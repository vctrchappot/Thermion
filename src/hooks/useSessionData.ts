import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import { api } from "../lib/ipc";
import type { Point, Stats } from "../lib/types";

const log = (error: unknown) => console.error("thermion:", error);

/** Session min/max/average, refreshed once a second while `active`. */
export function useStats(active: boolean): Stats {
  const [stats, setStats] = useState<Stats>({});

  useEffect(() => {
    if (!active) return;
    let disposed = false;
    const load = () => api.getStats().then((s) => !disposed && setStats(s), log);
    load();
    const timer = setInterval(load, 1000);
    const reset = listen("stats-reset", load);
    return () => {
      disposed = true;
      clearInterval(timer);
      reset.then((unlisten) => unlisten());
    };
  }, [active]);

  return stats;
}

/** History for a few series. Long windows change slowly, so they refresh less often. */
export function useSeries(keys: string[], windowS: number): Record<string, Point[]> {
  const [series, setSeries] = useState<Record<string, Point[]>>({});
  const joined = keys.join("|");

  useEffect(() => {
    const wanted = joined ? joined.split("|") : [];
    if (!wanted.length) return;
    let disposed = false;
    const load = () => api.getSeries(wanted, windowS).then((s) => !disposed && setSeries(s), log);
    load();
    const timer = setInterval(load, Math.max(1000, (windowS * 1000) / 240));
    return () => {
      disposed = true;
      clearInterval(timer);
    };
  }, [joined, windowS]);

  return series;
}
