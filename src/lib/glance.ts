// The readings the floating bar can show. Ids match `GLANCE_METRICS` in Rust.

import { DASH, num, percent, rate, temp } from "./format";
import { tempStatus, usageStatus, type Status } from "./status";
import type { Settings, Snapshot } from "./types";

export interface Reading {
  value: string;
  /** Heat or pressure; absent for plain figures. */
  status?: Status;
  simulated: boolean;
}

interface GlanceMetric {
  name: string;
  label: string;
  /** Width in characters, so the window does not resize as digits change. */
  width: number;
  read: (snapshot: Snapshot, settings: Settings) => Reading;
}

const sim = (s: Snapshot, path: string) => s.simulated.includes(path);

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
      simulated: sim(s, "cpu.tempC"),
    }),
  },
  cpuLoad: {
    name: "CPU load",
    label: "CPU",
    width: 4,
    read: (s) => ({ value: `${num(s.cpu.loadPct)}%`, simulated: sim(s, "cpu.loadPct") }),
  },
  cpuClock: {
    name: "CPU clock",
    label: "CLK",
    width: 7,
    read: (s) => ({ value: `${num(s.cpu.clockGhz, 2)}GHz`, simulated: sim(s, "cpu.clockGhz") }),
  },
  cpuPower: {
    name: "CPU power",
    label: "CPU",
    width: 4,
    read: (s) => ({ value: `${num(s.cpu.powerW)}W`, simulated: sim(s, "cpu.powerW") }),
  },
  gpuTemp: {
    name: "GPU temperature",
    label: "GPU",
    width: 4,
    read: (s, set) => ({
      value: `${temp(s.gpu.tempC, set.unit)}°`,
      status: tempStatus(s.gpu.tempC, set.gpuThresholdC),
      simulated: sim(s, "gpu.tempC"),
    }),
  },
  gpuLoad: {
    name: "GPU load",
    label: "GPU",
    width: 4,
    read: (s) => ({ value: `${num(s.gpu.loadPct)}%`, simulated: sim(s, "gpu.loadPct") }),
  },
  gpuPower: {
    name: "GPU power",
    label: "GPU",
    width: 4,
    read: (s) => ({ value: `${num(s.gpu.powerW)}W`, simulated: sim(s, "gpu.powerW") }),
  },
  ram: {
    name: "Memory used",
    label: "RAM",
    width: 4,
    read: (s) => {
      const used = percent(s.memory.usedGb, s.memory.totalGb);
      return { value: `${num(used)}%`, status: usageStatus(used), simulated: sim(s, "memory.usedGb") };
    },
  },
  net: {
    name: "Network speed",
    label: "NET",
    width: 19,
    read: (s, set) => ({
      value: `↓${rate(s.network.downBps, set.rateUnit)} ↑${rate(s.network.upBps, set.rateUnit)}`,
      simulated: false,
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
        simulated: !!drive && sim(s, `storage.${drive.id}.tempC`),
      };
    },
  },
  fan: {
    name: "GPU fan",
    label: "FAN",
    width: 7,
    read: (s) => ({ value: `${num(s.gpu.fanRpm)}rpm`, simulated: sim(s, "gpu.fanRpm") }),
  },
};
