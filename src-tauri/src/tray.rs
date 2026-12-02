//! Tray icon showing the live temperature, with a quick-toggle menu.

use tauri::image::Image;
use tauri::menu::{CheckMenuItemBuilder, Menu, MenuBuilder, MenuEvent, SubmenuBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};
use tauri_plugin_autostart::ManagerExt;

use crate::commands;
use crate::monitor::{format_temp, AppState};
use crate::recorder::Format;
use crate::sensors::Snapshot;
use crate::settings::{Dock, GlanceStyle, Settings, TraySource, Unit};
use crate::shell;

const TRAY_ID: &str = "thermion";
const SIZE: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    Unknown,
    Normal,
    Warm,
    Hot,
}

impl Status {
    /// "Warm" starts 15 °C below the alert threshold, matching the UI.
    fn of(temp_c: f32, threshold_c: f32) -> Self {
        if temp_c >= threshold_c {
            Self::Hot
        } else if temp_c >= threshold_c - 15.0 {
            Self::Warm
        } else {
            Self::Normal
        }
    }

    fn color(self) -> [u8; 3] {
        match self {
            Self::Unknown => [161, 161, 170],
            Self::Normal => [62, 230, 160],
            Self::Warm => [251, 191, 36],
            Self::Hot => [251, 113, 133],
        }
    }
}

#[derive(Default)]
pub struct Cache {
    icon: Option<(String, Status)>,
    tooltip: String,
}

/// 3x5 glyphs, one row per 3 bits.
fn glyph(c: char) -> [u8; 5] {
    match c {
        '0' => [7, 5, 5, 5, 7],
        '1' => [2, 6, 2, 2, 7],
        '2' => [7, 1, 7, 4, 7],
        '3' => [7, 1, 7, 1, 7],
        '4' => [5, 5, 7, 1, 1],
        '5' => [7, 4, 7, 1, 7],
        '6' => [7, 4, 7, 5, 7],
        '7' => [7, 1, 1, 2, 2],
        '8' => [7, 5, 7, 5, 7],
        '9' => [7, 5, 7, 1, 7],
        _ => [0, 0, 7, 0, 0],
    }
}

/// Renders up to three characters onto a rounded dark tile.
fn render(text: &str, status: Status) -> Vec<u8> {
    let mut rgba = vec![0u8; SIZE * SIZE * 4];
    let mut put = |x: usize, y: usize, [r, g, b]: [u8; 3]| {
        if x < SIZE && y < SIZE {
            rgba[(y * SIZE + x) * 4..][..4].copy_from_slice(&[r, g, b, 255]);
        }
    };

    let radius = 7isize;
    for y in 0..SIZE as isize {
        for x in 0..SIZE as isize {
            let dx = (radius - x).max(x - (SIZE as isize - 1 - radius)).max(0);
            let dy = (radius - y).max(y - (SIZE as isize - 1 - radius)).max(0);
            if dx * dx + dy * dy <= radius * radius {
                put(x as usize, y as usize, [9, 9, 11]);
            }
        }
    }

    let chars: Vec<char> = text.chars().take(3).collect();
    let (scale, gap) = if chars.len() > 2 { (3, 1) } else { (4, 3) };
    let width = chars.len() * 3 * scale + chars.len().saturating_sub(1) * gap;
    let left = SIZE.saturating_sub(width) / 2;
    let top = (SIZE - 5 * scale) / 2;
    for (i, c) in chars.iter().enumerate() {
        let origin = left + i * (3 * scale + gap);
        for (row, bits) in glyph(*c).iter().enumerate() {
            for column in 0..3 {
                if bits & (4 >> column) == 0 {
                    continue;
                }
                for dy in 0..scale {
                    for dx in 0..scale {
                        put(
                            origin + column * scale + dx,
                            top + row * scale + dy,
                            status.color(),
                        );
                    }
                }
            }
        }
    }
    rgba
}

fn menu(app: &AppHandle, settings: &Settings) -> tauri::Result<Menu<Wry>> {
    let check = |id: &str, label: &str, checked: bool| {
        CheckMenuItemBuilder::with_id(id, label)
            .checked(checked)
            .build(app)
    };
    let autostart = app.autolaunch().is_enabled().unwrap_or(false);

    let recording = app.state::<AppState>().recording().active;
    let at = |dock: Dock| settings.glance_dock == dock;

    let dock = SubmenuBuilder::new(app, "Dock glance bar")
        .item(&check("dock-top", "Top", at(Dock::Top))?)
        .item(&check("dock-bottom", "Bottom", at(Dock::Bottom))?)
        .item(&check("dock-left", "Left (vertical)", at(Dock::Left))?)
        .item(&check("dock-right", "Right (vertical)", at(Dock::Right))?)
        .build()?;
    let source = SubmenuBuilder::new(app, "Tray temperature")
        .item(&check(
            "tray-auto",
            "Automatic",
            settings.tray_source == TraySource::Auto,
        )?)
        .item(&check(
            "tray-cpu",
            "CPU",
            settings.tray_source == TraySource::Cpu,
        )?)
        .item(&check(
            "tray-gpu",
            "GPU",
            settings.tray_source == TraySource::Gpu,
        )?)
        .build()?;

    MenuBuilder::new(app)
        .text("open", "Open Thermion")
        .separator()
        .item(&check("glance", "Glance bar", settings.glance_mode)?)
        .item(&check(
            "glance-lock",
            "Lock glance bar (click-through)",
            settings.glance_locked,
        )?)
        .item(&dock)
        .item(&source)
        .item(&check(
            "fahrenheit",
            "Fahrenheit",
            settings.unit == Unit::F,
        )?)
        .separator()
        .item(&check("record", "Record session", recording)?)
        .text("reset-stats", "Reset min / max")
        .separator()
        .item(&check("autostart", "Launch at startup", autostart)?)
        .item(&check(
            "minimize-tray",
            "Minimize to tray on close",
            settings.minimize_to_tray,
        )?)
        .separator()
        .text("quit", "Quit")
        .build()
}

/// Rebuilds the menu so its check marks match the settings.
pub fn sync(app: &AppHandle, settings: &Settings) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    if let Err(error) = menu(app, settings).and_then(|m| tray.set_menu(Some(m))) {
        eprintln!("thermion: tray menu update failed: {error}");
    }
}

fn on_menu(app: &AppHandle, event: MenuEvent) {
    let id = event.id().as_ref();
    match id {
        "open" => shell::spawn(app, shell::open),
        "quit" => app.exit(0),
        "glance" => shell::spawn(app, |app| {
            let enabled = !commands::current_settings(app).glance_mode;
            shell::set_glance(app, enabled)
        }),
        "record" => {
            let recording = app.state::<AppState>().recording().active;
            let start = (!recording).then_some(Format::Csv);
            if let Err(error) = commands::apply_recording(app, start) {
                eprintln!("thermion: {error}");
                commands::apply_recording(app, None).ok();
            }
        }
        "reset-stats" => commands::clear_stats(app),
        "autostart" => {
            let enabled = !app.autolaunch().is_enabled().unwrap_or(false);
            if let Err(error) = commands::apply_autostart(app, enabled) {
                eprintln!("thermion: autostart: {error}");
            }
        }
        _ => {
            let mut next = commands::current_settings(app);
            match id {
                // Choosing an edge also picks a bar shape that fits it.
                "dock-top" | "dock-bottom" => {
                    next.glance_dock = if id == "dock-top" {
                        Dock::Top
                    } else {
                        Dock::Bottom
                    };
                    if next.glance_style == GlanceStyle::Vertical {
                        next.glance_style = GlanceStyle::Pill;
                    }
                }
                "dock-left" | "dock-right" => {
                    next.glance_dock = if id == "dock-left" {
                        Dock::Left
                    } else {
                        Dock::Right
                    };
                    next.glance_style = GlanceStyle::Vertical;
                }
                "glance-lock" => next.glance_locked = !next.glance_locked,
                "tray-auto" => next.tray_source = TraySource::Auto,
                "tray-cpu" => next.tray_source = TraySource::Cpu,
                "tray-gpu" => next.tray_source = TraySource::Gpu,
                "fahrenheit" => {
                    next.unit = if next.unit == Unit::C {
                        Unit::F
                    } else {
                        Unit::C
                    }
                }
                "minimize-tray" => next.minimize_to_tray = !next.minimize_to_tray,
                _ => return,
            }
            commands::apply_settings(app, next);
        }
    }
}

pub fn create(app: &AppHandle, settings: &Settings) -> tauri::Result<()> {
    TrayIconBuilder::with_id(TRAY_ID)
        .icon(Image::new_owned(
            render("--", Status::Unknown),
            SIZE as u32,
            SIZE as u32,
        ))
        .tooltip("Thermion")
        .menu(&menu(app, settings)?)
        .show_menu_on_left_click(false)
        .on_menu_event(on_menu)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                shell::spawn(tray.app_handle(), shell::open);
            }
        })
        .build(app)?;
    Ok(())
}

/// Refreshes icon and tooltip, touching the shell only when something changed.
pub fn update(app: &AppHandle, snap: &Snapshot, settings: &Settings, cache: &mut Cache) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    // Simulated values never reach the tray.
    let cpu = snap
        .real_cpu_temp()
        .map(|t| (t, settings.cpu_threshold_c, "CPU"));
    let gpu = snap
        .real_gpu_temp()
        .map(|t| (t, settings.gpu_threshold_c, "GPU"));
    let shown = match settings.tray_source {
        TraySource::Auto => cpu.or(gpu),
        TraySource::Cpu => cpu,
        TraySource::Gpu => gpu,
    };

    let (text, status) = match shown {
        Some((temp, threshold, _)) => {
            let value = match settings.unit {
                Unit::C => temp,
                Unit::F => temp * 9.0 / 5.0 + 32.0,
            };
            (format!("{value:.0}"), Status::of(temp, threshold))
        }
        None => ("--".into(), Status::Unknown),
    };

    let describe = |label: &str, reading: Option<(f32, f32, &str)>| match reading {
        Some((t, _, _)) => format!("{label} {}", format_temp(t, settings.unit)),
        None => format!("{label} n/a"),
    };
    let mut tooltip = format!(
        "Thermion\n{}  ·  {}",
        describe("CPU", cpu),
        describe("GPU", gpu)
    );
    if let Some((_, _, label)) = shown {
        tooltip.push_str(&format!("\nIcon shows {label}"));
    }

    let icon = (text, status);
    if cache.icon.as_ref() != Some(&icon) {
        let image = Image::new_owned(render(&icon.0, icon.1), SIZE as u32, SIZE as u32);
        if tray.set_icon(Some(image)).is_ok() {
            // The menu bar on macOS can show the text itself.
            #[cfg(target_os = "macos")]
            let _ = tray.set_title(Some(format!("{}°", icon.0)));
            cache.icon = Some(icon);
        }
    }
    if cache.tooltip != tooltip && tray.set_tooltip(Some(&tooltip)).is_ok() {
        cache.tooltip = tooltip;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_has_transparent_corners_and_colored_digits() {
        for text in ["--", "42", "185"] {
            let rgba = render(text, Status::Hot);
            assert_eq!(rgba.len(), SIZE * SIZE * 4);
            assert_eq!(rgba[3], 0);
            assert!(rgba
                .as_chunks::<4>()
                .0
                .iter()
                .any(|p| p[..3] == Status::Hot.color()));
        }
    }

    #[test]
    fn status_bands_follow_the_threshold() {
        assert_eq!(Status::of(69.0, 85.0), Status::Normal);
        assert_eq!(Status::of(70.0, 85.0), Status::Warm);
        assert_eq!(Status::of(85.0, 85.0), Status::Hot);
    }
}
