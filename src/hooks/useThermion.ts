import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useState } from "react";
import { api, inTauri } from "../lib/ipc";
import { percent } from "../lib/format";
import type { HistoryPoint, Recording, Settings, Snapshot } from "../lib/types";

export const HISTORY_MS = 60_000;

interface Telemetry {
  snapshot: Snapshot | null;
  history: HistoryPoint[];
}

function toPoint(s: Snapshot): HistoryPoint {
  const driveTemps = s.storage.drives.flatMap((d) => (d.tempC == null ? [] : [d.tempC]));
  return {
    t: s.timestampMs,
    cpu: s.cpu.tempC,
    gpu: s.gpu.tempC,
    ram: percent(s.memory.usedGb, s.memory.totalGb),
    storage: driveTemps.length ? Math.max(...driveTemps) : null,
    down: s.network.downBps,
    up: s.network.upBps,
  };
}

function append(history: HistoryPoint[], snapshot: Snapshot): HistoryPoint[] {
  const point = toPoint(snapshot);
  // Keep one point past the window so the line reaches the left edge.
  const recent = history.filter((p) => p.t < point.t && point.t - p.t <= HISTORY_MS + 2_000);
  return [...recent, point];
}

/** Settings and live telemetry, kept in sync with the Rust side. */
export function useThermion() {
  const [{ snapshot, history }, setTelemetry] = useState<Telemetry>({ snapshot: null, history: [] });
  const [settings, setSettings] = useState<Settings | null>(null);
  const [autostart, setAutostart] = useState(false);
  const [recording, setRecording] = useState<Recording | null>(null);
  const [exportDir, setExportDir] = useState("");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!inTauri) {
      setError("Thermion needs its Rust backend. Start it with “npm run tauri dev”.");
      return;
    }
    let disposed = false;

    // History lives in Rust, so a re-opened or restored window has no gap.
    const sync = () =>
      api
        .getState()
        .then((view) => {
          if (disposed) return;
          setSettings(view.settings);
          setAutostart(view.autostart);
          setRecording(view.recording);
          setExportDir(view.exportDir);
          setTelemetry({ snapshot: view.snapshot, history: view.history });
        })
        .catch((e) => setError(String(e)));

    const subscriptions = [
      listen<Snapshot>("telemetry", ({ payload }) =>
        setTelemetry((t) => ({ snapshot: payload, history: append(t.history, payload) })),
      ),
      listen<Settings>("settings", ({ payload }) => setSettings(payload)),
      listen<boolean>("autostart", ({ payload }) => setAutostart(payload)),
      listen<Recording>("recording", ({ payload }) => setRecording(payload)),
    ];
    Promise.all(subscriptions).then(sync);
    window.addEventListener("focus", sync);

    return () => {
      disposed = true;
      window.removeEventListener("focus", sync);
      subscriptions.forEach((s) => s.then((unlisten) => unlisten()));
    };
  }, []);

  // Themes are a set of token overrides keyed on the root element.
  const theme = settings?.theme;
  useEffect(() => {
    if (theme) document.documentElement.dataset.theme = theme;
  }, [theme]);

  const update = useCallback((patch: Partial<Settings>) => {
    setSettings((current) => {
      if (!current) return current;
      const next = { ...current, ...patch };
      api.updateSettings(next).catch((e) => console.error("thermion:", e));
      return next;
    });
  }, []);

  const toggleAutostart = useCallback((enabled: boolean) => {
    return api.setAutostart(enabled).then(setAutostart);
  }, []);

  return { snapshot, history, settings, autostart, recording, exportDir, error, update, toggleAutostart };
}
