<img src="assets/icon.svg" width="64" height="64" alt="">

# Thermion

A lightweight, dark desktop hardware monitor built with Tauri 2, Rust, React,
TypeScript and Tailwind CSS.

- Dashboard for CPU, GPU, memory, storage and network with 60 seconds of history
- Click a card for details: session min/average/max, 1m–1h charts, per-thread
  load and clocks, drive health, top five processes
- Always-on-top glance bar as a pill, vertical dock or text-only overlay, with
  your choice of readings, click-through lock and OLED burn-in shift
- Command palette (`Ctrl+K` / `⌘K`)
- Alert limits and custom rules with native notifications, including thermal
  throttling where it can be detected
- Session recording and last-hour export to CSV or JSON
- Fan speeds and fan curve preview (read-only, see [Cooling](#cooling))
- Matte, OLED black, glass and light themes; °C/°F, MB/s or Mbps, 250 ms to 2 s
  polling
- Tray icon showing the live temperature, with a quick-toggle menu

The visual language is documented in [docs/design-system.md](docs/design-system.md).
Policies and security: [Privacy Policy](PRIVACY.md) · [Code Signing Policy](CODE_SIGNING.md) · [Security Policy](SECURITY.md) · [Contributing](CONTRIBUTING.md).

## Download for Windows

**[⬇ Download Thermion (installer)](https://github.com/vctrchappot/Thermion/releases/latest/download/Thermion-Setup.exe)**

1. Open the downloaded `Thermion-Setup.exe`.
2. Windows SmartScreen may currently display **"Windows protected your PC"** because releases are **not yet code-signed** (an application to the SignPath Foundation free open-source code signing program is being prepared; see [Code signing policy](CODE_SIGNING.md)). Verify the download source and `SHA256SUMS.txt` before selecting **More info → Run anyway**.
3. Follow the installer. No administrator rights are needed.

Prefer not to install? Get the
[portable version](https://github.com/vctrchappot/Thermion/releases/latest/download/Thermion-Portable.exe)
and just run it. Older versions and SHA-256 checksums are on the
[releases page](https://github.com/vctrchappot/Thermion/releases).

Needs 64-bit Windows 11 or 10 (tested on 11 only). The installer adds Microsoft's
WebView2 runtime if it is missing; the portable version needs it already present,
as it is on Windows 11.

Closing the window keeps Thermion running in the tray. Right-click the tray icon
and choose **Quit** to stop it.

### Uninstall

- **Installed version:** Open Windows **Settings → Apps → Installed apps**, select **Thermion**, and click **Uninstall**.
- **Portable version:** Quit Thermion from the tray and delete `Thermion-Portable.exe`.
- **Optional user data cleanup:** Remove `%APPDATA%\dev.thermion.monitor\`, `%LOCALAPPDATA%\dev.thermion.monitor\`, and any exports saved in `Documents\Thermion\`.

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

To produce the Windows downloads, use `npm run dist:windows` instead: it strips
your user folder path from the binary and collects the files in `release/`.

## Sensor support

| Metric | Windows | Linux | macOS |
| --- | --- | --- | --- |
| CPU load, per-thread load | yes | yes | yes |
| CPU clock | performance counters | sysinfo | sysinfo |
| CPU temperature | LibreHardwareMonitor, else a firmware CPU thermal zone | hwmon (`coretemp`, `k10temp`) | SMC via sysinfo |
| CPU power | energy meter (Intel RAPL, AMD laptops) or LibreHardwareMonitor | RAPL (often root only) | no |
| GPU (AMD) | ADL, from the driver | amdgpu sysfs | partial |
| GPU (NVIDIA) | NVML (no hotspot or fan RPM) | NVML | no |
| GPU (other) | load and VRAM used only | no | partial |
| Drive temperature | NVMe/storage queries, no admin | hwmon | no |
| Drive activity and throughput | performance counters | `/sys/block` | no |
| Drive wear and health (NVMe) | health log, no admin | no | no |
| Per-thread clocks | performance counters | cpufreq | no |
| CPU throttling flag | needs CPU temperature | Intel kernel counter | no |
| GPU clocks, memory temp, fan % | ADL or NVML | amdgpu sysfs | no |
| GPU encode/decode load | NVML; AMD: combined video engine | no | no |
| Motherboard fans | LibreHardwareMonitor | hwmon | no |
| Memory type and speed | firmware tables | no | no |
| Network throughput, local IP | yes | yes | yes |
| Battery | charge and wattage | no | no |

RAM timings and frame rate (FPS) are not offered: neither can be read without a
kernel driver or administrator tracing. Whatever a system does not expose shows
as `–`.

Only Windows 11 machines with AMD hardware (a desktop and a Ryzen AI laptop) have been run.
Part of the Linux reader is unit-tested against a fake sysfs tree; macOS, the
NVIDIA path, batteries and the LibreHardwareMonitor bridge against a live server
are untested.

### CPU temperature on Windows

The package sensor is only reachable through a kernel driver, which Thermion
does not ship. Without help, Thermion reads the firmware's CPU thermal zone,
which many laptops publish and which needs no administrator rights. The dial is
then captioned **firmware**: the value is measured, but reacts more slowly than
a package sensor. Machines without such a zone (most desktops) show `–`.

For the package sensor, run
[LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor)
as administrator and enable **Options → Remote Web Server → Run**. Thermion reads
`http://127.0.0.1:8085/data.json` automatically (the port is configurable, and
the server must not require a password).

### Only measured values

Thermion never estimates or fills in a reading. A sensor the system does not
expose is left out or shown as `–`.

## Cooling

Thermion **does not write fan speeds**. Writing to fan controllers needs
board-specific drivers, and a mistake can overheat hardware. The Cooling view
lists the fans it can read and lets you draw and compare curves; apply the one
you like in your BIOS or vendor tool.

## Recordings and privacy

Recordings and exports are written to `Documents/Thermion/`. They contain
timestamps and sensor readings only: no process names, IP addresses or host name.
A recording stops by itself at 200 MB. Nothing is sent over the network; the only
connection is to LibreHardwareMonitor on `127.0.0.1`.

Read the full [Privacy Policy](PRIVACY.md) for details on sensor handling,
local storage locations, optional WebView2 installation, and website hosting.

## Code signing policy

Thermion is preparing to apply for free open-source code signing through the
SignPath Foundation. Releases published prior to acceptance and workflow
activation are **unsigned** and accompanied by `SHA256SUMS.txt`.

Read [CODE_SIGNING.md](CODE_SIGNING.md) for team roles, MFA requirements,
trusted CI build provenance, verification commands, and SignPath Foundation
attribution details.

## Security

Report security vulnerabilities privately following [SECURITY.md](SECURITY.md).

## Footprint

Measured on a Windows 11 desktop, release build, private working set summed
over the app and its WebView2 processes:

| State | Memory | CPU (share of one core) |
| --- | --- | --- |
| Dashboard, 1 s polling | 115–130 MB | 1–2% |
| Dashboard, 250 ms polling | about 135 MB | about 4% |
| Glance bar | about 100 MB | under 1% |
| Tray only | about 11 MB | under 0.5% |

Almost all of the memory with a window open is WebView2. Closing to the tray
destroys the window rather than hiding it, which releases those processes; the
tray state is the one that stays under 50 MB. History uses fixed-size buffers
covering one hour, so it is capped rather than growing with uptime.

## License

[MIT](LICENSE). The AMD ADL bindings follow the layouts published in AMD's
Display Library SDK (MIT).

## Layout

```
src/                  React UI
website/              Static product website (Vercel-ready)
.github/workflows/    CI, unsigned release, and SignPath signed release pipelines
.signpath/            SignPath artifact configuration templates
src-tauri/src/
  sensors.rs          collector
  sensors/            telemetry types and sources (ADL, NVML, PDH, NVMe, SMBIOS,
                      Linux sysfs, LibreHardwareMonitor, network, processes)
  monitor.rs          polling thread, shared state, notifications
  history.rs          bounded history and session statistics
  alerts.rs           sustained alert rules
  recorder.rs         CSV/JSON recording and export
  shell.rs            dashboard and glance windows
  tray.rs             tray icon and menu
  settings.rs         persisted settings
  commands.rs         commands exposed to the UI
```
