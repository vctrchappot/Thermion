//! User settings, persisted as JSON in the app config directory.
//! Temperatures are always stored in °C; the unit only affects display.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Unit {
    C,
    F,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Dock {
    Top,
    Bottom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TraySource {
    Auto,
    Cpu,
    Gpu,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub unit: Unit,
    pub poll_ms: u64,
    pub cpu_threshold_c: f32,
    pub gpu_threshold_c: f32,
    pub storage_threshold_c: f32,
    pub alerts_enabled: bool,
    pub minimize_to_tray: bool,
    /// Fill missing sensors with clearly labelled simulated values.
    pub simulate_missing: bool,
    pub glance_mode: bool,
    pub glance_dock: Dock,
    pub tray_source: TraySource,
    /// LibreHardwareMonitor web server port; 0 disables the bridge.
    pub lhm_port: u16,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            unit: Unit::C,
            poll_ms: 1000,
            cpu_threshold_c: 85.0,
            gpu_threshold_c: 85.0,
            storage_threshold_c: 70.0,
            alerts_enabled: true,
            minimize_to_tray: true,
            simulate_missing: true,
            glance_mode: false,
            glance_dock: Dock::Top,
            tray_source: TraySource::Auto,
            lhm_port: 8085,
        }
    }
}

impl Settings {
    /// Clamps values coming from disk or the UI into their supported ranges.
    pub fn sanitized(mut self) -> Self {
        if !matches!(self.poll_ms, 500 | 1000 | 2000) {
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
}
