import type { RateUnit, Unit } from "./types";

export const DASH = "–";

export function toUnit(celsius: number, unit: Unit): number {
  return unit === "f" ? (celsius * 9) / 5 + 32 : celsius;
}

export function fromUnit(value: number, unit: Unit): number {
  return unit === "f" ? ((value - 32) * 5) / 9 : value;
}

export const unitLabel = (unit: Unit) => (unit === "f" ? "°F" : "°C");

export function temp(celsius: number | null | undefined, unit: Unit): string {
  return celsius == null ? DASH : toUnit(celsius, unit).toFixed(0);
}

export function num(value: number | null | undefined, digits = 0): string {
  return value == null ? DASH : value.toFixed(digits);
}

/** Decimal steps, as network and drive vendors count them. */
export function rate(bytesPerSecond: number | null | undefined, unit: RateUnit): string {
  if (bytesPerSecond == null) return DASH;
  const units = unit === "bits" ? ["bps", "Kbps", "Mbps", "Gbps"] : ["B/s", "KB/s", "MB/s", "GB/s"];
  let value = Math.max(0, bytesPerSecond) * (unit === "bits" ? 8 : 1);
  let i = 0;
  while (value >= 999.5 && i < units.length - 1) {
    value /= 1000;
    i++;
  }
  return `${value.toFixed(i === 0 || value >= 100 ? 0 : 1)} ${units[i]}`;
}

export function capacity(gb: number): string {
  return gb >= 1000 ? `${(gb / 1024).toFixed(2)} TB` : `${gb.toFixed(0)} GB`;
}

export function bytes(value: number): string {
  const mb = value / 1024 ** 2;
  return mb >= 1024 ? `${(mb / 1024).toFixed(1)} GB` : `${mb.toFixed(0)} MB`;
}

export function percent(used: number | null, total: number | null): number | null {
  return used == null || !total ? null : (used / total) * 100;
}

/** `3d 4h`, `4h 12m`, `12m 05s` */
export function duration(seconds: number | null | undefined): string {
  if (seconds == null) return DASH;
  const s = Math.max(0, Math.floor(seconds));
  const days = Math.floor(s / 86_400);
  const hours = Math.floor((s % 86_400) / 3600);
  const minutes = Math.floor((s % 3600) / 60);
  if (days) return `${days}d ${hours}h`;
  if (hours) return `${hours}h ${minutes}m`;
  return `${minutes}m ${String(s % 60).padStart(2, "0")}s`;
}
