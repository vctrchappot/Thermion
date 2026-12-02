import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { AppView, ExportFormat, Point, Recording, Settings, Stats } from "./types";

export const inTauri = "__TAURI_INTERNALS__" in window;

export const windowLabel = inTauri ? getCurrentWindow().label : "main";

const report = (error: unknown) => console.error("thermion:", error);

export const api = {
  getState: () => invoke<AppView>("get_state"),
  updateSettings: (settings: Settings) => invoke<Settings>("update_settings", { settings }),
  setAutostart: (enabled: boolean) => invoke<boolean>("set_autostart", { enabled }),
  getStats: () => invoke<Stats>("get_stats"),
  resetStats: () => invoke<void>("reset_stats"),
  getSeries: (keys: string[], windowS: number) => invoke<Record<string, Point[]>>("get_series", { keys, windowS }),
  setWatch: (processes: boolean, video: boolean) => invoke<void>("set_watch", { processes, video }).catch(report),
  startRecording: (format: ExportFormat) => invoke<Recording>("start_recording", { format }),
  stopRecording: () => invoke<Recording>("stop_recording"),
  exportHistory: (format: ExportFormat) => invoke<string>("export_history", { format }),
  openExportDir: () => invoke<void>("open_export_dir"),
  setGlance: (enabled: boolean) => invoke<void>("set_glance", { enabled }).catch(report),
  resizeGlance: (width: number, height: number) => invoke<void>("resize_glance", { width, height }).catch(report),
  closeWindow: () => invoke<void>("close_window").catch(report),
  testNotification: () => invoke<void>("test_notification"),
  minimize: () => getCurrentWindow().minimize().catch(report),
};
