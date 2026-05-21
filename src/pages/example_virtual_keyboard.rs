// Create a virtual keyboard, just while this is running.
// Generally this requires root.

use crate::{DataShared, Permission, pages::private};
use egui::Ui;
use egui_pages::{DisplayablePage, displayable_page_common};
use evdev::KeyEvent;
use evdev::{AttributeSet, EventType, InputEvent, KeyCode, uinput::VirtualDevice};
use std::thread::sleep;
use std::time::Duration;

#[derive(Debug, serde::Serialize, serde::Deserialize, Default)]
#[serde(default)]
pub struct UiExampleVirtualKeyboard {
    is_open: bool,
    page_unique_number: usize,
}

impl DisplayablePage<DataShared, Permission, private::Token> for UiExampleVirtualKeyboard {
    displayable_page_common!("Example Virtual Keyboard", &[], private::Token);

    fn show(&mut self, ui: &mut Ui, _data_shared: &mut DataShared) {}
}

fn main() -> std::io::Result<()> {
    let mut keys = AttributeSet::<KeyCode>::new();
    keys.insert(KeyCode::BTN_DPAD_UP);

    let mut device = VirtualDevice::builder()?
        .name("Fake Keyboard")
        .with_keys(&keys)?
        .build()
        .unwrap();

    for path in device.enumerate_dev_nodes_blocking()? {
        let path = path?;
        println!("Available as {}", path.display());
    }

    // Note this will ACTUALLY PRESS the button on your computer.
    // Hopefully you don't have BTN_DPAD_UP bound to anything important.
    let code = KeyCode::BTN_DPAD_UP.code();

    println!("Waiting for Ctrl-C...");
    loop {
        // this guarantees a key event
        let down_event = *KeyEvent::new(KeyCode(code), 1);
        device.emit(&[down_event]).unwrap();
        println!("Pressed.");
        sleep(Duration::from_secs(2));

        // alternatively we can create a InputEvent, which will be any variant of
        // InputEvent depending on the type_ value
        let up_event = InputEvent::new(EventType::KEY.0, code, 0);
        device.emit(&[up_event]).unwrap();
        println!("Released.");
        sleep(Duration::from_secs(2));
    }
}
