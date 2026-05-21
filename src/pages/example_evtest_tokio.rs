//! Demonstrating how to monitor events with evdev + tokio

// cli/"tui" shared between the evtest examples
use super::pick_device;
use crate::{DataShared, Permission, pages::private};
use egui::Ui;
use egui_pages::{DisplayablePage, displayable_page_common};

#[derive(Debug, serde::Serialize, serde::Deserialize, Default)]
#[serde(default)]
pub struct UiExampleEvtestTokio {
    is_open: bool,
    page_unique_number: usize,
}

impl DisplayablePage<DataShared, Permission, private::Token> for UiExampleEvtestTokio {
    displayable_page_common!("Example Evtest Tokio", &[], private::Token);

    fn show(&mut self, ui: &mut Ui, _data_shared: &mut DataShared) {}
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let d = pick_device::pick_device();
    println!("{}", d);
    println!("Events:");
    let mut events = d.into_event_stream()?;
    loop {
        let ev = events.next_event().await?;
        println!("{:?}", ev);
    }
}
