import type { LucideIcon } from "lucide-react";
import type { ReactNode } from "react";
import { STATUS_COLOR, STATUS_TINT, type Status } from "../lib/status";

/** Two layers: a shell carrying the header, and an inset well carrying the data. */
export function Panel({
  icon: Icon,
  title,
  meta,
  aside,
  children,
  className = "",
}: {
  icon: LucideIcon;
  title: string;
  meta?: string;
  aside?: ReactNode;
  children: ReactNode;
  className?: string;
}) {
  return (
    <section className={`panel transition-colors duration-150 hover:border-line ${className}`}>
      <header className="flex items-center gap-2.5 px-2 pt-1 pb-2">
        <span className="grid size-8 shrink-0 place-items-center rounded-control border border-dashed border-line-strong">
          <Icon size={15} strokeWidth={1.5} className="text-ink" />
        </span>
        <div className="min-w-0 flex-1">
          <h2 className="text-[13px] leading-tight font-medium">{title}</h2>
          <p className="truncate font-mono text-[10.5px] leading-snug text-ink-3" title={meta}>
            {meta}
          </p>
        </div>
        {aside}
      </header>
      <div className="well flex min-h-0 flex-1 flex-col gap-2.5 p-3">{children}</div>
    </section>
  );
}

const STATUS_TEXT: Record<Status, string> = {
  normal: "Normal",
  warm: "Warm",
  hot: "High",
  unknown: "No data",
};

export function Dot({ status, className = "" }: { status: Status; className?: string }) {
  return (
    <span
      className={`inline-block size-1.5 shrink-0 rounded-full ${className}`}
      style={{ background: STATUS_COLOR[status] }}
    />
  );
}

/** Colour is always paired with a word or a number. */
export function Chip({ status, children }: { status: Status; children: ReactNode }) {
  return (
    <span
      className="flex shrink-0 items-center gap-1.5 rounded-chip px-2 py-1 font-mono text-[11px] leading-none tabular-nums"
      style={{ background: STATUS_TINT[status], color: STATUS_COLOR[status] }}
    >
      <Dot status={status} />
      {children}
    </span>
  );
}

export function StatusChip({ status, labels }: { status: Status; labels?: Partial<Record<Status, string>> }) {
  return <Chip status={status}>{labels?.[status] ?? STATUS_TEXT[status]}</Chip>;
}

export function Sim({ show }: { show: boolean }) {
  if (!show) return null;
  return (
    <span
      className="ml-1.5 inline-block rounded border border-dashed border-line-strong px-1 align-middle font-mono text-[9px] leading-[13px] text-ink-3"
      title="Simulated: this sensor is not available on this system"
    >
      SIM
    </span>
  );
}

/** A label/value line; `swatch` keys it to a mark in a chart or gauge. */
export function Readout({
  label,
  value,
  unit,
  swatch,
  simulated = false,
}: {
  label: string;
  value: string;
  unit?: string;
  swatch?: string;
  simulated?: boolean;
}) {
  return (
    <div className="flex items-center gap-2 border-b border-dashed border-line py-[5px] last:border-b-0">
      {swatch && <span className="size-2 shrink-0 rounded-[2px]" style={{ background: swatch }} />}
      <span className="truncate text-xs text-ink-2">
        {label}
        <Sim show={simulated} />
      </span>
      <span className="ml-auto shrink-0 font-mono text-[13px] tabular-nums">
        {value}
        {unit && <span className="ml-1 text-[10.5px] text-ink-3">{unit}</span>}
      </span>
    </div>
  );
}

/** Compact stat for the strip along the bottom of a well. */
export function Stat({ label, value, simulated = false }: { label: string; value: string; simulated?: boolean }) {
  return (
    <div className="min-w-0">
      <div className="truncate text-[11px] text-ink-3">
        {label}
        <Sim show={simulated} />
      </div>
      <div className="truncate font-mono text-xs tabular-nums">{value}</div>
    </div>
  );
}

export function TickBar({ pct, color = "var(--color-ink-2)", label, className = "h-2.5" }: { pct: number | null; color?: string; label: string; className?: string }) {
  const value = Math.min(100, Math.max(0, pct ?? 0));
  return (
    <div
      className={`ticks relative text-tick ${className}`}
      role="meter"
      aria-label={label}
      aria-valuenow={Math.round(value)}
      aria-valuemin={0}
      aria-valuemax={100}
    >
      {/* Clipped rather than resized, so lit ticks stay aligned with the track. */}
      <div className="ticks absolute inset-0" style={{ color, clipPath: `inset(0 ${100 - value}% 0 0)` }} />
    </div>
  );
}

export function Segmented<T extends string | number>({
  value,
  options,
  onChange,
  label,
}: {
  value: T;
  options: [T, string][];
  onChange: (v: T) => void;
  label: string;
}) {
  return (
    <div role="radiogroup" aria-label={label} className="flex shrink-0 rounded-control bg-well p-0.5">
      {options.map(([option, text]) => (
        <button
          key={option}
          type="button"
          role="radio"
          aria-checked={value === option}
          onClick={() => onChange(option)}
          className={`rounded-chip px-2.5 py-1 font-mono text-[11px] tabular-nums transition-colors duration-150 ${
            value === option ? "bg-raised text-ink" : "text-ink-3 hover:text-ink"
          }`}
        >
          {text}
        </button>
      ))}
    </div>
  );
}
