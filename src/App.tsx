import {
  Activity,
  BellRing,
  CircleDot,
  Cpu,
  Download,
  Fan,
  FolderOpen,
  Gauge,
  Gpu,
  HardDrive,
  Lock,
  MemoryStick,
  Network,
  Palette,
  PictureInPicture2,
  RotateCcw,
  Settings2,
  Timer,
  X,
} from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { CpuCard, GpuCard, MemoryCard, NetworkCard, StorageCard } from "./components/cards";
import { CommandPalette, type Command } from "./components/CommandPalette";
import { CoolingDialog } from "./components/Cooling";
import { GlanceBar } from "./components/GlanceBar";
import { defaultTab, InspectDrawer, type Tab, type Target } from "./components/Inspect";
import { SettingsDrawer, type SettingsTab } from "./components/SettingsDrawer";
import { Titlebar } from "./components/Titlebar";
import { useThermion } from "./hooks/useThermion";
import { duration } from "./lib/format";
import { api, inTauri, windowLabel } from "./lib/ipc";
import type { ExportFormat, Settings, Snapshot, Theme } from "./lib/types";

type View =
  | { kind: "inspect"; target: Target; tab: Tab }
  | { kind: "settings"; tab: SettingsTab }
  | { kind: "cooling" }
  | { kind: "palette" }
  | null;

interface Toast {
  text: string;
  folder: boolean;
}

function footnote(snapshot: Snapshot): string | null {
  const simulated = snapshot.simulated.length > 0;
  const noCpuTemp = snapshot.cpu.tempC == null || snapshot.simulated.includes("cpu.tempC");
  const parts = [];
  if (simulated) parts.push("SIM marks simulated values.");
  if (noCpuTemp) {
    parts.push(
      navigator.userAgent.includes("Windows")
        ? "For real CPU temperature, run LibreHardwareMonitor as administrator with its web server on."
        : "CPU temperature is not exposed on this system.",
    );
  }
  return parts.join(" ") || null;
}

function hostLine({ host }: Snapshot): string {
  const parts = [];
  if (host.uptimeS != null) parts.push(`Up ${duration(host.uptimeS)}`);
  const battery = host.battery;
  if (battery) {
    const state = battery.charging ? "charging" : battery.onAc ? "on AC" : "on battery";
    const watts = battery.watts == null || Math.abs(battery.watts) < 0.5 ? "" : ` ${Math.abs(battery.watts).toFixed(0)} W`;
    parts.push(`Battery ${battery.percent.toFixed(0)}% ${state}${watts}`);
  }
  return parts.join(" · ");
}

const THEMES: [Theme, string][] = [
  ["matte", "Matte dark"],
  ["oled", "Pure OLED black"],
  ["glass", "Translucent glass"],
  ["light", "Minimal light"],
];

export default function App() {
  const { snapshot, history, settings, autostart, recording, exportDir, error, update, toggleAutostart } = useThermion();
  const [view, setView] = useState<View>(null);
  const [toast, setToast] = useState<Toast | null>(null);
  const close = useCallback(() => setView(null), []);
  const main = windowLabel === "main";

  const inspect = useCallback((target: Target, tab = defaultTab(target)) => setView({ kind: "inspect", target, tab }), []);

  useEffect(() => {
    if (!main) return;
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && !e.altKey && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setView((v) => (v?.kind === "palette" ? null : { kind: "palette" }));
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [main]);

  // Top processes and video load cost extra, so Rust only collects them on demand.
  const wantsProcesses = view?.kind === "inspect" && view.tab === "processes";
  const wantsVideo = view?.kind === "inspect" && view.target === "gpu";
  useEffect(() => {
    if (inTauri && main) api.setWatch(wantsProcesses, wantsVideo);
  }, [wantsProcesses, wantsVideo, main]);

  useEffect(() => {
    if (!toast) return;
    const timer = setTimeout(() => setToast(null), 8000);
    return () => clearTimeout(timer);
  }, [toast]);

  const fail = useCallback((e: unknown) => setToast({ text: String(e), folder: false }), []);

  const record = useCallback(
    (format: ExportFormat | null) => {
      const request = format ? api.startRecording(format) : api.stopRecording();
      request.then((status) => {
        if (!format && status.path) setToast({ text: `Saved ${status.samples} samples to ${status.path}`, folder: true });
      }, fail);
    },
    [fail],
  );

  const exportHistory = useCallback(
    (format: ExportFormat) => api.exportHistory(format).then((path) => setToast({ text: `Saved ${path}`, folder: true }), fail),
    [fail],
  );

  if (!main) {
    return settings ? <GlanceBar snapshot={snapshot} settings={settings} onChange={update} /> : null;
  }

  const now = snapshot?.timestampMs ?? Date.now();
  const toggle = (next: NonNullable<View>) => setView((v) => (v?.kind === next.kind ? null : next));

  const commands = (s: Settings): Command[] => [
    ...(
      [
        ["cpu", "CPU", Cpu],
        ["gpu", "GPU", Gpu],
        ["memory", "Memory", MemoryStick],
        ["storage", "Storage", HardDrive],
        ["network", "Network", Network],
      ] as const
    ).map(([target, label, icon]) => ({ id: target, group: "View", label: `Inspect ${label}`, icon, run: () => inspect(target) })),
    { id: "processes", group: "View", label: "Show top processes", icon: Activity, run: () => inspect("cpu", "processes") },
    { id: "cooling", group: "View", label: "Cooling and fan curves", icon: Fan, run: () => setView({ kind: "cooling" }) },
    { id: "settings", group: "View", label: "Settings", icon: Settings2, run: () => setView({ kind: "settings", tab: "general" }) },
    { id: "alerts", group: "View", label: "Alert rules", icon: BellRing, run: () => setView({ kind: "settings", tab: "alerts" }) },
    { id: "glance-settings", group: "Glance", label: "Customise glance bar", icon: Settings2, run: () => setView({ kind: "settings", tab: "glance" }) },
    { id: "glance", group: "Glance", label: "Switch to glance bar", icon: PictureInPicture2, run: () => void api.setGlance(true) },
    {
      id: "lock",
      group: "Glance",
      label: "Toggle click-through lock",
      icon: Lock,
      hint: s.glanceLocked ? "On" : "Off",
      run: () => update({ glanceLocked: !s.glanceLocked }),
    },
    { id: "reset", group: "Session", label: "Reset min / max statistics", icon: RotateCcw, run: () => void api.resetStats().catch(fail) },
    ...(recording?.active
      ? [{ id: "stop", group: "Session", label: "Stop recording", icon: CircleDot, run: () => record(null) }]
      : (["csv", "json"] as const).map((format) => ({
          id: `record-${format}`,
          group: "Session",
          label: `Record session as ${format.toUpperCase()}`,
          icon: CircleDot,
          run: () => record(format),
        }))),
    ...(["csv", "json"] as const).map((format) => ({
      id: `export-${format}`,
      group: "Session",
      label: `Export last hour as ${format.toUpperCase()}`,
      icon: Download,
      run: () => void exportHistory(format),
    })),
    { id: "folder", group: "Session", label: "Open export folder", icon: FolderOpen, run: () => void api.openExportDir().catch(fail) },
    ...THEMES.map(([theme, label]) => ({
      id: `theme-${theme}`,
      group: "Theme",
      label,
      icon: Palette,
      hint: s.theme === theme ? "Active" : undefined,
      run: () => update({ theme }),
    })),
    {
      id: "unit",
      group: "Units",
      label: "Switch temperature unit",
      icon: Gauge,
      hint: s.unit === "c" ? "°C" : "°F",
      run: () => update({ unit: s.unit === "c" ? "f" : "c" }),
    },
    {
      id: "rate",
      group: "Units",
      label: "Switch transfer rate unit",
      icon: Gauge,
      hint: s.rateUnit === "bytes" ? "MB/s" : "Mbps",
      run: () => update({ rateUnit: s.rateUnit === "bytes" ? "bits" : "bytes" }),
    },
    ...[250, 500, 1000, 2000].map((pollMs) => ({
      id: `poll-${pollMs}`,
      group: "Polling",
      label: `Poll every ${pollMs} ms`,
      icon: Timer,
      hint: s.pollMs === pollMs ? "Active" : undefined,
      run: () => update({ pollMs }),
    })),
    { id: "close", group: "App", label: s.minimizeToTray ? "Close to tray" : "Quit", icon: X, run: () => void api.closeWindow() },
  ];

  return (
    <div className="relative flex h-screen flex-col overflow-hidden bg-canvas select-none">
      <Titlebar
        onPalette={() => toggle({ kind: "palette" })}
        onCooling={() => toggle({ kind: "cooling" })}
        onSettings={() => toggle({ kind: "settings", tab: "general" })}
        onStopRecording={() => record(null)}
        recording={recording}
        now={now}
        closesToTray={settings?.minimizeToTray ?? true}
      />
      {!snapshot || !settings ? (
        <p className="m-auto px-8 text-center text-sm text-ink-3">{error ?? "Reading sensors…"}</p>
      ) : (
        <>
          <main className="min-h-0 flex-1 overflow-y-auto p-3" inert={view != null}>
            <div className="grid min-h-full grid-cols-12 grid-rows-[minmax(326px,1.2fr)_minmax(268px,1fr)] gap-3">
              <div className="col-span-6 grid min-w-0">
                <CpuCard snapshot={snapshot} history={history} settings={settings} onInspect={() => inspect("cpu")} />
              </div>
              <div className="col-span-6 grid min-w-0">
                <GpuCard snapshot={snapshot} history={history} settings={settings} onInspect={() => inspect("gpu")} />
              </div>
              <div className="col-span-4 grid min-w-0">
                <MemoryCard snapshot={snapshot} history={history} settings={settings} onInspect={() => inspect("memory")} />
              </div>
              <div className="col-span-5 grid min-w-0">
                <StorageCard snapshot={snapshot} history={history} settings={settings} onInspect={() => inspect("storage")} />
              </div>
              <div className="col-span-3 grid min-w-0">
                <NetworkCard snapshot={snapshot} history={history} settings={settings} onInspect={() => inspect("network")} />
              </div>
            </div>
          </main>
          <footer className="flex shrink-0 items-center gap-3 border-t border-line-soft px-4 py-1.5 text-[11px] text-ink-3">
            <span className="min-w-0 flex-1 truncate" title={footnote(snapshot) ?? undefined}>
              {footnote(snapshot)}
            </span>
            <span className="shrink-0 font-mono text-[10.5px]">{hostLine(snapshot)}</span>
            <span className="shrink-0 font-mono text-[10.5px]">{snapshot.sources.join(" · ")}</span>
          </footer>

          {view?.kind === "inspect" && (
            <InspectDrawer
              key={view.target}
              target={view.target}
              tab={view.tab}
              snapshot={snapshot}
              settings={settings}
              onTab={(tab) => setView({ ...view, tab })}
              onClose={close}
              onExport={() => void exportHistory("csv")}
            />
          )}
          {view?.kind === "settings" && (
            <SettingsDrawer
              tab={view.tab}
              settings={settings}
              autostart={autostart}
              recording={recording}
              exportDir={exportDir}
              now={now}
              onTab={(tab) => setView({ kind: "settings", tab })}
              onChange={update}
              onAutostart={toggleAutostart}
              onRecord={record}
              onExport={(format) => void exportHistory(format)}
              onClose={close}
            />
          )}
          {view?.kind === "cooling" && <CoolingDialog snapshot={snapshot} settings={settings} onChange={update} onClose={close} />}
          {view?.kind === "palette" && <CommandPalette commands={commands(settings)} onClose={close} />}

          {toast && (
            <div role="status" className="sheet absolute right-3 bottom-9 z-30 max-w-[560px] flex-row! items-center gap-2 px-3! py-2!">
              <span className="min-w-0 flex-1 text-xs break-all">{toast.text}</span>
              {toast.folder && (
                <button type="button" onClick={() => void api.openExportDir().catch(fail)} className="shrink-0 rounded-chip px-2 py-1 text-xs text-ink-2 hover:bg-raised hover:text-ink">
                  Show folder
                </button>
              )}
              <button type="button" aria-label="Dismiss" onClick={() => setToast(null)} className="shrink-0 rounded-chip p-1 text-ink-3 hover:bg-raised hover:text-ink">
                <X size={12} />
              </button>
            </div>
          )}
        </>
      )}
    </div>
  );
}
