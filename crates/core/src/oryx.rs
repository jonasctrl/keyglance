//! The layouts that Oryx, ZSA's configurator, serves for firmware it built.
//!
//! The board's bundled layout lists its keys in the order Oryx does, so labels pair with keys by index.

use std::fmt;

use serde::Deserialize;
use serde_json::json;

use crate::layout::{KeyLabel, KeyboardLayout, Labels};

pub const ENDPOINT: &str = "https://oryx.zsa.io/graphql";

const QUERY: &str = "query getLayout($hashId: String!, $revisionId: String!, $geometry: String) {
  layout(hashId: $hashId, geometry: $geometry, revisionId: $revisionId) {
    revision { layers { keys } }
  }
}";

const LAYER_CODES: [&str; 5] = ["MO", "OSL", "TG", "TO", "TT"];

/// Short labels for QMK key codes without their "KC_" prefix. `NAMES` in scripts/build-layout.py must match.
const NAMES: &[(&str, &str)] = &[
    ("ESCAPE", "Esc"),
    ("LEFT", "←"),
    ("RIGHT", "→"),
    ("UP", "↑"),
    ("DOWN", "↓"),
    ("TAB", "Tab"),
    ("BSPC", "⌫"),
    ("SPACE", "Space"),
    ("ENTER", "⏎"),
    ("LEFT_CTRL", "⌃"),
    ("RIGHT_CTRL", "⌃"),
    ("LEFT_SHIFT", "⇧"),
    ("RIGHT_SHIFT", "⇧"),
    ("LEFT_ALT", "⌥"),
    ("RIGHT_ALT", "⌥"),
    ("LEFT_GUI", "⌘"),
    ("RIGHT_GUI", "⌘"),
    ("GRAVE", "`"),
    ("EQUAL", "="),
    ("MINUS", "-"),
    ("BSLS", "\\"),
    ("SCLN", ";"),
    ("QUOTE", "'"),
    ("COMMA", ","),
    ("DOT", "."),
    ("SLASH", "/"),
    ("LBRC", "["),
    ("RBRC", "]"),
    ("EXLM", "!"),
    ("AT", "@"),
    ("LCBR", "{"),
    ("RCBR", "}"),
    ("PIPE", "|"),
    ("HASH", "#"),
    ("DLR", "$"),
    ("LPRN", "("),
    ("RPRN", ")"),
    ("CIRC", "^"),
    ("TILD", "~"),
    ("ASTR", "*"),
    ("KP_PLUS", "+"),
    ("AMPR", "&"),
    ("HOME", "Home"),
    ("END", "End"),
    ("PGDN", "PgDn"),
    ("PAGE_UP", "PgUp"),
    ("MEDIA_PLAY_PAUSE", "⏯"),
    ("MEDIA_PREV_TRACK", "⏮"),
    ("MEDIA_NEXT_TRACK", "⏭"),
    ("AUDIO_VOL_UP", "Vol+"),
    ("AUDIO_VOL_DOWN", "Vol-"),
    ("AUDIO_MUTE", "Mute"),
    ("WWW_BACK", "Back"),
    ("DELETE", "Del"),
    ("CAPS_LOCK", "Caps"),
    ("ALL_T", "Hyper"),
    ("MEH_T", "Meh"),
    ("APPLICATION", "Menu"),
    ("CW_TOGG", "CW"),
    ("QK_BOOT", "Boot"),
    ("PERC", "%"),
    ("PLUS", "+"),
    ("MEDIA_STOP", "⏹"),
    ("MS_UP", "Ms↑"),
    ("MS_DOWN", "Ms↓"),
    ("MS_LEFT", "Ms←"),
    ("MS_RIGHT", "Ms→"),
    ("MS_BTN1", "Btn1"),
    ("MS_BTN2", "Btn2"),
    ("RGB_TOG", "RGB"),
    ("RGB_VAI", "Bri+"),
    ("RGB_VAD", "Bri-"),
    ("RGB_HUI", "Hue+"),
    ("RGB_HUD", "Hue-"),
    ("RGB_MODE_FORWARD", "Mode"),
    ("RGB_SLD", "Solid"),
    ("TOGGLE_LAYER_COLOR", "Colors"),
];

#[derive(Debug, PartialEq, Eq)]
pub struct Error(String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

/// The body of the request to `ENDPOINT` for the layout the firmware was built from.
pub fn request(layout: &str, revision: &str, geometry: &str) -> String {
    json!({
        "query": QUERY,
        "variables": { "hashId": layout, "revisionId": revision, "geometry": geometry },
    })
    .to_string()
}

/// Places the labels of an Oryx response on the keys of the board's bundled layout.
pub fn layout(response: &str, board: &KeyboardLayout) -> Result<KeyboardLayout, Error> {
    let decoded: Response = serde_json::from_str(response).map_err(|error| Error(error.to_string()))?;
    let Some(layers) = decoded.data.and_then(|data| data.layout).map(|layout| layout.revision.layers) else {
        let message = decoded.errors.into_iter().flatten().next().map(|error| error.message);
        return Err(Error(message.unwrap_or_else(|| "Oryx sent no layout".to_owned())));
    };
    if layers.iter().any(|layer| layer.keys.len() != board.keys.len()) {
        return Err(Error(format!("The Oryx layout does not have the keys of the {}", board.name)));
    }
    let layers = layers
        .iter()
        .map(|layer| {
            board
                .keys
                .iter()
                .zip(&layer.keys)
                .map(|(key, oryx_key)| (key.position().to_string(), key_label(oryx_key)))
                .filter(|(_, label)| !label.tap.is_empty() || !label.hold.is_empty())
                .collect::<Labels>()
        })
        .collect();
    Ok(KeyboardLayout { layers, ..board.clone() })
}

fn key_label(key: &Key) -> KeyLabel {
    let tap = match key.custom_label.as_deref() {
        Some(custom) if !custom.is_empty() => custom.to_owned(),
        _ => action_label(key.tap.as_ref()),
    };
    KeyLabel { tap, hold: action_label(key.hold.as_ref()) }
}

fn action_label(action: Option<&Action>) -> String {
    let Some(action) = action else { return String::new() };
    let Some(code) = action.code.as_deref() else { return String::new() };
    if code == "KC_TRANSPARENT" {
        return String::new();
    }
    if let Some(layer) = action.layer
        && LAYER_CODES.contains(&code)
    {
        return format!("{code} {layer}");
    }
    let name = code.strip_prefix("KC_").unwrap_or(code);
    NAMES.iter().find(|(code, _)| *code == name).map_or(name, |(_, label)| label).to_owned()
}

#[derive(Deserialize)]
struct Response {
    data: Option<Payload>,
    errors: Option<Vec<Message>>,
}

#[derive(Deserialize)]
struct Payload {
    layout: Option<Layout>,
}

#[derive(Deserialize)]
struct Layout {
    revision: Revision,
}

#[derive(Deserialize)]
struct Revision {
    layers: Vec<Layer>,
}

#[derive(Deserialize)]
struct Layer {
    keys: Vec<Key>,
}

#[derive(Deserialize)]
struct Message {
    message: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Key {
    tap: Option<Action>,
    hold: Option<Action>,
    custom_label: Option<String>,
}

#[derive(Deserialize)]
struct Action {
    code: Option<String>,
    layer: Option<i64>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Key;

    fn board() -> KeyboardLayout {
        KeyboardLayout {
            name: "test".into(),
            driver: "zsa".into(),
            width: 3.0,
            height: 1.0,
            keys: (0..3).map(|col| Key { row: 0, col, x: col.into(), y: 0.0, w: 1.0, h: 1.0, angle: 0.0 }).collect(),
            layers: Vec::new(),
        }
    }

    fn label(tap: &str, hold: &str) -> KeyLabel {
        KeyLabel { tap: tap.into(), hold: hold.into() }
    }

    #[test]
    fn labels_the_board_keys_in_oryx_order() {
        let response = r#"{"data": {"layout": {"revision": {"layers": [{"keys": [
            {"tap": {"code": "KC_ESCAPE"}, "hold": {"code": "MO", "layer": 1}},
            {"tap": {"code": "KC_A"}, "customLabel": "Alpha"},
            {"tap": {"code": "KC_TRANSPARENT"}}
        ]}]}}}}"#;
        let layout = layout(response, &board()).unwrap();
        assert_eq!(layout.keys, board().keys);
        let expected = Labels::from([("0,0".into(), label("Esc", "MO 1")), ("0,1".into(), label("Alpha", ""))]);
        assert_eq!(layout.layers, [expected]);
    }

    #[test]
    fn rejects_a_layout_for_another_board() {
        let response = r#"{"data": {"layout": {"revision": {"layers": [{"keys": [{"tap": {"code": "KC_A"}}]}]}}}}"#;
        assert!(layout(response, &board()).is_err());
    }

    #[test]
    fn reports_the_oryx_error() {
        let response = r#"{"data": {"layout": null}, "errors": [{"message": "Layout not found"}]}"#;
        assert_eq!(layout(response, &board()), Err(Error("Layout not found".into())));
    }

    #[test]
    fn names_match_the_layout_script() {
        let script = include_str!("../../../scripts/build-layout.py");
        let start = script.find("NAMES = {").expect("the script defines NAMES");
        let block = &script[start..start + script[start..].find("\n}").unwrap()];
        let strings = python_strings(block);
        let script_names: Vec<(&str, &str)> =
            strings.chunks(2).map(|pair| (pair[0].as_str(), pair[1].as_str())).collect();
        assert_eq!(script_names, NAMES);
    }

    fn python_strings(text: &str) -> Vec<String> {
        let mut strings = Vec::new();
        let mut chars = text.chars();
        while let Some(char) = chars.next() {
            if char != '"' {
                continue;
            }
            let mut string = String::new();
            while let Some(char) = chars.next() {
                match char {
                    '"' => break,
                    '\\' => string.extend(chars.next()),
                    _ => string.push(char),
                }
            }
            strings.push(string);
        }
        strings
    }
}
