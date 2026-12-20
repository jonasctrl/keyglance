//! Drivers report key presses for one keyboard family. A layout file names its driver.

pub mod zsa;

use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use keyglance_core::{KeyPosition, KeyboardLayout};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    NeedsPermission,
    Disconnected,
    Connected { name: String },
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Key {
        position: KeyPosition,
        pressed: bool,
    },
    Layer(u8),
    Status(Status),
    /// The keymap read from the keyboard, with its own labels.
    Layout(KeyboardLayout),
}

/// The extension point for other keyboards. Add each driver to `DRIVERS` under the name layouts use.
pub trait KeyboardDriver: Send {
    /// Reads the keyboard on a thread of its own and sends events until the receiver hangs up.
    fn run(self: Box<Self>, events: Sender<Event>);
}

type MakeDriver = fn() -> Box<dyn KeyboardDriver>;

const DRIVERS: [(&str, MakeDriver); 1] = [("zsa", || Box::new(zsa::ZsaDriver))];

pub fn names() -> impl Iterator<Item = &'static str> {
    DRIVERS.iter().map(|(name, _)| *name)
}

/// Starts the driver with this name and returns its events, or none for an unknown name.
pub fn start(name: &str) -> Option<Receiver<Event>> {
    let (_, make) = DRIVERS.iter().find(|(driver, _)| *driver == name)?;
    let driver = make();
    let (sender, receiver) = mpsc::channel();
    thread::Builder::new()
        .name(format!("{name} driver"))
        .spawn(move || driver.run(sender))
        .expect("the driver thread starts");
    Some(receiver)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_layouts_name_a_registered_driver() {
        for name in ["moonlander", "voyager"] {
            let layout = KeyboardLayout::bundled(name).unwrap();
            assert!(names().any(|driver| driver == layout.driver), "{name} names {}", layout.driver);
        }
    }
}
