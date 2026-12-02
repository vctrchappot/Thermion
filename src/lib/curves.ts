import type { CoolingProfile, CurvePoint } from "./types";

const curve = (...points: [number, number][]): CurvePoint[] => points.map(([tempC, pct]) => ({ tempC, pct }));

export const MIN_TEMP = 20;
export const MAX_TEMP = 100;
/** At and above this temperature every curve runs the fan flat out. */
export const FULL_SPEED_C = 90;
export const MAX_POINTS = 8;

export const PRESETS: Record<Exclude<CoolingProfile, "custom">, CurvePoint[]> = {
  silent: curve([30, 20], [55, 25], [70, 40], [80, 65], [90, 100]),
  balanced: curve([30, 25], [50, 35], [70, 60], [90, 100]),
  performance: curve([30, 40], [50, 55], [65, 75], [80, 95], [90, 100]),
};

/** Fan duty the curve asks for at a temperature. */
export function dutyAt(points: CurvePoint[], tempC: number): number {
  if (!points.length) return 0;
  if (tempC <= points[0].tempC) return points[0].pct;
  for (let i = 1; i < points.length; i++) {
    const [a, b] = [points[i - 1], points[i]];
    if (tempC <= b.tempC) return a.pct + ((tempC - a.tempC) / (b.tempC - a.tempC)) * (b.pct - a.pct);
  }
  return points[points.length - 1].pct;
}

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));

/**
 * Moves one point while keeping the curve valid: temperatures stay in order and
 * the fan never slows down as it gets hotter. Mirrors the checks in Rust.
 */
export function movePoint(points: CurvePoint[], index: number, tempC: number, pct: number): CurvePoint[] {
  const before = points[index - 1];
  const after = points[index + 1];
  const next = {
    tempC: Math.round(clamp(tempC, before ? before.tempC + 1 : MIN_TEMP, after ? after.tempC - 1 : MAX_TEMP)),
    pct: Math.round(clamp(pct, before?.pct ?? 0, after?.pct ?? 100)),
  };
  if (next.tempC >= FULL_SPEED_C) next.pct = 100;
  return points.map((p, i) => (i === index ? next : p));
}

/** Splits the widest gap; returns the same array if there is no room. */
export function addPoint(points: CurvePoint[]): CurvePoint[] {
  if (points.length >= MAX_POINTS) return points;
  let widest = 1;
  for (let i = 2; i < points.length; i++) {
    if (points[i].tempC - points[i - 1].tempC > points[widest].tempC - points[widest - 1].tempC) widest = i;
  }
  const [a, b] = [points[widest - 1], points[widest]];
  if (b.tempC - a.tempC < 2) return points;
  const tempC = Math.round((a.tempC + b.tempC) / 2);
  const added = { tempC, pct: Math.round(dutyAt(points, tempC)) };
  return [...points.slice(0, widest), added, ...points.slice(widest)];
}
