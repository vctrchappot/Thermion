//! AMD GPUs through the Display Library (`atiadlxx.dll`, installed by the driver).
//! No elevation required. Layouts follow AMD's `adl_structures.h` / `adl_defines.h`.

use std::alloc::{alloc, Layout};
use std::ffi::{c_char, c_int, c_void};

use libloading::os::windows::{Library, LOAD_LIBRARY_SEARCH_SYSTEM32};

use super::{fill, plausible_temp, Gpu};

const ADL_OK: c_int = 0;
const MAX_PATH: usize = 256;
const MAX_SENSORS: usize = 256;

// ADL_PMLOG_SENSORS
const CLK_GFXCLK: usize = 1;
const CLK_MEMCLK: usize = 2;
const TEMPERATURE_EDGE: usize = 8;
const TEMPERATURE_MEM: usize = 9;
const FAN_RPM: usize = 14;
const FAN_PERCENTAGE: usize = 15;
const INFO_ACTIVITY_GFX: usize = 19;
const ASIC_POWER: usize = 23;
const TEMPERATURE_HOTSPOT: usize = 27;
const TEMPERATURE_GFX: usize = 28;
const GFX_POWER: usize = 30;
/// Only integrated GPUs (APUs) report this sensor.
const CPU_POWER: usize = 33;
/// Share of time throttled by GPU, memory and regulator temperature.
const THERMAL_THROTTLE: [usize; 3] = [52, 53, 54];
const BOARD_POWER: usize = 73;

type Context = *mut c_void;
type MallocCallback = unsafe extern "system" fn(c_int) -> *mut c_void;

#[repr(C)]
#[derive(Clone, Copy)]
struct AdapterInfo {
    size: c_int,
    adapter_index: c_int,
    udid: [c_char; MAX_PATH],
    bus_number: c_int,
    device_number: c_int,
    function_number: c_int,
    vendor_id: c_int,
    adapter_name: [c_char; MAX_PATH],
    display_name: [c_char; MAX_PATH],
    present: c_int,
    exist: c_int,
    driver_path: [c_char; MAX_PATH],
    driver_path_ext: [c_char; MAX_PATH],
    pnp_string: [c_char; MAX_PATH],
    os_display_index: c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct SensorData {
    supported: c_int,
    value: c_int,
}

#[repr(C)]
struct PmLogDataOutput {
    size: c_int,
    sensors: [SensorData; MAX_SENSORS],
}

#[repr(C)]
struct MemoryInfoX4 {
    memory_size: i64,
    memory_type: [c_char; MAX_PATH],
    rest: [i64; 7],
}

type ControlCreate = unsafe extern "system" fn(MallocCallback, c_int, *mut Context) -> c_int;
type ControlDestroy = unsafe extern "system" fn(Context) -> c_int;
type NumberOfAdapters = unsafe extern "system" fn(Context, *mut c_int) -> c_int;
type GetAdapterInfo = unsafe extern "system" fn(Context, *mut AdapterInfo, c_int) -> c_int;
type QueryPmLog = unsafe extern "system" fn(Context, c_int, *mut PmLogDataOutput) -> c_int;
type GetMemoryInfo = unsafe extern "system" fn(Context, c_int, *mut MemoryInfoX4) -> c_int;
type GetVramUsage = unsafe extern "system" fn(Context, c_int, *mut c_int) -> c_int;

/// ADL allocates some out-parameters through this; we call none that do, but the
/// pointer must be valid.
unsafe extern "system" fn adl_malloc(size: c_int) -> *mut c_void {
    match Layout::from_size_align(size.max(1) as usize, 16) {
        Ok(layout) => alloc(layout).cast(),
        Err(_) => std::ptr::null_mut(),
    }
}

pub struct AdlSource {
    context: Context,
    adapter: c_int,
    name: String,
    vram_total_gb: Option<f32>,
    destroy: ControlDestroy,
    query: QueryPmLog,
    vram_usage: Option<GetVramUsage>,
    // Keeps the function pointers above valid.
    _library: Library,
}

// The context is only ever used from the polling thread that owns the collector.
unsafe impl Send for AdlSource {}

impl AdlSource {
    pub fn new() -> Option<Self> {
        // SAFETY: signatures match the ADL SDK; the DLL is only loaded from System32.
        unsafe {
            let library =
                Library::load_with_flags("atiadlxx.dll", LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            let create: ControlCreate = *library.get(b"ADL2_Main_Control_Create\0").ok()?;
            let destroy: ControlDestroy = *library.get(b"ADL2_Main_Control_Destroy\0").ok()?;
            let count: NumberOfAdapters =
                *library.get(b"ADL2_Adapter_NumberOfAdapters_Get\0").ok()?;
            let info: GetAdapterInfo = *library.get(b"ADL2_Adapter_AdapterInfo_Get\0").ok()?;
            let query: QueryPmLog = *library.get(b"ADL2_New_QueryPMLogData_Get\0").ok()?;
            let memory: Option<GetMemoryInfo> = library
                .get(b"ADL2_Adapter_MemoryInfoX4_Get\0")
                .ok()
                .map(|s| *s);
            let vram_usage: Option<GetVramUsage> = library
                .get(b"ADL2_Adapter_DedicatedVRAMUsage_Get\0")
                .ok()
                .map(|s| *s);

            let mut context: Context = std::ptr::null_mut();
            if create(adl_malloc, 1, &mut context) != ADL_OK {
                return None;
            }

            let mut adapters = 0;
            if count(context, &mut adapters) != ADL_OK || !(1..=256).contains(&adapters) {
                destroy(context);
                return None;
            }
            let mut infos: Vec<AdapterInfo> = vec![std::mem::zeroed(); adapters as usize];
            let bytes = (std::mem::size_of::<AdapterInfo>() * infos.len()) as c_int;
            if info(context, infos.as_mut_ptr(), bytes) != ADL_OK {
                destroy(context);
                return None;
            }

            // One physical GPU shows up once per output. Take the one with the most
            // VRAM so a discrete card wins over an integrated one.
            let mut best: Option<(c_int, String, i64)> = None;
            for adapter in &infos {
                let mut data: PmLogDataOutput = std::mem::zeroed();
                data.size = std::mem::size_of::<PmLogDataOutput>() as c_int;
                if query(context, adapter.adapter_index, &mut data) != ADL_OK {
                    continue;
                }
                let mut size = 0;
                if let Some(memory) = memory {
                    let mut mem: MemoryInfoX4 = std::mem::zeroed();
                    if memory(context, adapter.adapter_index, &mut mem) == ADL_OK {
                        size = mem.memory_size;
                    }
                }
                if best.as_ref().is_none_or(|(_, _, s)| size > *s) {
                    let name: Vec<u8> = adapter
                        .adapter_name
                        .iter()
                        .take_while(|&&c| c != 0)
                        .map(|&c| c as u8)
                        .collect();
                    best = Some((
                        adapter.adapter_index,
                        String::from_utf8_lossy(&name).trim().to_string(),
                        size,
                    ));
                }
            }

            let Some((adapter, name, size)) = best else {
                destroy(context);
                return None;
            };
            Some(Self {
                context,
                adapter,
                name,
                vram_total_gb: (size > 0).then(|| (size as f64 / super::GIB) as f32),
                destroy,
                query,
                vram_usage,
                _library: library,
            })
        }
    }

    pub fn poll(&self, gpu: &mut Gpu) -> bool {
        // SAFETY: context and adapter index were validated in `new`.
        let (data, status) = unsafe {
            let mut data: PmLogDataOutput = std::mem::zeroed();
            data.size = std::mem::size_of::<PmLogDataOutput>() as c_int;
            let status = (self.query)(self.context, self.adapter, &mut data);
            (data, status)
        };
        if status != ADL_OK {
            return false;
        }
        let read = |id: usize| {
            let sensor = data.sensors[id];
            (sensor.supported != 0).then_some(sensor.value as f32)
        };

        gpu.name = self.name.clone();
        let temp = read(TEMPERATURE_EDGE)
            .and_then(plausible_temp)
            .or_else(|| read(TEMPERATURE_GFX).and_then(plausible_temp));
        fill(&mut gpu.temp_c, temp);
        fill(
            &mut gpu.hotspot_c,
            read(TEMPERATURE_HOTSPOT).and_then(plausible_temp),
        );
        fill(&mut gpu.load_pct, read(INFO_ACTIVITY_GFX));
        // 0 RPM is a valid reading: the card stops its fans when idle.
        fill(&mut gpu.fan_rpm, read(FAN_RPM));
        fill(&mut gpu.fan_pct, read(FAN_PERCENTAGE));
        fill(
            &mut gpu.mem_temp_c,
            read(TEMPERATURE_MEM).and_then(plausible_temp),
        );
        fill(&mut gpu.core_clock_mhz, read(CLK_GFXCLK));
        fill(&mut gpu.mem_clock_mhz, read(CLK_MEMCLK));
        let throttle: Vec<f32> = THERMAL_THROTTLE.iter().filter_map(|&id| read(id)).collect();
        if !throttle.is_empty() {
            gpu.throttle_detection = Some("driver thermal throttle counters");
            gpu.is_throttling = throttle.iter().any(|&pct| pct > 0.0);
        }
        // On an APU the board and ASIC figures cover the whole chip, CPU cores
        // included, so take the graphics share there.
        let power = if read(CPU_POWER).is_some() {
            read(GFX_POWER)
        } else {
            read(BOARD_POWER).or_else(|| read(ASIC_POWER))
        };
        fill(&mut gpu.power_w, power);
        fill(&mut gpu.vram_total_gb, self.vram_total_gb);

        if let Some(usage) = self.vram_usage {
            let mut megabytes = 0;
            // SAFETY: out-parameter is a valid int.
            if unsafe { usage(self.context, self.adapter, &mut megabytes) } == ADL_OK {
                fill(&mut gpu.vram_used_gb, Some(megabytes as f32 / 1024.0));
            }
        }
        true
    }
}

impl Drop for AdlSource {
    fn drop(&mut self) {
        // SAFETY: context was created by ADL2_Main_Control_Create.
        unsafe { (self.destroy)(self.context) };
    }
}
