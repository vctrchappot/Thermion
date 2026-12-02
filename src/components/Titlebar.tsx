import { Fan, Minus, PictureInPicture2, Search, Settings2, Square, Thermometer, X, type LucideIcon } from "lucide-react";
import { duration } from "../lib/format";
import { api } from "../lib/ipc";
import type { Recording } from "../lib/types";

function Button({ icon: Icon, label, onClick, danger = false }: { icon: LucideIcon; label: string; onClick: () => void; danger?: boolean }) {
  return (
    <button
      type="button"
      title={label}
      aria-label={label}
      onClick={onClick}
      className={`grid h-7 w-8 place-items-center rounded-control text-ink-2 transition duration-150 active:scale-90 ${
        danger ? "hover:bg-hot/15 hover:text-hot" : "hover:bg-raised hover:text-ink"
      }`}
    >
      <Icon size={14} strokeWidth={1.5} />
    </button>
  );
}

export function Titlebar({
  onPalette,
  onCooling,
  onSettings,
  onStopRecording,
  recording,
  now,
  closesToTray,
}: {
  onPalette: () => void;
  onCooling: () => void;
  onSettings: () => void;
  onStopRecording: () => void;
  recording: Recording | null;
  now: number;
  closesToTray: boolean;
}) {
  return (
    // "deep" lets the whole bar drag while buttons stay clickable.
    <div data-tauri-drag-region="deep" className="relative z-20 flex h-11 shrink-0 items-center gap-2 border-b border-line-soft pr-2 pl-3">
      <span className="grid size-6 place-items-center rounded-chip border border-dashed border-line-strong">
        <Thermometer size={13} strokeWidth={1.75} />
      </span>
      <span className="text-[13px] font-medium tracking-tight">Thermion</span>
      <div className="flex-1" />
      {recording?.active && (
        <button
          type="button"
          onClick={onStopRecording}
          title="Stop recording"
          className="flex items-center gap-1.5 rounded-chip bg-hot/12 px-2 py-1 font-mono text-[11px] leading-none text-hot tabular-nums hover:bg-hot/20"
        >
          <span className="size-1.5 rounded-full bg-hot" />
          REC {duration((now - (recording.startedMs ?? now)) / 1000)}
          <Square size={10} fill="currentColor" />
        </button>
      )}
      <button
        type="button"
        onClick={onPalette}
        className="flex h-7 items-center gap-1.5 rounded-control border border-line-soft px-2 font-mono text-[11px] text-ink-3 transition duration-150 hover:border-line hover:text-ink"
        aria-label="Command palette"
        title="Command palette"
      >
        <Search size={12} strokeWidth={1.5} />
        {navigator.userAgent.includes("Mac") ? "⌘K" : "Ctrl K"}
      </button>
      <Button icon={Fan} label="Cooling" onClick={onCooling} />
      <Button icon={Settings2} label="Settings" onClick={onSettings} />
      <Button icon={PictureInPicture2} label="Glance bar" onClick={() => api.setGlance(true)} />
      <span className="mx-1 h-4 w-px bg-line" />
      <Button icon={Minus} label="Minimize" onClick={api.minimize} />
      <Button icon={X} label={closesToTray ? "Close to tray" : "Quit"} onClick={api.closeWindow} danger />
    </div>
  );
}
