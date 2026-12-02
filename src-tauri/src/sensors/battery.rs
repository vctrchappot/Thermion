//! Battery state. Returns `None` on machines without one.

use super::Battery;

#[cfg(target_os = "windows")]
pub fn read() -> Option<Battery> {
    use windows_sys::Win32::System::Power::{
        CallNtPowerInformation, GetSystemPowerStatus, SystemBatteryState, SYSTEM_BATTERY_STATE,
        SYSTEM_POWER_STATUS,
    };

    const NO_BATTERY: u8 = 128;
    // SAFETY: plain out-parameters of the documented sizes.
    unsafe {
        let mut status: SYSTEM_POWER_STATUS = std::mem::zeroed();
        if GetSystemPowerStatus(&mut status) == 0
            || status.BatteryFlag & NO_BATTERY != 0
            || status.BatteryLifePercent > 100
        {
            return None;
        }
        let mut state: SYSTEM_BATTERY_STATE = std::mem::zeroed();
        let result = CallNtPowerInformation(
            SystemBatteryState,
            std::ptr::null(),
            0,
            (&raw mut state).cast(),
            std::mem::size_of::<SYSTEM_BATTERY_STATE>() as u32,
        );
        // Rate is signed milliwatts despite its unsigned declaration.
        let watts = (result == 0 && state.Rate != 0 && state.Rate != 0x8000_0000)
            .then(|| state.Rate as i32 as f32 / 1000.0);
        Some(Battery {
            percent: f32::from(status.BatteryLifePercent),
            on_ac: status.ACLineStatus == 1,
            charging: status.BatteryFlag & 8 != 0,
            watts,
        })
    }
}

#[cfg(target_os = "linux")]
pub fn read() -> Option<Battery> {
    let root = std::path::Path::new("/sys/class/power_supply");
    let battery = std::fs::read_dir(root)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with("BAT"))
        })?;
    let text = |name: &str| {
        std::fs::read_to_string(battery.join(name))
            .ok()
            .map(|s| s.trim().to_string())
    };
    let number = |name: &str| text(name)?.parse::<f64>().ok();

    let status = text("status").unwrap_or_default();
    let charging = status == "Charging";
    let microwatts =
        number("power_now").or_else(|| Some(number("current_now")? * number("voltage_now")? / 1e6));
    Some(Battery {
        percent: number("capacity")? as f32,
        on_ac: status != "Discharging",
        charging,
        watts: microwatts.filter(|&w| w > 0.0).map(|w| {
            let watts = (w / 1e6) as f32;
            if status == "Discharging" {
                -watts
            } else {
                watts
            }
        }),
    })
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub fn read() -> Option<Battery> {
    None
}
