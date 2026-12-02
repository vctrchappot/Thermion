//! Top consumers. Enumerating every process is the most expensive thing Thermion
//! does, so it only happens while a view shows the result, at most every two
//! seconds, and the cache is released afterwards.

use std::time::{Duration, Instant};

use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, RefreshKind, System};

use super::{Process, TopProcesses};

const INTERVAL: Duration = Duration::from_secs(2);
const TOP: usize = 5;

#[derive(Default)]
pub struct ProcessSource {
    system: Option<System>,
    refreshed_at: Option<Instant>,
    latest: Option<TopProcesses>,
}

impl ProcessSource {
    pub fn poll(&mut self, watched: bool) -> Option<TopProcesses> {
        if !watched {
            *self = Self::default();
            return None;
        }
        if self.refreshed_at.is_some_and(|at| at.elapsed() < INTERVAL) {
            return self.latest.clone();
        }
        let first = self.system.is_none();
        if first {
            self.system = System::new_with_specifics(RefreshKind::nothing()).ok();
        }
        let system = self.system.as_mut()?;
        system.refresh_memory();
        system.refresh_cpu_list(sysinfo::CpuRefreshKind::nothing());
        system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing().with_cpu().with_memory(),
        );
        self.refreshed_at = Some(Instant::now());
        // CPU usage needs two samples; the first pass only primes the counters.
        if first {
            return None;
        }

        let cpus = system.cpus().len().max(1) as f32;
        let total = system.total_memory().max(1) as f32;
        let all: Vec<Process> = system
            .processes()
            .values()
            // Linux lists threads too; pid 0 is the Windows idle process.
            .filter(|p| p.thread_kind().is_none() && p.pid() != Pid::from_u32(0))
            .map(|p| Process {
                name: p.name().to_string_lossy().into_owned(),
                pid: p.pid().as_u32(),
                cpu_pct: p.cpu_usage() / cpus,
                memory_bytes: p.memory(),
                memory_pct: p.memory() as f32 / total * 100.0,
            })
            .collect();

        let top = |compare: fn(&Process, &Process) -> std::cmp::Ordering| {
            let mut list = all.clone();
            list.sort_by(compare);
            list.truncate(TOP);
            list
        };
        self.latest = Some(TopProcesses {
            by_cpu: top(|a, b| b.cpu_pct.total_cmp(&a.cpu_pct)),
            by_memory: top(|a, b| b.memory_bytes.cmp(&a.memory_bytes)),
        });
        self.latest.clone()
    }
}
