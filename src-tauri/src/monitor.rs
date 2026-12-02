//! The polling thread and the state shared with commands, tray and windows.

use std::collections::VecDeque;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::alerts::{Alarm, Engine, Rule};
use crate::history::History;
use crate::recorder::{Format, Recorder, Status};
use crate::sensors::{Collector, PollOptions, Snapshot};
use crate::settings::{RateUnit, Settings, Unit};
use crate::{shell, tray};

const HISTORY_MS: u64 = 62_000;
const BURN_IN_INTERVAL: Duration = Duration::from_secs(180);
/// A throttle flag must persist briefly before it is worth a notification.
const THROTTLE_SUSTAIN: Duration = Duration::from_secs(2);

/// The dashboard's one-minute sparklines.
#[derive(Debug, Clone, Serialize)]
pub struct HistoryPoint {
    pub t: u64,
    pub cpu: Option<f32>,
    pub gpu: Option<f32>,
    /// Memory in use, percent.
    pub ram: Option<f32>,
    /// Hottest drive.
    pub storage: Option<f32>,
    /// Network throughput, bytes per second.
    pub down: Option<f32>,
    pub up: Option<f32>,
}

impl HistoryPoint {
    fn from_snapshot(snap: &Snapshot) -> Self {
        Self {
            t: snap.timestamp_ms,
            cpu: snap.cpu.temp_c,
            gpu: snap.gpu.temp_c,
            ram: snap.memory_used_pct(),
            storage: snap
                .storage
                .drives
                .iter()
                .filter_map(|d| d.temp_c)
                .reduce(f32::max),
            down: snap.network.down_bps.map(|v| v as f32),
            up: snap.network.up_bps.map(|v| v as f32),
        }
    }
}

#[derive(Default)]
pub struct Telemetry {
    pub latest: Option<Snapshot>,
    pub history: VecDeque<HistoryPoint>,
}

impl Telemetry {
    fn record(&mut self, snap: Snapshot) {
        let now = snap.timestamp_ms;
        self.history.push_back(HistoryPoint::from_snapshot(&snap));
        while self
            .history
            .front()
            // A point from the "future" means the system clock was set back.
            .is_some_and(|p| p.t > now || now - p.t > HISTORY_MS)
        {
            self.history.pop_front();
        }
        self.latest = Some(snap);
    }
}

pub struct AppState {
    settings: Mutex<Settings>,
    pub settings_path: PathBuf,
    /// Where recordings and exports are written.
    pub export_dir: PathBuf,
    telemetry: Mutex<Telemetry>,
    history: Mutex<History>,
    recorder: Mutex<Option<Recorder>>,
    /// Set by the UI while a view needs the more expensive readings.
    watch_processes: AtomicBool,
    watch_video: AtomicBool,
    wake: Sender<()>,
}

/// A poisoned lock only means another thread panicked; the data is still usable.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

impl AppState {
    pub fn new(settings_path: PathBuf, export_dir: PathBuf, wake: Sender<()>) -> Self {
        Self {
            settings: Mutex::new(Settings::load(&settings_path)),
            settings_path,
            export_dir,
            telemetry: Mutex::default(),
            history: Mutex::default(),
            recorder: Mutex::default(),
            watch_processes: AtomicBool::new(false),
            watch_video: AtomicBool::new(false),
            wake,
        }
    }

    pub fn settings(&self) -> Settings {
        lock(&self.settings).clone()
    }

    /// Applies `change`, persists the result and wakes the poller.
    pub fn modify_settings(&self, change: impl FnOnce(&mut Settings)) -> Settings {
        let mut guard = lock(&self.settings);
        let mut next = guard.clone();
        change(&mut next);
        let next = next.sanitized();
        if next != *guard {
            *guard = next.clone();
            if let Err(error) = next.save(&self.settings_path) {
                eprintln!("thermion: could not save settings: {error}");
            }
            let _ = self.wake.send(());
        }
        next
    }

    pub fn telemetry(&self) -> MutexGuard<'_, Telemetry> {
        lock(&self.telemetry)
    }

    pub fn history(&self) -> MutexGuard<'_, History> {
        lock(&self.history)
    }

    pub fn set_watch(&self, processes: bool, video: bool) {
        let processes_before = self.watch_processes.swap(processes, Ordering::Relaxed);
        let video_before = self.watch_video.swap(video, Ordering::Relaxed);
        // Show newly requested data without waiting for a slow poll interval.
        if (processes && !processes_before) || (video && !video_before) {
            let _ = self.wake.send(());
        }
    }

    pub fn recording(&self) -> Status {
        lock(&self.recorder)
            .as_ref()
            .map(Recorder::status)
            .unwrap_or_default()
    }

    /// Does nothing if a recording is already running.
    pub fn start_recording(&self, format: Format) -> Result<Status, String> {
        let first = self
            .telemetry()
            .latest
            .as_ref()
            .map(Snapshot::metrics)
            .unwrap_or_default();
        let mut recorder = lock(&self.recorder);
        if recorder.is_none() {
            let started = Recorder::start(&self.export_dir, format, &first)
                .map_err(|e| format!("Could not start recording: {e}"))?;
            *recorder = Some(started);
        }
        Ok(recorder.as_ref().map(Recorder::status).unwrap_or_default())
    }

    /// Completes the file and returns where it is.
    pub fn stop_recording(&self) -> Status {
        let finished = lock(&self.recorder).take();
        let mut status = finished.as_ref().map(Recorder::status).unwrap_or_default();
        status.active = false;
        status
    }

    /// Appends one sample. Returns a message if the recording had to end.
    fn record_sample(&self, t_ms: u64, metrics: &[(String, f32)]) -> Option<String> {
        let mut guard = lock(&self.recorder);
        let message = match guard.as_mut()?.record(t_ms, metrics) {
            Ok(true) => return None,
            Ok(false) => "The recording reached its size limit and was saved.".to_string(),
            Err(error) => format!("Recording stopped: {error}"),
        };
        *guard = None;
        Some(message)
    }
}

pub fn format_temp(temp_c: f32, unit: Unit) -> String {
    match unit {
        Unit::C => format!("{temp_c:.0} °C"),
        Unit::F => format!("{:.0} °F", temp_c * 9.0 / 5.0 + 32.0),
    }
}

fn metric_label(key: &str) -> &str {
    match key {
        "cpu.tempC" => "CPU temperature",
        "cpu.loadPct" => "CPU load",
        "cpu.powerW" => "CPU power",
        "cpu.clockGhz" => "CPU clock",
        "gpu.tempC" => "GPU temperature",
        "gpu.hotspotC" => "GPU hotspot",
        "gpu.memTempC" => "GPU memory temperature",
        "gpu.loadPct" => "GPU load",
        "gpu.powerW" => "GPU power",
        "gpu.fanRpm" => "GPU fan",
        "memory.usedPct" => "Memory use",
        "storage.hottestC" => "Drive temperature",
        "net.downBps" => "Download rate",
        "net.upBps" => "Upload rate",
        other => other,
    }
}

fn format_value(key: &str, value: f32, settings: &Settings) -> String {
    if key.ends_with('C') {
        format_temp(value, settings.unit)
    } else if key.ends_with("Pct") {
        format!("{value:.0} %")
    } else if key.ends_with("Bps") {
        match settings.rate_unit {
            RateUnit::Bytes => format!("{:.1} MB/s", value / 1e6),
            RateUnit::Bits => format!("{:.1} Mbps", value * 8.0 / 1e6),
        }
    } else if key.ends_with('W') {
        format!("{value:.0} W")
    } else if key.ends_with("Rpm") {
        format!("{value:.0} RPM")
    } else if key.ends_with("Mhz") {
        format!("{value:.0} MHz")
    } else if key.ends_with("Ghz") {
        format!("{value:.2} GHz")
    } else {
        format!("{value:.1}")
    }
}

/// The three built-in temperature limits plus the user's own rules.
fn rules(settings: &Settings) -> Vec<Rule> {
    let builtin = |id: &str, metric: &str, value: f32| Rule {
        id: id.into(),
        metric: metric.into(),
        above: true,
        value,
        for_s: settings.alert_sustain_s,
        enabled: true,
    };
    let mut rules = vec![
        builtin("cpu", "cpu.tempC", settings.cpu_threshold_c),
        builtin("gpu", "gpu.tempC", settings.gpu_threshold_c),
        builtin("drive", "storage.hottestC", settings.storage_threshold_c),
    ];
    rules.extend(settings.rules.iter().map(|rule| Rule {
        id: format!("custom.{}", rule.id),
        ..rule.clone()
    }));
    rules
}

fn notify(app: &AppHandle, title: &str, body: &str) {
    if let Err(error) = app.notification().builder().title(title).body(body).show() {
        eprintln!("thermion: notification failed: {error}");
    }
}

#[derive(Default)]
struct Alarms {
    engine: Engine,
    throttle: Alarm,
}

impl Alarms {
    fn check(
        &mut self,
        app: &AppHandle,
        snap: &Snapshot,
        metrics: &[(String, f32)],
        settings: &Settings,
    ) {
        let now = Instant::now();
        // Always evaluate so that enabling alerts mid-spike behaves.
        let rules = rules(settings);
        for (rule, reading) in self.engine.evaluate(&rules, metrics, now) {
            if !settings.alerts_enabled {
                continue;
            }
            let label = metric_label(&rule.metric);
            let direction = if rule.above { "high" } else { "low" };
            let body = format!(
                "{label} is at {} (limit {}).",
                format_value(&rule.metric, reading, settings),
                format_value(&rule.metric, rule.value, settings)
            );
            notify(app, &format!("{label} {direction}"), &body);
        }

        let throttled: Vec<&str> = [
            (snap.cpu.is_throttling, "CPU"),
            (snap.gpu.is_throttling, "GPU"),
        ]
        .iter()
        .filter_map(|&(on, name)| on.then_some(name))
        .collect();
        let active = !throttled.is_empty();
        let fire = self.throttle.update(active, !active, THROTTLE_SUSTAIN, now);
        if fire && settings.alerts_enabled && settings.alert_on_throttle {
            let body = format!(
                "{} slowed down to stay within thermal limits.",
                throttled.join(" and ")
            );
            notify(app, "Thermal throttling", &body);
        }
    }
}

pub fn spawn(app: AppHandle, wake: Receiver<()>) -> std::io::Result<()> {
    std::thread::Builder::new()
        .name("telemetry".into())
        .spawn(move || run(app, wake))
        .map(|_| ())
}

fn run(app: AppHandle, wake: Receiver<()>) {
    let mut collector = Collector::new();
    let mut alarms = Alarms::default();
    let mut tray_cache = tray::Cache::default();
    let mut shifted_at = Instant::now();
    let mut shift_step = 0;

    loop {
        let state = app.state::<AppState>();
        let settings = state.settings();
        // Nothing to draw while hidden or minimized, so skip the IPC and the
        // readings only the UI wants.
        let visible = app
            .webview_windows()
            .values()
            .any(|w| !w.is_minimized().unwrap_or(false));
        let recording = state.recording().active;
        let options = PollOptions {
            lhm_port: settings.lhm_port,
            simulate_missing: settings.simulate_missing,
            processes: visible && state.watch_processes.load(Ordering::Relaxed),
            video: recording || (visible && state.watch_video.load(Ordering::Relaxed)),
        };

        match catch_unwind(AssertUnwindSafe(|| collector.poll(options))) {
            Ok(snap) => {
                let metrics = snap.metrics();
                state.history().record(snap.timestamp_ms, &metrics);
                state.telemetry().record(snap.clone());
                if recording {
                    let ended = state.record_sample(snap.timestamp_ms, &metrics);
                    if let Some(message) = &ended {
                        notify(&app, "Thermion", message);
                        tray::sync(&app, &settings);
                    }
                    if visible || ended.is_some() {
                        let _ = app.emit("recording", state.recording());
                    }
                }
                if visible {
                    if let Err(error) = app.emit("telemetry", &snap) {
                        eprintln!("thermion: emit failed: {error}");
                    }
                }
                tray::update(&app, &snap, &settings, &mut tray_cache);
                alarms.check(&app, &snap, &metrics, &settings);
            }
            Err(_) => eprintln!("thermion: sensor poll panicked, retrying"),
        }

        if settings.glance_burn_in && shifted_at.elapsed() >= BURN_IN_INTERVAL {
            shell::nudge(&app, shift_step);
            shift_step = (shift_step + 1) % 4;
            shifted_at = Instant::now();
        }

        match wake.recv_timeout(Duration::from_millis(settings.poll_ms)) {
            // Settings changed: collapse any burst of wake-ups into one poll.
            Ok(()) => {
                while wake.try_recv().is_ok() {}
                // Rate counters need a minimum window to be meaningful.
                std::thread::sleep(Duration::from_millis(200));
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_are_described_in_the_chosen_units() {
        let mut settings = Settings {
            unit: Unit::F,
            ..Default::default()
        };
        assert_eq!(format_value("cpu.tempC", 85.0, &settings), "185 °F");
        assert_eq!(
            format_value("net.downBps", 2_500_000.0, &settings),
            "2.5 MB/s"
        );
        settings.rate_unit = RateUnit::Bits;
        assert_eq!(
            format_value("net.downBps", 2_500_000.0, &settings),
            "20.0 Mbps"
        );
    }

    #[test]
    fn custom_rules_cannot_collide_with_built_in_ones() {
        let settings = Settings {
            rules: vec![Rule {
                id: "cpu".into(),
                metric: "cpu.loadPct".into(),
                above: true,
                value: 99.0,
                for_s: 5,
                enabled: true,
            }],
            ..Default::default()
        };
        let ids: Vec<String> = rules(&settings).into_iter().map(|r| r.id).collect();
        assert_eq!(ids, ["cpu", "gpu", "drive", "custom.cpu"]);
    }
}
