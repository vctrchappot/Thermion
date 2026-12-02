import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { AppView, Settings } from "./types";

export const inTauri = "__TAURI_INTERNALS__" in window;

export const windowLabel = inTauri ? getCurrentWindow().label : "main";

const report = (error: unknown) => console.error("thermion:", error);

export const api = {
  getState: () => invoke<AppView>("get_state"),
  updateSettings: (settings: Settings) => invoke<Settings>("update_settings", { settings }),
  setAutostart: (enabled: boolean) => invoke<boolean>("set_autostart", { enabled }),
  setGlance: (enabled: boolean) => invoke<void>("set_glance", { enabled }).catch(report),
  closeWindow: () => invoke<void>("close_window").catch(report),
  testNotification: () => invoke<void>("test_notification"),
  minimize: () => getCurrentWindow().minimize().catch(report),
};
