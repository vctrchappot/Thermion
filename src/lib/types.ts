// Mirrors the serde output of `src-tauri` (sensors.rs, settings.rs, commands.rs).

export interface Cpu {
  name: string;
  tempC: number | null;
  coreTempsC: number[];
  loadPct: number | null;
  coreLoadsPct: number[];
  clockGhz: number | null;
  powerW: number | null;
}

export interface Gpu {
  name: string;
  tempC: number | null;
  hotspotC: number | null;
  loadPct: number | null;
  vramUsedGb: number | null;
  vramTotalGb: number | null;
  fanRpm: number | null;
  powerW: number | null;
}

export interface Memory {
  usedGb: number | null;
  totalGb: number | null;
  swapUsedGb: number | null;
  swapTotalGb: number | null;
}

export interface Drive {
  id: string;
  name: string;
  tempC: number | null;
  usedGb: number | null;
  totalGb: number | null;
  activePct: number | null;
}

export interface Storage {
  drives: Drive[];
  readBps: number | null;
  writeBps: number | null;
}

export interface Snapshot {
  timestampMs: number;
  cpu: Cpu;
  gpu: Gpu;
  memory: Memory;
  storage: Storage;
  simulated: string[];
  sources: string[];
}

export interface HistoryPoint {
  t: number;
  cpu: number | null;
  gpu: number | null;
  ram: number | null;
  storage: number | null;
}

export type Unit = "c" | "f";
export type Dock = "top" | "bottom";
export type TraySource = "auto" | "cpu" | "gpu";

export interface Settings {
  unit: Unit;
  pollMs: number;
  cpuThresholdC: number;
  gpuThresholdC: number;
  storageThresholdC: number;
  alertsEnabled: boolean;
  minimizeToTray: boolean;
  simulateMissing: boolean;
  glanceMode: boolean;
  glanceDock: Dock;
  traySource: TraySource;
  lhmPort: number;
}

export interface AppView {
  settings: Settings;
  snapshot: Snapshot | null;
  history: HistoryPoint[];
  autostart: boolean;
  platform: string;
}
