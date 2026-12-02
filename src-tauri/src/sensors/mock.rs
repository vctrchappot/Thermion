//! Simulated readings for sensors the host does not expose.

use std::time::Instant;

use super::{Drive, Snapshot};

pub struct Mock {
    started: Instant,
}

impl Mock {
    pub fn new() -> Self {
        Self {
            started: Instant::now(),
        }
    }

    /// Smooth, deterministic wave around `base`.
    fn wave(&self, base: f32, amplitude: f32, period_s: f32) -> f32 {
        let t = self.started.elapsed().as_secs_f32();
        let a = (t * std::f32::consts::TAU / period_s).sin();
        let b = (t * std::f32::consts::TAU / (period_s * 0.37)).sin() * 0.35;
        base + (a + b) * amplitude
    }

    pub fn fill(&self, snap: &mut Snapshot) {
        let mut simulated = Vec::new();
        macro_rules! mock {
            ($slot:expr, $path:expr, $value:expr) => {
                if $slot.is_none() {
                    $slot = Some($value);
                    simulated.push($path.to_string());
                }
            };
        }

        if snap.cpu.name.is_empty() {
            snap.cpu.name = "Simulated CPU".into();
        }
        if snap.gpu.name.is_empty() {
            snap.gpu.name = "Simulated GPU".into();
        }

        let cpu_temp_missing = snap.cpu.temp_c.is_none();
        mock!(snap.cpu.temp_c, "cpu.tempC", self.wave(52.0, 6.0, 41.0));
        mock!(snap.cpu.load_pct, "cpu.loadPct", self.wave(18.0, 9.0, 23.0));
        mock!(
            snap.cpu.clock_ghz,
            "cpu.clockGhz",
            self.wave(4.2, 0.3, 17.0)
        );
        mock!(snap.cpu.power_w, "cpu.powerW", self.wave(48.0, 12.0, 29.0));
        // Many CPUs (all Ryzen, for one) have no per-core sensors. Only invent them
        // when the package temperature is invented too.
        if cpu_temp_missing && snap.cpu.core_temps_c.is_empty() {
            let cores = (snap.cpu.core_loads_pct.len() / 2).clamp(4, 32);
            snap.cpu.core_temps_c = (0..cores)
                .map(|i| self.wave(50.0, 5.0, 19.0 + i as f32 * 3.0))
                .collect();
            simulated.push("cpu.coreTempsC".into());
        }

        mock!(snap.gpu.temp_c, "gpu.tempC", self.wave(47.0, 5.0, 53.0));
        mock!(
            snap.gpu.hotspot_c,
            "gpu.hotspotC",
            self.wave(58.0, 7.0, 53.0)
        );
        mock!(snap.gpu.load_pct, "gpu.loadPct", self.wave(12.0, 8.0, 31.0));
        mock!(snap.gpu.vram_total_gb, "gpu.vramTotalGb", 8.0);
        mock!(
            snap.gpu.vram_used_gb,
            "gpu.vramUsedGb",
            self.wave(1.6, 0.2, 47.0)
        );
        mock!(
            snap.gpu.fan_rpm,
            "gpu.fanRpm",
            self.wave(1100.0, 120.0, 37.0)
        );
        mock!(snap.gpu.power_w, "gpu.powerW", self.wave(42.0, 9.0, 27.0));

        mock!(snap.memory.total_gb, "memory.totalGb", 16.0);
        mock!(
            snap.memory.used_gb,
            "memory.usedGb",
            self.wave(7.4, 0.3, 61.0)
        );

        if snap.storage.drives.is_empty() {
            snap.storage.drives.push(Drive {
                id: "sim".into(),
                name: "Simulated SSD".into(),
                used_gb: Some(412.0),
                total_gb: Some(931.0),
                ..Default::default()
            });
            simulated.push("storage.drives".into());
        }
        for (i, drive) in snap.storage.drives.iter_mut().enumerate() {
            let period = 67.0 + i as f32 * 11.0;
            mock!(
                drive.temp_c,
                format!("storage.{}.tempC", drive.id),
                self.wave(39.0, 2.0, period)
            );
        }
        mock!(
            snap.storage.read_bps,
            "storage.readBps",
            self.wave(2.0e6, 1.4e6, 13.0).max(0.0) as f64
        );
        mock!(
            snap.storage.write_bps,
            "storage.writeBps",
            self.wave(9.0e5, 6.0e5, 11.0).max(0.0) as f64
        );

        snap.simulated = simulated;
    }
}
