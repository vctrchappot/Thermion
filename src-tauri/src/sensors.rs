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
//! Optionally, empty headline fields are then filled with simulated values. Those
//! are always listed in `Snapshot::simulated` so the UI can label them and so
//! that alerts, history, exports and the tray never act on invented numbers.

pub mod lhm;
pub mod mock;
mod types;

mod battery;
mod network;
mod processes;
mod smbios;
mod topology;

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

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use sysinfo::{Components, CpuRefreshKind, Disks, MemoryRefreshKind, RefreshKind, System};

pub use types::*;

const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
const BATTERY_INTERVAL: Duration = Duration::from_secs(5);
const DISK_INTERVAL: Duration = Duration::from_secs(15);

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

#[derive(Debug, Clone, Copy, Default)]
pub struct PollOptions {
    /// LibreHardwareMonitor web server port; 0 disables it.
    pub lhm_port: u16,
    pub simulate_missing: bool,
    /// Collect the top processes (expensive).
    pub processes: bool,
    /// Collect video encode/decode load (expensive on Windows).
    pub video: bool,
}

pub struct Collector {
    // `None` when the OS refuses to initialise that part of `sysinfo`.
    system: Option<System>,
    components: Option<Components>,
    disks: Option<Disks>,
    ticks: u64,
    last_disk_refresh: Instant,
    battery: Option<Battery>,
    battery_read_at: Option<Instant>,
    memory_modules: smbios::MemoryInfo,
    core_kinds: Vec<&'static str>,
    network: network::NetworkSource,
    processes: processes::ProcessSource,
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
        // The generic GPU counters are expensive, so only keep them open without
        // a vendor API.
        #[cfg(target_os = "windows")]
        let pdh = pdh::PdhSource::new(nvml.is_none() && adl.is_none());

        Self {
            system,
            components: Components::new_with_refreshed_list().ok(),
            disks: Disks::new_with_refreshed_list().ok(),
            ticks: 0,
            last_disk_refresh: Instant::now(),
            battery: None,
            battery_read_at: None,
            memory_modules: smbios::read(),
            core_kinds: topology::core_kinds(),
            network: network::NetworkSource::new(),
            processes: processes::ProcessSource::default(),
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

    pub fn poll(&mut self, options: PollOptions) -> Snapshot {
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
        if self.lhm.poll(options.lhm_port, &mut snap) {
            snap.sources.push("LibreHardwareMonitor".into());
        }
        self.poll_os(options, &mut snap);
        self.poll_sysinfo(&mut snap);
        self.poll_host(&mut snap);
        snap.network = self.network.poll();
        snap.processes = self.processes.poll(options.processes);

        // The GPU fan joins the motherboard fans in one list.
        if snap.gpu.fan_rpm.is_some() || snap.gpu.fan_pct.is_some() {
            snap.fans.insert(
                0,
                Fan {
                    id: "gpu".into(),
                    label: "GPU fan".into(),
                    rpm: snap.gpu.fan_rpm,
                    pct: snap.gpu.fan_pct,
                },
            );
        }

        if options.simulate_missing {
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
    fn poll_os(&mut self, options: PollOptions, snap: &mut Snapshot) {
        #[cfg(target_os = "windows")]
        {
            let base_mhz = self
                .system
                .as_ref()
                .and_then(|s| s.cpus().first())
                .map(|c| c.frequency());
            if let Some(pdh) = &mut self.pdh {
                pdh.poll(base_mhz, options.video, snap);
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
        snap.cpu.core_kinds = self.core_kinds.clone();
        // The very first sample has no previous reference point.
        if self.ticks > 0 {
            fill(&mut snap.cpu.load_pct, Some(system.global_cpu_usage()));
        }

        // Windows reports the nominal clock here, so PDH takes precedence there.
        if !cfg!(target_os = "windows") {
            system.refresh_cpu_frequency();
            let mhz: Vec<f32> = system.cpus().iter().map(|c| c.frequency() as f32).collect();
            let max = mhz.iter().copied().reduce(f32::max);
            fill(
                &mut snap.cpu.clock_ghz,
                max.filter(|&m| m > 0.0).map(|m| m / 1000.0),
            );
            if snap.cpu.core_clocks_mhz.is_empty() && max.is_some_and(|m| m > 0.0) {
                snap.cpu.core_clocks_mhz = mhz;
            }
        }

        let gib = |bytes: u64| (bytes as f64 / GIB) as f32;
        let total = system.total_memory();
        if total > 0 {
            snap.memory.total_gb = Some(gib(total));
            snap.memory.used_gb = Some(gib(system.used_memory()));
            snap.memory.available_gb = Some(gib(system.available_memory()));
            snap.memory.swap_total_gb = Some(gib(system.total_swap()));
            snap.memory.swap_used_gb = Some(gib(system.used_swap()));
        }
        snap.memory.speed_mts = self.memory_modules.speed_mts;
        snap.memory.kind = self.memory_modules.kind;
        snap.memory.modules = self.memory_modules.modules;
    }

    fn poll_sysinfo(&mut self, snap: &mut Snapshot) {
        self.poll_cpu_and_memory(snap);
        self.poll_components(snap);

        let Some(disks) = &mut self.disks else {
            return;
        };
        if self.last_disk_refresh.elapsed() >= DISK_INTERVAL {
            disks.refresh(true);
            self.last_disk_refresh = Instant::now();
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

    fn poll_host(&mut self, snap: &mut Snapshot) {
        snap.host.uptime_s = System::uptime().ok();
        if self
            .battery_read_at
            .is_none_or(|at| at.elapsed() >= BATTERY_INTERVAL)
        {
            self.battery = battery::read();
            self.battery_read_at = Some(Instant::now());
        }
        snap.host.battery = self.battery.clone();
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
        fill(&mut snap.cpu.temp_c, cpu.into_iter().reduce(f32::max));
        fill(&mut snap.gpu.temp_c, gpu.into_iter().reduce(f32::max));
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
        // History, statistics, rules and exports are fed from `metrics`.
        assert_eq!(snap.metrics(), Vec::new());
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
        let options = PollOptions {
            lhm_port: 8085,
            processes: true,
            video: true,
            ..Default::default()
        };
        let mut collector = Collector::new();
        collector.poll(options);
        std::thread::sleep(Duration::from_millis(2100));
        collector.poll(options);
        std::thread::sleep(Duration::from_millis(1000));
        let started = Instant::now();
        let snap = collector.poll(options);
        println!("poll took {:?}", started.elapsed());
        println!("{}", serde_json::to_string_pretty(&snap).unwrap());

        let cheap = PollOptions {
            processes: false,
            video: false,
            ..options
        };
        collector.poll(cheap);
        std::thread::sleep(Duration::from_millis(500));
        let started = Instant::now();
        collector.poll(cheap);
        println!("poll without watched extras took {:?}", started.elapsed());
    }
}
