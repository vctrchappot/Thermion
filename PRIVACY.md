# Privacy Policy

**Effective date:** 2026-12-03  
**Applies to:** Thermion desktop application and the official Thermion website

> **Desktop application statement:** This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it.

This document distinguishes between the **Thermion desktop application** (Section 1) and the **official Thermion website** (Section 2). Both are designed to avoid unnecessary data collection.

---

## 1. Thermion Desktop Application

The Thermion desktop application is an offline-first, open-source hardware monitor. It contains **no analytics, no usage telemetry, no crash reporting, no advertising, and no third-party tracking SDKs**. It does not contact any server operated by the Thermion maintainer.

The desktop interface enforces a strict Content Security Policy (`default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src ipc: http://ipc.localhost`) that blocks remote network requests from the WebView. UI fonts (`@fontsource-variable/geist` and `@fontsource-variable/geist-mono`) are bundled directly into the application binary.

### 1.1 Hardware sensor readings

Thermion reads local hardware metrics (CPU load, clocks, power, temperature, throttling state, and hybrid core topology; GPU temperature, hotspot, memory temperature, clocks, VRAM, fan speed, power, and video engine load; RAM and swap usage plus SMBIOS memory type/speed/module count; drive capacity, throughput, temperature, and NVMe wear/health; battery status; and system uptime).

Readings come exclusively from local OS APIs and installed vendor GPU drivers:

- Windows Performance Data Helper (PDH) counters (including the energy meter and firmware thermal zones), `IOCTL_STORAGE_QUERY_PROPERTY` / NVMe health log, SMBIOS `GetSystemFirmwareTable`, Win32 power APIs
- AMD Display Library (`atiadlxx.dll`, loaded strictly from `System32`) and NVIDIA Management Library (`nvml.dll`, via `nvml-wrapper`)
- Linux `sysfs` / `hwmon` and cross-platform `sysinfo`

Sensor data is held in bounded in-memory buffers (up to 60 seconds at the configured polling rate and up to 1 hour at one sample per second, capped at 48 series) along with running session min/average/max statistics. All in-memory telemetry is discarded when Thermion exits.

### 1.2 Process information

Process enumeration occurs **only on demand** while you have the **Processes** tab open inside an inspect drawer, at most once every 2 seconds. Thermion reads running process names, PIDs, CPU percentages, and memory usage locally via `sysinfo` to display the top five consumers by CPU and by memory.

When the Processes tab is closed or the window is closed/minimized, enumeration stops and the cached process list is dropped immediately. Process names and PIDs are **never** persisted to settings, history rings, session recordings, CSV/JSON exports, or any network connection.

### 1.3 Local IP addresses and network interfaces

Thermion displays the active network interface name, download/upload throughput, and your machine's local outbound IP address (e.g., `192.168.x.x`). To detect which interface carries the default route, Thermion binds a local UDP socket and calls `connect("192.0.2.1:9")` (an RFC 5737 documentation-only address) roughly every 10 seconds. **No network packet is transmitted**; UDP `connect()` queries the local OS routing table only. Local IP addresses and interface names are never written to history, recordings, exports, or settings.

### 1.4 Local application settings and retention

User preferences (theme, temperature/rate units, polling interval, alert limits and up to 16 custom rules, glance bar configuration, tray source, LibreHardwareMonitor port, and read-only fan curve preview points) are saved locally as JSON:

- **Windows:** `%APPDATA%\dev.thermion.monitor\settings.json`
- **Linux:** `~/.config/dev.thermion.monitor/settings.json`
- **macOS:** `~/Library/Application Support/dev.thermion.monitor/settings.json`

Settings are retained locally until you modify or delete the file. Enabling **Launch at startup** writes a standard per-user login entry via your operating system (on Windows: `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` launching Thermion with `--minimized`).

### 1.5 Session recordings and CSV / JSON exports

Files are written to disk **only** when you explicitly start **Record session** or trigger **Export last hour**:

- **Location:** `Documents/Thermion/` (falling back to the OS application data directory if a Documents directory is unavailable)
- **Filenames:** `thermion-session-YYYY-MM-DDTHH-MM-SSZ.{csv,json}` and `thermion-history-YYYY-MM-DDTHH-MM-SSZ.{csv,json}` (existing files are never overwritten)
- **Size limit:** Live recordings stop automatically at **200 MB**
- **Contents:** UTC ISO 8601 timestamps and measured numeric sensor readings **only** — no process names, no IP addresses, no hostnames, and no usernames

Exported and recorded files remain on your device under your sole control until you delete them.

### 1.6 LibreHardwareMonitor localhost integration

On Windows, CPU package temperature, CPU power, and motherboard fan headers can optionally be read from a local instance of [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor) running its built-in web server.

- Thermion connects **exclusively to the loopback address `127.0.0.1`** on the configured port (default `8085`) using plain HTTP/1.0 (`GET /data.json`).
- Responses are capped at 4 MiB, timeouts are short (150 ms connect / 400 ms read), and unavailable ports back off for 15 seconds.
- Setting the port to `0` in **Settings → General → Sensors** disables this loopback connection completely.
- Thermion never connects to remote LibreHardwareMonitor hosts.

### 1.7 Third-party dependencies, installer, and WebView2 network activity

- **Bundled open-source dependencies:** All compiled Rust crates and frontend packages (Tauri v2, React, `sysinfo`, `serde`, `nvml-wrapper`, `libloading`, `windows-sys`, `lucide-react`, bundled Fontsource fonts) run locally and contain no third-party analytics or telemetry services.
- **Windows NSIS installer (`Thermion-Setup.exe`):** Uses Tauri's standard NSIS WebView2 bootstrapper. On Windows 11, Microsoft Edge WebView2 Runtime is already present; if missing on an older Windows installation, the installer downloads and installs the WebView2 Runtime directly from Microsoft, subject to the [Microsoft Privacy Statement](https://privacy.microsoft.com/privacystatement).
- **Portable executable (`Thermion-Portable.exe`):** Does not run an installer and makes no WebView2 download requests.
- **WebView2 runtime storage:** On Windows, Tauri renders the UI via Microsoft Edge WebView2, which stores local browser profile/cache state under `%LOCALAPPDATA%\dev.thermion.monitor\EBWebView`. Any OS-level WebView2 servicing is governed by Microsoft and Windows settings, not by Thermion.

### 1.8 Update mechanism

Thermion has **no built-in auto-updater** and performs zero background update checks. Users check for and install updates manually via GitHub Releases or the official download page.

---

## 2. Official Thermion Website

The static website in `website/` is designed for minimal data exposure:

- **No cookies, analytics, or advertising:** The website sets no cookies and loads no analytics, tracking scripts, or advertising networks.
- **Self-hosted typography:** Inter and Geist Mono web fonts are self-hosted in `website/assets/fonts/`. No requests are sent to Google Fonts or external font CDNs.
- **Static hosting (Vercel):** The website is designed to be hosted on Vercel. Standard HTTP access logs (IP address, request path, timestamp, user-agent) may be processed by Vercel to serve requests and mitigate abuse under the [Vercel Privacy Policy](https://vercel.com/legal/privacy-policy).
- **GitHub API & Release downloads:** The website may issue a read-only browser `fetch()` to `https://api.github.com/repos/vctrchappot/Thermion/releases/latest` to display the current release tag and file sizes, and download links point directly to `github.com` / GitHub Releases, governed by the [GitHub Privacy Statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

---

## 3. Contact & Policy Updates

- **Maintainer:** dg-vctr ([@vctrchappot](https://github.com/vctrchappot))
- **Contact email:** `[MAINTAINER_EMAIL_REQUIRED]` *(Maintainer action: replace with your direct contact email before publishing and submitting to SignPath Foundation.)*
- **Issue tracker:** https://github.com/vctrchappot/Thermion/issues

Revisions to this policy are tracked in public Git history in this repository.
