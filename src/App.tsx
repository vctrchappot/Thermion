import { useCallback, useState } from "react";
import { CpuCard, GpuCard, MemoryCard, StorageCard } from "./components/cards";
import { GlanceBar } from "./components/GlanceBar";
import { SettingsDrawer } from "./components/SettingsDrawer";
import { Titlebar } from "./components/Titlebar";
import { useThermion } from "./hooks/useThermion";
import { windowLabel } from "./lib/ipc";
import type { Snapshot } from "./lib/types";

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

export default function App() {
  const { snapshot, history, settings, autostart, error, update, toggleAutostart } = useThermion();
  const [settingsOpen, setSettingsOpen] = useState(false);
  const closeSettings = useCallback(() => setSettingsOpen(false), []);

  if (windowLabel === "glance") {
    return settings ? <GlanceBar snapshot={snapshot} settings={settings} onChange={update} /> : null;
  }

  return (
    <div className="relative flex h-screen flex-col overflow-hidden bg-canvas select-none">
      <Titlebar onOpenSettings={() => setSettingsOpen((v) => !v)} closesToTray={settings?.minimizeToTray ?? true} />
      {!snapshot || !settings ? (
        <p className="m-auto px-8 text-center text-sm text-ink-3">{error ?? "Reading sensors…"}</p>
      ) : (
        <>
          <main className="min-h-0 flex-1 overflow-y-auto p-3">
            <div className="grid min-h-full grid-cols-12 grid-rows-[minmax(326px,1.2fr)_minmax(268px,1fr)] gap-3">
              <div className="col-span-6 grid min-w-0">
                <CpuCard snapshot={snapshot} history={history} settings={settings} />
              </div>
              <div className="col-span-6 grid min-w-0">
                <GpuCard snapshot={snapshot} history={history} settings={settings} />
              </div>
              <div className="col-span-5 grid min-w-0">
                <MemoryCard snapshot={snapshot} history={history} settings={settings} />
              </div>
              <div className="col-span-7 grid min-w-0">
                <StorageCard snapshot={snapshot} history={history} settings={settings} />
              </div>
            </div>
          </main>
          <footer className="flex shrink-0 items-center gap-3 border-t border-line-soft px-4 py-1.5 text-[11px] text-ink-3">
            <span className="min-w-0 flex-1 truncate" title={footnote(snapshot) ?? undefined}>
              {footnote(snapshot)}
            </span>
            <span className="shrink-0 font-mono text-[10.5px]">{snapshot.sources.join(" · ")}</span>
          </footer>
          <SettingsDrawer
            open={settingsOpen}
            settings={settings}
            autostart={autostart}
            onChange={update}
            onAutostart={toggleAutostart}
            onClose={closeSettings}
          />
        </>
      )}
    </div>
  );
}
