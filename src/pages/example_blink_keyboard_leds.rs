use std::collections::VecDeque;

use super::pick_device;
use evdev::{LedCode, LedEvent};

use crate::{DataShared, Permission, pages::private};
use egui::Ui;
use egui_pages::{DisplayablePage, displayable_page_common};

#[derive(Debug, serde::Serialize, serde::Deserialize, Default)]
#[serde(default)]
pub struct UiExampleBlinkKeyboardLeds {
    is_open: bool,
    page_unique_number: usize,
    max_rows: u16,
    iteration: Option<u8>,
    iteration_count: u8,

    display_lines: VecDeque<String>,

    #[serde(skip)]
    device: Option<evdev::Device>,
}

impl DisplayablePage<DataShared, Permission, private::Token> for UiExampleBlinkKeyboardLeds {
    displayable_page_common!("Example Blink Keyboard Leds", &[], private::Token);

    fn show(&mut self, ui: &mut Ui, _data_shared: &mut DataShared) {
        egui::Panel::top(self.unique_prefix_for_id("top")).show_inside(ui, |ui| {
            self.ui_top_controls(ui);
            pick_device::ui_pick_device(ui, &mut self.device);
        });
        egui::CentralPanel::default().show_inside(ui, |ui| {
            self.ui_display_lines(ui);
        });
        self.drive_example();
    }
}

impl UiExampleBlinkKeyboardLeds {
    fn ui_top_controls(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label("Message Limit");
            ui.add(
                egui::DragValue::new(&mut self.max_rows)
                    .speed(100.0)
                    .range(10..=u16::MAX)
                    .clamp_existing_to_range(true),
            );
        });
        ui.horizontal(|ui| {
            ui.label(format!(
                "Current Message Count: {}",
                self.display_lines.len()
            ));
            if ui.button("Clear Display").clicked() {
                self.display_lines.clear();
            }
        });
        ui.horizontal(|ui| {
            ui.label("Iteration Count");
            ui.add(
                egui::DragValue::new(&mut self.iteration_count)
                    .speed(1.0)
                    .range(6..=u8::MAX)
                    .clamp_existing_to_range(true),
            );
        });
        ui.horizontal(|ui| {
            if ui
                .add_enabled(
                    self.iteration.is_none() && self.device.is_some(),
                    egui::Button::new("Start"),
                )
                .clicked()
            {
                self.iteration = Some(0);
                self.push_display("Start Blinking the Keyboard LEDS...");
            }
            if ui
                .add_enabled(self.iteration.is_some(), egui::Button::new("Abort"))
                .clicked()
            {
                self.iteration = None;
                self.push_display("Aborted");
            }
        });
    }

    fn ui_display_lines(&mut self, ui: &mut Ui) {
        if self.display_lines.len() > self.max_rows as usize {
            self.display_lines.pop_front();
        }
        let text_style = egui::TextStyle::Body;
        let row_height = ui.text_style_height(&text_style);
        egui::ScrollArea::vertical().auto_shrink(false).show_rows(
            ui,
            row_height,
            self.display_lines.len(),
            |ui, row_range| {
                for row in row_range {
                    ui.label(&self.display_lines[row]);
                }
            },
        );
    }

    fn drive_example(&mut self) {
        let mut msg = None;
        if let Some(device) = self.device.as_mut()
            && let Some(i) = self.iteration.as_mut()
        {
            if *i > self.iteration_count {
                self.iteration = None;
            } else {
                let on = *i % 2 != 0;
                device
                    .send_events(&[
                        *LedEvent::new(LedCode::LED_CAPSL, if on { i32::MAX } else { 0 }),
                        *LedEvent::new(LedCode::LED_NUML, if on { i32::MAX } else { 0 }),
                        *LedEvent::new(LedCode::LED_SCROLLL, if on { i32::MAX } else { 0 }),
                    ])
                    .expect("failed to send events");
                msg = Some(format!(
                    "Iteration: {i} - Leds: {}",
                    if on { "OFF" } else { "ON" }
                ));
                std::thread::sleep(std::time::Duration::from_secs(1));
                *i += 1;
            }
        }
        if let Some(msg) = msg {
            self.push_display(msg);
        }
    }

    fn push_display<S: Into<String>>(&mut self, value: S) {
        let value: String = value.into();
        for line in value.lines().filter_map(|x| {
            if x.trim().is_empty() {
                None
            } else {
                Some(x.trim())
            }
        }) {
            self.display_lines.push_back(line.to_owned());
        }
    }
}
