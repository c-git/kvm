//! Similar to the evtest tool.

// cli/"tui" shared between the evtest examples
use super::pick_device;

fn main() {
    let mut d = pick_device::pick_device();
    println!("{d}");
    println!("Events:");
    loop {
        for ev in d.fetch_events().unwrap() {
            println!("{ev:?}");
        }
    }
}
