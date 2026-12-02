import type { Unit } from "./types";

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

export function rate(bytesPerSecond: number | null): string {
  if (bytesPerSecond == null) return DASH;
  const units = ["B/s", "KB/s", "MB/s", "GB/s"];
  let value = Math.max(0, bytesPerSecond);
  let i = 0;
  while (value >= 1000 && i < units.length - 1) {
    value /= 1024;
    i++;
  }
  return `${value.toFixed(i === 0 || value >= 100 ? 0 : 1)} ${units[i]}`;
}

export function capacity(gb: number): string {
  return gb >= 1000 ? `${(gb / 1024).toFixed(2)} TB` : `${gb.toFixed(0)} GB`;
}

export function percent(used: number | null, total: number | null): number | null {
  return used == null || !total ? null : (used / total) * 100;
}
