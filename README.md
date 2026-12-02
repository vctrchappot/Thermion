<img src="assets/icon.svg" width="64" height="64" alt="">

# Thermion

A lightweight, dark desktop hardware monitor built with Tauri 2, Rust, React,
TypeScript and Tailwind CSS.

- Dashboard for CPU, GPU, memory and storage with 60 seconds of history
- Always-on-top glance bar, docked to the top or bottom of the screen
- Tray icon showing the live temperature, with a quick-toggle menu
- °C/°F, polling rate, alert limits with native notifications, launch at startup,
  minimize to tray

The visual language is documented in [docs/design-system.md](docs/design-system.md).

## Requirements

- [Node.js](https://nodejs.org) 22 or newer
- [Rust](https://rustup.rs) stable
- The [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your OS.
  On Windows: Visual Studio Build Tools with the C++ workload, and WebView2
  (preinstalled on Windows 11).

## Develop

```sh
npm install
npm run tauri dev
```

Checks:

```sh
npm run build                                   # typecheck and bundle the UI
cd src-tauri
cargo check
cargo clippy --all-targets
cargo test
cargo test live_snapshot -- --ignored --nocapture   # print this machine's sensors
```

## Package

```sh
npm run tauri build
```

Installers are written to `src-tauri/target/release/bundle/` (`nsis/` and `msi/`
on Windows, `dmg/` on macOS, `deb/`, `rpm/` and `appimage/` on Linux). Build on
the OS you are targeting. The installers are not code-signed, so Windows
SmartScreen and macOS Gatekeeper will warn on first run.

## Sensor support

| Metric | Windows | Linux | macOS |
| --- | --- | --- | --- |
| CPU load, per-thread load | yes | yes | yes |
| CPU clock | performance counters | sysinfo | sysinfo |
| CPU temperature | LibreHardwareMonitor | hwmon (`coretemp`, `k10temp`) | SMC via sysinfo |
| CPU power | energy meter or LibreHardwareMonitor | RAPL (often root only) | no |
| GPU (AMD) | ADL, from the driver | amdgpu sysfs | partial |
| GPU (NVIDIA) | NVML (no hotspot or fan RPM) | NVML | no |
| GPU (other) | load and VRAM used only | no | partial |
| Drive temperature | NVMe/storage queries, no admin | hwmon | no |
| Drive activity | performance counters | `/sys/block` | no |

Only Windows with an AMD GPU has been run on real hardware. The Linux reader is
unit-tested against a fake sysfs tree; macOS and the NVIDIA path are untested.

### CPU temperature on Windows

Windows only exposes it through a kernel driver, which Thermion does not ship.
Run [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor)
as administrator and enable **Options → Remote Web Server → Run**. Thermion reads
`http://127.0.0.1:8085/data.json` automatically (the port is configurable, and
the server must not require a password).

### Simulated values

Sensors that are unavailable are filled with simulated values, tagged `SIM`.
They never trigger alerts or appear in the tray. Turn this off in
**Settings → Sensors** to show blanks instead.

## Footprint

Measured on a Windows 11 desktop, release build, private working set summed
over the app and its WebView2 processes:

| State | Memory | CPU (share of one core) |
| --- | --- | --- |
| Dashboard | about 110 MB | 1–3% |
| Glance bar | about 95 MB | under 1% |
| Tray only | about 8 MB | about 0% |

Closing to the tray destroys the window rather than hiding it, which releases the
WebView2 processes.

## License

[MIT](LICENSE). The AMD ADL bindings follow the layouts published in AMD's
Display Library SDK (MIT).

## Layout

```
src/                  React UI
src-tauri/src/
  sensors.rs          collector and telemetry types
  sensors/            ADL, NVML, PDH, NVMe, Linux sysfs, LibreHardwareMonitor, mock
  monitor.rs          polling thread, history, alerts
  shell.rs            dashboard and glance windows
  tray.rs             tray icon and menu
  settings.rs         persisted settings
  commands.rs         commands exposed to the UI
```
