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
use ts_rs::TS;

use crate::model::{self, Model};
use crate::{settings, store};

const LABEL: &str = "overlay";
const MARGIN: f64 = 16.0;
const POLL_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Clone, Serialize, TS)]
#[ts(export, export_to = "bindings.ts")]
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

/// A key of the layout with its label on the current layer.
#[derive(Clone, Serialize, TS)]
#[ts(export, export_to = "bindings.ts")]
struct OverlayKey {
    #[serde(flatten)]
    key: Key,
    #[serde(flatten)]
    label: KeyLabel,
    pressed: bool,
}

#[derive(Clone, Serialize, TS)]
#[ts(export, export_to = "bindings.ts")]
struct KeyPress {
    #[serde(flatten)]
    position: KeyPosition,
    pressed: bool,
}

pub fn create(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("overlay/index.html".into()))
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
    #[cfg(target_os = "macos")]
    {
        use objc2::runtime::NSObjectProtocol;
        use objc2::{msg_send, sel};
        use objc2_app_kit::{NSWindow, NSWindowCollectionBehavior as Behavior};

        // SAFETY: Tauri returns the overlay's NSWindow, and the app sets it up on the main thread.
        let ns_window = unsafe { &*window.ns_window()?.cast::<NSWindow>() };
        // Tauri has no setting that shows a window over full screen apps.
        ns_window
            .setCollectionBehavior(Behavior::CanJoinAllSpaces | Behavior::FullScreenAuxiliary | Behavior::Stationary);
        // A click on the overlay would activate the app and take the keyboard from the app in front. AppKit has no
        // public way to stop that short of a non-activating NSPanel, whose style makes this private call.
        if ns_window.respondsToSelector(sel!(_setPreventsActivation:)) {
            // SAFETY: The window answers the selector, which takes a BOOL.
            let _: () = unsafe { msg_send![ns_window, _setPreventsActivation: true] };
        }
    }
    Ok(window)
}

pub fn toggle(app: &AppHandle) -> tauri::Result<()> {
    // A second launch with --toggle can arrive before setup has created the overlay.
    let Some(window) = app.get_webview_window(LABEL) else {
        return Ok(());
    };
    if window.is_visible()? {
        return set_visible(&window, false);
    }
    let showing = {
        let mut model = model::lock(app);
        model.layout = store::load_layout();
        model.showings += 1;
        model.showings
    };
    place(app, &window)?;
    emit_state(app);
    set_visible(&window, true)?;
    // GTK can only change how a window takes the mouse once the window has shown.
    set_click_through(&window, true)?;
    follow_option_key(app.clone(), window, showing);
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
    // Sending under the lock keeps an older state from arriving after a newer one from another thread.
    let model = model::lock(app);
    if let Err(error) = app.emit_to(LABEL, "overlay-state", state(&model)) {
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
    let origin = origin(&window(&app))?;
    let cursor = cursor(&app)?;
    model::lock(&app).drag = Some(Point { x: origin.x - cursor.x, y: origin.y - cursor.y });
    Ok(())
}

#[tauri::command]
pub fn drag_move(app: AppHandle) -> tauri::Result<()> {
    let Some(offset) = model::lock(&app).drag else {
        return Ok(());
    };
    let cursor = cursor(&app)?;
    move_to(&window(&app), Point { x: cursor.x + offset.x, y: cursor.y + offset.y })
}

/// Saves where the overlay was dropped. `OverlayPosition::from_origin` snaps a drop near an edge to that edge.
#[tauri::command]
pub fn drag_end(app: AppHandle) -> tauri::Result<()> {
    if model::lock(&app).drag.take().is_none() {
        return Ok(());
    }
    let Some(monitor) = monitor_under_cursor(&app)? else {
        return Ok(());
    };
    let window = window(&app);
    let origin = origin(&window)?;
    let units = units_per_point(&monitor);
    let origin = Point { x: origin.x / units, y: origin.y / units };

    let model = model::lock(&app);
    let size = model.layout.overlay_size(model.settings.scale);
    let mut settings = model.settings.clone();
    drop(model);
    settings.position = OverlayPosition::from_origin(origin, size, area(&monitor));
    model::save_settings(&app, settings);
    place(&app, &window)?;
    settings::emit_state(&app);
    Ok(())
}

fn window(app: &AppHandle) -> WebviewWindow {
    app.get_webview_window(LABEL).expect("the pages run only once setup has created the overlay")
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
    let units = units_per_point(&monitor);
    move_to(window, Point { x: origin.x * units, y: origin.y * units })
}

fn monitor_under_cursor(app: &AppHandle) -> tauri::Result<Option<Monitor>> {
    let cursor = cursor(app)?;
    let monitor = app.monitor_from_point(cursor.x, cursor.y)?;
    Ok(monitor.or(app.primary_monitor()?))
}

/// The work area of a monitor in points, less the margin the overlay keeps from its edges.
fn area(monitor: &Monitor) -> Rect {
    let work = monitor.work_area();
    let origin = work.position.to_logical::<f64>(monitor.scale_factor());
    let size = work.size.to_logical::<f64>(monitor.scale_factor());
    Rect { x: origin.x, y: origin.y, width: size.width, height: size.height }.inset(MARGIN)
}

// Windows places windows in pixels and the other systems place them in points, so `cursor`, `origin` and `move_to`
// use pixels on Windows and points elsewhere. Placement and the saved position are in points everywhere.

/// How many units of `cursor`, `origin` and `move_to` make one point on the monitor.
fn units_per_point(monitor: &Monitor) -> f64 {
    if cfg!(windows) { monitor.scale_factor() } else { 1.0 }
}

fn cursor(app: &AppHandle) -> tauri::Result<Point> {
    let cursor = app.cursor_position()?;
    if cfg!(windows) {
        return Ok(Point { x: cursor.x, y: cursor.y });
    }
    // On macOS and Linux, Tauri reports the cursor in pixels of the primary monitor.
    let scale = app.primary_monitor()?.map_or(1.0, |primary| primary.scale_factor());
    Ok(Point { x: cursor.x / scale, y: cursor.y / scale })
}

fn origin(window: &WebviewWindow) -> tauri::Result<Point> {
    let origin = window.outer_position()?;
    let scale = if cfg!(windows) { 1.0 } else { window.scale_factor()? };
    Ok(Point { x: f64::from(origin.x) / scale, y: f64::from(origin.y) / scale })
}

fn move_to(window: &WebviewWindow, origin: Point) -> tauri::Result<()> {
    let position: Position = if cfg!(windows) {
        PhysicalPosition::new(origin.x, origin.y).into()
    } else {
        LogicalPosition::new(origin.x, origin.y).into()
    };
    window.set_position(position)
}

/// Lets the overlay take the mouse while ⌥ is held, so it can be dragged, until the overlay hides or shows again. It
/// polls the key, because reading the modifier keys needs no permission, unlike watching key events in other apps.
fn follow_option_key(app: AppHandle, window: WebviewWindow, showing: u64) {
    thread::spawn(move || {
        let option_key = option_key();
        let mut movable = false;
        while window.is_visible().unwrap_or(false) {
            let model = model::lock(&app);
            if model.showings != showing {
                return;
            }
            let dragging = model.drag.is_some();
            drop(model);

            let held = option_key();
            if held != movable && !dragging {
                movable = held;
                if let Err(error) = set_click_through(&window, !held) {
                    log::error!("Letting the overlay take the mouse failed: {error}");
                }
            }
            thread::sleep(POLL_INTERVAL);
        }
    });
}

// Tao shows a window with SW_SHOW on Windows, which activates even a window that can't take focus, so the overlay
// would take the keyboard from the app in front. Showing it natively leaves tao's own flags stale, and tao would then
// hide the window at its next flag change, so on Windows the overlay also hides and passes clicks natively.

#[cfg(not(windows))]
fn set_visible(window: &WebviewWindow, visible: bool) -> tauri::Result<()> {
    if visible { window.show() } else { window.hide() }
}

#[cfg(not(windows))]
fn set_click_through(window: &WebviewWindow, through: bool) -> tauri::Result<()> {
    window.set_ignore_cursor_events(through)
}

#[cfg(windows)]
fn set_visible(window: &WebviewWindow, visible: bool) -> tauri::Result<()> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_SHOWNOACTIVATE, ShowWindow};

    let hwnd = window.hwnd()?.0;
    // SAFETY: The handle belongs to the overlay, which lives as long as the app.
    unsafe { ShowWindow(hwnd, if visible { SW_SHOWNOACTIVATE } else { SW_HIDE }) };
    Ok(())
}

/// Sets the style bits that tao's `set_ignore_cursor_events` sets.
#[cfg(windows)]
fn set_click_through(window: &WebviewWindow, through: bool) -> tauri::Result<()> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GWL_EXSTYLE, GetWindowLongPtrW, SetWindowLongPtrW, WS_EX_LAYERED, WS_EX_TRANSPARENT,
    };

    let bits = (WS_EX_TRANSPARENT | WS_EX_LAYERED) as isize;
    let hwnd = window.hwnd()?.0;
    // SAFETY: The handle belongs to the overlay, which lives as long as the app.
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, if through { style | bits } else { style & !bits });
    }
    Ok(())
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
