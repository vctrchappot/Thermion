//! Windows performance counters. The "English" counter API is used so that paths
//! work on every display language.

use std::collections::HashMap;

use windows_sys::Win32::System::Performance::{
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW,
    PdhGetFormattedCounterValue, PdhOpenQueryW, PDH_CSTATUS_NEW_DATA, PDH_CSTATUS_VALID_DATA,
    PDH_FMT_COUNTERVALUE, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY,
    PDH_MORE_DATA,
};

use super::{fill, Snapshot};

/// Not exported by `windows-sys`; lets "% Processor Performance" exceed 100.
const PDH_FMT_NOCAP100: u32 = 0x8000;

pub struct PdhSource {
    query: PDH_HQUERY,
    cpu_performance: Option<PDH_HCOUNTER>,
    disk_read: Option<PDH_HCOUNTER>,
    disk_write: Option<PDH_HCOUNTER>,
    disk_idle: Option<PDH_HCOUNTER>,
    energy: Option<PDH_HCOUNTER>,
    gpu_engine: Option<PDH_HCOUNTER>,
    gpu_memory: Option<PDH_HCOUNTER>,
}

// The query handle is only used from the polling thread.
unsafe impl Send for PdhSource {}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

fn valid(status: u32) -> bool {
    status == PDH_CSTATUS_VALID_DATA || status == PDH_CSTATUS_NEW_DATA
}

impl PdhSource {
    pub fn new(generic_gpu: bool) -> Option<Self> {
        let mut query: PDH_HQUERY = std::ptr::null_mut();
        // SAFETY: valid out-pointer; a null data source means live data.
        if unsafe { PdhOpenQueryW(std::ptr::null(), 0, &mut query) } != 0 {
            return None;
        }
        let add = |path: &str| {
            let path = wide(path);
            let mut counter: PDH_HCOUNTER = std::ptr::null_mut();
            // SAFETY: `path` is NUL terminated and outlives the call.
            let status = unsafe { PdhAddEnglishCounterW(query, path.as_ptr(), 0, &mut counter) };
            (status == 0).then_some(counter)
        };
        let source = Self {
            query,
            cpu_performance: add(r"\Processor Information(_Total)\% Processor Performance"),
            disk_read: add(r"\PhysicalDisk(*)\Disk Read Bytes/sec"),
            disk_write: add(r"\PhysicalDisk(*)\Disk Write Bytes/sec"),
            disk_idle: add(r"\PhysicalDisk(*)\% Idle Time"),
            energy: add(r"\Energy Meter(*)\Power"),
            gpu_engine: generic_gpu
                .then(|| add(r"\GPU Engine(*)\Utilization Percentage"))
                .flatten(),
            gpu_memory: generic_gpu
                .then(|| add(r"\GPU Adapter Memory(*)\Dedicated Usage"))
                .flatten(),
        };
        // Rate counters need a first sample.
        // SAFETY: query is open.
        unsafe { PdhCollectQueryData(query) };
        Some(source)
    }

    fn value(&self, counter: Option<PDH_HCOUNTER>) -> Option<f64> {
        let counter = counter?;
        // SAFETY: counter belongs to this query; `value` is a valid out-pointer.
        unsafe {
            let mut value: PDH_FMT_COUNTERVALUE = std::mem::zeroed();
            let status = PdhGetFormattedCounterValue(
                counter,
                PDH_FMT_DOUBLE | PDH_FMT_NOCAP100,
                std::ptr::null_mut(),
                &mut value,
            );
            (status == 0 && valid(value.CStatus)).then_some(value.Anonymous.doubleValue)
        }
    }

    /// All instances of a wildcard counter.
    fn values(&self, counter: Option<PDH_HCOUNTER>) -> Vec<(String, f64)> {
        let Some(counter) = counter else {
            return Vec::new();
        };
        // SAFETY: standard two-call size negotiation. The buffer is u64-aligned and
        // at least as large as PDH asked for; names point into that same buffer.
        unsafe {
            let (mut size, mut count) = (0u32, 0u32);
            let status = PdhGetFormattedCounterArrayW(
                counter,
                PDH_FMT_DOUBLE,
                &mut size,
                &mut count,
                std::ptr::null_mut(),
            );
            if status != PDH_MORE_DATA || size == 0 {
                return Vec::new();
            }
            let mut buffer = vec![0u64; (size as usize).div_ceil(8)];
            let items = buffer.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            if PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut size, &mut count, items)
                != 0
            {
                return Vec::new();
            }
            std::slice::from_raw_parts(items, count as usize)
                .iter()
                .filter(|item| valid(item.FmtValue.CStatus))
                .map(|item| {
                    let mut len = 0;
                    while *item.szName.add(len) != 0 {
                        len += 1;
                    }
                    let name =
                        String::from_utf16_lossy(std::slice::from_raw_parts(item.szName, len));
                    (name, item.FmtValue.Anonymous.doubleValue)
                })
                .collect()
        }
    }

    /// `base_mhz` is the nominal clock; the counter reports the percentage of it
    /// the processor is currently running at (above 100 when boosting).
    pub fn poll(&mut self, base_mhz: Option<u64>, snap: &mut Snapshot) {
        // SAFETY: query is open.
        if unsafe { PdhCollectQueryData(self.query) } != 0 {
            return;
        }

        if let (Some(base), Some(pct)) = (base_mhz, self.value(self.cpu_performance)) {
            if base > 0 && pct > 0.0 {
                fill(
                    &mut snap.cpu.clock_ghz,
                    Some((base as f64 * pct / 100_000.0) as f32),
                );
            }
        }

        // Present on machines exposing RAPL through the Windows energy meter (mW).
        let package = self
            .values(self.energy)
            .into_iter()
            .filter(|(name, _)| name.to_ascii_uppercase().ends_with("_PKG"))
            .map(|(_, milliwatts)| milliwatts / 1000.0)
            .sum::<f64>();
        if package > 0.0 {
            fill(&mut snap.cpu.power_w, Some(package as f32));
        }

        let total = |values: &[(String, f64)]| {
            values
                .iter()
                .find(|(name, _)| name == "_Total")
                .map(|(_, v)| *v)
        };
        let read = self.values(self.disk_read);
        let write = self.values(self.disk_write);
        fill(&mut snap.storage.read_bps, total(&read));
        fill(&mut snap.storage.write_bps, total(&write));

        // Instances are named "<disk number> <volumes>", e.g. "0 C:".
        for (name, idle) in self.values(self.disk_idle) {
            let Some(number) = name.split(' ').next().and_then(|n| n.parse::<u32>().ok()) else {
                continue;
            };
            let id = super::nvme::drive_id(number);
            let active = (100.0 - idle).clamp(0.0, 100.0) as f32;
            match snap.storage.drives.iter_mut().find(|d| d.id == id) {
                Some(drive) => drive.active_pct = Some(active),
                None => snap.storage.drives.push(super::Drive {
                    id,
                    name: name.clone(),
                    active_pct: Some(active),
                    ..Default::default()
                }),
            }
        }

        self.poll_generic_gpu(snap);
    }

    /// Vendor-neutral load and VRAM usage, as shown by Task Manager.
    fn poll_generic_gpu(&self, snap: &mut Snapshot) {
        // Instances: pid_<n>_luid_<hi>_<lo>_phys_<n>_eng_<n>_engtype_<type>.
        let mut engines: HashMap<String, f64> = HashMap::new();
        for (name, value) in self.values(self.gpu_engine) {
            if let Some(start) = name.find("luid_") {
                *engines.entry(name[start..].to_string()).or_default() += value;
            }
        }
        if !engines.is_empty() {
            let busiest = engines.values().copied().fold(0.0, f64::max);
            fill(&mut snap.gpu.load_pct, Some(busiest.min(100.0) as f32));
        }
        let used = self
            .values(self.gpu_memory)
            .into_iter()
            .map(|(_, bytes)| bytes)
            .fold(0.0, f64::max);
        if used > 0.0 {
            fill(&mut snap.gpu.vram_used_gb, Some((used / super::GIB) as f32));
        }
    }
}

impl Drop for PdhSource {
    fn drop(&mut self) {
        // SAFETY: query was opened by us and is closed exactly once.
        unsafe { PdhCloseQuery(self.query) };
    }
}
