//! Linux metrics read straight from sysfs/procfs (the same data `lm-sensors`
//! shows). Kept to `std` so it is also compiled and tested on other hosts.

#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use super::{fill, plausible_temp, Drive, Snapshot};

pub struct LinuxSource {
    root: PathBuf,
    previous_energy: Option<(u64, Instant)>,
    /// device -> (sectors read, sectors written, ms doing I/O)
    previous_disks: HashMap<String, (u64, u64, u64)>,
    previous_at: Option<Instant>,
}

fn text(path: &Path) -> Option<String> {
    Some(fs::read_to_string(path).ok()?.trim().to_string())
}

fn int(path: &Path) -> Option<u64> {
    text(path)?.parse().ok()
}

/// hwmon temperatures are in millidegrees.
fn millis(path: &Path) -> Option<f32> {
    plausible_temp(text(path)?.parse::<f32>().ok()? / 1000.0)
}

fn entries(path: &Path) -> Vec<PathBuf> {
    let mut list: Vec<PathBuf> = fs::read_dir(path)
        .map(|dir| dir.flatten().map(|e| e.path()).collect())
        .unwrap_or_default();
    list.sort();
    list
}

impl LinuxSource {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            previous_energy: None,
            previous_disks: HashMap::new(),
            previous_at: None,
        }
    }

    pub fn poll(&mut self, snap: &mut Snapshot) {
        self.cpu_temps(snap);
        self.cpu_power(snap);
        self.amd_gpu(snap);
        self.disks(snap);
    }

    fn cpu_temps(&self, snap: &mut Snapshot) {
        for hwmon in entries(&self.root.join("sys/class/hwmon")) {
            let name = text(&hwmon.join("name")).unwrap_or_default();
            if !matches!(name.as_str(), "coretemp" | "k10temp" | "zenpower") {
                continue;
            }
            let mut cores = Vec::new();
            for index in 1..=128 {
                let Some(temp) = millis(&hwmon.join(format!("temp{index}_input"))) else {
                    continue;
                };
                let label = text(&hwmon.join(format!("temp{index}_label"))).unwrap_or_default();
                if label.starts_with("Package") || label == "Tctl" || label == "Tdie" {
                    fill(&mut snap.cpu.temp_c, Some(temp));
                } else if let Some(core) = label.strip_prefix("Core ") {
                    if let Ok(core) = core.parse::<u32>() {
                        cores.push((core, temp));
                    }
                }
            }
            cores.sort_by_key(|(core, _)| *core);
            if snap.cpu.core_temps_c.is_empty() {
                snap.cpu.core_temps_c = cores.into_iter().map(|(_, t)| t).collect();
            }
        }
    }

    /// RAPL energy counter; readable by root only on many distributions.
    fn cpu_power(&mut self, snap: &mut Snapshot) {
        let path = self.root.join("sys/class/powercap/intel-rapl:0/energy_uj");
        let Some(energy) = int(&path) else { return };
        let now = Instant::now();
        if let Some((previous, at)) = self.previous_energy.replace((energy, now)) {
            let seconds = now.duration_since(at).as_secs_f64();
            if energy >= previous && seconds > 0.0 {
                let watts = (energy - previous) as f64 / 1e6 / seconds;
                fill(&mut snap.cpu.power_w, Some(watts as f32));
            }
        }
    }

    fn amd_gpu(&self, snap: &mut Snapshot) {
        // Prefer the card with the most VRAM (discrete over integrated).
        let device = entries(&self.root.join("sys/class/drm"))
            .into_iter()
            .map(|card| card.join("device"))
            .filter(|d| d.join("gpu_busy_percent").exists())
            .max_by_key(|d| int(&d.join("mem_info_vram_total")).unwrap_or(0));
        let Some(device) = device else { return };
        let gpu = &mut snap.gpu;
        if gpu.name.is_empty() {
            gpu.name = text(&device.join("product_name")).unwrap_or_else(|| "AMD GPU".into());
        }
        let gib = |bytes: u64| (bytes as f64 / super::GIB) as f32;
        fill(
            &mut gpu.load_pct,
            int(&device.join("gpu_busy_percent")).map(|v| v as f32),
        );
        fill(
            &mut gpu.vram_used_gb,
            int(&device.join("mem_info_vram_used")).map(gib),
        );
        fill(
            &mut gpu.vram_total_gb,
            int(&device.join("mem_info_vram_total")).map(gib),
        );
        for hwmon in entries(&device.join("hwmon")) {
            fill(&mut gpu.temp_c, millis(&hwmon.join("temp1_input")));
            fill(&mut gpu.hotspot_c, millis(&hwmon.join("temp2_input")));
            fill(
                &mut gpu.fan_rpm,
                int(&hwmon.join("fan1_input")).map(|v| v as f32),
            );
            fill(
                &mut gpu.power_w,
                int(&hwmon.join("power1_average")).map(|uw| uw as f32 / 1e6),
            );
        }
    }

    fn disks(&mut self, snap: &mut Snapshot) {
        let now = Instant::now();
        let seconds = self
            .previous_at
            .replace(now)
            .map(|at| now.duration_since(at).as_secs_f64())
            .filter(|s| *s > 0.0);
        let (mut read, mut write) = (0u64, 0u64);

        for block in entries(&self.root.join("sys/block")) {
            let Some(name) = block.file_name().map(|n| n.to_string_lossy().into_owned()) else {
                continue;
            };
            if !(name.starts_with("nvme") || name.starts_with("sd")) {
                continue;
            }
            let stats: Vec<u64> = text(&block.join("stat"))
                .unwrap_or_default()
                .split_whitespace()
                .filter_map(|v| v.parse().ok())
                .collect();
            if stats.len() < 10 {
                continue;
            }
            let current = (stats[2], stats[6], stats[9]);
            let mut active = None;
            if let (Some(previous), Some(seconds)) =
                (self.previous_disks.insert(name.clone(), current), seconds)
            {
                read += current.0.saturating_sub(previous.0) * 512;
                write += current.1.saturating_sub(previous.1) * 512;
                let busy = current.2.saturating_sub(previous.2) as f64 / (seconds * 10.0);
                active = Some(busy.min(100.0) as f32);
            }

            // NVMe exposes hwmon below the controller; SATA needs `drivetemp`.
            let device = block.join("device");
            let temp = entries(&device)
                .into_iter()
                .chain(entries(&device.join("hwmon")))
                .find_map(|dir| millis(&dir.join("temp1_input")));
            let size = int(&block.join("size")).map(|s| (s as f64 * 512.0 / super::GIB) as f32);

            snap.storage.drives.push(Drive {
                id: name.clone(),
                name: text(&device.join("model")).unwrap_or(name),
                temp_c: temp,
                total_gb: size,
                used_gb: None,
                active_pct: active,
            });
        }

        if let Some(seconds) = seconds {
            fill(&mut snap.storage.read_bps, Some(read as f64 / seconds));
            fill(&mut snap.storage.write_bps, Some(write as f64 / seconds));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_k10temp_from_a_fake_sysfs() {
        let root = std::env::temp_dir().join(format!("thermion-sysfs-{}", std::process::id()));
        let hwmon = root.join("sys/class/hwmon/hwmon0");
        fs::create_dir_all(&hwmon).unwrap();
        fs::write(hwmon.join("name"), "k10temp\n").unwrap();
        fs::write(hwmon.join("temp1_label"), "Tctl\n").unwrap();
        fs::write(hwmon.join("temp1_input"), "48250\n").unwrap();

        let mut snap = Snapshot::default();
        LinuxSource::new(&root).poll(&mut snap);
        fs::remove_dir_all(&root).unwrap();

        assert_eq!(snap.cpu.temp_c, Some(48.25));
        assert_eq!(snap.gpu.temp_c, None);
    }
}
