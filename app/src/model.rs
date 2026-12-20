//! The keyboard state that the driver changes and the overlay shows.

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
    /// Where the overlay was when a drag began, while one is in progress.
    pub drag: Option<Point>,
}

pub fn lock(app: &AppHandle) -> MutexGuard<'_, Model> {
    app.state::<Mutex<Model>>().inner().lock().unwrap()
}

/// Loads the layout and the settings, then starts the driver that the layout names.
pub fn start(app: &AppHandle) {
    let layout = store::load_layout();
    let driver = layout.driver.clone();
    let settings = store::load_settings();
    app.manage(Mutex::new(Model { layout, layer: 0, pressed: BTreeSet::new(), settings, drag: None }));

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
