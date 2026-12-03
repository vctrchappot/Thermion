export type SupportLevel = "full" | "partial" | "none";

export interface HardwareCell {
  level: SupportLevel;
  summary: string;
  detail?: string;
}

export interface HardwareRow {
  metric: string;
  windows: HardwareCell;
  linux: HardwareCell;
  macos: HardwareCell;
}

export interface ReleaseArtifact {
  id: "setup" | "portable";
  title: string;
  badge: string;
  filename: string;
  url: string;
  format: string;
  arch: string;
  size: string;
  sha256: string;
  recommended: boolean;
  summary: string;
  bullets: string[];
}

export const SITE = {
  name: "Thermion",
  tagline: "Lightweight desktop hardware monitor",
  repoSlug: "vctrchappot/Thermion",
  repoUrl: "https://github.com/vctrchappot/Thermion",
  releasesUrl: "https://github.com/vctrchappot/Thermion/releases",
  issuesUrl: "https://github.com/vctrchappot/Thermion/issues",
  licenseUrl: "https://github.com/vctrchappot/Thermion/blob/master/LICENSE",
  securityUrl: "https://github.com/vctrchappot/Thermion/blob/master/SECURITY.md",
  privacyRepoUrl: "https://github.com/vctrchappot/Thermion/blob/master/PRIVACY.md",
  signingRepoUrl: "https://github.com/vctrchappot/Thermion/blob/master/CODE_SIGNING.md",
  maintainerName: "dg-vctr",
  maintainerHandle: "@vctrchappot",
  maintainerUrl: "https://github.com/vctrchappot",
  // TODO(maintainer): Set your public privacy/security contact email here before
  // submitting the SignPath Foundation application (e.g. "contact@example.com").
  // When null, the website omits the email line instead of showing a placeholder.
  contactEmail: null as string | null,
  policyUpdated: "2026-12-03",
  signingState: "pending" as "pending" | "active",
  release: {
    version: "v0.2.0",
    numericVersion: "0.2.0",
    date: "2026-12-02",
    checksumsUrl:
      "https://github.com/vctrchappot/Thermion/releases/latest/download/SHA256SUMS.txt",
  },
} as const;

export const ARTIFACTS: ReleaseArtifact[] = [
  {
    id: "setup",
    title: "Windows Installer",
    badge: "Recommended",
    filename: "Thermion-Setup.exe",
    url: "https://github.com/vctrchappot/Thermion/releases/latest/download/Thermion-Setup.exe",
    format: "NSIS (.exe)",
    arch: "x64",
    size: "2.11 MB",
    sha256: "698e2ea93d9ff4cbd185358931a4b65941c019175720266368108293a07858c6",
    recommended: true,
    summary: "Per-user NSIS setup with Start Menu shortcut and standard Windows uninstaller.",
    bullets: [
      "Installs without administrator rights",
      "Adds Microsoft Edge WebView2 Runtime if missing",
      "Clean uninstall via Windows Settings → Apps",
    ],
  },
  {
    id: "portable",
    title: "Windows Portable",
    badge: "No install",
    filename: "Thermion-Portable.exe",
    url: "https://github.com/vctrchappot/Thermion/releases/latest/download/Thermion-Portable.exe",
    format: "Standalone (.exe)",
    arch: "x64",
    size: "7.86 MB",
    sha256: "ca2bfb94deef6a2beaeb2d4e0465ffe2a50e90e4463004a4ec62fdabc238c29a",
    recommended: false,
    summary: "Single self-contained executable that runs directly from any folder.",
    bullets: [
      "Zero installation or registry shortcuts",
      "Requires WebView2 already present (preinstalled on Win 11)",
      "Delete the executable to remove",
    ],
  },
];

export const HERO_SPECS = [
  { label: "INSTALLER", value: "2.11 MB" },
  { label: "TRAY RAM", value: "~11 MB" },
  { label: "PRIVILEGES", value: "No admin" },
  { label: "KERNEL DRIVER", value: "None" },
  { label: "TELEMETRY", value: "Zero" },
  { label: "LICENSE", value: "MIT" },
] as const;

export const WALKTHROUGH_STEPS = [
  {
    id: "dashboard",
    index: "01",
    tag: "TELEMETRY",
    title: "Bento dashboard & detail drawers",
    sentence:
      "60-second sparklines for CPU, GPU, memory, storage, and network — click any card for 1 m to 1 h history, per-thread clocks, NVMe wear, and on-demand top five processes.",
    meta: ["60 s fine + 1 h coarse ring", "SIM badge on unavailable sensors"],
  },
  {
    id: "alerts",
    index: "02",
    tag: "ALERTS",
    title: "Sustained thresholds & throttle flags",
    sentence:
      "Native OS notifications wait until a temperature or custom rule stays over limit for your sustain window, avoiding brief load-spike noise.",
    meta: ["Up to 16 custom metric rules", "CPU & GPU thermal throttle detection"],
  },
  {
    id: "logging",
    index: "03",
    tag: "SESSION LOG",
    title: "Streaming CSV & JSON recordings",
    sentence:
      "Stream live sessions straight to disk or export the last hour in one click. Files contain UTC timestamps and measured numbers only — never process names or IPs.",
    meta: ["Documents/Thermion/ · 200 MB cap", "Simulated values excluded"],
  },
  {
    id: "cooling",
    index: "04",
    tag: "COOLING",
    title: "Read-only fan telemetry & curves",
    sentence:
      "Inspect GPU and motherboard fans and compare Silent, Balanced, Performance, or custom curves without risking hardware — Thermion never writes fan speeds.",
    meta: ["No ring-0 driver shipped", "Apply your curve in BIOS / vendor tool"],
  },
  {
    id: "palette",
    index: "05",
    tag: "KEYBOARD",
    title: "Command palette & four themes",
    sentence:
      "Jump straight to any inspector, recording action, unit toggle, polling rate, or theme with Ctrl+K (⌘K) — zero nested menus.",
    meta: ["Matte · OLED · Glass · Light", "250 ms – 2 s polling · °C/°F"],
  },
] as const;

export const HARDWARE_MATRIX: HardwareRow[] = [
  {
    metric: "CPU load & per-thread load",
    windows: { level: "full", summary: "Full", detail: "sysinfo + P/E core labels" },
    linux: { level: "full", summary: "Full", detail: "sysinfo" },
    macos: { level: "full", summary: "Full", detail: "sysinfo" },
  },
  {
    metric: "CPU & per-thread clocks",
    windows: { level: "full", summary: "Full", detail: "Windows PDH counters" },
    linux: { level: "full", summary: "Full", detail: "sysinfo / cpufreq" },
    macos: { level: "partial", summary: "Nominal", detail: "sysinfo" },
  },
  {
    metric: "CPU temperature",
    windows: { level: "partial", summary: "Zone / LHM", detail: "Firmware CPU zone, or LibreHardwareMonitor" },
    linux: { level: "full", summary: "Full", detail: "hwmon (coretemp, k10temp)" },
    macos: { level: "full", summary: "Full", detail: "SMC via sysinfo" },
  },
  {
    metric: "CPU package power",
    windows: { level: "partial", summary: "Meter / LHM", detail: "Energy meter or LibreHardwareMonitor" },
    linux: { level: "partial", summary: "RAPL", detail: "Often root-only" },
    macos: { level: "none", summary: "Not exposed" },
  },
  {
    metric: "GPU (AMD)",
    windows: { level: "full", summary: "Full", detail: "AMD ADL (atiadlxx.dll, no admin)" },
    linux: { level: "full", summary: "Full", detail: "amdgpu sysfs" },
    macos: { level: "partial", summary: "Partial", detail: "Limited telemetry" },
  },
  {
    metric: "GPU (NVIDIA)",
    windows: { level: "partial", summary: "NVML", detail: "No hotspot or fan RPM in public API" },
    linux: { level: "partial", summary: "NVML", detail: "Public NVML API" },
    macos: { level: "none", summary: "Not exposed" },
  },
  {
    metric: "Drive temp & NVMe wear",
    windows: { level: "full", summary: "Full", detail: "Storage IOCTLs & NVMe log, no admin" },
    linux: { level: "partial", summary: "Temp only", detail: "hwmon" },
    macos: { level: "none", summary: "Not exposed" },
  },
  {
    metric: "Memory type & MT/s speed",
    windows: { level: "full", summary: "Full", detail: "SMBIOS tables (DDR3–LPDDR5)" },
    linux: { level: "partial", summary: "Usage only", detail: "RAM & swap via sysinfo" },
    macos: { level: "partial", summary: "Usage only", detail: "RAM & swap via sysinfo" },
  },
  {
    metric: "Network throughput & local IP",
    windows: { level: "full", summary: "Full", detail: "Active default-route interface" },
    linux: { level: "full", summary: "Full", detail: "Active default-route interface" },
    macos: { level: "full", summary: "Full", detail: "Active default-route interface" },
  },
  {
    metric: "Motherboard fans & battery",
    windows: { level: "partial", summary: "LHM + Win32", detail: "LHM fans · Win32 battery API" },
    linux: { level: "partial", summary: "hwmon / sysfs", detail: "hwmon fans · sysfs battery" },
    macos: { level: "none", summary: "Not exposed" },
  },
];

export const REQUIREMENTS_SPECS = [
  { key: "Operating system", value: "Windows 10 / 11 (64-bit x64 · tested on 11)" },
  { key: "WebView2 Runtime", value: "Preinstalled on Win 11 · auto-added by installer" },
  { key: "Privileges", value: "Standard user (no admin rights required)" },
  { key: "Windows CPU temp", value: "Firmware CPU zone · package via LibreHardwareMonitor" },
  { key: "History memory cap", value: "Fixed 1 h ring (~60 KB per series)" },
  { key: "Network access", value: "None required (offline desktop app)" },
] as const;

export const BIG_NUMBERS = [
  {
    prefix: "~",
    target: 11,
    suffix: " MB",
    staticText: "~11 MB",
    label: "Tray RAM (window closed)",
    sub: "WebView2 released on close",
    thermal: true,
  },
  {
    prefix: "",
    target: 0,
    suffix: "",
    staticText: "0",
    label: "Kernel drivers",
    sub: "User-mode APIs only",
    thermal: false,
  },
  {
    prefix: "",
    target: 0,
    suffix: "",
    staticText: "0",
    label: "Telemetry or analytics",
    sub: "Strict offline WebView CSP",
    thermal: false,
  },
  {
    prefix: "",
    target: 0,
    suffix: "",
    staticText: "0",
    label: "Admin rights required",
    sub: "Per-user install & run",
    thermal: false,
  },
] as const;

export const FOOTPRINT_BARS = [
  {
    state: "Dashboard · 250 ms polling",
    ramLabel: "~135 MB",
    cpuLabel: "~4% of 1 core",
    ramClass: "bar-w-100",
    tone: "hot" as const,
    hero: false,
  },
  {
    state: "Dashboard · 1 s polling",
    ramLabel: "115–130 MB",
    cpuLabel: "1–2% of 1 core",
    ramClass: "bar-w-90",
    tone: "warm" as const,
    hero: false,
  },
  {
    state: "Glance bar",
    ramLabel: "~100 MB",
    cpuLabel: "<1% of 1 core",
    ramClass: "bar-w-74",
    tone: "cool" as const,
    hero: false,
  },
  {
    state: "Tray only (window closed)",
    ramLabel: "~11 MB",
    cpuLabel: "<0.5% of 1 core",
    ramClass: "bar-w-9",
    tone: "cold" as const,
    hero: true,
  },
] as const;

export const NAV_LINKS = [
  { href: "/", label: "Overview" },
  { href: "/download", label: "Download" },
  { href: "/privacy", label: "Privacy" },
  { href: "/code-signing", label: "Code signing" },
] as const;
