package StackAttack2;

import java.io.InputStream;
import javax.microedition.io.Connector;
import javax.microedition.lcdui.*;
import javax.microedition.m3g.Graphics3D;
import javax.microedition.m3g.Image2D;
import javax.microedition.m3g.Loader;
import javax.microedition.m3g.Texture2D;
import javax.microedition.m3g.World;
import javax.microedition.midlet.MIDlet;
import javax.microedition.rms.RecordStore;

/** Synthetic MIDlet. Its name activates the Siemens MT50 compatibility profile. */
public final class StackAttack2 extends MIDlet implements com.siemens.mp.io.ConnectionListener {
    private volatile boolean inputDuringStartup;
    private boolean playing;
    private int color = 0x2050a0;

    protected void startApp() {
        if (!"99".equals(getAppProperty("x-char"))) {
            throw new IllegalStateException("JAD property missing");
        }
        if (!"en".equals(System.getProperty("microedition.locale"))) {
            throw new IllegalStateException("Locale does not match bundled resources");
        }
        new com.siemens.mp.io.Connection("probe").setListener(this);
        final World scene;
        try {
            InputStream input = Connector.openInputStream("resource:\\probe\\payload.txt");
            int value = input.read();
            input.close();
            if (value != 'W') throw new IllegalStateException("Wrong resource payload");
            RecordStore records = RecordStore.openRecordStore("probe", true);
            if (records.getNumRecords() == 0) {
                records.addRecord(new byte[] { 1 }, 0, 1);
            } else {
                color = 0x4080a0; // This marker appears only after reopening the same save.
            }
            records.closeRecordStore();
            Image2D pixels = (Image2D) Loader.load("/probe/texel.png")[0];
            new Texture2D(pixels).setBlending(228); // FUNC_REPLACE
            scene = (World) Loader.load("/probe/splash.m3g")[0];
        } catch (Exception e) {
            throw new IllegalStateException("Bundled resource unavailable: " + e);
        }

        final Display display = Display.getDisplay(this);
        final Canvas screen = new Canvas() {
            protected void paint(Graphics graphics) {
                if (!playing) {
                    Graphics3D renderer = Graphics3D.getInstance();
                    renderer.bindTarget(graphics);
                    renderer.render(scene);
                    renderer.releaseTarget();
                    return;
                }
                graphics.setColor(color);
                graphics.fillRect(0, 0, getWidth(), getHeight());
            }

            protected void keyPressed(int key) {
                if (!playing && key == -62) {
                    inputDuringStartup = true;
                    return;
                }
                if (!playing) return;
                if (key == -12) {
                    notifyDestroyed();
                } else if (key == -61 || key == -62 || key == -26) {
                    color = key == -61 ? 0xa02040 : key == -62 ? 0x208040 : 0xd0a020;
                    repaint();
                }
            }
        };
        screen.setFullScreenMode(true);
        display.setCurrent(screen);

        // Long enough for the event queue to run, finite even if it is never scheduled.
        for (int i = 0; i < 2_000_000 && !inputDuringStartup; i++) {}
        if (!inputDuringStartup) throw new IllegalStateException("Startup input was not delivered");

        List menu = new List("Probe menu", List.EXCLUSIVE);
        for (int i = 0; i < 10; i++) menu.append("Item " + i, null);
        menu.addCommand(new com.siemens.mp.lcdui.Command("Back", 2, 1, ' '));
        menu.setCommandListener(new CommandListener() {
            public void commandAction(Command command, Displayable view) {
                if (command == List.SELECT_COMMAND) {
                    playing = true;
                    display.setCurrent(screen);
                } else {
                    notifyDestroyed();
                }
            }
        });
        display.setCurrent(menu);
    }

    protected void pauseApp() {}
    protected void destroyApp(boolean unconditional) {}
    public void receiveData(byte[] data) {}
}
