//! Window management. Only one webview exists at a time, and none while the app
//! sits in the tray, which keeps the idle footprint to the Rust process alone.
//!
//! On Windows, building a window from a synchronous command or event handler
//! deadlocks, so callers on those paths go through [`spawn`].

use tauri::{
    AppHandle, Manager, PhysicalPosition, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};

use crate::monitor::AppState;
use crate::settings::Dock;
use crate::tray;

pub const MAIN: &str = "main";
pub const GLANCE: &str = "glance";

const GLANCE_WIDTH: f64 = 600.0;
const GLANCE_HEIGHT: f64 = 44.0;
const DOCK_MARGIN: f64 = 8.0;

/// Runs a window operation off the event loop thread.
pub fn spawn(
    app: &AppHandle,
    action: impl FnOnce(&AppHandle) -> tauri::Result<()> + Send + 'static,
) {
    let app = app.clone();
    std::thread::spawn(move || {
        if let Err(error) = action(&app) {
            eprintln!("thermion: window operation failed: {error}");
        }
    });
}

fn reveal(window: &WebviewWindow) -> tauri::Result<()> {
    window.unminimize()?;
    window.show()?;
    window.set_focus()
}

/// Opens the dashboard or the glance bar, whichever mode is active.
pub fn open(app: &AppHandle) -> tauri::Result<()> {
    if app.state::<AppState>().settings().glance_mode {
        show_glance(app)
    } else {
        show_main(app)
    }
}

fn show_main(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(MAIN) {
        return reveal(&window);
    }
    WebviewWindowBuilder::new(app, MAIN, WebviewUrl::default())
        .title("Thermion")
        .inner_size(1040.0, 736.0)
        .min_inner_size(820.0, 560.0)
        .center()
        .decorations(false)
        .shadow(true)
        .background_color(tauri::window::Color(9, 9, 11, 255))
        .build()?;
    Ok(())
}

fn show_glance(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(GLANCE) {
        return reveal(&window);
    }
    let builder = WebviewWindowBuilder::new(app, GLANCE, WebviewUrl::default())
        .title("Thermion Glance")
        .inner_size(GLANCE_WIDTH, GLANCE_HEIGHT)
        .decorations(false)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .shadow(true)
        .visible(false);

    // macOS needs the private-API flag for transparency; it gets an opaque bar.
    #[cfg(not(target_os = "macos"))]
    let builder = builder.transparent(true);

    // Real blur of what is behind the window; CSS alone cannot do that.
    #[cfg(target_os = "windows")]
    let builder = builder.effects(
        tauri::window::EffectsBuilder::new()
            .effect(tauri::window::Effect::Acrylic)
            .color(tauri::window::Color(9, 9, 11, 120))
            .build(),
    );

    let window = builder.build()?;
    position(&window, app.state::<AppState>().settings().glance_dock)?;
    window.show()
}

/// Centers the glance bar on the top or bottom edge of its monitor's work area.
fn position(window: &WebviewWindow, dock: Dock) -> tauri::Result<()> {
    let monitor = match window.current_monitor()? {
        Some(monitor) => Some(monitor),
        None => window.primary_monitor()?,
    };
    let Some(monitor) = monitor else {
        return Ok(());
    };
    let area = monitor.work_area();
    // The outer size includes the invisible shadow frame and would skew docking.
    let size = window.inner_size()?;
    let margin = (DOCK_MARGIN * monitor.scale_factor()).round() as i32;
    let x = area.position.x + (area.size.width as i32 - size.width as i32) / 2;
    let y = match dock {
        Dock::Top => area.position.y + margin,
        Dock::Bottom => area.position.y + area.size.height as i32 - size.height as i32 - margin,
    };
    window.set_position(PhysicalPosition::new(x, y))
}

/// Switches between dashboard and glance bar.
pub fn set_glance(app: &AppHandle, enabled: bool) -> tauri::Result<()> {
    let state = app.state::<AppState>();
    let settings = state.modify_settings(|s| s.glance_mode = enabled);
    tray::sync(app, &settings);

    // Create the new window before destroying the old one.
    open(app)?;
    let other = if enabled { MAIN } else { GLANCE };
    if let Some(window) = app.get_webview_window(other) {
        window.destroy()?;
    }
    Ok(())
}

/// Re-docks an open glance bar.
pub fn redock(app: &AppHandle, dock: Dock) -> tauri::Result<()> {
    match app.get_webview_window(GLANCE) {
        Some(window) => position(&window, dock),
        None => Ok(()),
    }
}

/// The close button: drop to the tray or quit, depending on the setting.
pub fn close(app: &AppHandle) -> tauri::Result<()> {
    if !app.state::<AppState>().settings().minimize_to_tray {
        app.exit(0);
        return Ok(());
    }
    // Destroying (not hiding) releases the webview processes.
    for window in app.webview_windows().values() {
        window.destroy()?;
    }
    Ok(())
}
