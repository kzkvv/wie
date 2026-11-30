use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

use test_utils::{TestPlatform, TestPlatformEvent};
use wie_backend::{Emulator, Event, KeyCode, Options, extract_zip};
use wie_j2me::J2MEEmulator;

const BUNDLE: &[u8] = include_bytes!("../../tests/fixtures/wie-probe.zip");

fn tick_until(emulator: &mut dyn Emulator, phase: &str, condition: impl Fn() -> bool) {
    for _ in 0..512 {
        emulator.handle_event(Event::Redraw);
        emulator.tick().unwrap_or_else(|error| panic!("{phase}: {error:?}"));
        if condition() {
            return;
        }
    }
    panic!("MIDlet did not reach {phase}");
}

#[test]
fn jad_suite_receives_input_while_startup_is_waiting_and_exits_cleanly() {
    let frames = Arc::new(Mutex::new(Vec::new()));
    let exited = Arc::new(AtomicBool::new(false));
    let platform = TestPlatform::with_paint_handler({
        let frames = frames.clone();
        move |image| {
            let pixel = image.get_pixel(0, 0);
            frames.lock().unwrap().push((image.width(), image.height(), [pixel.r, pixel.g, pixel.b]));
        }
    })
    .on_event({
        let exited = exited.clone();
        move |event| {
            if matches!(event, TestPlatformEvent::Exit) {
                exited.store(true, Ordering::Relaxed);
            }
        }
    });

    let files = extract_zip(BUNDLE).unwrap();
    let (title, _) = J2MEEmulator::archive_metadata(&files).unwrap().unwrap();
    assert_eq!(title, "WIE Probe");
    let mut emulator = J2MEEmulator::from_archive(Box::new(platform), files, Options::default()).unwrap();
    let painted = |color| frames.lock().unwrap().contains(&(101, 64, color));

    // The fixture checks the JAD argument and reads a bundled resource before painting the splash.
    tick_until(&mut emulator, "splash shown from startApp", || painted([0x20, 0x50, 0xa0]));
    emulator.handle_event(Event::Keydown(KeyCode::RIGHT));
    tick_until(&mut emulator, "menu shown after the Siemens key was delivered during startup", || {
        painted([0x26, 0x37, 0x46])
    });
    emulator.handle_event(Event::Keydown(KeyCode::OK));
    tick_until(&mut emulator, "another game frame after selecting the menu", || {
        frames.lock().unwrap().last() == Some(&(101, 64, [0x20, 0x50, 0xa0]))
    });
    emulator.handle_event(Event::Keydown(KeyCode::LEFT));
    tick_until(&mut emulator, "active game received the Siemens left key", || painted([0xa0, 0x20, 0x40]));
    emulator.handle_event(Event::Keydown(KeyCode::RIGHT_SOFT_KEY));
    tick_until(&mut emulator, "MIDlet requested platform exit", || exited.load(Ordering::Relaxed));
}
