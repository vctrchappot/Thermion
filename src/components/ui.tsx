import { ChevronRight, X, type LucideIcon } from "lucide-react";
import { useEffect, useRef, type MouseEvent, type ReactNode } from "react";
import { STATUS_COLOR, STATUS_TINT, type Status } from "../lib/status";

/** Clicks on these keep their own meaning inside a clickable panel. */
const CONTROLS = "button, input, select, a, [role=radiogroup]";

/** Two layers: a shell carrying the header, and an inset well carrying the data. */
export function Panel({
  icon: Icon,
  title,
  meta,
  aside,
  onInspect,
  children,
  className = "",
}: {
  icon: LucideIcon;
  title: string;
  meta?: string;
  aside?: ReactNode;
  /** Makes the whole panel open its detail view. */
  onInspect?: () => void;
  children: ReactNode;
  className?: string;
}) {
  const onClick = (event: MouseEvent<HTMLElement>) => {
    if (!(event.target as HTMLElement).closest(CONTROLS)) onInspect?.();
  };

  return (
    <section
      className={`panel group transition-colors duration-150 hover:border-line ${onInspect ? "cursor-pointer" : ""} ${className}`}
      onClick={onInspect && onClick}
    >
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
        {onInspect && (
          <button
            type="button"
            aria-label={`Inspect ${title}`}
            title={`Inspect ${title}`}
            onClick={onInspect}
            className="-ml-1 grid size-6 shrink-0 place-items-center rounded-chip text-ink-3 transition-colors duration-150 group-hover:text-ink hover:bg-raised"
          >
            <ChevronRight size={14} strokeWidth={1.5} />
          </button>
        )}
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
      <span className="ml-auto min-w-0 truncate pl-2 font-mono text-[13px] tabular-nums">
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

export function TickBar({
  pct,
  color = "var(--color-ink-2)",
  label,
  className = "h-2.5",
}: {
  pct: number | null;
  color?: string;
  label: string;
  className?: string;
}) {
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
  className = "bg-well",
}: {
  value: T;
  options: [T, string][];
  onChange: (v: T) => void;
  label: string;
  className?: string;
}) {
  return (
    <div role="radiogroup" aria-label={label} className={`flex shrink-0 rounded-control p-0.5 ${className}`}>
      {options.map(([option, text]) => (
        <button
          key={option}
          type="button"
          role="radio"
          aria-checked={value === option}
          onClick={() => onChange(option)}
          className={`flex-1 rounded-chip px-2.5 py-1 font-mono text-[11px] whitespace-nowrap tabular-nums transition-colors duration-150 ${
            value === option ? "bg-raised text-ink" : "text-ink-3 hover:text-ink"
          }`}
        >
          {text}
        </button>
      ))}
    </div>
  );
}

export function Toggle({ checked, onChange, label }: { checked: boolean; onChange: (v: boolean) => void; label: string }) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      onClick={() => onChange(!checked)}
      className={`h-5 w-9 shrink-0 rounded-full p-0.5 transition-colors duration-150 ${checked ? "bg-ok" : "bg-tick"}`}
    >
      <span className={`block size-4 rounded-full transition-transform duration-150 ${checked ? "translate-x-4 bg-canvas" : "bg-ink"}`} />
    </button>
  );
}

export function Button({
  icon: Icon,
  children,
  onClick,
  disabled,
  className = "",
}: {
  icon?: LucideIcon;
  children: ReactNode;
  onClick: () => void;
  disabled?: boolean;
  className?: string;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      disabled={disabled}
      className={`flex items-center justify-center gap-1.5 rounded-control border border-line bg-raised px-2.5 py-1.5 text-xs transition duration-150 hover:border-line-strong active:scale-[0.98] disabled:pointer-events-none disabled:opacity-40 ${className}`}
    >
      {Icon && <Icon size={12} strokeWidth={1.5} />}
      {children}
    </button>
  );
}

/** A titled group of settings or readings. */
export function Section({ title, aside, children }: { title: string; aside?: ReactNode; children: ReactNode }) {
  return (
    <section>
      <div className="mb-1.5 flex items-center justify-between gap-2 px-1">
        <h3 className="font-mono text-[10.5px] tracking-wide text-ink-3 uppercase">{title}</h3>
        {aside}
      </div>
      <div className="well flex flex-col gap-3 p-3">{children}</div>
    </section>
  );
}

const PLACEMENT = {
  right: "absolute inset-y-2 right-2 w-[560px] max-w-[calc(100%-16px)] starting:translate-x-6",
  narrow: "absolute inset-y-2 right-2 w-[372px] max-w-[calc(100%-16px)] starting:translate-x-6",
  center: "absolute inset-x-0 top-4 mx-auto max-h-[calc(100%-32px)] w-[700px] max-w-[calc(100%-32px)] starting:translate-y-3",
  top: "absolute inset-x-0 top-16 mx-auto max-h-[min(420px,calc(100%-80px))] w-[520px] max-w-[calc(100%-32px)] starting:-translate-y-2",
};

/**
 * Drawer or dialog below the titlebar. Mounted only while open; it eases in,
 * closes on Escape or a backdrop click and returns focus afterwards.
 */
export function Overlay({
  label,
  placement,
  onClose,
  title,
  header,
  children,
}: {
  label: string;
  placement: keyof typeof PLACEMENT;
  onClose: () => void;
  /** Omit for an overlay without a header row. */
  title?: ReactNode;
  header?: ReactNode;
  children: ReactNode;
}) {
  const box = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const previous = document.activeElement as HTMLElement | null;
    if (!box.current?.contains(document.activeElement)) box.current?.focus();
    return () => previous?.focus?.();
  }, []);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && onClose();
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  return (
    <div className="absolute inset-x-0 top-11 bottom-0 z-10">
      <div className="absolute inset-0 bg-black/55 transition-opacity duration-200 starting:opacity-0" onClick={onClose} />
      <div
        ref={box}
        role="dialog"
        aria-modal="true"
        aria-label={label}
        tabIndex={-1}
        className={`sheet transition duration-200 ease-out outline-none starting:opacity-0 ${PLACEMENT[placement]}`}
      >
        {title != null && (
          <div className="flex items-center gap-2 px-2.5 py-1.5">
            <h2 className="min-w-0 flex-1 truncate text-[13px] font-medium">{title}</h2>
            {header}
            <button
              type="button"
              aria-label={`Close ${label}`}
              onClick={onClose}
              className="rounded-control p-1 text-ink-2 hover:bg-raised hover:text-ink"
            >
              <X size={14} />
            </button>
          </div>
        )}
        {children}
      </div>
    </div>
  );
}
