//! The tray icon and its menu with the keyboard status.

use std::io;
use std::process::Command;
use std::thread;

use keyglance_drivers::Status;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, Wry};

use crate::{overlay, settings};

// The status item's text when the keyboard needs a permission, and the page that grants it. macOS asks for Input
// Monitoring, Linux needs ZSA's udev rule, and Windows asks for nothing.
#[cfg(target_os = "macos")]
const PERMISSION: &str = "Allow Input Monitoring…";
#[cfg(target_os = "macos")]
const PERMISSION_PAGE: &str = "x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent";
#[cfg(not(target_os = "macos"))]
const PERMISSION: &str = "Set Up Keyboard Access…";
#[cfg(not(target_os = "macos"))]
const PERMISSION_PAGE: &str = "https://github.com/zsa/wally/wiki/Linux-install";
/// The command that opens a page in the app that the system picks for it.
const OPENER: &str = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };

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
/// macOS colors the icon as a template for the menu bar. Elsewhere the purple of the app icon reads on light and dark
/// panels alike.
const COLOR: [u8; 4] = if cfg!(target_os = "macos") { [0, 0, 0, 255] } else { [0x7e, 0x5b, 0xb5, 255] };

struct Tray {
    status: MenuItem<Wry>,
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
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
    TrayIconBuilder::new()
        .icon_templated(icon())
        .tooltip("KeyGlance")
        .menu(&menu)
        .on_menu_event(|app, event| {
            let id = event.id().as_ref();
            let result = match id {
                "status" => open(PERMISSION_PAGE).map_err(Into::into),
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

/// Shows the keyboard status. When the keyboard needs a permission, the item opens the page that grants it.
pub fn show_status(app: &AppHandle, status: &Status) {
    let (text, enabled) = match status {
        Status::NeedsPermission => (PERMISSION.to_owned(), true),
        Status::Disconnected => ("No keyboard found".to_owned(), false),
        Status::Connected { name } => (format!("{name} connected"), false),
    };
    let item = &app.state::<Tray>().status;
    if let Err(error) = item.set_text(text).and_then(|()| item.set_enabled(enabled)) {
        log::error!("Showing the keyboard status failed: {error}");
    }
}

/// Opens a page, and reaps the opener once it has handed the page over.
fn open(page: &str) -> io::Result<()> {
    let mut child = Command::new(OPENER).arg(page).spawn()?;
    thread::spawn(move || child.wait());
    Ok(())
}

/// Draws the creature in a square of `CELLS`, with `SCALE` pixels for each of its pixels.
fn icon() -> Image<'static> {
    let left = (CELLS - PIXELS[0].len()) / 2;
    let top = (CELLS - PIXELS.len()) / 2;
    let size = CELLS * SCALE;
    let mut rgba = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        let row = (y / SCALE).checked_sub(top).and_then(|row| PIXELS.get(row));
        for x in 0..size {
            let pixel = (x / SCALE).checked_sub(left).and_then(|col| row?.as_bytes().get(col));
            rgba.extend(if pixel == Some(&b'#') { COLOR } else { [0; 4] });
        }
    }
    Image::new_owned(rgba, size as u32, size as u32)
}
