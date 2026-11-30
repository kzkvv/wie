#!/usr/bin/env python3
"""Regenerate our synthetic test archive using a JDK (javac --release 8)."""
from io import BytesIO
from pathlib import Path
from subprocess import run
from struct import pack
from tempfile import TemporaryDirectory
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
from zlib import adler32, compress, crc32

FIXTURES = Path(__file__).resolve().parent

STUBS = {
    "midlet/MIDlet": """
        public abstract class MIDlet {
            public final native String getAppProperty(String key);
            public final native void notifyDestroyed();
            protected abstract void startApp();
            protected abstract void pauseApp();
            protected abstract void destroyApp(boolean unconditional);
        }""",
    "io/Connector": """
        public class Connector {
            public static native java.io.InputStream openInputStream(String name)
                throws java.io.IOException;
        }""",
    "lcdui/Display": """
        public class Display {
            public static native Display getDisplay(javax.microedition.midlet.MIDlet midlet);
            public native void setCurrent(Displayable displayable);
        }""",
    "lcdui/Displayable": """
        public class Displayable {
            public native int getWidth();
            public native int getHeight();
            public native void setCommandListener(CommandListener listener);
            public native void addCommand(Command command);
        }""",
    "lcdui/Command": "public class Command {}",
    "lcdui/CommandListener": """
        public interface CommandListener {
            void commandAction(Command command, Displayable displayable);
        }""",
    "lcdui/Canvas": """
        public abstract class Canvas extends Displayable {
            protected abstract void paint(Graphics graphics);
            protected void keyPressed(int key) {}
            public native void setFullScreenMode(boolean fullScreen);
            public native void repaint();
        }""",
    "lcdui/Graphics": """
        public class Graphics {
            public native void setColor(int rgb);
            public native void fillRect(int x, int y, int width, int height);
        }""",
    "lcdui/List": """
        public class List extends Displayable {
            public static final int EXCLUSIVE = 1;
            public static final Command SELECT_COMMAND = new Command();
            public List(String title, int type) {}
            public native int append(String label, Image image);
        }""",
    "lcdui/Image": "public class Image {}",
    "m3g/Object3D": "public class Object3D {}",
    "m3g/Image2D": "public class Image2D extends Object3D {}",
    "m3g/Texture2D": "public class Texture2D { public Texture2D(Image2D image) {} public native void setBlending(int mode); }",
    "m3g/World": "public class World extends Object3D {}",
    "m3g/Loader": "public class Loader { public static native Object3D[] load(String name) throws java.io.IOException; }",
    "m3g/Graphics3D": """
        public class Graphics3D {
            public static native Graphics3D getInstance();
            public native void bindTarget(Object target);
            public native void render(World world);
            public native void releaseTarget();
        }""",
    "rms/RecordStore": """
        public class RecordStore {
            public static native RecordStore openRecordStore(String name, boolean create);
            public native int getNumRecords();
            public native int addRecord(byte[] value, int offset, int length);
            public native void closeRecordStore();
        }""",
}


def add(archive, name, data):
    entry = ZipInfo(name)
    entry.compress_type = ZIP_DEFLATED
    archive.writestr(entry, data)


def texel_png():
    def chunk(kind, payload):
        return pack(">I", len(payload)) + kind + payload + pack(">I", crc32(kind + payload))
    return (b"\x89PNG\r\n\x1a\n"
            + chunk(b"IHDR", pack(">IIBBBBB", 1, 1, 8, 2, 0, 0, 0))
            + chunk(b"IDAT", compress(bytes([0, 32, 80, 160])))
            + chunk(b"IEND", b""))


def splash_scene():
    def obj(kind, data):
        return pack("<BI", kind, len(data)) + data

    def section(data, compressed=False):
        payload = compress(data) if compressed else data
        header = pack("<BII", int(compressed), len(payload) + 13, len(data))
        return header + payload + pack("<I", adler32(header + payload))

    def base(object_id):
        return pack("<III", object_id, 0, 0)

    # A world with an identity camera and a blue background, with no game assets.
    node = pack("<BBBBBIB", 0, 0, 1, 1, 255, 0xFFFFFFFF, 0)
    background = obj(4, base(1) + bytes([32, 80, 160, 255]) + bytes(23) + b"\x01")
    camera = obj(5, base(2) + node + pack("<Bffff", 49, 2, 1, 1, 10))
    world = obj(22, base(3) + node + pack("<IIII", 1, 3, 3, 2))
    scene = background + camera + world
    magic = b"\xabJSR184\xbb\r\n\x1a\n"
    objects = section(scene, compressed=True)
    def header(file_size):
        return section(obj(0, pack("<BB?II", 1, 0, False, file_size, len(scene)) + b"WIE test\x00"))
    return magic + header(len(magic) + len(header(0)) + len(objects)) + objects


with TemporaryDirectory() as directory:
    work = Path(directory)
    sources = []
    for name, body in STUBS.items():
        path = work / "javax/microedition" / (name + ".java")
        path.parent.mkdir(parents=True, exist_ok=True)
        package = name.rsplit("/", 1)[0]
        path.write_text(f"package javax.microedition.{package};\n{body}\n")
        sources.append(path)
    for name, body in {
        "lcdui/Command": """
            public class Command extends javax.microedition.lcdui.Command {
                public Command(String label, int type, int priority, char icon) {}
            }""",
        "io/ConnectionListener": "public interface ConnectionListener { void receiveData(byte[] data); }",
        "io/Connection": """
            public class Connection {
                public Connection(String locator) {}
                public native void setListener(ConnectionListener listener);
            }""",
    }.items():
        vendor = work / "com/siemens/mp" / (name + ".java")
        vendor.parent.mkdir(parents=True, exist_ok=True)
        vendor.write_text(f"package com.siemens.mp.{name.rsplit('/', 1)[0]};\n{body}\n")
        sources.append(vendor)
    classes = work / "classes"
    run(["javac", "--release", "8", "-g:none", "-d", classes, *sources, FIXTURES / "StackAttack2.java"], check=True)
    jar = BytesIO()
    with ZipFile(jar, "w") as archive:
        add(archive, "META-INF/MANIFEST.MF", "Manifest-Version: 1.0\r\n\r\n")
        for path in sorted((classes / "StackAttack2").glob("*.class")):
            add(archive, path.relative_to(classes).as_posix(), path.read_bytes())
        add(archive, "probe/payload.txt", "WIE synthetic regression fixture\n")
        add(archive, "probe/texel.png", texel_png())
        add(archive, "probe/splash.m3g", splash_scene())
    bundle = jar.getvalue()
    with ZipFile(FIXTURES / "wie-probe.zip", "w") as archive:
        add(archive, "probe.jar", bundle)
        add(archive, "probe.jad", (
            "MIDlet-1: WIE Probe,,StackAttack2.StackAttack2\n"
            "MIDlet-Vendor: Siemens AG\n"
            "MIDlet-Version: 1.01\n"
            f"MIDlet-Jar-Size: {len(bundle)}\n"
            "x-char: 99\n"
        ))
