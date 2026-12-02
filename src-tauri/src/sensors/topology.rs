//! Performance and efficiency cores on hybrid CPUs.

/// One `"P"` / `"E"` per logical processor, or empty when all cores are alike.
fn label(classes: &[u8]) -> Vec<&'static str> {
    let Some(&highest) = classes.iter().max() else {
        return Vec::new();
    };
    if classes.iter().all(|&c| c == highest) {
        return Vec::new();
    }
    classes
        .iter()
        .map(|&c| if c == highest { "P" } else { "E" })
        .collect()
}

#[cfg(target_os = "windows")]
pub fn core_kinds() -> Vec<&'static str> {
    use windows_sys::Win32::System::SystemInformation::{
        GetLogicalProcessorInformationEx, RelationProcessorCore,
    };

    let mut size = 0u32;
    // SAFETY: a null buffer only reports the required size.
    unsafe {
        GetLogicalProcessorInformationEx(RelationProcessorCore, std::ptr::null_mut(), &mut size)
    };
    if size == 0 {
        return Vec::new();
    }
    let mut buffer = vec![0u64; (size as usize).div_ceil(8)];
    // SAFETY: the buffer is 8-byte aligned and at least `size` long.
    let ok = unsafe {
        GetLogicalProcessorInformationEx(
            RelationProcessorCore,
            buffer.as_mut_ptr().cast(),
            &mut size,
        )
    };
    if ok == 0 {
        return Vec::new();
    }
    // SAFETY: viewing initialised u64s as bytes.
    let bytes = unsafe { std::slice::from_raw_parts(buffer.as_ptr().cast::<u8>(), size as usize) };

    // Entry: relationship u32, size u32, flags u8, efficiency class u8,
    // 20 reserved, group count u16, then { mask u64, group u16, reserved[3] }.
    let mut classes: Vec<(usize, u8)> = Vec::new();
    let mut offset = 0;
    while offset + 48 <= bytes.len() {
        let length =
            u32::from_le_bytes(bytes[offset + 4..offset + 8].try_into().unwrap_or_default())
                as usize;
        if length < 48 || offset + length > bytes.len() {
            break;
        }
        let class = bytes[offset + 9];
        let mask = u64::from_le_bytes(
            bytes[offset + 32..offset + 40]
                .try_into()
                .unwrap_or_default(),
        );
        let group = u16::from_le_bytes(
            bytes[offset + 40..offset + 42]
                .try_into()
                .unwrap_or_default(),
        );
        for bit in 0..64 {
            if mask & (1 << bit) != 0 {
                classes.push((group as usize * 64 + bit, class));
            }
        }
        offset += length;
    }
    classes.sort_by_key(|(index, _)| *index);
    label(&classes.into_iter().map(|(_, c)| c).collect::<Vec<_>>())
}

#[cfg(target_os = "linux")]
pub fn core_kinds() -> Vec<&'static str> {
    // Intel hybrid parts publish the E-core list, e.g. "16-23".
    let Ok(list) = std::fs::read_to_string("/sys/devices/cpu_atom/cpus") else {
        return Vec::new();
    };
    let total = std::thread::available_parallelism().map_or(0, |n| n.get());
    let mut classes = vec![1u8; total];
    for range in list.trim().split(',') {
        let mut ends = range.splitn(2, '-').filter_map(|v| v.parse::<usize>().ok());
        let Some(start) = ends.next() else { continue };
        for index in start..=ends.next().unwrap_or(start) {
            if let Some(class) = classes.get_mut(index) {
                *class = 0;
            }
        }
    }
    label(&classes)
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub fn core_kinds() -> Vec<&'static str> {
    label(&[])
}

#[cfg(test)]
mod tests {
    use super::label;

    #[test]
    fn labels_only_hybrid_layouts() {
        assert!(label(&[0, 0, 0, 0]).is_empty());
        assert!(label(&[]).is_empty());
        assert_eq!(label(&[1, 1, 0, 0]), ["P", "P", "E", "E"]);
    }
}
