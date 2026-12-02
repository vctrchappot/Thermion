//! Window management. Only one webview exists at a time, and none while the app
//! sits in the tray, which keeps the idle footprint to the Rust process alone.
//!
//! On Windows, building a window from a synchronous command or event handler
//! deadlocks, so callers on those paths go through [`spawn`].

use tauri::{
    AppHandle, LogicalSize, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

use crate::monitor::AppState;
use crate::settings::{Dock, GlanceStyle, Settings, Theme};
use crate::tray;

pub const MAIN: &str = "main";
pub const GLANCE: &str = "glance";

const DOCK_MARGIN: f64 = 8.0;
/// Burn-in protection walks the bar around a one pixel square.
const SHIFT_PATH: [(i32, i32); 4] = [(0, 0), (1, 0), (1, 1), (0, 1)];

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
    let state = app.state::<AppState>();
    // A freshly loaded page watches nothing until its views say otherwise.
    if app.webview_windows().is_empty() {
        state.set_watch(false, false);
    }
    if state.settings().glance_mode {
        show_glance(app)
    } else {
        show_main(app)
    }
}

/// Real blur of what is behind the window; CSS alone cannot do that.
#[allow(unused_variables)]
fn set_blur(window: &WebviewWindow, tint: Option<[u8; 4]>) -> tauri::Result<()> {
    #[cfg(target_os = "windows")]
    {
        let effects = tint.map(|[r, g, b, a]| {
            tauri::window::EffectsBuilder::new()
                .effect(tauri::window::Effect::Acrylic)
                .color(tauri::window::Color(r, g, b, a))
                .build()
        });
        window.set_effects(effects)?;
    }
    Ok(())
}

fn style_main(window: &WebviewWindow, theme: Theme) -> tauri::Result<()> {
    window.set_theme(Some(if theme == Theme::Light {
        tauri::Theme::Light
    } else {
        tauri::Theme::Dark
    }))?;
    set_blur(window, (theme == Theme::Glass).then_some([9, 9, 11, 150]))
}

fn style_glance(window: &WebviewWindow, settings: &Settings) -> tauri::Result<()> {
    // The text overlay has no surface at all, so no blur and no shadow.
    let surface = settings.glance_style != GlanceStyle::Text;
    let tint = if settings.theme == Theme::Light {
        [250, 250, 250, 150]
    } else {
        [9, 9, 11, 120]
    };
    set_blur(window, surface.then_some(tint))?;
    window.set_shadow(surface)?;
    window.set_ignore_cursor_events(settings.glance_locked)
}

fn show_main(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(MAIN) {
        return reveal(&window);
    }
    let builder = WebviewWindowBuilder::new(app, MAIN, WebviewUrl::default())
        .title("Thermion")
        .inner_size(1040.0, 736.0)
        .min_inner_size(820.0, 560.0)
        .center()
        .decorations(false)
        .shadow(true);

    // The glass theme needs a transparent window; the other themes paint over
    // it. macOS needs the private-API flag, so it stays opaque.
    #[cfg(not(target_os = "macos"))]
    let builder = builder.transparent(true);

    let window = builder.build()?;
    style_main(&window, app.state::<AppState>().settings().theme)
}

/// Rough size until the page reports what its content needs.
fn initial_size(style: GlanceStyle) -> (f64, f64) {
    match style {
        GlanceStyle::Pill => (480.0, 44.0),
        GlanceStyle::Vertical => (136.0, 280.0),
        GlanceStyle::Text => (420.0, 28.0),
    }
}

fn show_glance(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(GLANCE) {
        return reveal(&window);
    }
    let settings = app.state::<AppState>().settings();
    let (width, height) = initial_size(settings.glance_style);
    let builder = WebviewWindowBuilder::new(app, GLANCE, WebviewUrl::default())
        .title("Thermion Glance")
        .inner_size(width, height)
        .decorations(false)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible(false);

    // macOS needs the private-API flag for transparency; it gets an opaque bar.
    #[cfg(not(target_os = "macos"))]
    let builder = builder.transparent(true);

    let window = builder.build()?;
    style_glance(&window, &settings)?;
    position(&window, settings.glance_dock, window.inner_size()?)?;
    window.show()
}

/// Places the glance bar in the middle of one edge of its monitor's work area.
fn position(window: &WebviewWindow, dock: Dock, size: PhysicalSize<u32>) -> tauri::Result<()> {
    let monitor = match window.current_monitor()? {
        Some(monitor) => Some(monitor),
        None => window.primary_monitor()?,
    };
    let Some(monitor) = monitor else {
        return Ok(());
    };
    let area = monitor.work_area();
    let margin = (DOCK_MARGIN * monitor.scale_factor()).round() as i32;
    let free_x = area.size.width as i32 - size.width as i32;
    let free_y = area.size.height as i32 - size.height as i32;
    let (x, y) = match dock {
        Dock::Top => (free_x / 2, margin),
        Dock::Bottom => (free_x / 2, free_y - margin),
        Dock::Left => (margin, free_y / 2),
        Dock::Right => (free_x - margin, free_y / 2),
    };
    // Positions are set on the outer frame, which on Windows extends invisibly
    // beyond what is drawn; dock the visible content instead.
    let (inner, outer) = (window.inner_position()?, window.outer_position()?);
    window.set_position(PhysicalPosition::new(
        area.position.x + x - (inner.x - outer.x),
        area.position.y + y - (inner.y - outer.y),
    ))
}

/// Fits the glance window to its content, keeping it docked.
pub fn resize_glance(app: &AppHandle, width: f64, height: f64) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window(GLANCE) else {
        return Ok(());
    };
    if !width.is_finite() || !height.is_finite() {
        return Ok(());
    }
    let logical = LogicalSize::new(width.clamp(60.0, 1600.0), height.clamp(20.0, 900.0));
    let wanted: PhysicalSize<u32> = logical.to_physical(window.scale_factor()?);
    // The outer size includes an invisible shadow frame and would skew docking.
    let current = window.inner_size()?;
    if current.width.abs_diff(wanted.width) <= 1 && current.height.abs_diff(wanted.height) <= 1 {
        return Ok(());
    }
    window.set_size(logical)?;
    position(
        &window,
        app.state::<AppState>().settings().glance_dock,
        wanted,
    )
}

/// Applies changed appearance settings to whichever window is open.
pub fn apply(app: &AppHandle, previous: &Settings, next: &Settings) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(MAIN) {
        if previous.theme != next.theme {
            style_main(&window, next.theme)?;
        }
    }
    if let Some(window) = app.get_webview_window(GLANCE) {
        if previous.theme != next.theme
            || previous.glance_style != next.glance_style
            || previous.glance_locked != next.glance_locked
        {
            style_glance(&window, next)?;
        }
        if previous.glance_dock != next.glance_dock {
            position(&window, next.glance_dock, window.inner_size()?)?;
        }
    }
    Ok(())
}

/// Moves an open glance bar by one pixel along the shift path.
pub fn nudge(app: &AppHandle, step: usize) {
    let Some(window) = app.get_webview_window(GLANCE) else {
        return;
    };
    let from = SHIFT_PATH[step % SHIFT_PATH.len()];
    let to = SHIFT_PATH[(step + 1) % SHIFT_PATH.len()];
    let moved = window.outer_position().and_then(|at| {
        window.set_position(PhysicalPosition::new(
            at.x + to.0 - from.0,
            at.y + to.1 - from.1,
        ))
    });
    if let Err(error) = moved {
        eprintln!("thermion: burn-in shift failed: {error}");
    }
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
