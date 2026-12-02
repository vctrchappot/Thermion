import { Minus, PictureInPicture2, Settings2, Thermometer, X, type LucideIcon } from "lucide-react";
import { api } from "../lib/ipc";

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

export function Titlebar({ onOpenSettings, closesToTray }: { onOpenSettings: () => void; closesToTray: boolean }) {
  return (
    // "deep" lets the whole bar drag while buttons stay clickable.
    <div data-tauri-drag-region="deep" className="flex h-11 shrink-0 items-center gap-2 border-b border-line-soft pr-2 pl-3">
      <span className="grid size-6 place-items-center rounded-chip border border-dashed border-line-strong">
        <Thermometer size={13} strokeWidth={1.75} />
      </span>
      <span className="text-[13px] font-medium tracking-tight">Thermion</span>
      <div className="flex-1" />
      <Button icon={Settings2} label="Settings" onClick={onOpenSettings} />
      <Button icon={PictureInPicture2} label="Glance bar" onClick={() => api.setGlance(true)} />
      <span className="mx-1 h-4 w-px bg-line" />
      <Button icon={Minus} label="Minimize" onClick={api.minimize} />
      <Button icon={X} label={closesToTray ? "Close to tray" : "Quit"} onClick={api.closeWindow} danger />
    </div>
  );
}
