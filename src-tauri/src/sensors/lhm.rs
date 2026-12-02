//! Optional bridge to LibreHardwareMonitor's "Remote Web Server".
//!
//! CPU temperature and power on Windows require a ring-0 driver. Rather than ship
//! one, we read `http://127.0.0.1:<port>/data.json` when LibreHardwareMonitor is
//! running. Plain HTTP/1.0 over a loopback socket keeps the dependency tree small.

use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::{Duration, Instant};

use serde_json::Value;

use super::{fill, plausible_temp, Fan, Snapshot};

const RETRY_AFTER: Duration = Duration::from_secs(15);
const MAX_BODY: u64 = 4 * 1024 * 1024;

pub struct Client {
    retry_at: Option<(u16, Instant)>,
}

#[derive(Debug)]
struct Sensor<'a> {
    hardware: &'a str,
    kind: &'a str,
    name: &'a str,
    value: f32,
}

impl Client {
    pub fn new() -> Self {
        Self { retry_at: None }
    }

    /// Returns true when LibreHardwareMonitor answered.
    pub fn poll(&mut self, port: u16, snap: &mut Snapshot) -> bool {
        if port == 0 {
            return false;
        }
        if let Some((failed_port, at)) = self.retry_at {
            if failed_port == port && Instant::now() < at {
                return false;
            }
        }
        match fetch(port) {
            Some(root) => {
                self.retry_at = None;
                apply(&root, snap);
                true
            }
            None => {
                self.retry_at = Some((port, Instant::now() + RETRY_AFTER));
                false
            }
        }
    }
}

fn fetch(port: u16) -> Option<Value> {
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let timeout = Duration::from_millis(150);
    let mut stream = TcpStream::connect_timeout(&addr, timeout).ok()?;
    stream
        .set_read_timeout(Some(Duration::from_millis(400)))
        .ok()?;
    stream.set_write_timeout(Some(timeout)).ok()?;
    let request = format!("GET /data.json HTTP/1.0\r\nHost: localhost:{port}\r\n\r\n");
    stream.write_all(request.as_bytes()).ok()?;

    let mut response = Vec::new();
    stream.take(MAX_BODY).read_to_end(&mut response).ok()?;
    parse_response(&response)
}

fn parse_response(response: &[u8]) -> Option<Value> {
    let split = response.windows(4).position(|w| w == b"\r\n\r\n")?;
    let (head, body) = response.split_at(split + 4);
    let status_ok = std::str::from_utf8(head)
        .ok()?
        .lines()
        .next()?
        .contains(" 200");
    if !status_ok {
        return None;
    }
    serde_json::from_slice(body).ok()
}

/// Accepts `"45,5 °C"`, `"45.5 °C"` and raw JSON numbers.
fn number(value: &Value) -> Option<f32> {
    if let Some(n) = value.as_f64() {
        return Some(n as f32);
    }
    let text = value.as_str()?;
    let numeric: String = text
        .chars()
        .take_while(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '-'))
        .collect();
    numeric.replace(',', ".").parse().ok()
}

/// Flattens the tree, tagging each sensor with its hardware id and type.
fn collect<'a>(node: &'a Value, hardware: &'a str, kind: &'a str, out: &mut Vec<Sensor<'a>>) {
    let text = node["Text"].as_str().unwrap_or_default();
    // `HardwareId` / `Type` exist in current releases; older ones only have icons.
    let image = node["ImageURL"].as_str().unwrap_or_default();
    let hardware =
        node["HardwareId"]
            .as_str()
            .unwrap_or(match image.rsplit('/').next().unwrap_or_default() {
                "cpu.png" => "/cpu/",
                "nvidia.png" => "/gpu-nvidia/",
                "ati.png" | "amd.png" => "/gpu-amd/",
                "intel.png" => "/gpu-intel/",
                "hdd.png" => "/hdd/",
                _ => hardware,
            });
    let kind = match text {
        "Temperatures" => "Temperature",
        "Load" => "Load",
        "Powers" => "Power",
        "Clocks" => "Clock",
        "Fans" => "Fan",
        _ => kind,
    };

    let children = node["Children"].as_array();
    if children.is_none_or(|c| c.is_empty()) {
        let raw = number(&node["RawValue"]);
        if let Some(value) = raw.or_else(|| number(&node["Value"])) {
            out.push(Sensor {
                hardware,
                kind: node["Type"].as_str().unwrap_or(kind),
                name: text,
                value,
            });
        }
        return;
    }
    for child in children.into_iter().flatten() {
        collect(child, hardware, kind, out);
    }
}

fn apply(root: &Value, snap: &mut Snapshot) {
    let mut sensors = Vec::new();
    collect(root, "", "", &mut sensors);

    let find = |hw: &str, kind: &str, names: &[&str]| -> Option<f32> {
        names.iter().find_map(|name| {
            sensors
                .iter()
                .find(|s| s.hardware.contains(hw) && s.kind == kind && s.name.contains(name))
                .map(|s| s.value)
        })
    };

    // CPU ids look like /amdcpu/0 or /intelcpu/0.
    let temp = find(
        "cpu",
        "Temperature",
        &[
            "CPU Package",
            "Core (Tctl/Tdie)",
            "Core (Tctl)",
            "Core (Tdie)",
            "Core Average",
        ],
    );
    fill(&mut snap.cpu.temp_c, temp.and_then(plausible_temp));
    fill(
        &mut snap.cpu.power_w,
        find("cpu", "Power", &["CPU Package", "Package"]),
    );

    let mut core_temps: Vec<(usize, f32)> = sensors
        .iter()
        .filter(|s| s.hardware.contains("cpu") && s.kind == "Temperature")
        .filter_map(|s| {
            let rest = s
                .name
                .strip_prefix("CPU Core #")
                .or_else(|| s.name.strip_prefix("Core #"))?;
            // Skips derived entries such as "CPU Core #1 Distance to TjMax".
            Some((rest.parse().ok()?, plausible_temp(s.value)?))
        })
        .collect();
    core_temps.sort_by_key(|(index, _)| *index);
    if snap.cpu.core_temps_c.is_empty() {
        snap.cpu.core_temps_c = core_temps.into_iter().map(|(_, t)| t).collect();
    }

    let temp = find("gpu", "Temperature", &["GPU Core"]);
    fill(&mut snap.gpu.temp_c, temp.and_then(plausible_temp));
    let hotspot = find("gpu", "Temperature", &["GPU Hot Spot"]);
    fill(&mut snap.gpu.hotspot_c, hotspot.and_then(plausible_temp));
    fill(&mut snap.gpu.load_pct, find("gpu", "Load", &["GPU Core"]));
    fill(
        &mut snap.gpu.fan_rpm,
        find("gpu", "Fan", &["GPU Fan", "GPU"]),
    );
    let temp = find("gpu", "Temperature", &["GPU Memory"]);
    fill(&mut snap.gpu.mem_temp_c, temp.and_then(plausible_temp));
    fill(
        &mut snap.gpu.core_clock_mhz,
        find("gpu", "Clock", &["GPU Core"]),
    );
    fill(
        &mut snap.gpu.mem_clock_mhz,
        find("gpu", "Clock", &["GPU Memory"]),
    );

    // Motherboard and cooler headers. GPU fans come from the vendor API.
    for sensor in &sensors {
        if sensor.kind == "Fan" && !sensor.hardware.contains("gpu") {
            snap.fans.push(Fan {
                id: format!("{}/{}", sensor.hardware, sensor.name),
                label: sensor.name.to_string(),
                rpm: Some(sensor.value),
                pct: None,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn leaf(name: &str, kind: &str, value: &str) -> Value {
        json!({ "Text": name, "Type": kind, "Value": value, "Children": [] })
    }

    #[test]
    fn reads_cpu_sensors_with_comma_decimals() {
        let tree = json!({ "Text": "Sensor", "Children": [{
            "Text": "AMD Ryzen 5 7600X", "HardwareId": "/amdcpu/0", "Children": [
                { "Text": "Temperatures", "Children": [
                    leaf("Core (Tctl/Tdie)", "Temperature", "61,5 °C"),
                    leaf("Core #2", "Temperature", "55,0 °C"),
                    leaf("Core #1", "Temperature", "53,0 °C"),
                    leaf("CPU Core #1 Distance to TjMax", "Temperature", "40,0 °C"),
                ]},
                { "Text": "Powers", "Children": [leaf("Package", "Power", "48,2 W")] },
            ]
        }]});
        let mut snap = Snapshot::default();
        apply(&tree, &mut snap);
        assert_eq!(snap.cpu.temp_c, Some(61.5));
        assert_eq!(snap.cpu.power_w, Some(48.2));
        assert_eq!(snap.cpu.core_temps_c, vec![53.0, 55.0]);
    }

    #[test]
    fn rejects_non_200_responses() {
        assert!(parse_response(b"HTTP/1.1 401 Unauthorized\r\n\r\n{}").is_none());
        assert!(parse_response(b"HTTP/1.1 200 OK\r\n\r\n{}").is_some());
    }
}
