export type Status = "normal" | "warm" | "hot" | "unknown";

/** Warm starts 15 °C below the alert threshold, matching the tray icon. */
export function tempStatus(celsius: number | null | undefined, threshold: number): Status {
  if (celsius == null) return "unknown";
  if (celsius >= threshold) return "hot";
  return celsius >= threshold - 15 ? "warm" : "normal";
}

export function usageStatus(pct: number | null): Status {
  if (pct == null) return "unknown";
  if (pct >= 90) return "hot";
  return pct >= 75 ? "warm" : "normal";
}

export const STATUS_COLOR: Record<Status, string> = {
  normal: "var(--color-ok)",
  warm: "var(--color-warm)",
  hot: "var(--color-hot)",
  unknown: "var(--color-ink-3)",
};

/** Faint fill behind a status chip. */
export const STATUS_TINT: Record<Status, string> = {
  normal: "color-mix(in srgb, var(--color-ok) 12%, transparent)",
  warm: "color-mix(in srgb, var(--color-warm) 12%, transparent)",
  hot: "color-mix(in srgb, var(--color-hot) 14%, transparent)",
  unknown: "var(--color-raised)",
};
