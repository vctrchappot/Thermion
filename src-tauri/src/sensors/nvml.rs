//! NVIDIA GPUs through NVML, which is loaded at runtime from the driver.

use nvml_wrapper::enum_wrappers::device::TemperatureSensor;
use nvml_wrapper::Nvml;

use super::{fill, plausible_temp, Gpu};

pub struct NvmlSource {
    nvml: Nvml,
}

impl NvmlSource {
    pub fn new() -> Option<Self> {
        let nvml = Nvml::init().ok()?;
        (nvml.device_count().ok()? > 0).then_some(Self { nvml })
    }

    pub fn poll(&self, gpu: &mut Gpu) -> bool {
        let Ok(device) = self.nvml.device_by_index(0) else {
            return false;
        };
        if let Ok(name) = device.name() {
            gpu.name = name;
        }
        let temp = device.temperature(TemperatureSensor::Gpu).ok();
        fill(&mut gpu.temp_c, temp.and_then(|t| plausible_temp(t as f32)));
        fill(
            &mut gpu.load_pct,
            device.utilization_rates().ok().map(|u| u.gpu as f32),
        );
        if let Ok(memory) = device.memory_info() {
            let gib = |bytes: u64| (bytes as f64 / super::GIB) as f32;
            fill(&mut gpu.vram_used_gb, Some(gib(memory.used)));
            fill(&mut gpu.vram_total_gb, Some(gib(memory.total)));
        }
        fill(
            &mut gpu.power_w,
            device.power_usage().ok().map(|mw| mw as f32 / 1000.0),
        );
        // NVML only reports fan duty as a percentage on most drivers; RPM may be
        // supplied by LibreHardwareMonitor instead. The hotspot sensor is likewise
        // not part of the public NVML API.
        true
    }
}
