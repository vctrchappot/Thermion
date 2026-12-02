//! The telemetry payload shared with the UI, tray, history, alerts and recorder.

use serde::Serialize;

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cpu {
    pub name: String,
    pub temp_c: Option<f32>,
    pub core_temps_c: Vec<f32>,
    pub load_pct: Option<f32>,
    /// Load per logical processor.
    pub core_loads_pct: Vec<f32>,
    /// Current clock per logical processor.
    pub core_clocks_mhz: Vec<f32>,
    /// `"P"` or `"E"` per logical processor; empty on non-hybrid CPUs.
    pub core_kinds: Vec<&'static str>,
    pub clock_ghz: Option<f32>,
    pub power_w: Option<f32>,
    pub is_throttling: bool,
    /// How throttling was detected; `None` means it cannot be on this system,
    /// so `is_throttling: false` carries no information.
    pub throttle_detection: Option<&'static str>,
    /// Share of full performance the OS currently allows (Windows).
    pub performance_limit_pct: Option<f32>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Gpu {
    pub name: String,
    pub temp_c: Option<f32>,
    pub hotspot_c: Option<f32>,
    pub mem_temp_c: Option<f32>,
    pub load_pct: Option<f32>,
    pub core_clock_mhz: Option<f32>,
    pub mem_clock_mhz: Option<f32>,
    pub vram_used_gb: Option<f32>,
    pub vram_total_gb: Option<f32>,
    pub power_w: Option<f32>,
    pub fan_rpm: Option<f32>,
    pub fan_pct: Option<f32>,
    pub encoder_pct: Option<f32>,
    pub decoder_pct: Option<f32>,
    /// Combined video engine load, where encode and decode are not separate.
    pub video_pct: Option<f32>,
    pub is_throttling: bool,
    pub throttle_detection: Option<&'static str>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Memory {
    pub used_gb: Option<f32>,
    pub total_gb: Option<f32>,
    pub available_gb: Option<f32>,
    pub cached_gb: Option<f32>,
    pub swap_used_gb: Option<f32>,
    pub swap_total_gb: Option<f32>,
    /// Configured transfer rate in MT/s.
    pub speed_mts: Option<u32>,
    /// e.g. `DDR5`.
    pub kind: Option<&'static str>,
    pub modules: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Drive {
    /// Stable key for the UI.
    pub id: String,
    pub name: String,
    pub temp_c: Option<f32>,
    pub used_gb: Option<f32>,
    pub total_gb: Option<f32>,
    pub active_pct: Option<f32>,
    pub read_bps: Option<f64>,
    pub write_bps: Option<f64>,
    /// Remaining rated endurance, from the NVMe health log.
    pub health_pct: Option<f32>,
    /// Endurance consumed; can exceed 100.
    pub wear_pct: Option<f32>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Storage {
    pub drives: Vec<Drive>,
    pub read_bps: Option<f64>,
    pub write_bps: Option<f64>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Network {
    pub interface: Option<String>,
    pub local_ip: Option<String>,
    /// Bytes per second on the active interface.
    pub down_bps: Option<f64>,
    pub up_bps: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Battery {
    pub percent: f32,
    pub on_ac: bool,
    pub charging: bool,
    /// Positive while charging, negative while discharging.
    pub watts: Option<f32>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HostInfo {
    pub uptime_s: Option<u64>,
    /// `None` on machines without a battery.
    pub battery: Option<Battery>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Fan {
    pub id: String,
    pub label: String,
    pub rpm: Option<f32>,
    pub pct: Option<f32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Process {
    pub name: String,
    pub pid: u32,
    /// Share of the whole machine, 0–100.
    pub cpu_pct: f32,
    pub memory_bytes: u64,
    pub memory_pct: f32,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopProcesses {
    pub by_cpu: Vec<Process>,
    pub by_memory: Vec<Process>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub timestamp_ms: u64,
    pub cpu: Cpu,
    pub gpu: Gpu,
    pub memory: Memory,
    pub storage: Storage,
    pub network: Network,
    pub host: HostInfo,
    pub fans: Vec<Fan>,
    /// Only collected while a view that shows it is open.
    pub processes: Option<TopProcesses>,
    /// Paths of fields holding simulated values, e.g. `cpu.tempC`.
    pub simulated: Vec<String>,
    /// Names of the data sources that answered.
    pub sources: Vec<String>,
}

impl Snapshot {
    pub fn is_simulated(&self, path: &str) -> bool {
        self.simulated.iter().any(|p| p == path)
    }

    /// CPU temperature only if it was actually measured.
    pub fn real_cpu_temp(&self) -> Option<f32> {
        self.cpu.temp_c.filter(|_| !self.is_simulated("cpu.tempC"))
    }

    /// GPU temperature only if it was actually measured.
    pub fn real_gpu_temp(&self) -> Option<f32> {
        self.gpu.temp_c.filter(|_| !self.is_simulated("gpu.tempC"))
    }

    /// Hottest measured drive.
    pub fn real_storage_temp(&self) -> Option<f32> {
        self.storage
            .drives
            .iter()
            .filter(|d| !self.is_simulated(&format!("storage.{}.tempC", d.id)))
            .filter_map(|d| d.temp_c)
            .reduce(f32::max)
    }

    pub fn memory_used_pct(&self) -> Option<f32> {
        match (self.memory.used_gb, self.memory.total_gb) {
            (Some(used), Some(total)) if total > 0.0 => Some(used / total * 100.0),
            _ => None,
        }
    }

    /// Every *measured* numeric reading, keyed by a stable path. Session stats,
    /// history, alert rules and exports are all built from this, so simulated
    /// values never reach any of them.
    pub fn metrics(&self) -> Vec<(String, f32)> {
        let mut out = Vec::with_capacity(64);
        let mut push = |key: &str, value: Option<f32>| {
            if let Some(value) = value.filter(|v| v.is_finite()) {
                if !self.is_simulated(key) {
                    out.push((key.to_string(), value));
                }
            }
        };

        let cpu = &self.cpu;
        push("cpu.tempC", cpu.temp_c);
        push("cpu.loadPct", cpu.load_pct);
        push("cpu.clockGhz", cpu.clock_ghz);
        push("cpu.powerW", cpu.power_w);

        let gpu = &self.gpu;
        push("gpu.tempC", gpu.temp_c);
        push("gpu.hotspotC", gpu.hotspot_c);
        push("gpu.memTempC", gpu.mem_temp_c);
        push("gpu.loadPct", gpu.load_pct);
        push("gpu.coreClockMhz", gpu.core_clock_mhz);
        push("gpu.memClockMhz", gpu.mem_clock_mhz);
        push("gpu.vramUsedGb", gpu.vram_used_gb);
        push("gpu.powerW", gpu.power_w);
        push("gpu.fanRpm", gpu.fan_rpm);
        push("gpu.fanPct", gpu.fan_pct);
        push("gpu.encoderPct", gpu.encoder_pct);
        push("gpu.decoderPct", gpu.decoder_pct);
        push("gpu.videoPct", gpu.video_pct);

        if !self.is_simulated("memory.usedGb") {
            push("memory.usedGb", self.memory.used_gb);
            push("memory.usedPct", self.memory_used_pct());
        }

        let rate = |v: Option<f64>| v.map(|v| v as f32);
        push("storage.readBps", rate(self.storage.read_bps));
        push("storage.writeBps", rate(self.storage.write_bps));
        push("storage.hottestC", self.real_storage_temp());
        for drive in &self.storage.drives {
            let id = &drive.id;
            push(&format!("storage.{id}.tempC"), drive.temp_c);
            push(&format!("storage.{id}.readBps"), rate(drive.read_bps));
            push(&format!("storage.{id}.writeBps"), rate(drive.write_bps));
        }

        push("net.downBps", rate(self.network.down_bps));
        push("net.upBps", rate(self.network.up_bps));

        if !self.is_simulated("cpu.coreTempsC") {
            for (i, t) in cpu.core_temps_c.iter().enumerate() {
                push(&format!("cpu.core.{i}.tempC"), Some(*t));
            }
        }
        for (i, load) in cpu.core_loads_pct.iter().enumerate() {
            push(&format!("cpu.thread.{i}.loadPct"), Some(*load));
        }
        for (i, mhz) in cpu.core_clocks_mhz.iter().enumerate() {
            push(&format!("cpu.thread.{i}.clockMhz"), Some(*mhz));
        }
        out
    }
}

/// Per-core and per-thread series get session statistics but no history ring.
pub fn has_history(key: &str) -> bool {
    !(key.starts_with("cpu.core.") || key.starts_with("cpu.thread."))
}
