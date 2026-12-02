mod alerts;
mod commands;
mod monitor;
mod sensors;
mod settings;
mod shell;
mod tray;

use std::sync::mpsc;

use tauri::{Manager, RunEvent, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;

/// Passed by the autostart entry so a login launch goes straight to the tray.
const MINIMIZED_FLAG: &str = "--minimized";

pub fn run() {
    let app = tauri::Builder::default()
        // Must be registered first.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            shell::spawn(app, shell::open);
        }))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec![MINIMIZED_FLAG]),
        ))
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::update_settings,
            commands::set_autostart,
            commands::set_glance,
            commands::close_window,
            commands::test_notification,
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            let (wake_tx, wake_rx) = mpsc::channel();
            let settings_path = app.path().app_config_dir()?.join("settings.json");
            app.manage(monitor::AppState::new(settings_path, wake_tx));

            tray::create(&handle, &commands::current_settings(&handle))?;
            monitor::spawn(handle.clone(), wake_rx)?;

            if !std::env::args().any(|a| a == MINIMIZED_FLAG) {
                shell::spawn(&handle, shell::open);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // Alt+F4 and friends; the titlebar button goes through `close_window`.
            if let WindowEvent::CloseRequested { .. } = event {
                if !commands::current_settings(window.app_handle()).minimize_to_tray {
                    window.app_handle().exit(0);
                }
            }
        })
        .build(tauri::generate_context!());

    match app {
        Ok(app) => app.run(|_app, event| match event {
            // `code` is None when the last window closed: stay in the tray.
            RunEvent::ExitRequested {
                code: None, api, ..
            } => api.prevent_exit(),
            #[cfg(target_os = "macos")]
            RunEvent::Reopen { .. } => shell::spawn(_app, shell::open),
            _ => {}
        }),
        Err(error) => {
            eprintln!("thermion: failed to start: {error}");
            std::process::exit(1);
        }
    }
}
