//! Commands exposed to the webview, plus the shared settings plumbing they use
//! together with the tray menu.

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_notification::NotificationExt;

use crate::monitor::{AppState, HistoryPoint};
use crate::sensors::Snapshot;
use crate::settings::Settings;
use crate::{shell, tray};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppView {
    settings: Settings,
    snapshot: Option<Snapshot>,
    history: Vec<HistoryPoint>,
    autostart: bool,
    platform: &'static str,
}

pub fn current_settings(app: &AppHandle) -> Settings {
    app.state::<AppState>().settings()
}

/// Stores new settings and propagates them to the tray, windows and webview.
pub fn apply_settings(app: &AppHandle, next: Settings) -> Settings {
    let state = app.state::<AppState>();
    let previous = state.settings();
    // Window mode is owned by `set_glance`; a stale UI copy must not flip it.
    let applied = state.modify_settings(|current| {
        let glance_mode = current.glance_mode;
        *current = next;
        current.glance_mode = glance_mode;
    });
    if previous.glance_dock != applied.glance_dock {
        if let Err(error) = shell::redock(app, applied.glance_dock) {
            eprintln!("thermion: docking failed: {error}");
        }
    }
    tray::sync(app, &applied);
    let _ = app.emit("settings", &applied);
    applied
}

pub fn apply_autostart(app: &AppHandle, enabled: bool) -> Result<bool, String> {
    let manager = app.autolaunch();
    let result = if enabled {
        manager.enable()
    } else {
        manager.disable()
    };
    let actual = manager.is_enabled().unwrap_or(false);
    tray::sync(app, &current_settings(app));
    let _ = app.emit("autostart", actual);
    result.map(|()| actual).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_state(app: AppHandle) -> AppView {
    let state = app.state::<AppState>();
    let settings = state.settings();
    let telemetry = state.telemetry();
    AppView {
        settings,
        snapshot: telemetry.latest.clone(),
        history: telemetry.history.iter().cloned().collect(),
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        platform: std::env::consts::OS,
    }
}

#[tauri::command]
pub fn update_settings(app: AppHandle, settings: Settings) -> Settings {
    apply_settings(&app, settings)
}

#[tauri::command]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Result<bool, String> {
    apply_autostart(&app, enabled)
}

// Window commands are async so they run off the main thread (see `shell`).

#[tauri::command]
pub async fn set_glance(app: AppHandle, enabled: bool) -> Result<(), String> {
    shell::set_glance(&app, enabled).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn close_window(app: AppHandle) -> Result<(), String> {
    shell::close(&app).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn test_notification(app: AppHandle) -> Result<(), String> {
    app.notification()
        .builder()
        .title("Thermion")
        .body("Temperature alerts will look like this.")
        .show()
        .map_err(|e| e.to_string())
}
