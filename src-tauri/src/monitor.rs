//! The polling thread and the state shared with commands, tray and windows.

use std::collections::VecDeque;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::alerts::Alarm;
use crate::sensors::{Collector, Snapshot};
use crate::settings::{Settings, Unit};
use crate::tray;

const HISTORY_MS: u64 = 62_000;

#[derive(Debug, Clone, Serialize)]
pub struct HistoryPoint {
    pub t: u64,
    pub cpu: Option<f32>,
    pub gpu: Option<f32>,
    /// Memory in use, percent.
    pub ram: Option<f32>,
    /// Hottest drive.
    pub storage: Option<f32>,
}

impl HistoryPoint {
    fn from_snapshot(snap: &Snapshot) -> Self {
        Self {
            t: snap.timestamp_ms,
            cpu: snap.cpu.temp_c,
            gpu: snap.gpu.temp_c,
            ram: match (snap.memory.used_gb, snap.memory.total_gb) {
                (Some(used), Some(total)) if total > 0.0 => Some(used / total * 100.0),
                _ => None,
            },
            storage: snap
                .storage
                .drives
                .iter()
                .filter_map(|d| d.temp_c)
                .reduce(f32::max),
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
    telemetry: Mutex<Telemetry>,
    wake: Sender<()>,
}

/// A poisoned lock only means another thread panicked; the data is still usable.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

impl AppState {
    pub fn new(settings_path: PathBuf, wake: Sender<()>) -> Self {
        Self {
            settings: Mutex::new(Settings::load(&settings_path)),
            settings_path,
            telemetry: Mutex::default(),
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
}

pub fn format_temp(temp_c: f32, unit: Unit) -> String {
    match unit {
        Unit::C => format!("{temp_c:.0} °C"),
        Unit::F => format!("{:.0} °F", temp_c * 9.0 / 5.0 + 32.0),
    }
}

struct Alarms {
    cpu: Alarm,
    gpu: Alarm,
    storage: Alarm,
}

impl Alarms {
    fn check(&mut self, app: &AppHandle, snap: &Snapshot, settings: &Settings) {
        let now = Instant::now();
        let checks = [
            (
                &mut self.cpu,
                "CPU",
                snap.real_cpu_temp(),
                settings.cpu_threshold_c,
            ),
            (
                &mut self.gpu,
                "GPU",
                snap.real_gpu_temp(),
                settings.gpu_threshold_c,
            ),
            (
                &mut self.storage,
                "Drive",
                snap.real_storage_temp(),
                settings.storage_threshold_c,
            ),
        ];
        for (alarm, label, temp, threshold) in checks {
            // Always advance the alarm so that enabling alerts mid-spike behaves.
            let fire = alarm.update(temp, threshold, now);
            let Some(temp) = temp.filter(|_| fire && settings.alerts_enabled) else {
                continue;
            };
            let body = format!(
                "{label} is at {} (limit {}).",
                format_temp(temp, settings.unit),
                format_temp(threshold, settings.unit)
            );
            if let Err(error) = app
                .notification()
                .builder()
                .title(format!("{label} temperature high"))
                .body(body)
                .show()
            {
                eprintln!("thermion: notification failed: {error}");
            }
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
    let mut alarms = Alarms {
        cpu: Alarm::default(),
        gpu: Alarm::default(),
        storage: Alarm::default(),
    };
    let mut tray_cache = tray::Cache::default();

    loop {
        let state = app.state::<AppState>();
        let settings = state.settings();

        let polled = catch_unwind(AssertUnwindSafe(|| {
            collector.poll(settings.lhm_port, settings.simulate_missing)
        }));
        match polled {
            Ok(snap) => {
                state.telemetry().record(snap.clone());
                // Nothing to draw while hidden or minimized, so skip the IPC.
                let visible = app
                    .webview_windows()
                    .values()
                    .any(|w| !w.is_minimized().unwrap_or(false));
                if visible {
                    if let Err(error) = app.emit("telemetry", &snap) {
                        eprintln!("thermion: emit failed: {error}");
                    }
                }
                tray::update(&app, &snap, &settings, &mut tray_cache);
                alarms.check(&app, &snap, &settings);
            }
            Err(_) => eprintln!("thermion: sensor poll panicked, retrying"),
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
