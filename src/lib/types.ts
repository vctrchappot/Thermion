// Mirrors the serde output of `src-tauri` (sensors/types.rs, settings.rs, commands.rs).

export interface Cpu {
  name: string;
  tempC: number | null;
  /** Set when tempC is not a package sensor. */
  tempSource: string | null;
  coreTempsC: number[];
  loadPct: number | null;
  coreLoadsPct: number[];
  coreClocksMhz: number[];
  coreKinds: string[];
  clockGhz: number | null;
  powerW: number | null;
  isThrottling: boolean;
  /** `null` when this system offers no way to detect throttling. */
  throttleDetection: string | null;
  performanceLimitPct: number | null;
}

export interface Gpu {
  name: string;
  tempC: number | null;
  hotspotC: number | null;
  memTempC: number | null;
  loadPct: number | null;
  coreClockMhz: number | null;
  memClockMhz: number | null;
  vramUsedGb: number | null;
  vramTotalGb: number | null;
  powerW: number | null;
  fanRpm: number | null;
  fanPct: number | null;
  encoderPct: number | null;
  decoderPct: number | null;
  videoPct: number | null;
  isThrottling: boolean;
  throttleDetection: string | null;
}

export interface Memory {
  usedGb: number | null;
  totalGb: number | null;
  availableGb: number | null;
  cachedGb: number | null;
  swapUsedGb: number | null;
  swapTotalGb: number | null;
  speedMts: number | null;
  kind: string | null;
  modules: number | null;
}

export interface Drive {
  id: string;
  name: string;
  tempC: number | null;
  usedGb: number | null;
  totalGb: number | null;
  activePct: number | null;
  readBps: number | null;
  writeBps: number | null;
  healthPct: number | null;
  wearPct: number | null;
}

export interface Storage {
  drives: Drive[];
  readBps: number | null;
  writeBps: number | null;
}

export interface Network {
  interface: string | null;
  localIp: string | null;
  downBps: number | null;
  upBps: number | null;
}

export interface Battery {
  percent: number;
  onAc: boolean;
  charging: boolean;
  watts: number | null;
}

export interface Host {
  uptimeS: number | null;
  battery: Battery | null;
}

export interface Fan {
  id: string;
  label: string;
  rpm: number | null;
  pct: number | null;
}

export interface Process {
  name: string;
  pid: number;
  cpuPct: number;
  memoryBytes: number;
  memoryPct: number;
}

export interface Snapshot {
  timestampMs: number;
  cpu: Cpu;
  gpu: Gpu;
  memory: Memory;
  storage: Storage;
  network: Network;
  host: Host;
  fans: Fan[];
  processes: { byCpu: Process[]; byMemory: Process[] } | null;
  sources: string[];
}

export interface HistoryPoint {
  t: number;
  cpu: number | null;
  gpu: number | null;
  ram: number | null;
  storage: number | null;
  down: number | null;
  up: number | null;
}

/** One point of a long-range series; `lo`/`hi` bound the samples it covers. */
export interface Point {
  t: number;
  v: number;
  lo: number;
  hi: number;
}

export interface SessionStat {
  min: number;
  max: number;
  avg: number;
  samples: number;
}

export type Stats = Record<string, SessionStat>;

export type Unit = "c" | "f";
export type RateUnit = "bytes" | "bits";
export type Theme = "matte" | "oled" | "glass" | "light";
export type Dock = "top" | "bottom" | "left" | "right";
export type GlanceStyle = "pill" | "vertical" | "text";
export type TraySource = "auto" | "cpu" | "gpu";
export type CoolingProfile = "silent" | "balanced" | "performance" | "custom";
export type ExportFormat = "csv" | "json";

export interface CurvePoint {
  tempC: number;
  pct: number;
}

export interface Rule {
  id: string;
  metric: string;
  above: boolean;
  value: number;
  forS: number;
  enabled: boolean;
}

export interface Settings {
  unit: Unit;
  rateUnit: RateUnit;
  theme: Theme;
  pollMs: number;
  cpuThresholdC: number;
  gpuThresholdC: number;
  storageThresholdC: number;
  alertsEnabled: boolean;
  alertSustainS: number;
  alertOnThrottle: boolean;
  rules: Rule[];
  minimizeToTray: boolean;
  glanceMode: boolean;
  glanceDock: Dock;
  glanceStyle: GlanceStyle;
  glanceMetrics: string[];
  glanceBurnIn: boolean;
  glanceLocked: boolean;
  traySource: TraySource;
  lhmPort: number;
  coolingProfile: CoolingProfile;
  customCurve: CurvePoint[];
}

export interface Recording {
  active: boolean;
  path: string | null;
  startedMs: number | null;
  samples: number;
  bytes: number;
}

export interface AppView {
  settings: Settings;
  snapshot: Snapshot | null;
  history: HistoryPoint[];
  autostart: boolean;
  platform: string;
  recording: Recording;
  exportDir: string;
}
