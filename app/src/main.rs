// Release builds on Windows run without a console window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod model;
mod overlay;
mod settings;
mod store;
mod tray;

use log::LevelFilter;
use tauri::{Manager, RunEvent, WindowEvent};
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
            if args.iter().any(|arg| arg == "--toggle")
                && let Err(error) = overlay::toggle(app)
            {
                log::error!("Toggling the overlay failed: {error}");
            }
        }))
        .plugin(tauri_plugin_log::Builder::new().level(LevelFilter::Info).build())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _, event| {
                    if event.state == ShortcutState::Pressed
                        && let Err(error) = overlay::toggle(app)
                    {
                        log::error!("Toggling the overlay failed: {error}");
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
            let overlay = overlay::create(app.handle())?;
            tray::create(app.handle(), overlay.theme()?)?;
            model::start(app.handle());
            let shortcut = model::lock(app.handle()).settings.shortcut.clone();
            if let Err(error) = app.global_shortcut().register(shortcut.as_str()) {
                log::warn!("Registering the shortcut {shortcut} failed: {error}");
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::ThemeChanged(theme) = event {
                tray::show_theme(window.app_handle(), *theme);
            }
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
