//! Telemetry collector.
//!
//! Every metric is an `Option`: a source that is missing or fails simply leaves the
//! field empty. Sources are layered, first writer wins:
//!
//! 1. vendor GPU APIs (NVML, AMD ADL, amdgpu sysfs)
//! 2. LibreHardwareMonitor's local web server (CPU temperature/power on Windows)
//! 3. OS facilities (PDH counters, storage IOCTLs, Linux sysfs)
//! 4. `sysinfo`
//!
//! Optionally, empty fields are then filled with simulated values. Those are always
//! listed in `Snapshot::simulated` so the UI can label them and so that alerts and
//! the tray never act on invented numbers.

pub mod lhm;
pub mod mock;
#[cfg(any(target_os = "windows", target_os = "linux"))]
mod nvml;

#[cfg(any(target_os = "linux", test))]
mod linux;

#[cfg(target_os = "windows")]
mod adl;
#[cfg(target_os = "windows")]
mod nvme;
#[cfg(target_os = "windows")]
mod pdh;

use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use sysinfo::{Components, CpuRefreshKind, Disks, MemoryRefreshKind, RefreshKind, System};

const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cpu {
    pub name: String,
    pub temp_c: Option<f32>,
    pub core_temps_c: Vec<f32>,
    pub load_pct: Option<f32>,
    /// Load per logical processor.
    pub core_loads_pct: Vec<f32>,
    pub clock_ghz: Option<f32>,
    pub power_w: Option<f32>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Gpu {
    pub name: String,
    pub temp_c: Option<f32>,
    pub hotspot_c: Option<f32>,
    pub load_pct: Option<f32>,
    pub vram_used_gb: Option<f32>,
    pub vram_total_gb: Option<f32>,
    pub fan_rpm: Option<f32>,
    pub power_w: Option<f32>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Memory {
    pub used_gb: Option<f32>,
    pub total_gb: Option<f32>,
    pub swap_used_gb: Option<f32>,
    pub swap_total_gb: Option<f32>,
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
pub struct Snapshot {
    pub timestamp_ms: u64,
    pub cpu: Cpu,
    pub gpu: Gpu,
    pub memory: Memory,
    pub storage: Storage,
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
            .fold(None, |max, t| Some(max.map_or(t, |m: f32| m.max(t))))
    }
}

/// Sets `slot` only when it is still empty.
pub(crate) fn fill<T>(slot: &mut Option<T>, value: Option<T>) {
    if slot.is_none() {
        *slot = value;
    }
}

/// Rejects readings that are physically implausible (disconnected sensors often
/// report 0, -1 or 255).
pub(crate) fn plausible_temp(t: f32) -> Option<f32> {
    (t.is_finite() && t > 1.0 && t < 150.0).then_some(t)
}

pub struct Collector {
    // `None` when the OS refuses to initialise that part of `sysinfo`.
    system: Option<System>,
    components: Option<Components>,
    disks: Option<Disks>,
    ticks: u64,
    last_disk_refresh: std::time::Instant,
    lhm: lhm::Client,
    mock: mock::Mock,
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    nvml: Option<nvml::NvmlSource>,
    #[cfg(target_os = "windows")]
    adl: Option<adl::AdlSource>,
    #[cfg(target_os = "windows")]
    pdh: Option<pdh::PdhSource>,
    #[cfg(target_os = "windows")]
    nvme: nvme::NvmeSource,
    #[cfg(target_os = "linux")]
    linux: linux::LinuxSource,
}

impl Collector {
    pub fn new() -> Self {
        let mut system = System::new_with_specifics(
            RefreshKind::nothing()
                .with_cpu(CpuRefreshKind::nothing().with_usage().with_frequency())
                .with_memory(MemoryRefreshKind::everything()),
        )
        .map_err(|e| eprintln!("thermion: system information unavailable: {e}"))
        .ok();
        if let Some(system) = &mut system {
            system.refresh_cpu_usage();
        }

        #[cfg(any(target_os = "windows", target_os = "linux"))]
        let nvml = nvml::NvmlSource::new();
        #[cfg(target_os = "windows")]
        let adl = adl::AdlSource::new();
        // The generic GPU counters are expensive, so only open them without a vendor API.
        #[cfg(target_os = "windows")]
        let pdh = pdh::PdhSource::new(nvml.is_none() && adl.is_none());

        Self {
            system,
            components: Components::new_with_refreshed_list().ok(),
            disks: Disks::new_with_refreshed_list().ok(),
            ticks: 0,
            last_disk_refresh: std::time::Instant::now(),
            lhm: lhm::Client::new(),
            mock: mock::Mock::new(),
            #[cfg(any(target_os = "windows", target_os = "linux"))]
            nvml,
            #[cfg(target_os = "windows")]
            adl,
            #[cfg(target_os = "windows")]
            pdh,
            #[cfg(target_os = "windows")]
            nvme: nvme::NvmeSource::new(),
            #[cfg(target_os = "linux")]
            linux: linux::LinuxSource::new("/"),
        }
    }

    pub fn poll(&mut self, lhm_port: u16, simulate_missing: bool) -> Snapshot {
        let mut snap = Snapshot {
            timestamp_ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_millis() as u64)
                .unwrap_or_default(),
            ..Default::default()
        };

        if let Some(system) = &mut self.system {
            system.refresh_cpu_usage();
            system.refresh_memory();
        }

        self.poll_vendor_gpu(&mut snap);
        if self.lhm.poll(lhm_port, &mut snap) {
            snap.sources.push("LibreHardwareMonitor".into());
        }
        self.poll_os(&mut snap);
        self.poll_sysinfo(&mut snap);

        if simulate_missing {
            self.mock.fill(&mut snap);
        }

        self.ticks = self.ticks.wrapping_add(1);
        snap
    }

    #[allow(unused_variables)]
    fn poll_vendor_gpu(&mut self, snap: &mut Snapshot) {
        #[cfg(any(target_os = "windows", target_os = "linux"))]
        if let Some(nvml) = &self.nvml {
            if nvml.poll(&mut snap.gpu) {
                snap.sources.push("NVML".into());
                return;
            }
        }
        #[cfg(target_os = "windows")]
        if let Some(adl) = &self.adl {
            if adl.poll(&mut snap.gpu) {
                snap.sources.push("AMD ADL".into());
            }
        }
    }

    #[allow(unused_variables)]
    fn poll_os(&mut self, snap: &mut Snapshot) {
        #[cfg(target_os = "windows")]
        {
            let base_mhz = self
                .system
                .as_ref()
                .and_then(|s| s.cpus().first())
                .map(|c| c.frequency());
            if let Some(pdh) = &mut self.pdh {
                pdh.poll(base_mhz, snap);
                snap.sources.push("Performance counters".into());
            }
            self.nvme
                .poll(snap, self.disks.as_deref().unwrap_or_default());
        }
        #[cfg(target_os = "linux")]
        {
            self.linux.poll(snap);
            snap.sources.push("sysfs".into());
        }
    }

    fn poll_cpu_and_memory(&mut self, snap: &mut Snapshot) {
        let Some(system) = &mut self.system else {
            return;
        };
        let cpus = system.cpus();
        if let Some(first) = cpus.first() {
            if snap.cpu.name.is_empty() {
                snap.cpu.name = first.brand().trim().to_string();
            }
        }
        snap.cpu.core_loads_pct = cpus.iter().map(|c| c.usage()).collect();
        // The very first sample has no previous reference point.
        if self.ticks > 0 {
            fill(&mut snap.cpu.load_pct, Some(system.global_cpu_usage()));
        }

        // Windows reports the nominal clock here, so PDH takes precedence there.
        if snap.cpu.clock_ghz.is_none() && !cfg!(target_os = "windows") {
            system.refresh_cpu_frequency();
            let max = system.cpus().iter().map(|c| c.frequency()).max();
            snap.cpu.clock_ghz = max.filter(|&mhz| mhz > 0).map(|mhz| mhz as f32 / 1000.0);
        }

        let total = system.total_memory();
        if total > 0 {
            snap.memory.total_gb = Some((total as f64 / GIB) as f32);
            snap.memory.used_gb = Some((system.used_memory() as f64 / GIB) as f32);
            snap.memory.swap_total_gb = Some((system.total_swap() as f64 / GIB) as f32);
            snap.memory.swap_used_gb = Some((system.used_swap() as f64 / GIB) as f32);
        }
    }

    fn poll_sysinfo(&mut self, snap: &mut Snapshot) {
        self.poll_cpu_and_memory(snap);
        self.poll_components(snap);

        let Some(disks) = &mut self.disks else {
            return;
        };
        if self.last_disk_refresh.elapsed().as_secs() >= 15 {
            disks.refresh(true);
            self.last_disk_refresh = std::time::Instant::now();
        }
        // Platforms without a per-device source list mounted volumes instead.
        if snap.storage.drives.is_empty() {
            let mut seen = Vec::new();
            for disk in disks.iter() {
                let name = disk.name().to_string_lossy().into_owned();
                if disk.total_space() == 0 || disk.is_removable() || seen.contains(&name) {
                    continue;
                }
                seen.push(name.clone());
                let total = disk.total_space() as f64 / GIB;
                snap.storage.drives.push(Drive {
                    id: format!("vol{}", seen.len() - 1),
                    name,
                    total_gb: Some(total as f32),
                    used_gb: Some((total - disk.available_space() as f64 / GIB) as f32),
                    ..Default::default()
                });
            }
        }
    }

    /// `sysinfo` temperature components: SMC on macOS, hwmon on Linux.
    fn poll_components(&mut self, snap: &mut Snapshot) {
        // On Windows this goes through WMI, needs elevation and only yields ACPI
        // thermal zones, which are not the CPU package.
        if cfg!(target_os = "windows") {
            return;
        }
        let Some(components) = &mut self.components else {
            return;
        };
        components.refresh(false);
        let mut cpu = Vec::new();
        let mut gpu = Vec::new();
        for component in components.iter() {
            let label = component.label().to_ascii_lowercase();
            let Some(temp) = component.temperature().and_then(plausible_temp) else {
                continue;
            };
            if label.contains("gpu") || label.starts_with("tg") {
                gpu.push(temp);
            } else if label.contains("cpu")
                || label.contains("package")
                || label.contains("tctl")
                || label.contains("pacc")
                || label.contains("eacc")
                || label.starts_with("tc")
            {
                cpu.push(temp);
            }
        }
        let max = |v: &[f32]| v.iter().copied().reduce(f32::max);
        if !cpu.is_empty() {
            fill(&mut snap.cpu.temp_c, max(&cpu));
        }
        if !gpu.is_empty() {
            fill(&mut snap.gpu.temp_c, max(&gpu));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulated_values_are_not_treated_as_real() {
        let mut snap = Snapshot::default();
        mock::Mock::new().fill(&mut snap);
        assert!(snap.cpu.temp_c.is_some());
        assert!(snap.real_cpu_temp().is_none());
        assert!(snap.real_gpu_temp().is_none());
        assert!(snap.real_storage_temp().is_none());
    }

    #[test]
    fn implausible_temperatures_are_rejected() {
        assert_eq!(plausible_temp(0.0), None);
        assert_eq!(plausible_temp(255.0), None);
        assert_eq!(plausible_temp(f32::NAN), None);
        assert_eq!(plausible_temp(45.5), Some(45.5));
    }

    /// Prints what the current machine exposes: `cargo test live_snapshot -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live_snapshot() {
        let mut collector = Collector::new();
        collector.poll(8085, false);
        std::thread::sleep(std::time::Duration::from_millis(1000));
        let started = std::time::Instant::now();
        let snap = collector.poll(8085, false);
        println!("poll took {:?}", started.elapsed());
        println!("{}", serde_json::to_string_pretty(&snap).unwrap());
    }
}
