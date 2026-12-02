//! Drive models and temperatures through `IOCTL_STORAGE_QUERY_PROPERTY`.
//! The device is opened with no access rights, so no elevation is needed.

use std::time::{Duration, Instant};

use sysinfo::Disk;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows_sys::Win32::System::IO::DeviceIoControl;

use super::{plausible_temp, Drive, Snapshot};

const IOCTL_STORAGE_QUERY_PROPERTY: u32 = 0x002D_1400;
const DEVICE_PROPERTY: u32 = 0;
const DEVICE_TEMPERATURE_PROPERTY: u32 = 52;
const DEVICE_PROTOCOL_PROPERTY: u32 = 50;
const MAX_DRIVES: u32 = 16;
/// Temperatures change slowly and querying them touches the drive.
const TEMP_INTERVAL: Duration = Duration::from_secs(5);
const RESCAN_INTERVAL: Duration = Duration::from_secs(60);
/// Endurance moves over weeks.
const WEAR_INTERVAL: Duration = Duration::from_secs(60);

pub fn drive_id(number: u32) -> String {
    format!("disk{number}")
}

struct Device {
    handle: HANDLE,
    number: u32,
    model: String,
    temp_c: Option<f32>,
    wear_pct: Option<f32>,
}

impl Drop for Device {
    fn drop(&mut self) {
        // SAFETY: handle was returned by CreateFileW and is closed exactly once.
        unsafe { CloseHandle(self.handle) };
    }
}

pub struct NvmeSource {
    devices: Vec<Device>,
    scanned_at: Option<Instant>,
    read_at: Option<Instant>,
    wear_at: Option<Instant>,
}

// Handles are only used from the polling thread.
unsafe impl Send for NvmeSource {}

fn open(number: u32) -> Option<HANDLE> {
    let path: Vec<u16> = format!(r"\\.\PhysicalDrive{number}")
        .encode_utf16()
        .chain(Some(0))
        .collect();
    // SAFETY: path is NUL terminated; zero desired access only permits queries.
    let handle = unsafe {
        CreateFileW(
            path.as_ptr(),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            std::ptr::null(),
            OPEN_EXISTING,
            0,
            std::ptr::null_mut(),
        )
    };
    (handle != INVALID_HANDLE_VALUE).then_some(handle)
}

fn query(handle: HANDLE, property: u32) -> Option<Vec<u8>> {
    // STORAGE_PROPERTY_QUERY { PropertyId, QueryType = standard, AdditionalParameters }
    send(handle, &[property, 0, 0])
}

/// Reads the NVMe SMART / health log page. Some drives only report here.
fn query_health_log(handle: HANDLE) -> Option<Vec<u8>> {
    // STORAGE_PROPERTY_QUERY header followed by STORAGE_PROTOCOL_SPECIFIC_DATA:
    // protocol NVMe, data type log page, log id 2, sub value, data offset, length.
    let mut request = [0u32; 12];
    request[..8].copy_from_slice(&[DEVICE_PROTOCOL_PROPERTY, 0, 3, 2, 2, 0, 40, 512]);
    send(handle, &request)
}

fn send(handle: HANDLE, request: &[u32]) -> Option<Vec<u8>> {
    let mut response = vec![0u8; 1024];
    let mut returned = 0u32;
    // SAFETY: both buffers are valid for the lengths passed.
    let ok = unsafe {
        DeviceIoControl(
            handle,
            IOCTL_STORAGE_QUERY_PROPERTY,
            request.as_ptr().cast(),
            std::mem::size_of_val(request) as u32,
            response.as_mut_ptr().cast(),
            response.len() as u32,
            &mut returned,
            std::ptr::null_mut(),
        )
    };
    if ok == 0 {
        return None;
    }
    response.truncate(returned as usize);
    Some(response)
}

fn u16_at(data: &[u8], offset: usize) -> Option<u16> {
    Some(u16::from_le_bytes(
        data.get(offset..offset + 2)?.try_into().ok()?,
    ))
}

/// Parses `STORAGE_DEVICE_DESCRIPTOR`; returns the product id string.
fn model(data: &[u8]) -> Option<String> {
    let offset = u32::from_le_bytes(data.get(16..20)?.try_into().ok()?) as usize;
    let bytes: Vec<u8> = data
        .get(offset..)?
        .iter()
        .copied()
        .take_while(|&b| b != 0)
        .collect();
    let name = String::from_utf8_lossy(&bytes).trim().to_string();
    (offset > 0 && !name.is_empty()).then_some(name)
}

/// Parses `STORAGE_TEMPERATURE_DATA_DESCRIPTOR`; the first entry is the composite
/// temperature.
fn temperature(data: &[u8]) -> Option<f32> {
    if u16_at(data, 12)? == 0 {
        return None;
    }
    plausible_temp(u16_at(data, 26)? as i16 as f32)
}

/// The response is an 8 byte header, the 40 byte protocol block, then the log.
/// Bytes 1..3 of the log are the composite temperature in kelvin.
fn health_log_temperature(data: &[u8]) -> Option<f32> {
    let kelvin = u16_at(data, 48 + 1)?;
    plausible_temp(f32::from(kelvin) - 273.0)
}

/// Byte 5 of the log is the percentage of rated endurance used. The temperature
/// check guards against drives that answer with an empty page.
fn health_log_wear(data: &[u8]) -> Option<f32> {
    health_log_temperature(data)?;
    data.get(48 + 5).map(|&used| f32::from(used))
}

fn read_temperature(handle: HANDLE) -> Option<f32> {
    query(handle, DEVICE_TEMPERATURE_PROPERTY)
        .and_then(|d| temperature(&d))
        .or_else(|| query_health_log(handle).and_then(|d| health_log_temperature(&d)))
}

impl NvmeSource {
    pub fn new() -> Self {
        Self {
            devices: Vec::new(),
            scanned_at: None,
            read_at: None,
            wear_at: None,
        }
    }

    fn scan(&mut self) {
        self.devices = (0..MAX_DRIVES)
            .filter_map(|number| {
                let handle = open(number)?;
                let model = query(handle, DEVICE_PROPERTY)
                    .and_then(|d| model(&d))
                    .unwrap_or_else(|| format!("Disk {number}"));
                Some(Device {
                    handle,
                    number,
                    model,
                    temp_c: None,
                    wear_pct: None,
                })
            })
            .collect();
        self.read_at = None;
        self.wear_at = None;
        self.scanned_at = Some(Instant::now());
    }

    pub fn poll(&mut self, snap: &mut Snapshot, volumes: &[Disk]) {
        if self
            .scanned_at
            .is_none_or(|t| t.elapsed() >= RESCAN_INTERVAL)
        {
            self.scan();
        }
        if self.read_at.is_none_or(|t| t.elapsed() >= TEMP_INTERVAL) {
            for device in &mut self.devices {
                device.temp_c = read_temperature(device.handle);
            }
            self.read_at = Some(Instant::now());
        }
        if self.wear_at.is_none_or(|t| t.elapsed() >= WEAR_INTERVAL) {
            for device in &mut self.devices {
                device.wear_pct = query_health_log(device.handle).and_then(|d| health_log_wear(&d));
            }
            self.wear_at = Some(Instant::now());
        }

        for device in &self.devices {
            let id = drive_id(device.number);
            let index = match snap.storage.drives.iter().position(|d| d.id == id) {
                Some(index) => index,
                None => {
                    snap.storage.drives.push(Drive {
                        id,
                        ..Default::default()
                    });
                    snap.storage.drives.len() - 1
                }
            };
            let drive = &mut snap.storage.drives[index];

            // The performance counter instance name carries the mounted volumes,
            // e.g. "0 C: D:". Use it to add up capacity.
            let letters: Vec<&str> = drive.name.split(' ').skip(1).collect();
            let (mut total, mut free) = (0u64, 0u64);
            for volume in volumes.iter() {
                let mount = volume.mount_point().to_string_lossy();
                let mount = mount.trim_end_matches('\\');
                if letters.iter().any(|l| l.eq_ignore_ascii_case(mount)) {
                    total += volume.total_space();
                    free += volume.available_space();
                }
            }
            if total > 0 {
                drive.total_gb = Some((total as f64 / super::GIB) as f32);
                drive.used_gb = Some(((total - free) as f64 / super::GIB) as f32);
            }
            drive.name = device.model.clone();
            drive.temp_c = device.temp_c;
            drive.wear_pct = device.wear_pct;
            drive.health_pct = device.wear_pct.map(|wear| (100.0 - wear).max(0.0));
        }
        // Drop counter-only entries (e.g. a drive removed since the last rescan).
        snap.storage
            .drives
            .retain(|d| self.devices.iter().any(|dev| drive_id(dev.number) == d.id));
        snap.storage.drives.sort_by(|a, b| a.id.cmp(&b.id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_temperature_descriptor() {
        let mut data = vec![0u8; 40];
        data[12] = 1;
        data[26..28].copy_from_slice(&41i16.to_le_bytes());
        assert_eq!(temperature(&data), Some(41.0));
        data[12] = 0;
        assert_eq!(temperature(&data), None);
        assert_eq!(temperature(&[]), None);
    }

    #[test]
    fn parses_health_log_kelvin() {
        let mut data = vec![0u8; 560];
        data[49..51].copy_from_slice(&314u16.to_le_bytes());
        data[53] = 7;
        assert_eq!(health_log_temperature(&data), Some(41.0));
        assert_eq!(health_log_wear(&data), Some(7.0));
        assert_eq!(health_log_wear(&[0u8; 560]), None);
        assert_eq!(health_log_temperature(&[0u8; 560]), None);
    }
}
