// The readings the floating bar can show. Ids match `GLANCE_METRICS` in Rust.

import { DASH, num, percent, rate, temp } from "./format";
import { tempStatus, usageStatus, type Status } from "./status";
import type { Settings, Snapshot } from "./types";

export interface Reading {
  value: string;
  /** Heat or pressure; absent for plain figures. */
  status?: Status;
}

interface GlanceMetric {
  name: string;
  label: string;
  /** Width in characters, so the window does not resize as digits change. */
  width: number;
  read: (snapshot: Snapshot, settings: Settings) => Reading;
}

function hottestDrive(s: Snapshot) {
  const drives = s.storage.drives.filter((d) => d.tempC != null);
  return drives.length ? drives.reduce((a, b) => (b.tempC! > a.tempC! ? b : a)) : null;
}

export const GLANCE_METRICS: Record<string, GlanceMetric> = {
  cpuTemp: {
    name: "CPU temperature",
    label: "CPU",
    width: 4,
    read: (s, set) => ({
      value: `${temp(s.cpu.tempC, set.unit)}°`,
      status: tempStatus(s.cpu.tempC, set.cpuThresholdC),
    }),
  },
  cpuLoad: {
    name: "CPU load",
    label: "CPU",
    width: 4,
    read: (s) => ({ value: `${num(s.cpu.loadPct)}%` }),
  },
  cpuClock: {
    name: "CPU clock",
    label: "CLK",
    width: 7,
    read: (s) => ({ value: `${num(s.cpu.clockGhz, 2)}GHz` }),
  },
  cpuPower: {
    name: "CPU power",
    label: "CPU",
    width: 4,
    read: (s) => ({ value: `${num(s.cpu.powerW)}W` }),
  },
  gpuTemp: {
    name: "GPU temperature",
    label: "GPU",
    width: 4,
    read: (s, set) => ({
      value: `${temp(s.gpu.tempC, set.unit)}°`,
      status: tempStatus(s.gpu.tempC, set.gpuThresholdC),
    }),
  },
  gpuLoad: {
    name: "GPU load",
    label: "GPU",
    width: 4,
    read: (s) => ({ value: `${num(s.gpu.loadPct)}%` }),
  },
  gpuPower: {
    name: "GPU power",
    label: "GPU",
    width: 4,
    read: (s) => ({ value: `${num(s.gpu.powerW)}W` }),
  },
  ram: {
    name: "Memory used",
    label: "RAM",
    width: 4,
    read: (s) => {
      const used = percent(s.memory.usedGb, s.memory.totalGb);
      return { value: `${num(used)}%`, status: usageStatus(used) };
    },
  },
  net: {
    name: "Network speed",
    label: "NET",
    width: 19,
    read: (s, set) => ({
      value: `↓${rate(s.network.downBps, set.rateUnit)} ↑${rate(s.network.upBps, set.rateUnit)}`,
    }),
  },
  disk: {
    name: "Drive temperature",
    label: "SSD",
    width: 4,
    read: (s, set) => {
      const drive = hottestDrive(s);
      return {
        value: drive ? `${temp(drive.tempC, set.unit)}°` : DASH,
        status: tempStatus(drive?.tempC, set.storageThresholdC),
      };
    },
  },
  fan: {
    name: "GPU fan",
    label: "FAN",
    width: 7,
    read: (s) => ({ value: `${num(s.gpu.fanRpm)}rpm` }),
  },
};
