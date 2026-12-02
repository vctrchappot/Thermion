import { useId, useLayoutEffect, useRef, useState, type PointerEvent } from "react";
import { HISTORY_MS } from "../hooks/useThermion";
import { duration } from "../lib/format";

export interface Sample {
  t: number;
  v: number | null;
  /** Extremes behind a downsampled point; drawn as a faint band. */
  lo?: number;
  hi?: number;
}

interface Props {
  samples: Sample[];
  color: string;
  /** Formats a raw value for the axis labels and tooltip. */
  format: (value: number) => string;
  label: string;
  /** Smallest vertical range, so sensor noise does not look like a spike. */
  minSpan?: number;
  threshold?: number;
  dashed?: boolean;
  className?: string;
  windowMs?: number;
}

/** Room on the right for the axis labels. */
const GUTTER = 34;
/** A pause longer than this breaks the line instead of bridging it. */
const GAP_MS = 5_000;

/** Single-series area chart over a time window, drawn as plain SVG. */
export function Sparkline({
  samples,
  color,
  format,
  label,
  minSpan = 20,
  threshold,
  dashed = false,
  className = "",
  windowMs = HISTORY_MS,
}: Props) {
  const box = useRef<HTMLDivElement>(null);
  const [{ width, height }, setSize] = useState({ width: 0, height: 0 });
  const [hoverX, setHoverX] = useState<number | null>(null);
  const gradient = useId();

  useLayoutEffect(() => {
    const element = box.current;
    if (!element) return;
    const observer = new ResizeObserver(([entry]) =>
      setSize({ width: entry.contentRect.width, height: entry.contentRect.height }),
    );
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  const values = samples.flatMap((s) => (s.v == null ? [] : [s.v]));
  const low = values.length ? Math.min(...samples.flatMap((s) => (s.v == null ? [] : [s.lo ?? s.v]))) : 0;
  const high = values.length ? Math.max(...samples.flatMap((s) => (s.v == null ? [] : [s.hi ?? s.v]))) : minSpan;
  const pad = Math.max((minSpan - (high - low)) / 2, (high - low) * 0.12);
  // None of the readings can be negative, so neither can the axis.
  const min = Math.max(0, Math.floor(low - pad));
  const max = Math.ceil(high + pad);

  const now = samples.length ? samples[samples.length - 1].t : 0;
  const plot = Math.max(0, width - GUTTER);
  const x = (t: number) => plot - ((now - t) / windowMs) * plot;
  const gap = Math.max(GAP_MS, windowMs / 80);
  const banded = samples.filter((s) => s.v != null && s.lo != null && s.hi != null && s.hi > s.lo);
  const y = (v: number) => 4 + (1 - (v - min) / (max - min || 1)) * (height - 8);

  const segments: { x: number; y: number }[][] = [];
  let previous: number | null = null;
  for (const sample of samples) {
    if (sample.v == null) {
      previous = null;
      continue;
    }
    if (previous == null || sample.t - previous > gap) segments.push([]);
    segments[segments.length - 1].push({ x: x(sample.t), y: y(sample.v) });
    previous = sample.t;
  }

  let hover: Sample | null = null;
  if (hoverX != null) {
    for (const s of samples) {
      if (s.v != null && (!hover || Math.abs(x(s.t) - hoverX) < Math.abs(x(hover.t) - hoverX))) {
        hover = s;
      }
    }
  }

  const onMove = (event: PointerEvent<HTMLDivElement>) =>
    setHoverX(event.clientX - event.currentTarget.getBoundingClientRect().left);

  return (
    <div
      ref={box}
      className={`relative min-h-10 overflow-hidden ${className}`}
      onPointerMove={onMove}
      onPointerLeave={() => setHoverX(null)}
      role="img"
      aria-label={
        values.length
          ? `${label}, last ${duration(windowMs / 1000)}: ${format(low)} to ${format(high)}`
          : `${label}: no data`
      }
    >
      {width > 0 && height > 0 && (
        <svg width={width} height={height} className="absolute inset-0 block">
          <defs>
            <linearGradient id={gradient} x1="0" y1="0" x2="0" y2="1">
              <stop offset="0" stopColor={color} stopOpacity="0.18" />
              <stop offset="1" stopColor={color} stopOpacity="0" />
            </linearGradient>
          </defs>
          {[4, height / 2, height - 4].map((line) => (
            <line key={line} x1="0" x2={plot} y1={line} y2={line} stroke="var(--color-line)" strokeDasharray="1 4" />
          ))}
          {threshold != null && threshold > min && threshold < max && (
            <line x1="0" x2={plot} y1={y(threshold)} y2={y(threshold)} stroke="var(--color-ink-3)" strokeDasharray="4 4" />
          )}
          {banded.map((s) => (
            <line
              key={s.t}
              x1={x(s.t)}
              x2={x(s.t)}
              y1={y(s.lo!)}
              y2={y(s.hi!)}
              stroke={color}
              strokeOpacity="0.22"
              strokeWidth={Math.max(1, plot / 240)}
            />
          ))}
          {segments.map((points, i) => {
            const line = points.map((p) => `${p.x.toFixed(1)},${p.y.toFixed(1)}`).join(" L");
            const first = points[0].x.toFixed(1);
            const last = points[points.length - 1].x.toFixed(1);
            return (
              <g key={i}>
                <path d={`M${first},${height} L${line} L${last},${height} Z`} fill={`url(#${gradient})`} />
                <path
                  d={`M${line}`}
                  fill="none"
                  stroke={color}
                  strokeWidth="1.5"
                  strokeLinejoin="round"
                  strokeLinecap="round"
                  strokeDasharray={dashed ? "3 4" : undefined}
                />
              </g>
            );
          })}
          {hover?.v != null && (
            <g>
              <line x1={x(hover.t)} x2={x(hover.t)} y1="0" y2={height} stroke="var(--color-line-strong)" />
              <circle cx={x(hover.t)} cy={y(hover.v)} r="4" fill="var(--color-ink)" stroke="var(--color-well)" strokeWidth="2" />
            </g>
          )}
        </svg>
      )}
      {values.length > 0 && (
        <div className="pointer-events-none absolute inset-y-0 right-0 flex flex-col justify-between font-mono text-[10px] leading-none text-ink-3 tabular-nums">
          <span>{format(max)}</span>
          <span>{format(min)}</span>
        </div>
      )}
      {hover?.v != null && (
        <div
          className="pointer-events-none absolute top-0 rounded-control border border-line-strong bg-sheet px-2 py-1 font-mono text-[11px] whitespace-nowrap tabular-nums"
          style={x(hover.t) > plot / 2 ? { right: width - x(hover.t) + 8 } : { left: x(hover.t) + 8 }}
        >
          {format(hover.v)}
          <span className="ml-2 text-ink-3">
            {now - hover.t < 60_000 ? `${Math.round((now - hover.t) / 1000)}s` : duration((now - hover.t) / 1000)} ago
          </span>
        </div>
      )}
    </div>
  );
}
