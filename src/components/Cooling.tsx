import { Info, Minus, Plus } from "lucide-react";
import { useEffect, useRef, useState, type KeyboardEvent, type PointerEvent } from "react";
import { addPoint, dutyAt, FULL_SPEED_C, MAX_POINTS, MAX_TEMP, MIN_TEMP, movePoint, PRESETS } from "../lib/curves";
import { DASH, num, temp, toUnit, unitLabel } from "../lib/format";
import type { CoolingProfile, CurvePoint, Settings, Snapshot } from "../lib/types";
import { Button, Overlay, Section, Segmented, Sim } from "./ui";

const WIDTH = 640;
const HEIGHT = 250;
const LEFT = 36;
const BOTTOM = 20;
const TOP = 10;
const RIGHT = 12;

const x = (t: number) => LEFT + ((t - MIN_TEMP) / (MAX_TEMP - MIN_TEMP)) * (WIDTH - LEFT - RIGHT);
const y = (pct: number) => TOP + (1 - pct / 100) * (HEIGHT - TOP - BOTTOM);

function Editor({
  points,
  editable,
  marker,
  settings,
  selected,
  onSelect,
  onChange,
  onCommit,
}: {
  points: CurvePoint[];
  editable: boolean;
  /** Hottest measured chip temperature, if any. */
  marker: number | null;
  settings: Settings;
  selected: number;
  onSelect: (i: number) => void;
  onChange: (points: CurvePoint[]) => void;
  onCommit: (points: CurvePoint[]) => void;
}) {
  const svg = useRef<SVGSVGElement>(null);
  const drag = useRef<{ index: number; points: CurvePoint[] } | null>(null);
  const degrees = (t: number) => `${toUnit(t, settings.unit).toFixed(0)}°`;

  const onPointerDown = (index: number) => (event: PointerEvent<SVGGElement>) => {
    if (!editable) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    drag.current = { index, points };
    onSelect(index);
  };

  const onPointerMove = (event: PointerEvent<SVGGElement>) => {
    const active = drag.current;
    const box = svg.current?.getBoundingClientRect();
    if (!active || !box) return;
    const px = ((event.clientX - box.left) / box.width) * WIDTH;
    const py = ((event.clientY - box.top) / box.height) * HEIGHT;
    const tempC = MIN_TEMP + ((px - LEFT) / (WIDTH - LEFT - RIGHT)) * (MAX_TEMP - MIN_TEMP);
    const pct = (1 - (py - TOP) / (HEIGHT - TOP - BOTTOM)) * 100;
    active.points = movePoint(active.points, active.index, tempC, pct);
    onChange(active.points);
  };

  const onPointerUp = () => {
    if (drag.current) onCommit(drag.current.points);
    drag.current = null;
  };

  const onKeyDown = (index: number) => (event: KeyboardEvent) => {
    if (!editable) return;
    const step = event.shiftKey ? 5 : 1;
    const delta: Record<string, [number, number]> = {
      ArrowLeft: [-step, 0],
      ArrowRight: [step, 0],
      ArrowUp: [0, step],
      ArrowDown: [0, -step],
    };
    const move = delta[event.key];
    if (!move) return;
    event.preventDefault();
    const point = points[index];
    const next = movePoint(points, index, point.tempC + move[0], point.pct + move[1]);
    onChange(next);
    onCommit(next);
  };

  const first = points[0];
  const last = points[points.length - 1];
  const line = [
    `M${x(MIN_TEMP)},${y(first.pct)}`,
    ...points.map((p) => `L${x(p.tempC)},${y(p.pct)}`),
    `L${x(MAX_TEMP)},${y(last.pct)}`,
  ].join(" ");

  return (
    <svg ref={svg} viewBox={`0 0 ${WIDTH} ${HEIGHT}`} className="w-full touch-none" role="group" aria-label="Fan curve">
      {[0, 25, 50, 75, 100].map((pct) => (
        <g key={pct}>
          <line x1={LEFT} x2={WIDTH - RIGHT} y1={y(pct)} y2={y(pct)} stroke="var(--color-line)" strokeDasharray="1 4" />
          <text x={LEFT - 6} y={y(pct) + 3} textAnchor="end" className="fill-ink-3 font-mono text-[10px]">
            {pct}%
          </text>
        </g>
      ))}
      {[20, 40, 60, 80, 100].map((t) => (
        <text key={t} x={x(t)} y={HEIGHT - 5} textAnchor={t === 100 ? "end" : "middle"} className="fill-ink-3 font-mono text-[10px]">
          {degrees(t)}
        </text>
      ))}
      <line x1={x(FULL_SPEED_C)} x2={x(FULL_SPEED_C)} y1={TOP} y2={HEIGHT - BOTTOM} stroke="var(--color-line-strong)" strokeDasharray="4 4" />
      {marker != null && marker >= MIN_TEMP && marker <= MAX_TEMP && (
        <g>
          <line x1={x(marker)} x2={x(marker)} y1={TOP} y2={HEIGHT - BOTTOM} stroke="var(--color-ink-3)" />
          <circle cx={x(marker)} cy={y(dutyAt(points, marker))} r="3.5" fill="var(--color-ink-3)" />
        </g>
      )}
      <path d={line} fill="none" stroke="var(--color-ink)" strokeWidth="1.5" strokeLinejoin="round" />
      {points.map((p, i) => (
        <g
          key={i}
          role={editable ? "slider" : "img"}
          tabIndex={editable ? 0 : undefined}
          aria-label={`Point ${i + 1}: ${degrees(p.tempC)} gives ${p.pct} percent`}
          aria-valuenow={editable ? p.pct : undefined}
          aria-valuemin={editable ? 0 : undefined}
          aria-valuemax={editable ? 100 : undefined}
          className={editable ? "cursor-grab outline-none [&:focus-visible>circle:last-child]:stroke-ink" : ""}
          onPointerDown={onPointerDown(i)}
          onPointerMove={onPointerMove}
          onPointerUp={onPointerUp}
          onFocus={() => onSelect(i)}
          onKeyDown={onKeyDown(i)}
        >
          {/* A larger invisible target makes the point easy to grab. */}
          <circle cx={x(p.tempC)} cy={y(p.pct)} r="13" fill="transparent" />
          <circle
            cx={x(p.tempC)}
            cy={y(p.pct)}
            r={editable ? 5 : 3}
            fill={editable && selected === i ? "var(--color-ink)" : "var(--color-well)"}
            stroke={editable ? "var(--color-ink-2)" : "var(--color-ink)"}
            strokeWidth="1.5"
          />
        </g>
      ))}
    </svg>
  );
}

export function CoolingDialog({
  snapshot,
  settings,
  onChange,
  onClose,
}: {
  snapshot: Snapshot;
  settings: Settings;
  onChange: (patch: Partial<Settings>) => void;
  onClose: () => void;
}) {
  const profile = settings.coolingProfile;
  const custom = profile === "custom";
  const [draft, setDraft] = useState(settings.customCurve);
  const [selected, setSelected] = useState(0);
  useEffect(() => setDraft(settings.customCurve), [settings.customCurve]);

  const points = custom ? draft : PRESETS[profile];
  const commit = (customCurve: CurvePoint[]) => onChange({ customCurve });
  const edit = (next: CurvePoint[]) => {
    setDraft(next);
    commit(next);
  };

  const measured = [
    snapshot.simulated.includes("cpu.tempC") ? null : snapshot.cpu.tempC,
    snapshot.simulated.includes("gpu.tempC") ? null : snapshot.gpu.tempC,
  ].filter((t) => t != null);
  const marker = measured.length ? Math.max(...measured) : null;
  const point = points[Math.min(selected, points.length - 1)];

  return (
    <Overlay label="Cooling" title="Cooling" placement="center" onClose={onClose}>
      <div className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto px-1 pb-1">
        <div className="flex items-start gap-2.5 rounded-well border border-dashed border-line-strong px-3 py-2 text-xs text-ink-2">
          <Info size={14} className="mt-px shrink-0" />
          <p>
            <span className="text-ink">Read-only.</span> Thermion does not write fan speeds, so nothing here changes how your
            fans run. Curves are saved and previewed; apply them in your BIOS or your vendor’s tool.
          </p>
        </div>

        <Section title="Detected fans">
          {snapshot.fans.length ? (
            <ul>
              {snapshot.fans.map((fan) => (
                <li key={fan.id} className="flex items-center gap-3 border-b border-dashed border-line py-1.5 last:border-b-0">
                  <span className="min-w-0 flex-1 truncate text-xs text-ink-2">
                    {fan.label}
                    <Sim show={fan.id === "gpu" && snapshot.simulated.includes("gpu.fanRpm")} />
                  </span>
                  <span className="font-mono text-[13px] tabular-nums">
                    {num(fan.rpm)} <span className="text-[10.5px] text-ink-3">RPM</span>
                  </span>
                  <span className="w-12 text-right font-mono text-[13px] tabular-nums">
                    {fan.pct == null ? DASH : `${fan.pct.toFixed(0)}%`}
                  </span>
                </li>
              ))}
            </ul>
          ) : (
            <p className="text-[11px] text-ink-3">No fan sensors are exposed on this system.</p>
          )}
        </Section>

        <Section
          title="Curve preview"
          aside={
            marker != null && (
              <span className="font-mono text-[11px] text-ink-3 tabular-nums">
                {temp(marker, settings.unit)}
                {unitLabel(settings.unit)} now would ask for {dutyAt(points, marker).toFixed(0)}%
              </span>
            )
          }
        >
          <Segmented<CoolingProfile>
            label="Cooling profile"
            className="bg-shell"
            value={profile}
            options={[["silent", "Silent"], ["balanced", "Balanced"], ["performance", "Performance"], ["custom", "Custom"]]}
            onChange={(coolingProfile) => onChange({ coolingProfile })}
          />
          <Editor
            points={points}
            editable={custom}
            marker={marker}
            settings={settings}
            selected={selected}
            onSelect={setSelected}
            onChange={setDraft}
            onCommit={commit}
          />
          {custom ? (
            <div className="flex flex-wrap items-center gap-2">
              <span className="font-mono text-[11px] text-ink-2 tabular-nums">
                {temp(point.tempC, settings.unit)}
                {unitLabel(settings.unit)} → {point.pct}%
              </span>
              <span className="flex-1 text-right text-[11px] text-ink-3">Drag points, or focus one and use the arrow keys.</span>
              <Button icon={Plus} disabled={points.length >= MAX_POINTS} onClick={() => edit(addPoint(points))}>
                Add point
              </Button>
              <Button
                icon={Minus}
                disabled={points.length <= 2}
                onClick={() => {
                  edit(points.filter((_, i) => i !== Math.min(selected, points.length - 1)));
                  setSelected(0);
                }}
              >
                Remove
              </Button>
            </div>
          ) : (
            <div className="flex items-center justify-between gap-2">
              <span className="text-[11px] text-ink-3">Every curve reaches full speed by {temp(FULL_SPEED_C, settings.unit)}°.</span>
              <Button onClick={() => onChange({ coolingProfile: "custom", customCurve: PRESETS[profile] })}>Edit as custom</Button>
            </div>
          )}
        </Section>
      </div>
    </Overlay>
  );
}
