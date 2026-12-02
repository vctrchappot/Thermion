import type { ReactNode } from "react";

const TICKS = 54;
const SWEEP = 270;
const START = 135;
/** Scale of the dial, in °C. */
const MIN_C = 20;
const MAX_C = 110;

const tickAt = (celsius: number) => Math.round(((celsius - MIN_C) / (MAX_C - MIN_C)) * TICKS);

const GEOMETRY = Array.from({ length: TICKS }, (_, i) => {
  const angle = ((START + (i / (TICKS - 1)) * SWEEP) * Math.PI) / 180;
  const cos = Math.cos(angle);
  const sin = Math.sin(angle);
  return { x1: 50 + cos * 39, y1: 50 + sin * 39, x2: 50 + cos * 48, y2: 50 + sin * 48 };
});

/**
 * Segmented temperature dial. Lit ticks show the reading in its status colour;
 * the single bright tick marks the alert limit.
 */
export function TickGauge({
  celsius,
  limit,
  color,
  simulated,
  label,
  children,
}: {
  celsius: number | null;
  limit: number;
  color: string;
  simulated: boolean;
  label: string;
  children: ReactNode;
}) {
  const lit = celsius == null ? 0 : Math.min(TICKS, Math.max(1, tickAt(celsius)));
  const limitTick = Math.min(TICKS - 1, Math.max(0, tickAt(limit)));

  return (
    <div
      className="relative size-32 shrink-0"
      role="meter"
      aria-label={label}
      aria-valuenow={celsius == null ? undefined : Math.round(celsius)}
      aria-valuemin={MIN_C}
      aria-valuemax={MAX_C}
    >
      <svg viewBox="0 0 100 100" className="size-full">
        {GEOMETRY.map((line, i) => (
          <line
            key={i}
            {...line}
            strokeWidth="1.7"
            strokeLinecap="round"
            stroke={i < lit ? color : i === limitTick ? "var(--color-ink-2)" : "var(--color-tick)"}
            opacity={i < lit && simulated ? 0.45 : 1}
          />
        ))}
      </svg>
      <div className="absolute inset-0 flex flex-col items-center justify-center">{children}</div>
    </div>
  );
}
