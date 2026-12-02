//! Commands exposed to the webview, plus the shared settings plumbing they use
//! together with the tray menu.

use std::collections::BTreeMap;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_notification::NotificationExt;

use crate::history::{Point, Stat};
use crate::monitor::{AppState, HistoryPoint};
use crate::recorder::{self, Format, Status};
use crate::sensors::Snapshot;
use crate::settings::Settings;
use crate::{shell, tray};

/// Most series one chart request may ask for.
const MAX_SERIES_PER_QUERY: usize = 12;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppView {
    settings: Settings,
    snapshot: Option<Snapshot>,
    history: Vec<HistoryPoint>,
    autostart: bool,
    platform: &'static str,
    recording: Status,
    export_dir: String,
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
    if let Err(error) = shell::apply(app, &previous, &applied) {
        eprintln!("thermion: updating the window failed: {error}");
    }
    tray::sync(app, &applied);
    let _ = app.emit("settings", &applied);
    applied
}

/// A locked bar cannot be clicked, so relaunching the app releases it.
pub fn unlock_glance(app: &AppHandle) {
    let mut settings = current_settings(app);
    if settings.glance_locked {
        settings.glance_locked = false;
        apply_settings(app, settings);
    }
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

pub fn apply_recording(app: &AppHandle, start: Option<Format>) -> Result<Status, String> {
    let state = app.state::<AppState>();
    let status = match start {
        Some(format) => state.start_recording(format),
        None => Ok(state.stop_recording()),
    }?;
    tray::sync(app, &state.settings());
    let _ = app.emit("recording", &status);
    Ok(status)
}

pub fn clear_stats(app: &AppHandle) {
    app.state::<AppState>().history().reset_stats();
    let _ = app.emit("stats-reset", ());
}

#[tauri::command]
pub fn get_state(app: AppHandle) -> AppView {
    let state = app.state::<AppState>();
    // A freshly loaded page watches nothing until its views say otherwise.
    state.set_watch(false, false);
    let settings = state.settings();
    let recording = state.recording();
    let telemetry = state.telemetry();
    AppView {
        settings,
        snapshot: telemetry.latest.clone(),
        history: telemetry.history.iter().cloned().collect(),
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        platform: std::env::consts::OS,
        recording,
        export_dir: state.export_dir.display().to_string(),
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

#[tauri::command]
pub fn get_stats(app: AppHandle) -> BTreeMap<String, Stat> {
    app.state::<AppState>().history().stats()
}

#[tauri::command]
pub fn reset_stats(app: AppHandle) {
    clear_stats(&app);
}

#[tauri::command]
pub fn get_series(
    app: AppHandle,
    keys: Vec<String>,
    window_s: u64,
) -> BTreeMap<String, Vec<Point>> {
    let state = app.state::<AppState>();
    let Some(now) = state.telemetry().latest.as_ref().map(|s| s.timestamp_ms) else {
        return BTreeMap::new();
    };
    let history = state.history();
    keys.into_iter()
        .take(MAX_SERIES_PER_QUERY)
        .map(|key| {
            let points = history.query(&key, window_s, now);
            (key, points)
        })
        .collect()
}

#[tauri::command]
pub fn set_watch(app: AppHandle, processes: bool, video: bool) {
    app.state::<AppState>().set_watch(processes, video);
}

#[tauri::command]
pub fn start_recording(app: AppHandle, format: Format) -> Result<Status, String> {
    apply_recording(&app, Some(format))
}

#[tauri::command]
pub fn stop_recording(app: AppHandle) -> Result<Status, String> {
    apply_recording(&app, None)
}

/// Saves the last hour of history; async so the disk work stays off the UI thread.
#[tauri::command]
pub async fn export_history(app: AppHandle, format: Format) -> Result<String, String> {
    let state = app.state::<AppState>();
    let (columns, rows) = state.history().table();
    if rows.is_empty() {
        return Err("There is no history to export yet.".into());
    }
    recorder::export(&state.export_dir, format, columns, &rows)
        .map(|path| path.display().to_string())
        .map_err(|e| format!("Export failed: {e}"))
}

/// Opens the export folder in the file manager. Takes no path from the page.
#[tauri::command]
pub async fn open_export_dir(app: AppHandle) -> Result<(), String> {
    let dir = app.state::<AppState>().export_dir.clone();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let program = if cfg!(target_os = "windows") {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    std::process::Command::new(program)
        .arg(dir)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

// Window commands are async so they run off the main thread (see `shell`).

#[tauri::command]
pub async fn set_glance(app: AppHandle, enabled: bool) -> Result<(), String> {
    shell::set_glance(&app, enabled).map_err(|e| e.to_string())
}

/// The page measures its content and asks for a window that fits it.
#[tauri::command]
pub async fn resize_glance(app: AppHandle, width: f64, height: f64) -> Result<(), String> {
    shell::resize_glance(&app, width, height).map_err(|e| e.to_string())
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
