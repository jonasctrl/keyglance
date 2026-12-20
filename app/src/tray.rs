//! The tray icon and its menu with the keyboard status.

use std::process::Command;

use keyglance_drivers::Status;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, Theme, Wry};

use crate::{overlay, settings};

const ID: &str = "keyglance";
const INPUT_MONITORING: &str = "x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent";

const PIXELS: [&str; 14] = [
    ".....######.....",
    "...##########...",
    "..############..",
    ".##############.",
    ".##############.",
    ".###..###.##.##.",
    ".###..####..###.",
    ".##############.",
    ".######..######.",
    ".##############.",
    ".##..##..##..##.",
    ".##..##..##..##.",
    "##..##....##..##",
    "#..##......##..#",
];
// macOS draws a tray icon 22 points high, so a 44-pixel square maps one to one onto a Retina screen.
#[cfg(target_os = "macos")]
const CELLS: usize = 22;
#[cfg(not(target_os = "macos"))]
const CELLS: usize = 16;
const SCALE: usize = 2;

struct Tray {
    status: MenuItem<Wry>,
}

pub fn create(app: &AppHandle, theme: Theme) -> tauri::Result<()> {
    let status = MenuItem::with_id(app, "status", "No keyboard found", false, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &status,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "toggle", "Show or Hide Keyboard", true, None::<&str>)?,
            &MenuItem::with_id(app, "settings", "Settings…", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "quit", "Quit KeyGlance", true, None::<&str>)?,
        ],
    )?;
    TrayIconBuilder::with_id(ID)
        .icon_templated(icon(theme))
        .tooltip("KeyGlance")
        .menu(&menu)
        .on_menu_event(|app, event| {
            let id = event.id().as_ref();
            let result = match id {
                "status" => Command::new("open").arg(INPUT_MONITORING).spawn().map(drop).map_err(Into::into),
                "toggle" => overlay::toggle(app),
                "settings" => settings::open(app),
                "quit" => {
                    app.exit(0);
                    Ok(())
                }
                _ => Ok(()),
            };
            if let Err(error) = result {
                log::error!("The menu item {id} failed: {error}");
            }
        })
        .build(app)?;
    app.manage(Tray { status });
    Ok(())
}

/// Shows the keyboard status. Only macOS asks for a permission, so only there the item opens the privacy settings.
pub fn show_status(app: &AppHandle, status: &Status) {
    let (text, enabled) = match status {
        Status::NeedsPermission => ("Allow Input Monitoring…".to_owned(), true),
        Status::Disconnected => ("No keyboard found".to_owned(), false),
        Status::Connected { name } => (format!("{name} connected"), false),
    };
    let item = &app.state::<Tray>().status;
    if let Err(error) = item.set_text(text).and_then(|()| item.set_enabled(enabled)) {
        log::error!("Showing the keyboard status failed: {error}");
    }
}

/// Redraws the icon in the color that stands out on the theme. macOS draws it as a template and ignores the color.
pub fn show_theme(app: &AppHandle, theme: Theme) {
    let Some(tray) = app.tray_by_id(ID) else {
        return;
    };
    if let Err(error) = tray.set_icon_templated(Some(icon(theme))) {
        log::error!("Redrawing the tray icon failed: {error}");
    }
}

/// Draws the creature in a square of `CELLS`, with `SCALE` pixels for each of its pixels.
fn icon(theme: Theme) -> Image<'static> {
    let color = if theme == Theme::Dark { [255, 255, 255, 255] } else { [0, 0, 0, 255] };
    let left = (CELLS - PIXELS[0].len()) / 2;
    let top = (CELLS - PIXELS.len()) / 2;
    let size = CELLS * SCALE;
    let mut rgba = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        let row = (y / SCALE).checked_sub(top).and_then(|row| PIXELS.get(row));
        for x in 0..size {
            let pixel = (x / SCALE).checked_sub(left).and_then(|col| row?.as_bytes().get(col));
            rgba.extend(if pixel == Some(&b'#') { color } else { [0; 4] });
        }
    }
    Image::new_owned(rgba, size as u32, size as u32)
}
