//! The transparent window that shows the layout and lights up the pressed keys.

use std::thread;
use std::time::Duration;

use keyglance_core::layout::{INSET, UNIT};
use keyglance_core::{Color, Key, KeyLabel, KeyPosition, OverlayPosition, Point, Rect, Theme};
use serde::Serialize;
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, Monitor, PhysicalPosition, Position, WebviewUrl,
    WebviewWindow, WebviewWindowBuilder,
};

use crate::model::{self, Model};
use crate::{settings, store};

const LABEL: &str = "overlay";
const MARGIN: f64 = 16.0;
const POLL_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Clone, Serialize)]
pub struct OverlayState {
    width: f64,
    height: f64,
    unit: f64,
    inset: f64,
    scale: f64,
    theme: Theme,
    highlight: Color,
    keys: Vec<OverlayKey>,
}

#[derive(Clone, Serialize)]
struct OverlayKey {
    #[serde(flatten)]
    key: Key,
    #[serde(flatten)]
    label: KeyLabel,
    pressed: bool,
}

#[derive(Clone, Serialize)]
struct KeyPress {
    #[serde(flatten)]
    position: KeyPosition,
    pressed: bool,
}

pub fn create(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("overlay.html".into()))
        .title("KeyGlance")
        .visible(false)
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .resizable(false)
        .always_on_top(true)
        .visible_on_all_workspaces(true)
        .skip_taskbar(true)
        .focused(false)
        .focusable(false)
        .accept_first_mouse(true)
        .build()?;
    // Tauri has no setting that shows a window over full screen apps.
    #[cfg(target_os = "macos")]
    {
        use objc2_app_kit::{NSWindow, NSWindowCollectionBehavior as Behavior};
        // SAFETY: Tauri returns the overlay's NSWindow, and the app sets it up on the main thread.
        let ns_window = unsafe { &*window.ns_window()?.cast::<NSWindow>() };
        ns_window
            .setCollectionBehavior(Behavior::CanJoinAllSpaces | Behavior::FullScreenAuxiliary | Behavior::Stationary);
    }
    Ok(window)
}

pub fn toggle(app: &AppHandle) -> tauri::Result<()> {
    let window = window(app);
    if window.is_visible()? {
        return window.hide();
    }
    model::lock(app).layout = store::load_layout();
    place(app, &window)?;
    emit_state(app);
    window.set_ignore_cursor_events(true)?;
    window.show()?;
    follow_option_key(app.clone(), window);
    Ok(())
}

/// Moves a visible overlay to its position after the layout, the corner or the size changed.
pub fn reposition(app: &AppHandle) -> tauri::Result<()> {
    let window = window(app);
    if !window.is_visible()? {
        return Ok(());
    }
    place(app, &window)
}

pub fn emit_state(app: &AppHandle) {
    let state = state(&model::lock(app));
    if let Err(error) = app.emit_to(LABEL, "overlay-state", state) {
        log::error!("Sending overlay-state failed: {error}");
    }
}

pub fn emit_key(app: &AppHandle, position: KeyPosition, pressed: bool) {
    if let Err(error) = app.emit_to(LABEL, "overlay-key", KeyPress { position, pressed }) {
        log::error!("Sending overlay-key failed: {error}");
    }
}

#[tauri::command]
pub fn overlay_state(app: AppHandle) -> OverlayState {
    state(&model::lock(&app))
}

#[tauri::command]
pub fn toggle_overlay(app: AppHandle) -> tauri::Result<()> {
    toggle(&app)
}

#[tauri::command]
pub fn drag_start(app: AppHandle) -> tauri::Result<()> {
    let window = window(&app);
    let origin = window.outer_position()?.to_logical::<f64>(window.scale_factor()?);
    model::lock(&app).drag = Some(Point { x: origin.x, y: origin.y });
    Ok(())
}

#[tauri::command]
pub fn drag_move(app: AppHandle, dx: f64, dy: f64) -> tauri::Result<()> {
    let Some(origin) = model::lock(&app).drag else {
        return Ok(());
    };
    window(&app).set_position(LogicalPosition::new(origin.x + dx, origin.y + dy))
}

/// Saves where the overlay was dropped, which snaps it to an edge within 20 points.
#[tauri::command]
pub fn drag_end(app: AppHandle) -> tauri::Result<()> {
    if model::lock(&app).drag.take().is_none() {
        return Ok(());
    }
    let Some(monitor) = monitor_under_cursor(&app)? else {
        return Ok(());
    };
    let window = window(&app);
    let origin = window.outer_position()?.to_logical::<f64>(monitor.scale_factor());

    let model = model::lock(&app);
    let size = model.layout.overlay_size(model.settings.scale);
    let mut settings = model.settings.clone();
    drop(model);
    settings.position = OverlayPosition::from_origin(Point { x: origin.x, y: origin.y }, size, area(&monitor));
    settings::save(&app, settings);
    place(&app, &window)?;
    settings::emit_state(&app);
    Ok(())
}

fn window(app: &AppHandle) -> WebviewWindow {
    app.get_webview_window(LABEL).expect("the overlay window lives as long as the app")
}

fn state(model: &Model) -> OverlayState {
    let layout = &model.layout;
    let settings = &model.settings;
    let size = layout.overlay_size(settings.scale);
    let keys = layout
        .keys
        .iter()
        .map(|key| OverlayKey {
            key: key.clone(),
            label: layout.label(model.layer.into(), key).cloned().unwrap_or_default(),
            pressed: model.pressed.contains(&key.position()),
        })
        .collect();
    OverlayState {
        width: size.width,
        height: size.height,
        unit: UNIT * settings.scale,
        inset: INSET * settings.scale,
        scale: settings.scale,
        theme: settings.theme,
        highlight: settings.highlight,
        keys,
    }
}

/// Sizes the overlay for the layout and moves it to its position on the monitor under the cursor.
fn place(app: &AppHandle, window: &WebviewWindow) -> tauri::Result<()> {
    let Some(monitor) = monitor_under_cursor(app)? else {
        return Ok(());
    };
    let model = model::lock(app);
    let size = model.layout.overlay_size(model.settings.scale);
    let origin = model.settings.position.origin(size, area(&monitor));
    drop(model);

    window.set_size(LogicalSize::new(size.width, size.height))?;
    // Windows places windows in pixels, so a point converts with the scale of the monitor it lands on.
    let position: Position = if cfg!(windows) {
        PhysicalPosition::new(origin.x * monitor.scale_factor(), origin.y * monitor.scale_factor()).into()
    } else {
        LogicalPosition::new(origin.x, origin.y).into()
    };
    window.set_position(position)
}

fn monitor_under_cursor(app: &AppHandle) -> tauri::Result<Option<Monitor>> {
    let Some(primary) = app.primary_monitor()? else {
        return Ok(None);
    };
    let cursor = app.cursor_position()?;
    // Tauri reports the cursor in pixels of the primary monitor, but finds monitors by points on macOS and Linux.
    #[cfg(not(windows))]
    let cursor = cursor.to_logical::<f64>(primary.scale_factor());
    Ok(Some(app.monitor_from_point(cursor.x, cursor.y)?.unwrap_or(primary)))
}

/// The work area of a monitor in points, less the margin the overlay keeps from its edges.
fn area(monitor: &Monitor) -> Rect {
    let work = monitor.work_area();
    let origin = work.position.to_logical::<f64>(monitor.scale_factor());
    let size = work.size.to_logical::<f64>(monitor.scale_factor());
    Rect { x: origin.x, y: origin.y, width: size.width, height: size.height }.inset(MARGIN)
}

/// Lets the overlay take the mouse while ⌥ is held, so it can be dragged, until the overlay hides. It polls the key,
/// because reading the modifier keys needs no permission, unlike watching key events in other apps.
fn follow_option_key(app: AppHandle, window: WebviewWindow) {
    thread::spawn(move || {
        let option_key = option_key();
        let mut movable = false;
        while window.is_visible().unwrap_or(false) {
            let held = option_key();
            if held != movable && model::lock(&app).drag.is_none() {
                movable = held;
                if let Err(error) = window.set_ignore_cursor_events(!held) {
                    log::error!("Letting the overlay take the mouse failed: {error}");
                }
            }
            thread::sleep(POLL_INTERVAL);
        }
    });
}

#[cfg(target_os = "macos")]
fn option_key() -> impl Fn() -> bool {
    use objc2_app_kit::{NSEvent, NSEventModifierFlags};

    || NSEvent::modifierFlags_class().contains(NSEventModifierFlags::Option)
}

#[cfg(windows)]
fn option_key() -> impl Fn() -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_MENU};

    // SAFETY: GetAsyncKeyState only reads the key state. It sets the high bit while the key is down.
    || unsafe { GetAsyncKeyState(VK_MENU.into()) } < 0
}

#[cfg(target_os = "linux")]
fn option_key() -> impl Fn() -> bool {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{ConnectionExt, KeyButMask};

    let x11 = x11rb::connect(None).inspect_err(|error| log::error!("Connecting to X11 failed: {error}")).ok();
    move || {
        let Some((connection, screen)) = &x11 else {
            return false;
        };
        let root = connection.setup().roots[*screen].root;
        let reply = connection.query_pointer(root).ok().and_then(|cookie| cookie.reply().ok());
        reply.is_some_and(|reply| reply.mask.contains(KeyButMask::MOD1))
    }
}
