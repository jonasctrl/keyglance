//! The state of the app. Every change to it goes through this module, which then updates the windows.

use std::collections::BTreeSet;
use std::sync::{Mutex, MutexGuard};
use std::thread;

use keyglance_core::{KeyPosition, KeyboardLayout, Point, Settings};
use keyglance_drivers::Event;
use tauri::{AppHandle, Manager};

use crate::{overlay, store, tray};

pub struct Model {
    pub layout: KeyboardLayout,
    pub layer: u8,
    pub pressed: BTreeSet<KeyPosition>,
    pub settings: Settings,
    /// How far the overlay's origin is from the cursor, while a drag is in progress.
    pub drag: Option<Point>,
    /// Counts the times the overlay was shown, so the ⌥ poll of an earlier showing stops.
    pub showings: u64,
}

pub fn lock(app: &AppHandle) -> MutexGuard<'_, Model> {
    app.state::<Mutex<Model>>().inner().lock().unwrap()
}

/// Saves the settings, makes them the ones the app uses, and shows them in both windows.
pub fn save_settings(app: &AppHandle, settings: Settings) {
    store::save_settings(&settings);
    lock(app).settings = settings;
    if let Err(error) = overlay::reposition(app) {
        log::error!("Moving the overlay failed: {error}");
    }
    overlay::emit_state(app);
    crate::settings::emit_state(app);
}

/// Reloads the layout, which the user may have edited, for a new showing of the overlay, and returns its number.
pub fn start_showing(app: &AppHandle) -> u64 {
    let mut model = lock(app);
    model.layout = store::load_layout();
    model.showings += 1;
    model.showings
}

/// Starts a drag that keeps the overlay's origin this far from the cursor.
pub fn start_drag(app: &AppHandle, offset: Point) {
    lock(app).drag = Some(offset);
}

/// Ends the drag in progress, and returns whether there was one.
pub fn end_drag(app: &AppHandle) -> bool {
    lock(app).drag.take().is_some()
}

/// Loads the layout and the settings, then starts the driver that the layout names.
pub fn start(app: &AppHandle) {
    let layout = store::load_layout();
    let driver = layout.driver.clone();
    let settings = store::load_settings();
    app.manage(Mutex::new(Model { layout, layer: 0, pressed: BTreeSet::new(), settings, drag: None, showings: 0 }));

    let Some(events) = keyglance_drivers::start(&driver) else {
        log::error!("Unknown driver {driver} in the layout");
        return;
    };
    let app = app.clone();
    thread::spawn(move || {
        for event in events {
            handle(&app, event);
        }
    });
}

fn handle(app: &AppHandle, event: Event) {
    match event {
        Event::Key { position, pressed } => {
            let mut model = lock(app);
            if pressed {
                model.pressed.insert(position);
            } else {
                model.pressed.remove(&position);
            }
            drop(model);
            overlay::emit_key(app, position, pressed);
        }
        Event::Layer(layer) => {
            lock(app).layer = layer;
            overlay::emit_state(app);
        }
        Event::Status(status) => {
            let mut model = lock(app);
            model.pressed.clear();
            model.layer = 0;
            drop(model);
            tray::show_status(app, &status);
            overlay::emit_state(app);
        }
        Event::Layout(layout) => {
            store::save_keyboard(&layout);
            lock(app).layout = store::load_layout();
            if let Err(error) = overlay::reposition(app) {
                log::error!("Moving the overlay failed: {error}");
            }
            overlay::emit_state(app);
        }
    }
}
