import { ArrowDown, ArrowUp, Bell, Download, FolderOpen, Plus, Trash2 } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { duration, fromUnit, toUnit, unitLabel } from "../lib/format";
import { GLANCE_METRICS } from "../lib/glance";
import { api } from "../lib/ipc";
import { fromRuleValue, metricLabel, RULE_METRICS, ruleDefault, ruleUnit, toRuleValue } from "../lib/metrics";
import type { ExportFormat, Recording, Rule, Settings, Unit } from "../lib/types";
import { Button, Overlay, Section, Segmented, Toggle } from "./ui";

export type SettingsTab = "general" | "glance" | "alerts";

interface Props {
  tab: SettingsTab;
  settings: Settings;
  autostart: boolean;
  recording: Recording | null;
  exportDir: string;
  now: number;
  onTab: (tab: SettingsTab) => void;
  onChange: (patch: Partial<Settings>) => void;
  onAutostart: (enabled: boolean) => Promise<void>;
  onRecord: (format: ExportFormat | null) => void;
  onExport: (format: ExportFormat) => void;
  onClose: () => void;
}

function Row({ label, hint, children }: { label: string; hint?: string; children: ReactNode }) {
  return (
    <div className="flex items-center justify-between gap-3">
      <div className="min-w-0">
        <div className="text-[13px]">{label}</div>
        {hint && <div className="text-[11px] leading-snug text-ink-3">{hint}</div>}
      </div>
      {children}
    </div>
  );
}

/** Segmented controls sit inside wells, so they get the shell colour as a track. */
function Choice<T extends string | number>(props: { label: string; value: T; options: [T, string][]; onChange: (v: T) => void }) {
  return <Segmented {...props} className="border border-line bg-shell" />;
}

/** A choice too wide to sit beside its label. */
function Stacked({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="flex flex-col gap-1.5">
      <div className="text-[13px]">{label}</div>
      {children}
    </div>
  );
}

const FIELD = "rounded-control border border-line bg-shell px-2 py-1 text-xs outline-none focus:border-line-strong";

/** A number input that saves on Enter or when it loses focus. */
function NumberField({
  value,
  min,
  max,
  label,
  onCommit,
  className = "w-16",
}: {
  value: number;
  min: number;
  max: number;
  label: string;
  onCommit: (v: number) => void;
  className?: string;
}) {
  const shown = String(Math.round(value * 10) / 10);
  const [text, setText] = useState(shown);
  useEffect(() => setText(shown), [shown]);

  const commit = () => {
    const next = Number(text);
    if (text.trim() !== "" && Number.isFinite(next) && next >= min && next <= max) {
      if (text !== shown) onCommit(next);
    } else setText(shown);
  };

  return (
    <input
      aria-label={label}
      inputMode="decimal"
      className={`${FIELD} shrink-0 text-right font-mono tabular-nums ${className}`}
      value={text}
      onChange={(e) => setText(e.target.value)}
      onBlur={commit}
      onKeyDown={(e) => e.key === "Enter" && commit()}
    />
  );
}

function Threshold({ label, celsius, unit, onCommit }: { label: string; celsius: number; unit: Unit; onCommit: (c: number) => void }) {
  // Dragging only updates local state; the value is saved on release.
  const [draft, setDraft] = useState(celsius);
  useEffect(() => setDraft(celsius), [celsius]);
  const commit = () => draft !== celsius && onCommit(draft);

  return (
    <label className="block">
      <div className="flex justify-between text-[13px]">
        <span>{label}</span>
        <span className="font-mono text-xs text-ink-2 tabular-nums">
          {toUnit(draft, unit).toFixed(0)} {unitLabel(unit)}
        </span>
      </div>
      <input
        type="range"
        className="mt-1 w-full accent-ok"
        min={Math.round(toUnit(40, unit))}
        max={Math.round(toUnit(110, unit))}
        value={Math.round(toUnit(draft, unit))}
        onChange={(e) => setDraft(fromUnit(Number(e.target.value), unit))}
        onPointerUp={commit}
        onKeyUp={commit}
        onBlur={commit}
      />
    </label>
  );
}

function General(props: Props & { onError: (message: string | null) => void }) {
  const { settings, autostart, recording, exportDir, now, onChange, onAutostart, onRecord, onExport, onError } = props;
  const active = !!recording?.active;

  return (
    <>
      <Section title="Display">
        <Stacked label="Theme">
          <Choice
            label="Theme"
            value={settings.theme}
            options={[["matte", "Matte"], ["oled", "OLED"], ["glass", "Glass"], ["light", "Light"]]}
            onChange={(theme) => onChange({ theme })}
          />
        </Stacked>
        <Row label="Temperature">
          <Choice label="Temperature unit" value={settings.unit} options={[["c", "°C"], ["f", "°F"]]} onChange={(unit) => onChange({ unit })} />
        </Row>
        <Row label="Transfer rates">
          <Choice label="Rate unit" value={settings.rateUnit} options={[["bytes", "MB/s"], ["bits", "Mbps"]]} onChange={(rateUnit) => onChange({ rateUnit })} />
        </Row>
        <Stacked label="Polling interval">
          <Choice
            label="Polling interval"
            value={settings.pollMs}
            options={[[250, "250 ms"], [500, "500 ms"], [1000, "1 s"], [2000, "2 s"]]}
            onChange={(pollMs) => onChange({ pollMs })}
          />
        </Stacked>
        <Row label="Tray icon shows">
          <Choice label="Tray icon source" value={settings.traySource} options={[["auto", "Auto"], ["cpu", "CPU"], ["gpu", "GPU"]]} onChange={(traySource) => onChange({ traySource })} />
        </Row>
      </Section>

      <Section title="Session log">
        <Row
          label={active ? "Recording" : "Record session"}
          hint={
            active
              ? `${duration((now - (recording.startedMs ?? now)) / 1000)} · ${recording.samples} samples`
              : "Streams every reading to a file until you stop."
          }
        >
          {active ? (
            <Button onClick={() => onRecord(null)}>Stop</Button>
          ) : (
            <div className="flex gap-1.5">
              <Button onClick={() => onRecord("csv")}>CSV</Button>
              <Button onClick={() => onRecord("json")}>JSON</Button>
            </div>
          )}
        </Row>
        <Row label="Export last hour" hint="One row per second.">
          <div className="flex gap-1.5">
            <Button icon={Download} onClick={() => onExport("csv")}>
              CSV
            </Button>
            <Button icon={Download} onClick={() => onExport("json")}>
              JSON
            </Button>
          </div>
        </Row>
        <Button icon={FolderOpen} onClick={() => api.openExportDir().catch((e) => onError(String(e)))}>
          Open folder
        </Button>
        <p className="font-mono text-[10.5px] break-all text-ink-3">{exportDir}</p>
      </Section>

      <Section title="System">
        <Row label="Launch at startup">
          <Toggle label="Launch at startup" checked={autostart} onChange={(v) => onAutostart(v).then(() => onError(null), (e) => onError(String(e)))} />
        </Row>
        <Row label="Minimize to tray on close">
          <Toggle label="Minimize to tray on close" checked={settings.minimizeToTray} onChange={(minimizeToTray) => onChange({ minimizeToTray })} />
        </Row>
      </Section>

      <Section title="Sensors">
        <Row label="Simulate missing sensors" hint="Fills gaps with fake values marked SIM. They are never logged or alerted on.">
          <Toggle label="Simulate missing sensors" checked={settings.simulateMissing} onChange={(simulateMissing) => onChange({ simulateMissing })} />
        </Row>
        <Row label="LibreHardwareMonitor port" hint="Its web server supplies CPU temperature on Windows. 0 turns this off.">
          <NumberField
            label="LibreHardwareMonitor port"
            value={settings.lhmPort}
            min={0}
            max={65535}
            onCommit={(v) => onChange({ lhmPort: Math.round(v) })}
          />
        </Row>
      </Section>
    </>
  );
}

function Glance({ settings, onChange }: Props) {
  const chosen = settings.glanceMetrics;
  const vertical = settings.glanceStyle === "vertical";

  const toggle = (id: string) =>
    onChange({ glanceMetrics: chosen.includes(id) ? chosen.filter((m) => m !== id) : [...chosen, id] });

  const shift = (index: number, by: number) => {
    const next = [...chosen];
    [next[index], next[index + by]] = [next[index + by], next[index]];
    onChange({ glanceMetrics: next });
  };

  const edge = (glanceDock: Settings["glanceDock"]) => onChange({ glanceDock });

  return (
    <>
      <Section title="Layout">
        <Stacked label="Style">
          <Choice
            label="Glance style"
            value={settings.glanceStyle}
            options={[["pill", "Pill"], ["vertical", "Vertical dock"], ["text", "Text only"]]}
            onChange={(glanceStyle) => onChange({ glanceStyle })}
          />
        </Stacked>
        <Row label="Dock to">
          {vertical ? (
            <Choice label="Dock edge" value={settings.glanceDock} options={[["left", "Left"], ["right", "Right"]]} onChange={edge} />
          ) : (
            <Choice label="Dock edge" value={settings.glanceDock} options={[["top", "Top"], ["bottom", "Bottom"]]} onChange={edge} />
          )}
        </Row>
        <Row label="OLED burn-in protection" hint="Shifts the bar by one pixel every three minutes.">
          <Toggle label="Burn-in protection" checked={settings.glanceBurnIn} onChange={(glanceBurnIn) => onChange({ glanceBurnIn })} />
        </Row>
        <Row label="Click-through lock" hint="Clicks pass through the bar. Unlock from the tray menu or by starting Thermion again.">
          <Toggle label="Click-through lock" checked={settings.glanceLocked} onChange={(glanceLocked) => onChange({ glanceLocked })} />
        </Row>
        <Button onClick={() => api.setGlance(true)}>Show glance bar</Button>
      </Section>

      <Section title="Metrics, in order">
        <ul className="flex flex-col gap-1">
          {chosen.map((id, i) => (
            <li key={id} className="flex items-center gap-2 rounded-control border border-line bg-shell py-1 pr-1 pl-2">
              <span className="flex-1 text-xs">{GLANCE_METRICS[id]?.name ?? id}</span>
              <button type="button" aria-label="Move up" disabled={i === 0} onClick={() => shift(i, -1)} className="rounded-chip p-1 text-ink-2 hover:bg-raised disabled:opacity-25">
                <ArrowUp size={12} />
              </button>
              <button type="button" aria-label="Move down" disabled={i === chosen.length - 1} onClick={() => shift(i, 1)} className="rounded-chip p-1 text-ink-2 hover:bg-raised disabled:opacity-25">
                <ArrowDown size={12} />
              </button>
              <button type="button" aria-label="Remove" disabled={chosen.length === 1} onClick={() => toggle(id)} className="rounded-chip p-1 text-ink-2 hover:bg-raised disabled:opacity-25">
                <Trash2 size={12} />
              </button>
            </li>
          ))}
        </ul>
        <div className="flex flex-wrap gap-1.5">
          {Object.entries(GLANCE_METRICS)
            .filter(([id]) => !chosen.includes(id))
            .map(([id, metric]) => (
              <button
                key={id}
                type="button"
                onClick={() => toggle(id)}
                className="flex items-center gap-1 rounded-chip border border-dashed border-line-strong px-2 py-1 text-[11px] text-ink-2 hover:text-ink"
              >
                <Plus size={11} /> {metric.name}
              </button>
            ))}
        </div>
        <p className="text-[11px] text-ink-3">Frame rate is not offered: reading it needs administrator tracing.</p>
      </Section>
    </>
  );
}

function RuleRow({ rule, settings, onChange }: { rule: Rule; settings: Settings; onChange: (rules: Rule[]) => void }) {
  const patch = (next: Partial<Rule>) => onChange(settings.rules.map((r) => (r.id === rule.id ? { ...r, ...next } : r)));

  return (
    <li className="flex flex-col gap-1.5 rounded-control border border-line bg-shell p-2">
      <div className="flex items-center gap-2">
        <select
          aria-label="Reading"
          className={`${FIELD} min-w-0 flex-1`}
          value={rule.metric}
          onChange={(e) => patch({ metric: e.target.value, value: ruleDefault(e.target.value) })}
        >
          {RULE_METRICS.map(([key]) => (
            <option key={key} value={key}>
              {metricLabel(key)}
            </option>
          ))}
        </select>
        <Toggle label="Rule enabled" checked={rule.enabled} onChange={(enabled) => patch({ enabled })} />
        <button type="button" aria-label="Delete rule" onClick={() => onChange(settings.rules.filter((r) => r.id !== rule.id))} className="rounded-chip p-1 text-ink-2 hover:bg-raised hover:text-hot">
          <Trash2 size={12} />
        </button>
      </div>
      <div className="flex items-center gap-1.5 text-[11px] text-ink-3">
        <select aria-label="Condition" className={FIELD} value={rule.above ? "above" : "below"} onChange={(e) => patch({ above: e.target.value === "above" })}>
          <option value="above">at least</option>
          <option value="below">at most</option>
        </select>
        <NumberField
          label="Limit"
          value={fromRuleValue(rule.metric, rule.value, settings)}
          min={0}
          max={100000}
          onCommit={(v) => patch({ value: toRuleValue(rule.metric, v, settings) })}
        />
        <span>{ruleUnit(rule.metric, settings)}</span>
        <span className="ml-auto">for</span>
        <NumberField label="Seconds" value={rule.forS} min={0} max={3600} className="w-12" onCommit={(v) => patch({ forS: Math.round(v) })} />
        <span>s</span>
      </div>
    </li>
  );
}

function Alerts({ settings, onChange, onError }: Props & { onError: (message: string | null) => void }) {
  const setRules = (rules: Rule[]) => onChange({ rules });

  return (
    <>
      <Section title="Notifications">
        <Row label="Notifications">
          <Toggle label="Notifications" checked={settings.alertsEnabled} onChange={(alertsEnabled) => onChange({ alertsEnabled })} />
        </Row>
        <Row label="Thermal throttling" hint="Notify when the CPU or GPU slows down to stay cool, where detectable.">
          <Toggle label="Alert on thermal throttling" checked={settings.alertOnThrottle} onChange={(alertOnThrottle) => onChange({ alertOnThrottle })} />
        </Row>
        <Button
          icon={Bell}
          onClick={() =>
            api.testNotification().then(
              () => onError(null),
              (e) => onError(String(e)),
            )
          }
        >
          Send test notification
        </Button>
      </Section>

      <Section title="Temperature limits">
        <Threshold label="CPU limit" celsius={settings.cpuThresholdC} unit={settings.unit} onCommit={(cpuThresholdC) => onChange({ cpuThresholdC })} />
        <Threshold label="GPU limit" celsius={settings.gpuThresholdC} unit={settings.unit} onCommit={(gpuThresholdC) => onChange({ gpuThresholdC })} />
        <Threshold label="Drive limit" celsius={settings.storageThresholdC} unit={settings.unit} onCommit={(storageThresholdC) => onChange({ storageThresholdC })} />
        <Row label="Sustained for" hint="Seconds over a limit before notifying.">
          <NumberField label="Sustain seconds" value={settings.alertSustainS} min={0} max={600} onCommit={(v) => onChange({ alertSustainS: Math.round(v) })} />
        </Row>
      </Section>

      <Section title="Your rules">
        {settings.rules.length > 0 && (
          <ul className="flex flex-col gap-1.5">
            {settings.rules.map((rule) => (
              <RuleRow key={rule.id} rule={rule} settings={settings} onChange={setRules} />
            ))}
          </ul>
        )}
        <Button
          icon={Plus}
          disabled={settings.rules.length >= 16}
          onClick={() =>
            setRules([
              ...settings.rules,
              { id: Date.now().toString(36), metric: "cpu.tempC", above: true, value: 85, forS: 10, enabled: true },
            ])
          }
        >
          Add rule
        </Button>
      </Section>
    </>
  );
}

export function SettingsDrawer(props: Props) {
  const [message, setMessage] = useState<string | null>(null);

  return (
    <Overlay label="Settings" title="Settings" placement="narrow" onClose={props.onClose}>
      <div className="px-1 pb-2">
        <Segmented
          label="Settings section"
          value={props.tab}
          options={[["general", "General"], ["glance", "Glance"], ["alerts", "Alerts"]]}
          onChange={props.onTab}
        />
      </div>
      <div className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto px-1 pb-1">
        {props.tab === "general" && <General {...props} onError={setMessage} />}
        {props.tab === "glance" && <Glance {...props} />}
        {props.tab === "alerts" && <Alerts {...props} onError={setMessage} />}
        {message && <p className="px-1 text-xs text-hot">{message}</p>}
      </div>
    </Overlay>
  );
}
