// How each metric key from the Rust side is labelled, scaled and coloured.

import { fromUnit, rate, toUnit, unitLabel } from "./format";
import { STATUS_COLOR, tempStatus, usageStatus } from "./status";
import type { RateUnit, Settings } from "./types";

type Kind = "temp" | "pct" | "watt" | "ghz" | "mhz" | "rpm" | "gb" | "rate";

export function kindOf(key: string): Kind {
  if (key.endsWith("C")) return "temp";
  if (key.endsWith("Pct")) return "pct";
  if (key.endsWith("Bps")) return "rate";
  if (key.endsWith("W")) return "watt";
  if (key.endsWith("Ghz")) return "ghz";
  if (key.endsWith("Mhz")) return "mhz";
  if (key.endsWith("Rpm")) return "rpm";
  return "gb";
}

/** A full value with its unit, e.g. `61 °C` or `4.2 MB/s`. */
export function formatMetric(key: string, value: number, settings: Settings): string {
  switch (kindOf(key)) {
    case "temp":
      return `${toUnit(value, settings.unit).toFixed(0)} ${unitLabel(settings.unit)}`;
    case "pct":
      return `${value.toFixed(0)} %`;
    case "rate":
      return rate(value, settings.rateUnit);
    case "watt":
      return `${value.toFixed(0)} W`;
    case "ghz":
      return `${value.toFixed(2)} GHz`;
    case "mhz":
      return `${value.toFixed(0)} MHz`;
    case "rpm":
      return `${value.toFixed(0)} RPM`;
    default:
      return `${value.toFixed(1)} GB`;
  }
}

/** Short form for chart axes. */
export function axisMetric(key: string, value: number, settings: Settings): string {
  switch (kindOf(key)) {
    case "temp":
      return `${toUnit(value, settings.unit).toFixed(0)}°`;
    case "pct":
      return `${value.toFixed(0)}%`;
    case "rate":
      return rate(value, settings.rateUnit).split(" ")[0] + rate(value, settings.rateUnit).split(" ")[1][0];
    case "ghz":
      return value.toFixed(1);
    default:
      return value.toFixed(0);
  }
}

/** Smallest vertical span of a chart, so noise does not look like a spike. */
export function minSpan(key: string): number {
  switch (kindOf(key)) {
    case "temp":
    case "watt":
      return 20;
    case "pct":
      return 25;
    case "rate":
      return 100_000;
    case "mhz":
      return 400;
    case "rpm":
      return 300;
    default:
      return 1;
  }
}

export function limitFor(key: string, settings: Settings): number | undefined {
  if (key.startsWith("cpu.") && key.endsWith("tempC")) return settings.cpuThresholdC;
  if (key === "gpu.tempC") return settings.gpuThresholdC;
  if (key.startsWith("storage.") && key.endsWith("C")) return settings.storageThresholdC;
  return undefined;
}

/** Status colour for heat and pressure; everything else stays grey. */
export function metricColor(key: string, value: number | null, settings: Settings): string {
  const limit = limitFor(key, settings);
  if (limit != null) return STATUS_COLOR[tempStatus(value, limit)];
  if (key === "memory.usedPct") return STATUS_COLOR[usageStatus(value)];
  return "var(--color-ink-2)";
}

export const RULE_METRICS: [string, string][] = [
  ["cpu.tempC", "CPU temperature"],
  ["cpu.loadPct", "CPU load"],
  ["cpu.powerW", "CPU power"],
  ["gpu.tempC", "GPU temperature"],
  ["gpu.hotspotC", "GPU hotspot"],
  ["gpu.memTempC", "GPU memory temp"],
  ["gpu.loadPct", "GPU load"],
  ["gpu.powerW", "GPU power"],
  ["gpu.fanRpm", "GPU fan speed"],
  ["memory.usedPct", "Memory use"],
  ["storage.hottestC", "Drive temperature"],
  ["net.downBps", "Download rate"],
  ["net.upBps", "Upload rate"],
];

export const metricLabel = (key: string) => RULE_METRICS.find(([k]) => k === key)?.[1] ?? key;

/** Rules store °C and bytes/s; these convert to and from what is typed. */
export function ruleUnit(key: string, settings: Settings): string {
  switch (kindOf(key)) {
    case "temp":
      return unitLabel(settings.unit);
    case "pct":
      return "%";
    case "rate":
      return settings.rateUnit === "bits" ? "Mbps" : "MB/s";
    case "watt":
      return "W";
    case "rpm":
      return "RPM";
    default:
      return "";
  }
}

const rateScale = (unit: RateUnit) => (unit === "bits" ? 125_000 : 1_000_000);

export function toRuleValue(key: string, typed: number, settings: Settings): number {
  if (kindOf(key) === "temp") return fromUnit(typed, settings.unit);
  if (kindOf(key) === "rate") return typed * rateScale(settings.rateUnit);
  return typed;
}

export function fromRuleValue(key: string, stored: number, settings: Settings): number {
  if (kindOf(key) === "temp") return toUnit(stored, settings.unit);
  if (kindOf(key) === "rate") return stored / rateScale(settings.rateUnit);
  return stored;
}

export function ruleDefault(key: string): number {
  switch (kindOf(key)) {
    case "temp":
      return 85;
    case "pct":
      return 95;
    case "rate":
      return 50_000_000;
    case "watt":
      return 150;
    default:
      return 2000;
  }
}
