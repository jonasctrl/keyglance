//! The logic of KeyGlance that needs no keyboard, window or file, so its tests run anywhere.

pub mod layout;
pub mod oryx;
pub mod settings;
pub mod zsa;

pub use layout::{Key, KeyLabel, KeyPosition, KeyboardLayout, Labels};
pub use settings::{Color, Corner, OverlayPosition, Point, Rect, Settings, Size, Theme};
