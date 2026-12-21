use std::fmt;
use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

/// A screen area in points, from the top left of the screen.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub fn inset(self, margin: f64) -> Self {
        Self {
            x: self.x + margin,
            y: self.y + margin,
            width: self.width - 2.0 * margin,
            height: self.height - 2.0 * margin,
        }
    }
}

/// Where the overlay sits. x and y run from 0 to 1 across the space the overlay can move in, from the top left.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct OverlayPosition {
    x: f64,
    y: f64,
}

impl OverlayPosition {
    const SNAP_DISTANCE: f64 = 20.0;

    pub fn new(x: f64, y: f64) -> Self {
        Self { x: x.clamp(0.0, 1.0), y: y.clamp(0.0, 1.0) }
    }

    /// The position of an overlay dropped at `origin`. A drop near or past an edge snaps to it.
    pub fn from_origin(origin: Point, size: Size, area: Rect) -> Self {
        Self::new(
            Self::fraction(origin.x - area.x, area.width - size.width),
            Self::fraction(origin.y - area.y, area.height - size.height),
        )
    }

    pub fn origin(self, size: Size, area: Rect) -> Point {
        Point { x: area.x + self.x * (area.width - size.width), y: area.y + self.y * (area.height - size.height) }
    }

    fn fraction(offset: f64, space: f64) -> f64 {
        if offset < Self::SNAP_DISTANCE {
            0.0
        } else if offset > space - Self::SNAP_DISTANCE {
            1.0
        } else {
            offset / space
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export_to = "bindings.ts")]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Corner {
    pub const ALL: [Corner; 4] = [Corner::TopLeft, Corner::TopRight, Corner::BottomLeft, Corner::BottomRight];

    pub fn position(self) -> OverlayPosition {
        match self {
            Corner::TopLeft => OverlayPosition::new(0.0, 0.0),
            Corner::TopRight => OverlayPosition::new(1.0, 0.0),
            Corner::BottomLeft => OverlayPosition::new(0.0, 1.0),
            Corner::BottomRight => OverlayPosition::new(1.0, 1.0),
        }
    }

    /// The corner at a position, or none for a position the overlay was dragged to.
    pub fn at(position: OverlayPosition) -> Option<Corner> {
        Self::ALL.into_iter().find(|corner| corner.position() == position)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export_to = "bindings.ts")]
pub enum Theme {
    #[default]
    System,
    Dark,
    Light,
}

/// An opaque color, saved as "#rrggbb" like an HTML color input reports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(try_from = "String", into = "String")]
#[ts(type = "string", export_to = "bindings.ts")]
pub struct Color {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.red, self.green, self.blue)
    }
}

impl TryFrom<String> for Color {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let invalid = || format!("{text} is not a color like #ff9500");
        let hex = text
            .strip_prefix('#')
            .filter(|hex| hex.len() == 6 && hex.bytes().all(|byte| byte.is_ascii_hexdigit()))
            .ok_or_else(invalid)?;
        let channel = |range| u8::from_str_radix(&hex[range], 16).map_err(|_| invalid());
        Ok(Self { red: channel(0..2)?, green: channel(2..4)?, blue: channel(4..6)? })
    }
}

impl From<Color> for String {
    fn from(color: Color) -> Self {
        color.to_string()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub position: OverlayPosition,
    pub theme: Theme,
    pub scale: f64,
    pub highlight: Color,
    /// An accelerator such as "CommandOrControl+Alt+K", which is ⌥⌘K on macOS and Ctrl+Alt+K elsewhere.
    pub shortcut: String,
}

impl Settings {
    pub const SCALE_RANGE: RangeInclusive<f64> = 0.6..=2.0;

    /// Reads saved settings. A value out of range falls back to its default.
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        let mut settings: Self = serde_json::from_str(json)?;
        settings.position = OverlayPosition::new(settings.position.x, settings.position.y);
        if !Self::SCALE_RANGE.contains(&settings.scale) {
            settings.scale = Self::default().scale;
        }
        Ok(settings)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("settings always encode")
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            position: Corner::BottomRight.position(),
            theme: Theme::System,
            scale: 1.0,
            highlight: Color { red: 0xff, green: 0x95, blue: 0x00 },
            shortcut: "CommandOrControl+Alt+K".to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Rect = Rect { x: 0.0, y: 0.0, width: 1000.0, height: 600.0 };
    const SIZE: Size = Size { width: 400.0, height: 200.0 };

    #[test]
    fn saves_changes_for_the_next_launch() {
        let settings = Settings {
            position: OverlayPosition::new(0.25, 0.5),
            theme: Theme::Dark,
            scale: 1.5,
            highlight: Color { red: 51, green: 102, blue: 153 },
            shortcut: "CommandOrControl+Shift+L".into(),
        };
        assert_eq!(Settings::from_json(&settings.to_json()).unwrap(), settings);
        assert!(settings.to_json().contains(r##""highlight": "#336699""##));
    }

    #[test]
    fn ignores_a_scale_outside_the_range() {
        assert_eq!(Settings::from_json(r#"{"scale": 9}"#).unwrap().scale, 1.0);
    }

    #[test]
    fn rejects_a_color_that_is_not_hex() {
        assert!(Settings::from_json(r#"{"highlight": "orange"}"#).is_err());
        assert!(Settings::from_json(r##"{"highlight": "#ff95"}"##).is_err());
        assert!(Settings::from_json(r##"{"highlight": "#+f9500"}"##).is_err());
    }

    #[test]
    fn defaults_match_the_first_release() {
        let defaults = Settings::default();
        assert_eq!(Corner::at(defaults.position), Some(Corner::BottomRight));
        assert_eq!(defaults.theme, Theme::System);
        assert_eq!(defaults.scale, 1.0);
        assert_eq!(defaults.highlight.to_string(), "#ff9500");
    }

    #[test]
    fn places_the_corners_at_the_edges_of_the_area() {
        assert_eq!(Corner::TopLeft.position().origin(SIZE, AREA), Point { x: 0.0, y: 0.0 });
        assert_eq!(Corner::BottomRight.position().origin(SIZE, AREA), Point { x: 600.0, y: 400.0 });
    }

    #[test]
    fn keeps_a_dragged_position() {
        let position = OverlayPosition::from_origin(Point { x: 300.0, y: 100.0 }, SIZE, AREA);
        assert_eq!(position, OverlayPosition::new(0.5, 0.25));
        assert_eq!(position.origin(SIZE, AREA), Point { x: 300.0, y: 100.0 });
        assert_eq!(Corner::at(position), None);
    }

    #[test]
    fn snaps_to_an_edge_near_or_past_it() {
        let near_top_left = OverlayPosition::from_origin(Point { x: 10.0, y: 5.0 }, SIZE, AREA);
        assert_eq!(Corner::at(near_top_left), Some(Corner::TopLeft));
        let past_bottom_right = OverlayPosition::from_origin(Point { x: 900.0, y: 450.0 }, SIZE, AREA);
        assert_eq!(Corner::at(past_bottom_right), Some(Corner::BottomRight));
    }
}
