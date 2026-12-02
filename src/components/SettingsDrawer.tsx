import { Bell, X } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { fromUnit, toUnit, unitLabel } from "../lib/format";
import { api } from "../lib/ipc";
import type { Settings, Unit } from "../lib/types";
import { Segmented } from "./ui";

interface Props {
  open: boolean;
  settings: Settings;
  autostart: boolean;
  onChange: (patch: Partial<Settings>) => void;
  onAutostart: (enabled: boolean) => Promise<void>;
  onClose: () => void;
}

function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section>
      <h3 className="mb-1.5 px-1 font-mono text-[10.5px] tracking-wide text-ink-3 uppercase">{title}</h3>
      <div className="well flex flex-col gap-3 p-3">{children}</div>
    </section>
  );
}

function Row({ label, hint, children }: { label: string; hint?: string; children: ReactNode }) {
  return (
    <div className="flex items-center justify-between gap-3">
      <div>
        <div className="text-[13px]">{label}</div>
        {hint && <div className="text-[11px] leading-snug text-ink-3">{hint}</div>}
      </div>
      {children}
    </div>
  );
}

/** Segmented controls sit inside wells, so they get the shell colour as a track. */
function Choice(props: Parameters<typeof Segmented<string | number>>[0]) {
  return (
    <div className="rounded-control border border-line [&>div]:bg-shell">
      <Segmented {...props} />
    </div>
  );
}

function Toggle({ checked, onChange, label }: { checked: boolean; onChange: (v: boolean) => void; label: string }) {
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

function Threshold({ label, celsius, unit, onCommit }: { label: string; celsius: number; unit: Unit; onCommit: (c: number) => void }) {
  // Dragging only updates local state; the value is saved on release.
  const [draft, setDraft] = useState(celsius);
  useEffect(() => setDraft(celsius), [celsius]);
  const commit = () => draft !== celsius && onCommit(draft);

  return (
    <label className="block">
      <div className="flex justify-between text-[13px]">
        <span>{label}</span>
        <span className="font-mono text-xs text-ink-2 tabular-nums">
          {toUnit(draft, unit).toFixed(0)} {unitLabel(unit)}
        </span>
      </div>
      <input
        type="range"
        className="mt-1 w-full accent-ok"
        min={Math.round(toUnit(40, unit))}
        max={Math.round(toUnit(110, unit))}
        value={Math.round(toUnit(draft, unit))}
        onChange={(e) => setDraft(fromUnit(Number(e.target.value), unit))}
        onPointerUp={commit}
        onKeyUp={commit}
        onBlur={commit}
      />
    </label>
  );
}

export function SettingsDrawer({ open, settings, autostart, onChange, onAutostart, onClose }: Props) {
  const [message, setMessage] = useState<string | null>(null);
  const [port, setPort] = useState(String(settings.lhmPort));
  useEffect(() => setPort(String(settings.lhmPort)), [settings.lhmPort]);

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && onClose();
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open, onClose]);

  const commitPort = () => {
    const value = Number(port);
    if (Number.isInteger(value) && value >= 0 && value <= 65535) onChange({ lhmPort: value });
    else setPort(String(settings.lhmPort));
  };

  return (
    <div className={`absolute inset-x-0 top-11 bottom-0 z-10 ${open ? "" : "pointer-events-none"}`} inert={!open}>
      <div className={`absolute inset-0 bg-black/60 transition-opacity duration-200 ${open ? "opacity-100" : "opacity-0"}`} onClick={onClose} />
      <aside
        role="dialog"
        aria-label="Settings"
        className={`panel absolute inset-y-2 right-2 w-80 border-line! transition duration-200 ease-out ${
          open ? "translate-x-0" : "invisible translate-x-[110%]"
        }`}
      >
        <div className="flex items-center justify-between px-2.5 py-1.5">
          <h2 className="text-[13px] font-medium">Settings</h2>
          <button type="button" aria-label="Close settings" onClick={onClose} className="rounded-control p-1 text-ink-2 hover:bg-raised hover:text-ink">
            <X size={14} />
          </button>
        </div>
        <div className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto pt-1">
          <Section title="Display">
            <Row label="Temperature unit">
              <Choice label="Temperature unit" value={settings.unit} options={[["c", "°C"], ["f", "°F"]]} onChange={(v) => onChange({ unit: v as Unit })} />
            </Row>
            <Row label="Polling rate" hint="Milliseconds">
              <Choice label="Polling rate" value={settings.pollMs} options={[[500, "500"], [1000, "1000"], [2000, "2000"]]} onChange={(v) => onChange({ pollMs: Number(v) })} />
            </Row>
            <Row label="Glance bar dock">
              <Choice label="Glance bar dock" value={settings.glanceDock} options={[["top", "Top"], ["bottom", "Bottom"]]} onChange={(v) => onChange({ glanceDock: v as Settings["glanceDock"] })} />
            </Row>
            <Row label="Tray icon shows">
              <Choice label="Tray icon source" value={settings.traySource} options={[["auto", "Auto"], ["cpu", "CPU"], ["gpu", "GPU"]]} onChange={(v) => onChange({ traySource: v as Settings["traySource"] })} />
            </Row>
          </Section>

          <Section title="Alerts">
            <Row label="Notifications" hint="Sent after three hot readings in a row.">
              <Toggle label="Temperature notifications" checked={settings.alertsEnabled} onChange={(alertsEnabled) => onChange({ alertsEnabled })} />
            </Row>
            <Threshold label="CPU limit" celsius={settings.cpuThresholdC} unit={settings.unit} onCommit={(cpuThresholdC) => onChange({ cpuThresholdC })} />
            <Threshold label="GPU limit" celsius={settings.gpuThresholdC} unit={settings.unit} onCommit={(gpuThresholdC) => onChange({ gpuThresholdC })} />
            <Threshold label="Drive limit" celsius={settings.storageThresholdC} unit={settings.unit} onCommit={(storageThresholdC) => onChange({ storageThresholdC })} />
            <button
              type="button"
              className="flex items-center justify-center gap-1.5 rounded-control border border-line bg-raised py-1.5 text-xs transition hover:border-line-strong active:scale-[0.98]"
              onClick={() =>
                api.testNotification().then(
                  () => setMessage(null),
                  (e) => setMessage(String(e)),
                )
              }
            >
              <Bell size={12} /> Send test notification
            </button>
          </Section>

          <Section title="System">
            <Row label="Launch at startup">
              <Toggle label="Launch at startup" checked={autostart} onChange={(v) => onAutostart(v).then(() => setMessage(null), (e) => setMessage(String(e)))} />
            </Row>
            <Row label="Minimize to tray on close">
              <Toggle label="Minimize to tray on close" checked={settings.minimizeToTray} onChange={(minimizeToTray) => onChange({ minimizeToTray })} />
            </Row>
          </Section>

          <Section title="Sensors">
            <Row label="Simulate missing sensors" hint="Fills gaps with fake values marked SIM. They never trigger alerts.">
              <Toggle label="Simulate missing sensors" checked={settings.simulateMissing} onChange={(simulateMissing) => onChange({ simulateMissing })} />
            </Row>
            <Row label="LibreHardwareMonitor port" hint="Its web server supplies CPU temperature on Windows. 0 turns this off.">
              <input
                aria-label="LibreHardwareMonitor port"
                inputMode="numeric"
                className="w-16 shrink-0 rounded-control border border-line bg-shell px-2 py-1 text-right font-mono text-xs tabular-nums outline-none focus:border-line-strong"
                value={port}
                onChange={(e) => setPort(e.target.value)}
                onBlur={commitPort}
                onKeyDown={(e) => e.key === "Enter" && commitPort()}
              />
            </Row>
          </Section>
          {message && <p className="px-1 text-xs text-hot">{message}</p>}
        </div>
      </aside>
    </div>
  );
}
