//! Windows performance counters. The "English" counter API is used so that paths
//! work on every display language.

use std::collections::HashMap;

use windows_sys::Win32::System::Performance::{
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW,
    PdhGetFormattedCounterValue, PdhOpenQueryW, PDH_CSTATUS_NEW_DATA, PDH_CSTATUS_VALID_DATA,
    PDH_FMT_COUNTERVALUE, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY,
    PDH_MORE_DATA,
};

use super::{fill, Drive, Snapshot};

/// Not exported by `windows-sys`; lets "% Processor Performance" exceed 100.
const PDH_FMT_NOCAP100: u32 = 0x8000;
/// A performance limit only counts as thermal above this temperature.
const THROTTLE_TEMP_C: f32 = 85.0;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

fn valid(status: u32) -> bool {
    status == PDH_CSTATUS_VALID_DATA || status == PDH_CSTATUS_NEW_DATA
}

/// An open PDH query.
struct Query(PDH_HQUERY);

// The handle is only used from the polling thread.
unsafe impl Send for Query {}

impl Query {
    fn open() -> Option<Self> {
        let mut query: PDH_HQUERY = std::ptr::null_mut();
        // SAFETY: valid out-pointer; a null data source means live data.
        let status = unsafe { PdhOpenQueryW(std::ptr::null(), 0, &mut query) };
        (status == 0).then_some(Self(query))
    }

    fn add(&self, path: &str) -> Option<PDH_HCOUNTER> {
        let path = wide(path);
        let mut counter: PDH_HCOUNTER = std::ptr::null_mut();
        // SAFETY: `path` is NUL terminated and outlives the call.
        let status = unsafe { PdhAddEnglishCounterW(self.0, path.as_ptr(), 0, &mut counter) };
        (status == 0).then_some(counter)
    }

    fn collect(&self) -> bool {
        // SAFETY: query is open.
        unsafe { PdhCollectQueryData(self.0) == 0 }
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
        let format = PDH_FMT_DOUBLE | PDH_FMT_NOCAP100;
        // SAFETY: standard two-call size negotiation. The buffer is u64-aligned and
        // at least as large as PDH asked for; names point into that same buffer.
        unsafe {
            let (mut size, mut count) = (0u32, 0u32);
            let status = PdhGetFormattedCounterArrayW(
                counter,
                format,
                &mut size,
                &mut count,
                std::ptr::null_mut(),
            );
            if status != PDH_MORE_DATA || size == 0 {
                return Vec::new();
            }
            let mut buffer = vec![0u64; (size as usize).div_ceil(8)];
            let items = buffer.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            if PdhGetFormattedCounterArrayW(counter, format, &mut size, &mut count, items) != 0 {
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
}

impl Drop for Query {
    fn drop(&mut self) {
        // SAFETY: opened by us, closed exactly once.
        unsafe { PdhCloseQuery(self.0) };
    }
}

/// GPU engine counters have one instance per process and engine, so this query
/// only exists while something displays its results.
struct Engines {
    query: Query,
    utilization: Option<PDH_HCOUNTER>,
}

pub struct PdhSource {
    query: Query,
    generic_gpu: bool,
    engines: Option<Engines>,
    cpu_performance: Option<PDH_HCOUNTER>,
    cpu_limit: Option<PDH_HCOUNTER>,
    cpu_limit_flags: Option<PDH_HCOUNTER>,
    disk_read: Option<PDH_HCOUNTER>,
    disk_write: Option<PDH_HCOUNTER>,
    disk_idle: Option<PDH_HCOUNTER>,
    energy: Option<PDH_HCOUNTER>,
    gpu_memory: Option<PDH_HCOUNTER>,
    /// Standby and modified lists: what Task Manager calls "Cached".
    cache: Vec<PDH_HCOUNTER>,
}

/// Parses `"0,5"` (group, processor) instance names; totals are skipped.
fn processor_index(name: &str) -> Option<usize> {
    let (group, number) = name.split_once(',')?;
    Some(group.parse::<usize>().ok()? * 64 + number.parse::<usize>().ok()?)
}

impl PdhSource {
    pub fn new(generic_gpu: bool) -> Option<Self> {
        let query = Query::open()?;
        let add = |path: &str| query.add(path);
        let cpu_performance = add(r"\Processor Information(*)\% Processor Performance");
        let cpu_limit = add(r"\Processor Information(_Total)\% Performance Limit");
        let cpu_limit_flags = add(r"\Processor Information(_Total)\Performance Limit Flags");
        let disk_read = add(r"\PhysicalDisk(*)\Disk Read Bytes/sec");
        let disk_write = add(r"\PhysicalDisk(*)\Disk Write Bytes/sec");
        let disk_idle = add(r"\PhysicalDisk(*)\% Idle Time");
        let energy = add(r"\Energy Meter(*)\Power");
        let gpu_memory = generic_gpu
            .then(|| add(r"\GPU Adapter Memory(*)\Dedicated Usage"))
            .flatten();
        let cache = [
            r"\Memory\Standby Cache Core Bytes",
            r"\Memory\Standby Cache Normal Priority Bytes",
            r"\Memory\Standby Cache Reserve Bytes",
            r"\Memory\Modified Page List Bytes",
        ]
        .iter()
        .filter_map(|path| add(path))
        .collect();
        // Rate counters need a first sample.
        query.collect();
        Some(Self {
            query,
            generic_gpu,
            engines: None,
            cpu_performance,
            cpu_limit,
            cpu_limit_flags,
            disk_read,
            disk_write,
            disk_idle,
            energy,
            gpu_memory,
            cache,
        })
    }

    /// `base_mhz` is the nominal clock; the counters report the percentage of it
    /// each processor is running at (above 100 when boosting).
    pub fn poll(&mut self, base_mhz: Option<u64>, watch_video: bool, snap: &mut Snapshot) {
        if !self.query.collect() {
            return;
        }
        self.cpu(base_mhz, snap);
        self.disks(snap);

        let cached: f64 = self
            .cache
            .iter()
            .filter_map(|&c| self.query.value(Some(c)))
            .sum();
        if cached > 0.0 {
            fill(
                &mut snap.memory.cached_gb,
                Some((cached / super::GIB) as f32),
            );
        }
        self.gpu(watch_video, snap);
    }

    fn cpu(&self, base_mhz: Option<u64>, snap: &mut Snapshot) {
        if let Some(base) = base_mhz.filter(|&b| b > 0) {
            let mut threads = Vec::new();
            for (name, pct) in self.query.values(self.cpu_performance) {
                let mhz = (base as f64 * pct / 100.0) as f32;
                if name == "_Total" && pct > 0.0 {
                    fill(&mut snap.cpu.clock_ghz, Some(mhz / 1000.0));
                } else if let Some(index) = processor_index(&name) {
                    threads.push((index, mhz));
                }
            }
            threads.sort_by_key(|(index, _)| *index);
            if snap.cpu.core_clocks_mhz.is_empty() {
                snap.cpu.core_clocks_mhz = threads.into_iter().map(|(_, mhz)| mhz).collect();
            }
        }

        // Present on machines exposing RAPL through the Windows energy meter (mW).
        let package = self
            .query
            .values(self.energy)
            .into_iter()
            .filter(|(name, _)| name.to_ascii_uppercase().ends_with("_PKG"))
            .map(|(_, milliwatts)| milliwatts / 1000.0)
            .sum::<f64>();
        if package > 0.0 {
            fill(&mut snap.cpu.power_w, Some(package as f32));
        }

        if let Some(limit) = self.query.value(self.cpu_limit) {
            snap.cpu.performance_limit_pct = Some(limit as f32);
            // The OS does not say why it limits the CPU (power plans do it too),
            // so thermal throttling is only reported alongside a real, high
            // temperature. Without one it stays undetectable.
            if let (Some(temp), Some(flags)) =
                (snap.real_cpu_temp(), self.query.value(self.cpu_limit_flags))
            {
                snap.cpu.throttle_detection = Some("OS performance limit at high temperature");
                snap.cpu.is_throttling = flags > 0.0 && limit < 100.0 && temp >= THROTTLE_TEMP_C;
            }
        }
    }

    fn disks(&self, snap: &mut Snapshot) {
        let read = self.query.values(self.disk_read);
        let write = self.query.values(self.disk_write);
        let of = |values: &[(String, f64)], name: &str| {
            values.iter().find(|(n, _)| n == name).map(|(_, v)| *v)
        };
        fill(&mut snap.storage.read_bps, of(&read, "_Total"));
        fill(&mut snap.storage.write_bps, of(&write, "_Total"));

        // Instances are named "<disk number> <volumes>", e.g. "0 C:".
        for (name, idle) in self.query.values(self.disk_idle) {
            let Some(number) = name.split(' ').next().and_then(|n| n.parse::<u32>().ok()) else {
                continue;
            };
            let id = super::nvme::drive_id(number);
            let index = match snap.storage.drives.iter().position(|d| d.id == id) {
                Some(index) => index,
                None => {
                    snap.storage.drives.push(Drive {
                        id,
                        name: name.clone(),
                        ..Default::default()
                    });
                    snap.storage.drives.len() - 1
                }
            };
            let drive = &mut snap.storage.drives[index];
            drive.active_pct = Some((100.0 - idle).clamp(0.0, 100.0) as f32);
            drive.read_bps = of(&read, &name);
            drive.write_bps = of(&write, &name);
        }
    }

    /// Vendor-neutral GPU engine and memory figures, as shown by Task Manager.
    fn gpu(&mut self, watch_video: bool, snap: &mut Snapshot) {
        if self.gpu_memory.is_some() {
            let used = self
                .query
                .values(self.gpu_memory)
                .into_iter()
                .map(|(_, bytes)| bytes)
                .fold(0.0, f64::max);
            if used > 0.0 {
                fill(&mut snap.gpu.vram_used_gb, Some((used / super::GIB) as f32));
            }
        }

        if !(self.generic_gpu || watch_video) {
            self.engines = None;
            return;
        }
        let first = self.engines.is_none();
        if first {
            self.engines = Query::open().map(|query| Engines {
                utilization: query.add(r"\GPU Engine(*)\Utilization Percentage"),
                query,
            });
        }
        let Some(engines) = &self.engines else { return };
        if !engines.query.collect() || first {
            return;
        }

        // Instances: pid_<n>_luid_<hi>_<lo>_phys_<n>_eng_<n>_engtype_<type>.
        // Sum over processes per physical engine, then take the busiest one.
        let mut sums: HashMap<String, f64> = HashMap::new();
        for (name, value) in engines.query.values(engines.utilization) {
            if let Some(start) = name.find("luid_") {
                *sums.entry(name[start..].to_ascii_lowercase()).or_default() += value;
            }
        }
        let busiest = |matches: &dyn Fn(&str) -> bool| {
            sums.iter()
                .filter(|(name, _)| {
                    name.split_once("engtype_")
                        .is_some_and(|(_, kind)| matches(kind))
                })
                .map(|(_, v)| v.min(100.0) as f32)
                .reduce(f32::max)
        };
        if self.generic_gpu {
            fill(&mut snap.gpu.load_pct, busiest(&|_| true));
        }
        if watch_video {
            let encode = busiest(&|k| k.contains("encode"));
            let decode = busiest(&|k| k.contains("decode") && !k.contains("jpeg"));
            // AMD exposes one engine for both directions.
            let combined = busiest(&|k| k.contains("video codec"));
            fill(&mut snap.gpu.encoder_pct, encode);
            fill(&mut snap.gpu.decoder_pct, decode);
            fill(&mut snap.gpu.video_pct, combined);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::processor_index;

    #[test]
    fn reads_processor_instance_names() {
        assert_eq!(processor_index("0,5"), Some(5));
        assert_eq!(processor_index("1,2"), Some(66));
        assert_eq!(processor_index("_Total"), None);
        assert_eq!(processor_index("0,_Total"), None);
    }
}
