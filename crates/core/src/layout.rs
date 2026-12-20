use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::settings::Size;

const BUNDLED: [(&str, &str); 2] = [
    ("moonlander", include_str!("../../../Resources/Layouts/moonlander.json")),
    ("voyager", include_str!("../../../Resources/Layouts/voyager.json")),
];

/// The size of one key unit and of the margin around the keys, in points at a scale of 1.
pub const UNIT: f64 = 36.0;
pub const INSET: f64 = 10.0;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyLabel {
    pub tap: String,
    pub hold: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct KeyPosition {
    pub row: u8,
    pub col: u8,
}

/// Layers name their keys as "row,col".
impl fmt::Display for KeyPosition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.row, self.col)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Key {
    pub row: u8,
    pub col: u8,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub angle: f64,
}

impl Key {
    pub fn position(&self) -> KeyPosition {
        KeyPosition { row: self.row, col: self.col }
    }
}

pub type Labels = BTreeMap<String, KeyLabel>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KeyboardLayout {
    pub name: String,
    pub driver: String,
    pub width: f64,
    pub height: f64,
    pub keys: Vec<Key>,
    pub layers: Vec<Labels>,
}

impl KeyboardLayout {
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("a layout always encodes")
    }

    /// The layout bundled for a board, such as "moonlander" or "voyager".
    pub fn bundled(name: &str) -> Option<Self> {
        let (_, json) = BUNDLED.iter().find(|(bundled, _)| *bundled == name)?;
        Some(Self::from_json(json).expect("the bundled layouts decode"))
    }

    /// The layout shown until the keyboard reports its own.
    pub fn fallback() -> Self {
        Self::bundled("moonlander").expect("the Moonlander layout is bundled")
    }

    /// The labels of a layer. A layer past the last one uses the last one.
    pub fn labels(&self, layer: usize) -> Option<&Labels> {
        self.layers.get(layer.min(self.layers.len().saturating_sub(1)))
    }

    pub fn label(&self, layer: usize, key: &Key) -> Option<&KeyLabel> {
        self.labels(layer)?.get(&key.position().to_string())
    }

    /// The size of the overlay that shows this layout, in points.
    pub fn overlay_size(&self, scale: f64) -> Size {
        Size { width: (self.width * UNIT + 2.0 * INSET) * scale, height: (self.height * UNIT + 2.0 * INSET) * scale }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn bundled_layouts_have_unique_keys() {
        for (name, count) in [("moonlander", 72), ("voyager", 52)] {
            let layout = KeyboardLayout::bundled(name).unwrap();
            assert_eq!(layout.keys.len(), count, "{name}");
            let positions: BTreeSet<_> = layout.keys.iter().map(Key::position).collect();
            assert_eq!(positions.len(), count, "{name}");
        }
    }

    #[test]
    fn every_label_belongs_to_a_key() {
        for (name, _) in BUNDLED {
            let layout = KeyboardLayout::bundled(name).unwrap();
            let positions: BTreeSet<_> = layout.keys.iter().map(|key| key.position().to_string()).collect();
            for (index, labels) in layout.layers.iter().enumerate() {
                for position in labels.keys() {
                    assert!(positions.contains(position), "{name} layer {index} labels {position}, which is no key");
                }
            }
        }
    }

    #[test]
    fn every_key_fits_inside_the_layout() {
        for (name, _) in BUNDLED {
            let layout = KeyboardLayout::bundled(name).unwrap();
            for key in &layout.keys {
                assert!(key.x >= 0.0 && key.y >= 0.0, "{name} {key:?}");
                assert!(key.x + key.w <= layout.width + 0.001, "{name} {key:?}");
                assert!(key.y + key.h <= layout.height + 0.001, "{name} {key:?}");
            }
        }
    }

    #[test]
    fn label_falls_back_to_the_last_layer() {
        let layout = KeyboardLayout::fallback();
        let key = &layout.keys[0];
        assert_eq!(layout.label(99, key), layout.label(layout.layers.len() - 1, key));
    }

    #[test]
    fn saved_layout_reads_back_unchanged() {
        let layout = KeyboardLayout::fallback();
        assert_eq!(KeyboardLayout::from_json(&layout.to_json()).unwrap(), layout);
    }
}
