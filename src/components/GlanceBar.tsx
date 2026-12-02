import { Lock, LockOpen, Maximize2, Move, X, type LucideIcon } from "lucide-react";
import { useEffect, useRef } from "react";
import { GLANCE_METRICS } from "../lib/glance";
import { api } from "../lib/ipc";
import { STATUS_COLOR } from "../lib/status";
import type { Dock, Settings, Snapshot } from "../lib/types";
import { Dot, Sim } from "./ui";

function Value({ id, snapshot, settings }: { id: string; snapshot: Snapshot | null; settings: Settings }) {
  const metric = GLANCE_METRICS[id];
  if (!metric) return null;
  const reading = snapshot ? metric.read(snapshot, settings) : null;
  const text = settings.glanceStyle === "text";
  const vertical = settings.glanceStyle === "vertical";
  // The two rates do not fit side by side in the narrow vertical dock.
  const lines = vertical && id === "net" ? (reading?.value.split(" ↑") ?? ["–"]) : null;

  return (
    // Children ignore the pointer so the whole bar acts as a drag handle.
    <div className={`pointer-events-none flex items-center gap-1.5 whitespace-nowrap ${vertical ? "w-full" : ""}`}>
      {!text && <Dot status={reading?.status ?? "unknown"} />}
      <span className={`text-[11px] ${text ? "font-mono" : "text-ink-2"}`}>{metric.label}</span>
      <span
        className={`font-mono text-[13px] font-medium tabular-nums ${vertical ? "ml-auto text-right" : ""}`}
        style={{
          minWidth: vertical ? undefined : `${metric.width}ch`,
          color: text && reading?.status && reading.status !== "normal" ? STATUS_COLOR[reading.status] : undefined,
        }}
      >
        {lines ? (
          <span className="block text-[11px] leading-tight">
            {lines[0]}
            {lines[1] && <span className="block">↑{lines[1]}</span>}
          </span>
        ) : (
          (reading?.value ?? "–")
        )}
      </span>
      <Sim show={!!reading?.simulated} />
    </div>
  );
}

function IconButton({ icon: Icon, label, onClick }: { icon: LucideIcon; label: string; onClick: () => void }) {
  return (
    <button
      type="button"
      title={label}
      aria-label={label}
      onClick={onClick}
      className="grid size-6 place-items-center rounded-chip text-ink-2 transition hover:bg-raised hover:text-ink active:scale-90"
    >
      <Icon size={13} strokeWidth={1.5} />
    </button>
  );
}

const NEXT_DOCK: Record<Dock, Dock> = { top: "bottom", bottom: "top", left: "right", right: "left" };

export function GlanceBar({ snapshot, settings, onChange }: { snapshot: Snapshot | null; settings: Settings; onChange: (patch: Partial<Settings>) => void }) {
  const box = useRef<HTMLDivElement>(null);
  const style = settings.glanceStyle;
  const vertical = style === "vertical";
  const text = style === "text";
  const locked = settings.glanceLocked;

  // The window follows its content, whichever metrics and style are chosen.
  useEffect(() => {
    const element = box.current;
    if (!element) return;
    const observer = new ResizeObserver(() => {
      const { width, height } = element.getBoundingClientRect();
      api.resizeGlance(Math.ceil(width), Math.ceil(height));
    });
    observer.observe(element);
    return () => observer.disconnect();
  }, [style]);

  const surface = text ? "glance-text" : "border border-line bg-canvas/70";
  const shape = vertical
    ? "w-[152px] flex-col items-stretch gap-2 px-2.5 py-2.5"
    : `w-max items-center gap-3 ${text ? "h-7 px-2" : "h-11 px-3"}`;

  return (
    <div ref={box} data-tauri-drag-region="deep" className={`group flex select-none ${surface} ${shape}`}>
      {settings.glanceMetrics.map((id, i) => (
        <div key={id} className={vertical ? "contents" : "flex items-center gap-3"}>
          {i > 0 && !text && (
            <span className={`pointer-events-none border-dashed border-line-strong ${vertical ? "border-t" : "h-4 border-l"}`} />
          )}
          <Value id={id} snapshot={snapshot} settings={settings} />
        </div>
      ))}
      {locked ? (
        <Lock size={11} strokeWidth={1.5} className={`pointer-events-none shrink-0 text-ink-3 ${vertical ? "self-center" : ""}`} aria-label="Click-through is on" />
      ) : (
        <div className={`flex items-center ${vertical ? "justify-between" : ""} ${text ? "opacity-0 transition-opacity group-hover:opacity-100 focus-within:opacity-100" : ""}`}>
          <IconButton icon={Move} label={`Dock to ${NEXT_DOCK[settings.glanceDock]}`} onClick={() => onChange({ glanceDock: NEXT_DOCK[settings.glanceDock] })} />
          <IconButton icon={LockOpen} label="Lock (unlock from the tray)" onClick={() => onChange({ glanceLocked: true })} />
          <IconButton icon={Maximize2} label="Open dashboard" onClick={() => api.setGlance(false)} />
          <IconButton icon={X} label={settings.minimizeToTray ? "Close to tray" : "Quit"} onClick={api.closeWindow} />
        </div>
      )}
    </div>
  );
}
