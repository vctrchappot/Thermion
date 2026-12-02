import { ArrowDownToLine, ArrowUpToLine, Maximize2, X, type LucideIcon } from "lucide-react";
import { num, percent, temp } from "../lib/format";
import { api } from "../lib/ipc";
import { STATUS_COLOR, tempStatus, usageStatus, type Status } from "../lib/status";
import type { Settings, Snapshot } from "../lib/types";
import { Dot, Sim } from "./ui";

function Reading({
  label,
  status,
  primary,
  secondary,
  load,
  simulated,
}: {
  label: string;
  status: Status;
  primary: string;
  secondary?: string;
  load: number | null;
  simulated: boolean;
}) {
  return (
    // Children ignore the pointer so the whole bar acts as a drag handle.
    <div className="pointer-events-none flex items-center gap-1.5">
      <Dot status={status} />
      <span className="text-[11px] text-ink-2">{label}</span>
      <span className="font-mono text-[13px] font-medium tabular-nums">{primary}</span>
      {secondary && <span className="w-8 font-mono text-[11px] text-ink-2 tabular-nums">{secondary}</span>}
      <span className="ticks relative h-2.5 w-[29px] text-white/15">
        <span
          className="ticks absolute inset-0"
          style={{ color: STATUS_COLOR[status], clipPath: `inset(0 ${100 - Math.min(100, Math.max(0, load ?? 0))}% 0 0)` }}
        />
      </span>
      <Sim show={simulated} />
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
      className="grid size-6 place-items-center rounded-chip text-ink-2 transition hover:bg-white/10 hover:text-ink active:scale-90"
    >
      <Icon size={13} strokeWidth={1.5} />
    </button>
  );
}

export function GlanceBar({ snapshot, settings, onChange }: { snapshot: Snapshot | null; settings: Settings; onChange: (patch: Partial<Settings>) => void }) {
  const sim = (path: string) => !!snapshot?.simulated.includes(path);
  const ram = snapshot ? percent(snapshot.memory.usedGb, snapshot.memory.totalGb) : null;
  const top = settings.glanceDock === "top";

  return (
    <div data-tauri-drag-region className="flex h-screen items-center gap-3 border border-line bg-canvas/70 px-3 backdrop-blur-xl select-none">
      <Reading
        label="CPU"
        status={tempStatus(snapshot?.cpu.tempC, settings.cpuThresholdC)}
        primary={`${temp(snapshot?.cpu.tempC, settings.unit)}°`}
        secondary={`${num(snapshot?.cpu.loadPct)}%`}
        load={snapshot?.cpu.loadPct ?? null}
        simulated={sim("cpu.tempC")}
      />
      <span className="pointer-events-none h-4 border-l border-dashed border-line-strong" />
      <Reading
        label="GPU"
        status={tempStatus(snapshot?.gpu.tempC, settings.gpuThresholdC)}
        primary={`${temp(snapshot?.gpu.tempC, settings.unit)}°`}
        secondary={`${num(snapshot?.gpu.loadPct)}%`}
        load={snapshot?.gpu.loadPct ?? null}
        simulated={sim("gpu.tempC")}
      />
      <span className="pointer-events-none h-4 border-l border-dashed border-line-strong" />
      <Reading label="RAM" status={usageStatus(ram)} primary={`${num(ram)}%`} load={ram} simulated={sim("memory.usedGb")} />
      <div data-tauri-drag-region className="h-full flex-1" />
      <div className="flex items-center">
        <IconButton
          icon={top ? ArrowDownToLine : ArrowUpToLine}
          label={top ? "Dock to bottom" : "Dock to top"}
          onClick={() => onChange({ glanceDock: top ? "bottom" : "top" })}
        />
        <IconButton icon={Maximize2} label="Open dashboard" onClick={() => api.setGlance(false)} />
        <IconButton icon={X} label={settings.minimizeToTray ? "Close to tray" : "Quit"} onClick={api.closeWindow} />
      </div>
    </div>
  );
}
