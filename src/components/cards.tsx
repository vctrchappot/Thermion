import { Cpu, Gpu, HardDrive, MemoryStick, Network } from "lucide-react";
import { useState, type ReactNode } from "react";
import { capacity, DASH, num, percent, rate, temp, toUnit, unitLabel } from "../lib/format";
import { axisMetric, minSpan } from "../lib/metrics";
import { STATUS_COLOR, tempStatus, usageStatus } from "../lib/status";
import type { HistoryPoint, Settings, Snapshot } from "../lib/types";
import { Sparkline } from "./Sparkline";
import { TickGauge } from "./TickGauge";
import { Chip, Dot, Panel, Readout, Segmented, Sim, Stat, StatusChip, TickBar } from "./ui";

interface Props {
  snapshot: Snapshot;
  history: HistoryPoint[];
  settings: Settings;
  onInspect: () => void;
}

const simulatedIn = (snapshot: Snapshot) => (path: string) => snapshot.simulated.includes(path);

function tempFormat(settings: Settings) {
  return (celsius: number) => `${toUnit(celsius, settings.unit).toFixed(0)}°`;
}

function Dial({
  celsius,
  limit,
  settings,
  simulated,
  caption,
}: {
  celsius: number | null;
  limit: number;
  settings: Settings;
  simulated: boolean;
  caption: string;
}) {
  return (
    <TickGauge
      celsius={celsius}
      limit={limit}
      color={STATUS_COLOR[tempStatus(celsius, limit)]}
      simulated={simulated}
      label={`${caption} temperature`}
    >
      <span className="font-mono text-[34px] leading-none tracking-tight tabular-nums">{temp(celsius, settings.unit)}</span>
      <span className="mt-1 text-[11px] text-ink-3">
        {unitLabel(settings.unit)} {caption}
      </span>
      {simulated && (
        <span className="absolute bottom-1">
          <Sim show />
        </span>
      )}
    </TickGauge>
  );
}

function Caption({ children, aside }: { children: ReactNode; aside?: ReactNode }) {
  return (
    <div className="mb-1.5 flex items-center justify-between gap-2 text-[11px] text-ink-3">
      <span>{children}</span>
      {aside}
    </div>
  );
}

/** Throttling outranks the temperature band: it means performance is lost. */
function HeatChip({ throttling, celsius, limit }: { throttling: boolean; celsius: number | null; limit: number }) {
  if (throttling) return <Chip status="hot">Throttling</Chip>;
  return <StatusChip status={tempStatus(celsius, limit)} />;
}

export function CpuCard({ snapshot, history, settings, onInspect }: Props) {
  const { cpu } = snapshot;
  const sim = simulatedIn(snapshot);
  const status = tempStatus(cpu.tempC, settings.cpuThresholdC);
  const [view, setView] = useState<"load" | "temp">("load");
  const coreTemps = cpu.coreTempsC;
  const showTemps = view === "temp" && coreTemps.length > 0;

  return (
    <Panel
      icon={Cpu}
      title="CPU"
      meta={cpu.name}
      onInspect={onInspect}
      aside={<HeatChip throttling={cpu.isThrottling} celsius={cpu.tempC} limit={settings.cpuThresholdC} />}
    >
      <div className="flex items-center gap-4">
        <Dial celsius={cpu.tempC} limit={settings.cpuThresholdC} settings={settings} simulated={sim("cpu.tempC")} caption="package" />
        <div className="min-w-0 flex-1">
          <Readout label="Load" value={num(cpu.loadPct)} unit="%" simulated={sim("cpu.loadPct")} />
          <Readout label="Clock" value={num(cpu.clockGhz, 2)} unit="GHz" simulated={sim("cpu.clockGhz")} />
          <Readout label="Power" value={num(cpu.powerW)} unit="W" simulated={sim("cpu.powerW")} />
          <Readout label="Limit" value={temp(settings.cpuThresholdC, settings.unit)} unit={unitLabel(settings.unit)} />
        </div>
      </div>
      <Sparkline
        className="flex-1"
        label="CPU temperature"
        samples={history.map((p) => ({ t: p.t, v: p.cpu }))}
        color={STATUS_COLOR[status]}
        format={tempFormat(settings)}
        threshold={settings.cpuThresholdC}
        dashed={sim("cpu.tempC")}
      />
      <div>
        <Caption
          aside={
            coreTemps.length > 0 && (
              <Segmented label="Per-core view" value={view} options={[["load", "Load"], ["temp", "Temps"]]} onChange={setView} />
            )
          }
        >
          {showTemps ? "Per core" : "Per thread"}
          <Sim show={showTemps && sim("cpu.coreTempsC")} />
        </Caption>
        {showTemps ? (
          <div className="grid h-8 auto-cols-fr grid-flow-col gap-1 overflow-x-auto">
            {coreTemps.map((t, i) => (
              <div
                key={i}
                className="flex items-center justify-center gap-1 rounded-chip border border-line px-1 font-mono text-[11px] tabular-nums"
                title={`Core ${i + 1}`}
              >
                <Dot status={tempStatus(t, settings.cpuThresholdC)} />
                {temp(t, settings.unit)}°
              </div>
            ))}
          </div>
        ) : (
          <div className="flex h-8 items-end gap-[3px]">
            {cpu.coreLoadsPct.map((load, i) => (
              <div
                key={i}
                className="segmented relative h-full min-w-0 flex-1 rounded-[2px] bg-tick/60"
                title={`Thread ${i + 1}: ${load.toFixed(0)}%`}
              >
                <div className="absolute inset-x-0 bottom-0 bg-ink-2" style={{ height: `${Math.max(8, Math.min(100, load))}%` }} />
              </div>
            ))}
          </div>
        )}
      </div>
    </Panel>
  );
}

export function GpuCard({ snapshot, history, settings, onInspect }: Props) {
  const { gpu } = snapshot;
  const sim = simulatedIn(snapshot);
  const status = tempStatus(gpu.tempC, settings.gpuThresholdC);
  const vram = percent(gpu.vramUsedGb, gpu.vramTotalGb);

  return (
    <Panel
      icon={Gpu}
      title="GPU"
      meta={gpu.name}
      onInspect={onInspect}
      aside={<HeatChip throttling={gpu.isThrottling} celsius={gpu.tempC} limit={settings.gpuThresholdC} />}
    >
      <div className="flex items-center gap-4">
        <Dial celsius={gpu.tempC} limit={settings.gpuThresholdC} settings={settings} simulated={sim("gpu.tempC")} caption="core" />
        <div className="min-w-0 flex-1">
          <Readout label="Hotspot" value={temp(gpu.hotspotC, settings.unit)} unit={unitLabel(settings.unit)} simulated={sim("gpu.hotspotC")} />
          <Readout label="Load" value={num(gpu.loadPct)} unit="%" simulated={sim("gpu.loadPct")} />
          <Readout label="Fan" value={num(gpu.fanRpm)} unit="RPM" simulated={sim("gpu.fanRpm")} />
          <Readout label="Power" value={num(gpu.powerW)} unit="W" simulated={sim("gpu.powerW")} />
        </div>
      </div>
      <Sparkline
        className="flex-1"
        label="GPU temperature"
        samples={history.map((p) => ({ t: p.t, v: p.gpu }))}
        color={STATUS_COLOR[status]}
        format={tempFormat(settings)}
        threshold={settings.gpuThresholdC}
        dashed={sim("gpu.tempC")}
      />
      <div>
        <Caption
          aside={
            <span className="font-mono text-ink tabular-nums">
              {num(gpu.vramUsedGb, 1)} <span className="text-ink-3">/ {num(gpu.vramTotalGb, 1)} GB</span>
            </span>
          }
        >
          VRAM
          <Sim show={sim("gpu.vramUsedGb")} />
        </Caption>
        <TickBar pct={vram} label="VRAM usage" className="h-8" />
      </div>
    </Panel>
  );
}

export function MemoryCard({ snapshot, history, onInspect }: Props) {
  const { memory } = snapshot;
  const sim = simulatedIn(snapshot);
  const used = percent(memory.usedGb, memory.totalGb);
  const status = usageStatus(used);
  const spec = [memory.kind, memory.speedMts && `${memory.speedMts} MT/s`].filter(Boolean).join(" ");

  return (
    <Panel
      icon={MemoryStick}
      title="Memory"
      meta={`${num(memory.totalGb, 1)} GB${spec ? ` ${spec}` : ""}`}
      onInspect={onInspect}
      aside={<StatusChip status={status} labels={{ warm: "Busy", hot: "Full" }} />}
    >
      <div className="flex items-baseline gap-2">
        <span className="font-mono text-[28px] leading-none tracking-tight tabular-nums">{num(memory.usedGb, 1)}</span>
        <span className="text-xs text-ink-3">GB used</span>
        <Sim show={sim("memory.usedGb")} />
        <span className="ml-auto font-mono text-[13px] tabular-nums" style={{ color: STATUS_COLOR[status] }}>
          {num(used)}%
        </span>
      </div>
      <TickBar pct={used} color={STATUS_COLOR[status]} label="Memory usage" className="h-4 shrink-0" />
      <Sparkline
        className="flex-1"
        label="Memory usage"
        samples={history.map((p) => ({ t: p.t, v: p.ram }))}
        color={STATUS_COLOR[status]}
        format={(v) => `${v.toFixed(0)}%`}
        minSpan={10}
        dashed={sim("memory.usedGb")}
      />
      <div>
        <Readout label="Available" value={num(memory.availableGb, 1)} unit="GB" swatch="var(--color-tick)" />
        {!!memory.swapTotalGb && (
          <Readout label="Swap" value={`${num(memory.swapUsedGb, 1)} / ${num(memory.swapTotalGb, 1)}`} unit="GB" swatch="var(--color-ink-3)" />
        )}
      </div>
    </Panel>
  );
}

export function StorageCard({ snapshot, history, settings, onInspect }: Props) {
  const { storage } = snapshot;
  const sim = simulatedIn(snapshot);
  const temps = storage.drives.flatMap((d) => (d.tempC == null ? [] : [d.tempC]));
  const hottest = temps.length ? Math.max(...temps) : null;
  const status = tempStatus(hottest, settings.storageThresholdC);
  const count = storage.drives.length;

  return (
    <Panel
      icon={HardDrive}
      title="Storage"
      meta={`${count} ${count === 1 ? "drive" : "drives"}`}
      onInspect={onInspect}
      aside={<StatusChip status={status} />}
    >
      <ul className="flex max-h-[106px] shrink-0 flex-col gap-1.5 overflow-y-auto">
        {storage.drives.map((drive) => {
          const driveStatus = tempStatus(drive.tempC, settings.storageThresholdC);
          const used = percent(drive.usedGb, drive.totalGb);
          return (
            <li key={drive.id} className="flex items-center gap-2.5 rounded-control border border-line bg-shell px-2.5 py-[5px]">
              <div className="min-w-0 flex-1">
                <div className="truncate font-mono text-xs" title={drive.name}>
                  {drive.name}
                </div>
                <div className="truncate font-mono text-[10.5px] text-ink-3 tabular-nums">
                  {drive.usedGb != null && drive.totalGb != null
                    ? `${capacity(drive.totalGb - drive.usedGb)} free`
                    : "no mounted volume"}
                  {drive.activePct != null && ` · ${drive.activePct.toFixed(0)}% active`}
                </div>
              </div>
              <div className="w-16 shrink-0">
                <TickBar pct={used} label={`${drive.name} capacity used`} />
              </div>
              <Sim show={sim(`storage.${drive.id}.tempC`) || sim("storage.drives")} />
              <Chip status={driveStatus}>
                {drive.tempC == null ? DASH : `${temp(drive.tempC, settings.unit)}${unitLabel(settings.unit)}`}
              </Chip>
            </li>
          );
        })}
      </ul>
      <Sparkline
        className="flex-1"
        label="Hottest drive temperature"
        samples={history.map((p) => ({ t: p.t, v: p.storage }))}
        color={STATUS_COLOR[status]}
        format={tempFormat(settings)}
        minSpan={10}
        threshold={settings.storageThresholdC}
        dashed={storage.drives.every((d) => sim(`storage.${d.id}.tempC`))}
      />
      <div className="grid grid-cols-3 gap-3 border-t border-dashed border-line pt-2">
        <Stat label="Read" value={rate(storage.readBps, settings.rateUnit)} simulated={sim("storage.readBps")} />
        <Stat label="Write" value={rate(storage.writeBps, settings.rateUnit)} simulated={sim("storage.writeBps")} />
        <Stat label="Hottest" value={hottest == null ? DASH : `${temp(hottest, settings.unit)}${unitLabel(settings.unit)}`} />
      </div>
    </Panel>
  );
}

export function NetworkCard({ snapshot, history, settings, onInspect }: Props) {
  const { network } = snapshot;
  const online = network.interface != null;

  return (
    <Panel
      icon={Network}
      title="Network"
      meta={network.interface ?? "No active interface"}
      onInspect={onInspect}
    >
      <div className="flex items-baseline gap-2">
        <span className="truncate font-mono text-[22px] leading-none tracking-tight tabular-nums">
          {rate(network.downBps, settings.rateUnit)}
        </span>
        <span className="text-xs text-ink-3">down</span>
      </div>
      <Sparkline
        className="flex-1"
        label="Download rate"
        samples={history.map((p) => ({ t: p.t, v: p.down }))}
        color="var(--color-ink-2)"
        format={(v) => axisMetric("net.downBps", v, settings)}
        minSpan={minSpan("net.downBps")}
      />
      <div>
        <Readout label="Upload" value={rate(network.upBps, settings.rateUnit)} />
        <Readout label="Local IP" value={online ? (network.localIp ?? DASH) : DASH} />
      </div>
    </Panel>
  );
}
