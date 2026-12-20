//! The layout and settings files in `<config>/KeyGlance`.

use std::fs;
use std::path::{Path, PathBuf};

use keyglance_core::{KeyboardLayout, Settings};

/// The layout from `layout.json`, then `keyboard.json`, then the bundled Moonlander.
pub fn load_layout() -> KeyboardLayout {
    let folder = folder();
    for name in ["layout.json", "keyboard.json"] {
        if let Some(layout) = read(&folder.join(name), KeyboardLayout::from_json) {
            return layout;
        }
    }
    KeyboardLayout::fallback()
}

/// Saves the layout read from the keyboard, which `layout.json` overrides.
pub fn save_keyboard(layout: &KeyboardLayout) {
    write("keyboard.json", &layout.to_json());
}

pub fn load_settings() -> Settings {
    read(&folder().join("settings.json"), Settings::from_json).unwrap_or_default()
}

pub fn save_settings(settings: &Settings) {
    write("settings.json", &settings.to_json());
}

fn folder() -> PathBuf {
    dirs::config_dir().expect("the system has a config folder").join("KeyGlance")
}

fn read<T>(path: &Path, decode: fn(&str) -> serde_json::Result<T>) -> Option<T> {
    let json = fs::read_to_string(path).ok()?;
    decode(&json).inspect_err(|error| log::error!("Ignoring {} because {error}", path.display())).ok()
}

fn write(name: &str, json: &str) {
    let folder = folder();
    let path = folder.join(name);
    if let Err(error) = fs::create_dir_all(&folder).and_then(|()| fs::write(&path, json)) {
        log::error!("Saving {} failed: {error}", path.display());
    }
}
