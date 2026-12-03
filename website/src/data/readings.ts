// Every figure in the previews comes from readings.json: one session recorded by
// Thermion on real hardware. Do not hand-edit values; record a new session.
import data from "./readings.json";

export const R = data;

export const recordedLabel = new Date(`${data.recordedOn}T00:00:00Z`).toLocaleDateString("en-GB", {
  day: "numeric",
  month: "short",
  year: "numeric",
  timeZone: "UTC",
});

/** The Balanced preset from the app's cooling view: `[°C, fan %]`. */
export const BALANCED_CURVE: [number, number][] = [
  [30, 25],
  [50, 35],
  [70, 60],
  [90, 100],
];

export function dutyAt(tempC: number): number {
  const points = BALANCED_CURVE;
  if (tempC <= points[0][0]) return points[0][1];
  for (let i = 1; i < points.length; i++) {
    const [a, b] = [points[i - 1], points[i]];
    if (tempC <= b[0]) return a[1] + ((tempC - a[0]) / (b[0] - a[0])) * (b[1] - a[1]);
  }
  return points[points.length - 1][1];
}

export function rate(bytesPerSecond: number): string {
  if (bytesPerSecond < 1_000) return `${bytesPerSecond.toFixed(0)} B/s`;
  if (bytesPerSecond < 1_000_000) return `${(bytesPerSecond / 1_000).toFixed(0)} KB/s`;
  return `${(bytesPerSecond / 1_000_000).toFixed(1)} MB/s`;
}

export function uptime(seconds: number): string {
  return `${Math.floor(seconds / 3600)} h ${Math.floor((seconds % 3600) / 60)} m`;
}

/** SVG path through evenly spaced samples, scaled into the given box. */
export function linePath(
  values: number[],
  { x = 0, width, top = 0, height, min, max }: { x?: number; width: number; top?: number; height: number; min: number; max: number },
): string {
  const step = width / Math.max(1, values.length - 1);
  return values
    .map((value, i) => {
      const y = top + height - ((value - min) / (max - min || 1)) * height;
      return `${i ? "L" : "M"}${(x + i * step).toFixed(1)} ${y.toFixed(1)}`;
    })
    .join(" ");
}
