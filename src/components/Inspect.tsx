import { RotateCcw } from "lucide-react";
import { useState } from "react";
import { useSeries, useStats } from "../hooks/useSessionData";
import { bytes, capacity, DASH, duration, num, percent, rate, temp, unitLabel } from "../lib/format";
import { api } from "../lib/ipc";
import { axisMetric, formatMetric, limitFor, metricColor, minSpan } from "../lib/metrics";
import { tempStatus, usageStatus } from "../lib/status";
import type { Process, Settings, Snapshot, Stats } from "../lib/types";
import { Sparkline } from "./Sparkline";
import { Button, Chip, Dot, Overlay, Readout, Section, Segmented, Sim, TickBar } from "./ui";

export type Target = "cpu" | "gpu" | "memory" | "storage" | "network";
export type Tab = "overview" | "cores" | "drives" | "history" | "processes";

const TITLE: Record<Target, string> = {
  cpu: "CPU",
  gpu: "GPU",
  memory: "Memory",
  storage: "Storage",
  network: "Network",
};

const TABS: Record<Target, [Tab, string][]> = {
  cpu: [["overview", "Overview"], ["cores", "Cores"], ["history", "History"], ["processes", "Processes"]],
  gpu: [["overview", "Overview"], ["history", "History"]],
  memory: [["overview", "Overview"], ["history", "History"], ["processes", "Processes"]],
  storage: [["drives", "Drives"], ["overview", "Session"], ["history", "History"]],
  network: [["overview", "Overview"], ["history", "History"]],
};

export const defaultTab = (target: Target): Tab => TABS[target][0][0];

/** `[metric key, label]` */
type Row = [string, string];

const ROWS: Record<Target, Row[]> = {
  cpu: [
    ["cpu.tempC", "Package temp"],
    ["cpu.loadPct", "Load"],
    ["cpu.clockGhz", "Peak clock"],
    ["cpu.powerW", "Package power"],
  ],
  gpu: [
    ["gpu.tempC", "Core temp"],
    ["gpu.hotspotC", "Hotspot"],
    ["gpu.memTempC", "Memory temp"],
    ["gpu.loadPct", "Load"],
    ["gpu.coreClockMhz", "Core clock"],
    ["gpu.memClockMhz", "Memory clock"],
    ["gpu.vramUsedGb", "VRAM used"],
    ["gpu.powerW", "Board power"],
    ["gpu.fanRpm", "Fan speed"],
    ["gpu.fanPct", "Fan duty"],
    ["gpu.encoderPct", "Video encode"],
    ["gpu.decoderPct", "Video decode"],
    ["gpu.videoPct", "Video engine"],
  ],
  memory: [
    ["memory.usedGb", "Used"],
    ["memory.usedPct", "Used share"],
  ],
  storage: [
    ["storage.hottestC", "Hottest drive"],
    ["storage.readBps", "Read"],
    ["storage.writeBps", "Write"],
  ],
  network: [
    ["net.downBps", "Download"],
    ["net.upBps", "Upload"],
  ],
};

const CHARTS: Record<Target, Row[]> = {
  cpu: [
    ["cpu.tempC", "Package temperature"],
    ["cpu.loadPct", "Load"],
    ["cpu.powerW", "Package power"],
    ["cpu.clockGhz", "Peak clock"],
  ],
  gpu: [
    ["gpu.tempC", "Core temperature"],
    ["gpu.hotspotC", "Hotspot temperature"],
    ["gpu.loadPct", "Load"],
    ["gpu.powerW", "Board power"],
    ["gpu.coreClockMhz", "Core clock"],
    ["gpu.fanRpm", "Fan speed"],
  ],
  memory: [["memory.usedPct", "Memory use"]],
  storage: [
    ["storage.hottestC", "Hottest drive"],
    ["storage.readBps", "Read"],
    ["storage.writeBps", "Write"],
  ],
  network: [
    ["net.downBps", "Download"],
    ["net.upBps", "Upload"],
  ],
};

/** The live value behind a metric key, including simulated ones. */
export function currentValue(snapshot: Snapshot, key: string): number | null {
  switch (key) {
    case "memory.usedPct":
      return percent(snapshot.memory.usedGb, snapshot.memory.totalGb);
    case "storage.hottestC": {
      const temps = snapshot.storage.drives.flatMap((d) => (d.tempC == null ? [] : [d.tempC]));
      return temps.length ? Math.max(...temps) : null;
    }
  }
  const [group, ...rest] = key.split(".");
  if (group === "storage" && rest.length === 2) {
    const drive = snapshot.storage.drives.find((d) => d.id === rest[0]);
    return (drive?.[rest[1] as "tempC"] ?? null) as number | null;
  }
  const source = (group === "net" ? snapshot.network : snapshot[group as "cpu"]) as unknown as Record<string, unknown>;
  const value = source?.[rest[0]];
  return typeof value === "number" ? value : null;
}

function StatTable({ rows, snapshot, stats, settings }: { rows: Row[]; snapshot: Snapshot; stats: Stats; settings: Settings }) {
  const cell = (key: string, value: number | undefined) => (value == null ? DASH : formatMetric(key, value, settings));

  return (
    <Section
      title="This session"
      aside={
        <button
          type="button"
          onClick={() => api.resetStats()}
          className="flex items-center gap-1 rounded-chip px-1.5 py-0.5 text-[11px] text-ink-3 hover:bg-raised hover:text-ink"
        >
          <RotateCcw size={11} /> Reset
        </button>
      }
    >
      <table className="w-full table-fixed text-right font-mono text-xs tabular-nums">
        <thead className="text-[10.5px] text-ink-3">
          <tr>
            <th className="w-[34%] text-left font-normal">Reading</th>
            <th className="font-normal">Now</th>
            <th className="font-normal">Min</th>
            <th className="font-normal">Avg</th>
            <th className="font-normal">Max</th>
          </tr>
        </thead>
        <tbody>
          {rows.map(([key, label]) => {
            const now = currentValue(snapshot, key);
            const stat = stats[key];
            return (
              <tr key={key} className="border-t border-dashed border-line">
                <th className="truncate py-1.5 text-left font-sans font-normal text-ink-2">
                  {label}
                  <Sim show={snapshot.simulated.includes(key)} />
                </th>
                <td style={{ color: limitFor(key, settings) != null && now != null ? metricColor(key, now, settings) : undefined }}>
                  {cell(key, now ?? undefined)}
                </td>
                <td className="text-ink-2">{cell(key, stat?.min)}</td>
                <td className="text-ink-2">{cell(key, stat?.avg)}</td>
                <td>{cell(key, stat?.max)}</td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </Section>
  );
}

const RANGES: [number, string][] = [
  [60, "1m"],
  [300, "5m"],
  [900, "15m"],
  [3600, "1h"],
];

function HistoryView({ rows, snapshot, settings }: { rows: Row[]; snapshot: Snapshot; settings: Settings }) {
  const [windowS, setWindowS] = useState(60);
  const series = useSeries(
    rows.map(([key]) => key),
    windowS,
  );

  return (
    <>
      <Segmented label="Time range" value={windowS} options={RANGES} onChange={setWindowS} />
      {rows.map(([key, label]) => {
        const points = series[key] ?? [];
        const now = currentValue(snapshot, key);
        return (
          <div key={key} className="well shrink-0 p-3">
            <div className="mb-2 flex items-baseline justify-between gap-2">
              <span className="text-xs text-ink-2">{label}</span>
              <span className="font-mono text-[13px] tabular-nums">{now == null ? DASH : formatMetric(key, now, settings)}</span>
            </div>
            {points.length ? (
              <Sparkline
                className="h-28"
                label={label}
                samples={points}
                windowMs={windowS * 1000}
                color={metricColor(key, now, settings)}
                format={(v) => axisMetric(key, v, settings)}
                threshold={limitFor(key, settings)}
                minSpan={minSpan(key)}
              />
            ) : (
              <p className="grid h-28 place-items-center text-center text-[11px] text-ink-3">
                {snapshot.simulated.includes(key) ? "Simulated values are not recorded." : "No measurements for this reading."}
              </p>
            )}
          </div>
        );
      })}
      <p className="px-1 text-[11px] text-ink-3">History is kept for one hour, in memory, while Thermion runs.</p>
    </>
  );
}

function Throttle({ active, how, limit }: { active: boolean; how: string | null; limit?: number | null }) {
  return (
    <div className="flex items-center justify-between gap-3">
      <div>
        <div className="text-[13px]">Thermal throttling</div>
        <div className="text-[11px] text-ink-3">{how ?? "This system gives no way to detect it right now."}</div>
      </div>
      <div className="flex items-center gap-2">
        {limit != null && <span className="font-mono text-[11px] text-ink-3">{limit.toFixed(0)}% performance</span>}
        {how == null ? <Chip status="unknown">Unknown</Chip> : <Chip status={active ? "hot" : "normal"}>{active ? "Throttling" : "None"}</Chip>}
      </div>
    </div>
  );
}

function Cores({ snapshot, stats, settings }: { snapshot: Snapshot; stats: Stats; settings: Settings }) {
  const { cpu } = snapshot;
  const mhz = (v: number | undefined | null) => (v == null ? DASH : (v / 1000).toFixed(2));

  return (
    <>
      <Section title="Core temperatures" aside={<Sim show={snapshot.simulated.includes("cpu.coreTempsC")} />}>
        {cpu.coreTempsC.length ? (
          <div className="grid grid-cols-4 gap-1.5">
            {cpu.coreTempsC.map((t, i) => (
              <div key={i} className="flex items-center gap-1.5 rounded-chip border border-line px-2 py-1 font-mono text-[11px] tabular-nums">
                <Dot status={tempStatus(t, settings.cpuThresholdC)} />
                <span className="text-ink-3">Core {i + 1}</span>
                <span className="ml-auto" title={stats[`cpu.core.${i}.tempC`] && `Max ${temp(stats[`cpu.core.${i}.tempC`].max, settings.unit)}°`}>
                  {temp(t, settings.unit)}°
                </span>
              </div>
            ))}
          </div>
        ) : (
          <p className="text-[11px] text-ink-3">Per-core temperatures are not exposed on this system.</p>
        )}
      </Section>
      <Section title="Logical processors">
        <table className="w-full table-fixed text-right font-mono text-xs tabular-nums">
          <thead className="text-[10.5px] text-ink-3">
            <tr>
              <th className="w-14 text-left font-normal">Thread</th>
              <th className="w-[30%] text-left font-normal">Load</th>
              <th className="font-normal">%</th>
              <th className="font-normal">Peak %</th>
              <th className="font-normal">GHz</th>
              <th className="font-normal">Peak GHz</th>
            </tr>
          </thead>
          <tbody>
            {cpu.coreLoadsPct.map((load, i) => (
              <tr key={i} className="border-t border-dashed border-line">
                <th className="py-1 text-left font-normal text-ink-2">
                  {i}
                  {cpu.coreKinds[i] && <span className="ml-1.5 text-[10px] text-ink-3">{cpu.coreKinds[i]}</span>}
                </th>
                <td>
                  <TickBar pct={load} label={`Thread ${i} load`} />
                </td>
                <td>{load.toFixed(0)}</td>
                <td className="text-ink-2">{num(stats[`cpu.thread.${i}.loadPct`]?.max)}</td>
                <td>{mhz(cpu.coreClocksMhz[i])}</td>
                <td className="text-ink-2">{mhz(stats[`cpu.thread.${i}.clockMhz`]?.max)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </Section>
    </>
  );
}

function ProcessTable({ title, list, by }: { title: string; list: Process[]; by: "cpu" | "memory" }) {
  return (
    <Section title={title}>
      <ul>
        {list.map((p) => (
          <li key={p.pid} className="flex items-center gap-3 border-b border-dashed border-line py-1.5 last:border-b-0">
            <span className="min-w-0 flex-1 truncate font-mono text-xs" title={p.name}>
              {p.name}
            </span>
            <span className="shrink-0 font-mono text-[10.5px] text-ink-3 tabular-nums">PID {p.pid}</span>
            <div className="w-20 shrink-0">
              <TickBar pct={by === "cpu" ? p.cpuPct : p.memoryPct} label={`${p.name} share`} />
            </div>
            <span className="w-16 shrink-0 text-right font-mono text-xs tabular-nums">
              {by === "cpu" ? `${p.cpuPct.toFixed(1)}%` : bytes(p.memoryBytes)}
            </span>
          </li>
        ))}
      </ul>
    </Section>
  );
}

function Processes({ snapshot, target }: { snapshot: Snapshot; target: Target }) {
  if (!snapshot.processes) return <p className="px-1 text-xs text-ink-3">Reading processes…</p>;
  return target === "memory" ? (
    <ProcessTable title="Top 5 by memory" list={snapshot.processes.byMemory} by="memory" />
  ) : (
    <ProcessTable title="Top 5 by CPU" list={snapshot.processes.byCpu} by="cpu" />
  );
}

function Drives({ snapshot, settings }: { snapshot: Snapshot; settings: Settings }) {
  const sim = (path: string) => snapshot.simulated.includes(path);

  return (
    <>
      {snapshot.storage.drives.map((drive) => {
        const used = percent(drive.usedGb, drive.totalGb);
        return (
          <Section
            key={drive.id}
            title={drive.name}
            aside={
              <Chip status={tempStatus(drive.tempC, settings.storageThresholdC)}>
                {drive.tempC == null ? DASH : `${temp(drive.tempC, settings.unit)}${unitLabel(settings.unit)}`}
              </Chip>
            }
          >
            <div>
              <div className="mb-1.5 flex justify-between font-mono text-[11px] tabular-nums">
                <span className="text-ink-3">
                  {drive.usedGb != null && drive.totalGb != null ? `${capacity(drive.usedGb)} of ${capacity(drive.totalGb)} used` : "No mounted volume"}
                </span>
                {drive.usedGb != null && drive.totalGb != null && <span>{capacity(drive.totalGb - drive.usedGb)} free</span>}
              </div>
              <TickBar pct={used} color={usageStatus(used) === "hot" ? "var(--color-hot)" : undefined} label={`${drive.name} used`} className="h-4" />
            </div>
            <div>
              <Readout label="Health" value={num(drive.healthPct)} unit="% endurance left" />
              <Readout label="Wear" value={num(drive.wearPct)} unit="% of rated" />
              <Readout label="Read" value={rate(drive.readBps, settings.rateUnit)} />
              <Readout label="Write" value={rate(drive.writeBps, settings.rateUnit)} />
              <Readout label="Active" value={num(drive.activePct)} unit="%" simulated={sim(`storage.${drive.id}.activePct`)} />
            </div>
          </Section>
        );
      })}
    </>
  );
}

function Overview({ target, snapshot, stats, settings }: { target: Target; snapshot: Snapshot; stats: Stats; settings: Settings }) {
  const { cpu, gpu, memory, network, host } = snapshot;

  return (
    <>
      {target === "cpu" && (
        <Section title={cpu.name || "Processor"}>
          <Throttle active={cpu.isThrottling} how={cpu.throttleDetection} limit={cpu.performanceLimitPct} />
        </Section>
      )}
      {target === "gpu" && (
        <Section title={gpu.name || "Graphics"}>
          <Throttle active={gpu.isThrottling} how={gpu.throttleDetection} />
          <div>
            <div className="mb-1.5 flex justify-between font-mono text-[11px] tabular-nums">
              <span className="text-ink-3">VRAM allocated</span>
              <span>
                {num(gpu.vramUsedGb, 1)} / {num(gpu.vramTotalGb, 1)} GB
              </span>
            </div>
            <TickBar pct={percent(gpu.vramUsedGb, gpu.vramTotalGb)} label="VRAM usage" className="h-4" />
          </div>
        </Section>
      )}
      {target === "memory" && (
        <Section title="Memory">
          <div>
            <Readout label="Installed" value={num(memory.totalGb, 1)} unit="GB" />
            <Readout label="Available" value={num(memory.availableGb, 1)} unit="GB" />
            <Readout label="Cached" value={num(memory.cachedGb, 1)} unit="GB" />
            <Readout label="Swap" value={`${num(memory.swapUsedGb, 1)} / ${num(memory.swapTotalGb, 1)}`} unit="GB" />
            <Readout label="Type" value={memory.kind ?? DASH} />
            <Readout label="Speed" value={num(memory.speedMts)} unit="MT/s" />
            <Readout label="Modules" value={num(memory.modules)} />
            <Readout label="Timings" value="Not exposed" />
          </div>
        </Section>
      )}
      {target === "network" && (
        <Section title="Connection">
          <div>
            <Readout label="Interface" value={network.interface ?? DASH} />
            <Readout label="Local IP" value={network.localIp ?? DASH} />
            <Readout label="System uptime" value={duration(host.uptimeS)} />
          </div>
        </Section>
      )}
      <StatTable rows={ROWS[target]} snapshot={snapshot} stats={stats} settings={settings} />
      <p className="px-1 text-[11px] text-ink-3">
        {DASH} means the system does not expose the reading. Simulated values are left out of session figures.
      </p>
    </>
  );
}

export function InspectDrawer({
  target,
  tab,
  snapshot,
  settings,
  onTab,
  onClose,
  onExport,
}: {
  target: Target;
  tab: Tab;
  snapshot: Snapshot;
  settings: Settings;
  onTab: (tab: Tab) => void;
  onClose: () => void;
  onExport: () => void;
}) {
  const stats = useStats(tab === "overview" || tab === "cores");

  return (
    <Overlay
      label={`${TITLE[target]} details`}
      title={TITLE[target]}
      placement="right"
      onClose={onClose}
      header={<Button onClick={onExport}>Export history</Button>}
    >
      <div className="px-1 pb-2">
        <Segmented label="View" value={tab} options={TABS[target]} onChange={onTab} />
      </div>
      <div className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto px-1 pb-1">
        {tab === "overview" && <Overview target={target} snapshot={snapshot} stats={stats} settings={settings} />}
        {tab === "cores" && <Cores snapshot={snapshot} stats={stats} settings={settings} />}
        {tab === "drives" && <Drives snapshot={snapshot} settings={settings} />}
        {tab === "history" && <HistoryView rows={CHARTS[target]} snapshot={snapshot} settings={settings} />}
        {tab === "processes" && <Processes snapshot={snapshot} target={target} />}
      </div>
    </Overlay>
  );
}
