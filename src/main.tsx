import "@fontsource-variable/geist";
import "@fontsource-variable/geist-mono";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import App from "./App";
import { windowLabel } from "./lib/ipc";
import "./index.css";

// The glance window is translucent; the dashboard paints its own background.
document.documentElement.dataset.window = windowLabel;

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
