//! The settings window, the global shortcut and Open at login.

use keyglance_core::{Color, Corner, Settings, Theme};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};
use ts_rs::TS;

use crate::{model, overlay};

const LABEL: &str = "settings";

#[derive(Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "bindings.ts")]
pub struct SettingsState {
    /// No corner means the user dragged the overlay somewhere else.
    corner: Option<Corner>,
    scale: f64,
    theme: Theme,
    highlight: Color,
    shortcut: String,
    open_at_login: bool,
    #[ts(type = "\"macos\" | \"windows\" | \"linux\"")]
    platform: &'static str,
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "bindings.ts")]
pub enum Change {
    Corner(Corner),
    Scale(f64),
    Theme(Theme),
    Highlight(Color),
    Shortcut(String),
    OpenAtLogin(bool),
}

pub fn open(app: &AppHandle) -> tauri::Result<()> {
    let window = match app.get_webview_window(LABEL) {
        Some(window) => window,
        None => WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("settings/index.html".into()))
            .title("KeyGlance Settings")
            .inner_size(400.0, 424.0)
            .resizable(false)
            .center()
            .build()?,
    };
    window.unminimize()?;
    window.show()?;
    // This also brings the app to the front on macOS, where it has no Dock icon to click.
    window.set_focus()
}

pub fn emit_state(app: &AppHandle) {
    if let Err(error) = app.emit_to(LABEL, "settings-state", state(app)) {
        log::error!("Sending settings-state failed: {error}");
    }
}

#[tauri::command]
pub fn settings_state(app: AppHandle) -> SettingsState {
    state(&app)
}

#[tauri::command]
pub fn update_settings(app: AppHandle, change: Change) -> Result<SettingsState, String> {
    update(&app, change)?;
    Ok(state(&app))
}

#[tauri::command]
pub fn reset_settings(app: AppHandle) -> tauri::Result<SettingsState> {
    reset(&app)?;
    Ok(state(&app))
}

fn state(app: &AppHandle) -> SettingsState {
    let open_at_login = app.autolaunch().is_enabled().unwrap_or_default();
    let settings = model::lock(app).settings.clone();
    SettingsState {
        corner: Corner::at(settings.position),
        scale: settings.scale,
        theme: settings.theme,
        highlight: settings.highlight,
        shortcut: settings.shortcut,
        open_at_login,
        platform: std::env::consts::OS,
    }
}

fn update(app: &AppHandle, change: Change) -> Result<(), String> {
    let moves = matches!(change, Change::Corner(_) | Change::Scale(_));
    let mut settings = model::lock(app).settings.clone();
    match change {
        Change::Corner(corner) => settings.position = corner.position(),
        Change::Scale(scale) => {
            let range = Settings::SCALE_RANGE;
            if !range.contains(&scale) {
                return Err(format!("The size must be from {} to {}", range.start(), range.end()));
            }
            settings.scale = scale;
        }
        Change::Theme(theme) => settings.theme = theme,
        Change::Highlight(highlight) => settings.highlight = highlight,
        Change::Shortcut(shortcut) => {
            replace_shortcut(app, &settings.shortcut, &shortcut)?;
            settings.shortcut = shortcut;
        }
        Change::OpenAtLogin(open) => {
            let autostart = app.autolaunch();
            let result = if open { autostart.enable() } else { autostart.disable() };
            return result.map_err(|error| error.to_string());
        }
    }
    model::save_settings(app, settings);
    if moves && let Err(error) = overlay::reposition(app) {
        log::error!("Moving the overlay failed: {error}");
    }
    overlay::emit_state(app);
    Ok(())
}

/// Restores the defaults but leaves Open at login as it is.
fn reset(app: &AppHandle) -> tauri::Result<()> {
    let mut settings = Settings::default();
    let old = model::lock(app).settings.shortcut.clone();
    if let Err(error) = replace_shortcut(app, &old, &settings.shortcut) {
        log::warn!("Keeping the shortcut {old} because {error}");
        settings.shortcut = old;
    }
    model::save_settings(app, settings);
    overlay::reposition(app)?;
    overlay::emit_state(app);
    Ok(())
}

/// Registers the new shortcut before it lets the old one go, so a shortcut the system refuses changes nothing.
/// The error is a sentence for the settings page.
fn replace_shortcut(app: &AppHandle, old: &str, new: &str) -> Result<(), String> {
    let new = new.parse::<Shortcut>().map_err(|error| {
        log::warn!("Parsing the shortcut {new} failed: {error}");
        "KeyGlance can't use this key in a shortcut.".to_owned()
    })?;
    let shortcuts = app.global_shortcut();
    if shortcuts.is_registered(new) {
        return Ok(());
    }
    shortcuts.register(new).map_err(|error| {
        log::warn!("Registering the shortcut failed: {error}");
        "The system refused this shortcut. Another app may use it.".to_owned()
    })?;
    // The old shortcut is not registered when the system refused it at launch.
    if let Ok(old) = old.parse::<Shortcut>()
        && old != new
    {
        let _ = shortcuts.unregister(old);
    }
    Ok(())
}
