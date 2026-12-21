// Release builds on Windows run without a console window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod model;
mod overlay;
mod settings;
mod store;
mod tray;

use log::LevelFilter;
use tauri::{AppHandle, RunEvent};
use tauri_plugin_autostart::MacosLauncher;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

fn main() {
    // Wayland doesn't let apps place their windows or keep them on top, so KeyGlance runs on XWayland.
    #[cfg(target_os = "linux")]
    if std::env::var_os("GDK_BACKEND").is_none() {
        // SAFETY: No other thread runs yet.
        unsafe { std::env::set_var("GDK_BACKEND", "x11") };
    }

    tauri::Builder::default()
        // `keyglance --toggle` is how Wayland users bind a shortcut, because global shortcuts need X11.
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            if args.iter().any(|arg| arg == "--toggle") {
                toggle_on_main_thread(app);
            }
        }))
        .plugin(tauri_plugin_log::Builder::new().level(LevelFilter::Info).build())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _, event| {
                    if event.state == ShortcutState::Pressed {
                        toggle_on_main_thread(app);
                    }
                })
                .build(),
        )
        .plugin(tauri_plugin_autostart::Builder::new().macos_launcher(MacosLauncher::LaunchAgent).build())
        .invoke_handler(tauri::generate_handler![
            overlay::overlay_state,
            overlay::toggle_overlay,
            overlay::drag_start,
            overlay::drag_move,
            overlay::drag_end,
            settings::settings_state,
            settings::update_settings,
            settings::reset_settings,
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            overlay::create(app.handle())?;
            tray::create(app.handle())?;
            model::start(app.handle());
            let shortcut = model::lock(app.handle()).settings.shortcut.clone();
            if let Err(error) = app.global_shortcut().register(shortcut.as_str()) {
                log::warn!("Registering the shortcut {shortcut} failed: {error}");
            }
            if std::env::args().any(|arg| arg == "--toggle")
                && let Err(error) = overlay::toggle(app.handle())
            {
                log::error!("Toggling the overlay failed: {error}");
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("KeyGlance starts")
        .run(|_, event| {
            // The app lives in the tray, so closing its last window must not quit it.
            if let RunEvent::ExitRequested { code: None, api, .. } = event {
                api.prevent_exit();
            }
        });
}

/// The shortcut's handler runs on an X11 thread on Linux. A window call from there waits for the main thread, which
/// may itself wait for that thread while it registers a new shortcut, so the toggle runs on the main thread.
fn toggle_on_main_thread(app: &AppHandle) {
    let handle = app.clone();
    let result = app.run_on_main_thread(move || {
        if let Err(error) = overlay::toggle(&handle) {
            log::error!("Toggling the overlay failed: {error}");
        }
    });
    if let Err(error) = result {
        log::error!("Toggling the overlay failed: {error}");
    }
}
