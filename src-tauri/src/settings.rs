//! User settings, persisted as JSON in the app config directory.
//! Temperatures are always stored in °C; the unit only affects display.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::alerts::Rule;

pub const MAX_RULES: usize = 16;
const MAX_CURVE_POINTS: usize = 8;
/// At and above this temperature every curve must run the fan flat out.
const FULL_SPEED_C: f32 = 90.0;
pub const GLANCE_METRICS: [&str; 11] = [
    "cpuTemp", "cpuLoad", "cpuClock", "cpuPower", "gpuTemp", "gpuLoad", "gpuPower", "ram", "net",
    "disk", "fan",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Unit {
    C,
    F,
}

/// How transfer rates are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RateUnit {
    Bytes,
    Bits,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Matte,
    Oled,
    Glass,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Dock {
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GlanceStyle {
    Pill,
    Vertical,
    Text,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TraySource {
    Auto,
    Cpu,
    Gpu,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CoolingProfile {
    Silent,
    Balanced,
    Performance,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurvePoint {
    pub temp_c: f32,
    pub pct: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub unit: Unit,
    pub rate_unit: RateUnit,
    pub theme: Theme,
    pub poll_ms: u64,
    pub cpu_threshold_c: f32,
    pub gpu_threshold_c: f32,
    pub storage_threshold_c: f32,
    pub alerts_enabled: bool,
    /// How long a temperature must stay over its limit before notifying.
    pub alert_sustain_s: u32,
    pub alert_on_throttle: bool,
    pub rules: Vec<Rule>,
    pub minimize_to_tray: bool,
    /// Fill missing sensors with clearly labelled simulated values.
    pub simulate_missing: bool,
    pub glance_mode: bool,
    pub glance_dock: Dock,
    pub glance_style: GlanceStyle,
    pub glance_metrics: Vec<String>,
    /// Shift the floating bar by a pixel now and then to protect OLED panels.
    pub glance_burn_in: bool,
    /// Let clicks pass through the floating bar.
    pub glance_locked: bool,
    pub tray_source: TraySource,
    /// LibreHardwareMonitor web server port; 0 disables the bridge.
    pub lhm_port: u16,
    pub cooling_profile: CoolingProfile,
    pub custom_curve: Vec<CurvePoint>,
}

impl Default for Settings {
    fn default() -> Self {
        let point = |temp_c, pct| CurvePoint { temp_c, pct };
        Self {
            unit: Unit::C,
            rate_unit: RateUnit::Bytes,
            theme: Theme::Matte,
            poll_ms: 1000,
            cpu_threshold_c: 85.0,
            gpu_threshold_c: 85.0,
            storage_threshold_c: 70.0,
            alerts_enabled: true,
            alert_sustain_s: 10,
            alert_on_throttle: true,
            rules: Vec::new(),
            minimize_to_tray: true,
            simulate_missing: true,
            glance_mode: false,
            glance_dock: Dock::Top,
            glance_style: GlanceStyle::Pill,
            glance_metrics: ["cpuTemp", "gpuTemp", "ram", "net"]
                .map(String::from)
                .to_vec(),
            glance_burn_in: true,
            glance_locked: false,
            tray_source: TraySource::Auto,
            lhm_port: 8085,
            cooling_profile: CoolingProfile::Balanced,
            custom_curve: vec![
                point(30.0, 25.0),
                point(50.0, 35.0),
                point(70.0, 60.0),
                point(90.0, 100.0),
            ],
        }
    }
}

/// Sorted, strictly increasing in temperature, never slowing down as it gets
/// hotter, and at full speed from [`FULL_SPEED_C`].
fn sanitize_curve(points: &[CurvePoint]) -> Vec<CurvePoint> {
    let mut curve: Vec<CurvePoint> = points
        .iter()
        .filter(|p| p.temp_c.is_finite() && p.pct.is_finite())
        .map(|p| CurvePoint {
            temp_c: p.temp_c.clamp(20.0, 100.0).round(),
            pct: p.pct.clamp(0.0, 100.0).round(),
        })
        .collect();
    curve.sort_by(|a, b| a.temp_c.total_cmp(&b.temp_c));
    curve.dedup_by(|a, b| a.temp_c == b.temp_c);
    if curve.len() < 2 {
        return Settings::default().custom_curve;
    }
    curve.truncate(MAX_CURVE_POINTS);
    if curve.iter().all(|p| p.temp_c < FULL_SPEED_C) {
        curve.truncate(MAX_CURVE_POINTS - 1);
        curve.push(CurvePoint {
            temp_c: FULL_SPEED_C,
            pct: 100.0,
        });
    }
    let mut floor = 0.0f32;
    for point in &mut curve {
        if point.temp_c >= FULL_SPEED_C {
            point.pct = 100.0;
        }
        point.pct = point.pct.max(floor);
        floor = point.pct;
    }
    curve
}

impl Settings {
    /// Clamps values coming from disk or the UI into their supported ranges.
    pub fn sanitized(mut self) -> Self {
        if !matches!(self.poll_ms, 250 | 500 | 1000 | 2000) {
            self.poll_ms = 1000;
        }
        let clamp = |v: f32, fallback: f32| {
            if v.is_finite() {
                v.clamp(30.0, 120.0)
            } else {
                fallback
            }
        };
        self.cpu_threshold_c = clamp(self.cpu_threshold_c, 85.0);
        self.gpu_threshold_c = clamp(self.gpu_threshold_c, 85.0);
        self.storage_threshold_c = clamp(self.storage_threshold_c, 70.0);
        self.alert_sustain_s = self.alert_sustain_s.min(600);

        let mut ids = Vec::new();
        self.rules.retain(|rule| {
            let valid = !rule.id.is_empty()
                && rule.id.len() <= 64
                && !rule.metric.is_empty()
                && rule.metric.len() <= 64
                && rule.value.is_finite()
                && !ids.contains(&rule.id);
            if valid {
                ids.push(rule.id.clone());
            }
            valid
        });
        self.rules.truncate(MAX_RULES);
        for rule in &mut self.rules {
            rule.for_s = rule.for_s.min(3600);
        }

        // A vertical bar lives on a side edge, the others on top or bottom.
        let side = matches!(self.glance_dock, Dock::Left | Dock::Right);
        match (self.glance_style == GlanceStyle::Vertical, side) {
            (true, false) => self.glance_dock = Dock::Right,
            (false, true) => self.glance_dock = Dock::Top,
            _ => {}
        }

        let mut metrics: Vec<String> = Vec::new();
        for id in std::mem::take(&mut self.glance_metrics) {
            if GLANCE_METRICS.contains(&id.as_str()) && !metrics.contains(&id) {
                metrics.push(id);
            }
        }
        if metrics.is_empty() {
            metrics.push("cpuTemp".into());
        }
        self.glance_metrics = metrics;

        self.custom_curve = sanitize_curve(&self.custom_curve);
        self
    }

    pub fn load(path: &Path) -> Self {
        fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Self>(&bytes).ok())
            .unwrap_or_default()
            .sanitized()
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        // Write-then-rename so a crash never leaves a truncated file.
        let temp = path.with_extension("tmp");
        fs::write(&temp, json).map_err(|e| e.to_string())?;
        fs::rename(&temp, path).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_and_out_of_range_files_are_repaired() {
        let parsed: Settings =
            serde_json::from_str(r#"{"pollMs": 3, "cpuThresholdC": 900}"#).unwrap();
        let settings = parsed.sanitized();
        assert_eq!(settings.poll_ms, 1000);
        assert_eq!(settings.cpu_threshold_c, 120.0);
        assert_eq!(settings.unit, Unit::C);
    }

    #[test]
    fn a_version_one_file_keeps_its_choices() {
        let old = r#"{"unit":"f","pollMs":2000,"glanceDock":"bottom","glanceMode":true}"#;
        let settings = serde_json::from_str::<Settings>(old).unwrap().sanitized();
        assert_eq!(settings.unit, Unit::F);
        assert_eq!(settings.glance_dock, Dock::Bottom);
        assert!(settings.glance_mode);
        assert_eq!(settings.theme, Theme::Matte);
    }

    #[test]
    fn curves_are_made_safe() {
        let point = |temp_c, pct| CurvePoint { temp_c, pct };
        let curve = sanitize_curve(&[point(80.0, 20.0), point(40.0, 50.0), point(95.0, 10.0)]);
        assert_eq!(
            curve,
            vec![point(40.0, 50.0), point(80.0, 50.0), point(95.0, 100.0)]
        );
        let low = sanitize_curve(&[point(30.0, 0.0), point(60.0, 30.0)]);
        assert_eq!(low.last(), Some(&point(90.0, 100.0)));
        assert_eq!(sanitize_curve(&[]), Settings::default().custom_curve);
    }

    #[test]
    fn glance_dock_follows_the_style_and_metrics_are_known() {
        let settings = Settings {
            glance_style: GlanceStyle::Vertical,
            glance_metrics: vec!["fps".into(), "ram".into(), "ram".into()],
            ..Default::default()
        }
        .sanitized();
        assert_eq!(settings.glance_dock, Dock::Right);
        assert_eq!(settings.glance_metrics, vec!["ram".to_string()]);
    }
}
