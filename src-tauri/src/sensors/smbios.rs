//! Memory type and speed from the SMBIOS "Memory Device" records. Timings live
//! in the modules' SPD chips, which need a kernel driver, so they are not read.

#![cfg_attr(not(target_os = "windows"), allow(dead_code))]

#[derive(Debug, Default, Clone, PartialEq)]
pub struct MemoryInfo {
    pub speed_mts: Option<u32>,
    pub kind: Option<&'static str>,
    pub modules: Option<u32>,
}

fn word(data: &[u8], offset: usize) -> Option<u16> {
    Some(u16::from_le_bytes(
        data.get(offset..offset + 2)?.try_into().ok()?,
    ))
}

/// Parses a raw SMBIOS structure table.
pub fn parse(table: &[u8]) -> MemoryInfo {
    let mut info = MemoryInfo::default();
    let mut offset = 0;
    while offset + 4 <= table.len() {
        let (kind, length) = (table[offset], table[offset + 1] as usize);
        if length < 4 || offset + length > table.len() {
            break;
        }
        let record = &table[offset..offset + length];
        // Type 17 with a non-zero size is a populated slot.
        if kind == 17 && word(record, 0x0C).is_some_and(|size| size != 0) {
            *info.modules.get_or_insert(0) += 1;
            let configured = word(record, 0x20).filter(|&s| s != 0 && s != 0xFFFF);
            let rated = word(record, 0x15).filter(|&s| s != 0 && s != 0xFFFF);
            info.speed_mts = info.speed_mts.or(configured.or(rated).map(u32::from));
            info.kind = info.kind.or(match record.get(0x12) {
                Some(0x18) => Some("DDR3"),
                Some(0x1A) => Some("DDR4"),
                Some(0x1E) => Some("LPDDR4"),
                Some(0x22) => Some("DDR5"),
                Some(0x23) => Some("LPDDR5"),
                _ => None,
            });
        }
        if kind == 127 {
            break;
        }
        // The formatted area is followed by strings ending in a double NUL.
        let mut end = offset + length;
        while end + 1 < table.len() && (table[end] != 0 || table[end + 1] != 0) {
            end += 1;
        }
        offset = end + 2;
    }
    info
}

#[cfg(target_os = "windows")]
pub fn read() -> MemoryInfo {
    use windows_sys::Win32::System::SystemInformation::GetSystemFirmwareTable;

    const RSMB: u32 = u32::from_be_bytes(*b"RSMB");
    // SAFETY: a null buffer asks for the size; the second call gets a buffer of it.
    unsafe {
        let size = GetSystemFirmwareTable(RSMB, 0, std::ptr::null_mut(), 0);
        if size <= 8 {
            return MemoryInfo::default();
        }
        let mut buffer = vec![0u8; size as usize];
        if GetSystemFirmwareTable(RSMB, 0, buffer.as_mut_ptr(), size) != size {
            return MemoryInfo::default();
        }
        // RawSMBIOSData: four version bytes and a length precede the table.
        parse(&buffer[8..])
    }
}

#[cfg(not(target_os = "windows"))]
pub fn read() -> MemoryInfo {
    // Linux exposes the same table to root only.
    MemoryInfo::default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(size: u16, kind: u8, rated: u16, configured: u16) -> Vec<u8> {
        let mut record = vec![0u8; 0x22];
        record[0] = 17;
        record[1] = 0x22;
        record[0x0C..0x0E].copy_from_slice(&size.to_le_bytes());
        record[0x12] = kind;
        record[0x15..0x17].copy_from_slice(&rated.to_le_bytes());
        record[0x20..0x22].copy_from_slice(&configured.to_le_bytes());
        record.extend_from_slice(b"DIMM\0\0");
        record
    }

    #[test]
    fn counts_populated_slots_and_prefers_the_configured_speed() {
        let mut table = device(0x4000, 0x22, 4800, 6000);
        table.extend(device(0, 0x22, 0, 0));
        table.extend(device(0x4000, 0x22, 4800, 6000));
        table.extend([127, 4, 0, 0, 0, 0]);
        assert_eq!(
            parse(&table),
            MemoryInfo {
                speed_mts: Some(6000),
                kind: Some("DDR5"),
                modules: Some(2)
            }
        );
    }

    #[test]
    fn survives_truncated_input() {
        assert_eq!(parse(&[17, 200, 0, 0]), MemoryInfo::default());
        assert_eq!(parse(&[]), MemoryInfo::default());
    }
}
