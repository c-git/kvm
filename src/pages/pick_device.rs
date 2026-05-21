#![allow(dead_code)]
//! An arg parser/prompt shared between the `evtest*` examples. Also
//! demonstrates opening/finding connected devices.

pub fn pick_device() -> evdev::Device {
    todo!("remove from all examples")
}

pub(crate) fn ui_pick_device(ui: &mut egui::Ui, device: &mut Option<evdev::Device>) {
    use std::io::prelude::*;
    let mut should_clear = false;
    if let Some(x) = device.as_ref() {
        ui.horizontal(|ui| {
            ui.label(format!(
                "Currently selected device is: {}",
                x.name().unwrap_or("Unnamed")
            ));
            if ui.button("Clear Device").clicked() {
                should_clear = true;
            }
        });
    } else {
        let mut devices = evdev::enumerate().map(|t| t.1).collect::<Vec<_>>();
        // readdir returns them in reverse order from their eventN names for some reason
        devices.reverse();
        if devices.is_empty() {
            ui.label("No devices found you probably need privileges");
            return;
        }
        ui.label("Click the device you want to use");
        for d in devices {
            if ui.button(d.name().unwrap_or("Unnamed device")).clicked() {
                *device = Some(d);
                return;
            }
        }
    }

    if should_clear {
        *device = None;
    }
}
