//! Session statistics and bounded in-memory history.
//!
//! Each tracked series keeps two fixed-size rings: native-rate samples for the
//! one-minute view and one bucket per second for up to an hour. Memory is capped
//! at roughly 60 KB per series and cannot grow with uptime.

use std::collections::{BTreeMap, HashMap, VecDeque};

use serde::Serialize;

use crate::sensors::has_history;

const FINE_MS: u64 = 61_000;
/// Four samples per second for the fine window, with headroom.
const FINE_CAP: usize = 260;
const COARSE_CAP: usize = 3600;
const MAX_SERIES: usize = 48;
const MAX_STATS: usize = 384;
/// Upper bound on points returned for one series.
const MAX_POINTS: u64 = 240;

#[derive(Debug, Clone, Copy)]
struct Bucket {
    second: u32,
    sum: f32,
    count: u16,
    min: f32,
    max: f32,
}

#[derive(Default)]
struct Series {
    fine: VecDeque<(u64, f32)>,
    coarse: VecDeque<Bucket>,
}

impl Series {
    fn push(&mut self, t_ms: u64, value: f32) {
        // A clock set backwards would otherwise leave "future" samples behind.
        if self.fine.back().is_some_and(|&(t, _)| t > t_ms) {
            self.fine.clear();
            self.coarse.clear();
        }
        self.fine.push_back((t_ms, value));
        while self.fine.len() > FINE_CAP
            || self.fine.front().is_some_and(|&(t, _)| t_ms - t > FINE_MS)
        {
            self.fine.pop_front();
        }

        let second = (t_ms / 1000) as u32;
        match self.coarse.back_mut() {
            Some(bucket) if bucket.second == second => {
                bucket.sum += value;
                bucket.count = bucket.count.saturating_add(1);
                bucket.min = bucket.min.min(value);
                bucket.max = bucket.max.max(value);
            }
            _ => {
                if self.coarse.len() == COARSE_CAP {
                    self.coarse.pop_front();
                }
                self.coarse.push_back(Bucket {
                    second,
                    sum: value,
                    count: 1,
                    min: value,
                    max: value,
                });
            }
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stat {
    pub min: f32,
    pub max: f32,
    pub avg: f32,
    pub samples: u64,
}

struct Running {
    min: f32,
    max: f32,
    sum: f64,
    count: u64,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq)]
pub struct Point {
    pub t: u64,
    pub v: f32,
    pub lo: f32,
    pub hi: f32,
}

#[derive(Default)]
pub struct History {
    series: HashMap<String, Series>,
    stats: HashMap<String, Running>,
}

impl History {
    pub fn record(&mut self, t_ms: u64, metrics: &[(String, f32)]) {
        for (key, value) in metrics {
            let value = *value;
            if let Some(stat) = self.stats.get_mut(key) {
                stat.min = stat.min.min(value);
                stat.max = stat.max.max(value);
                stat.sum += f64::from(value);
                stat.count += 1;
            } else if self.stats.len() < MAX_STATS {
                self.stats.insert(
                    key.clone(),
                    Running {
                        min: value,
                        max: value,
                        sum: f64::from(value),
                        count: 1,
                    },
                );
            }

            if !has_history(key) {
                continue;
            }
            if let Some(series) = self.series.get_mut(key) {
                series.push(t_ms, value);
            } else if self.series.len() < MAX_SERIES {
                let mut series = Series::default();
                series.push(t_ms, value);
                self.series.insert(key.clone(), series);
            }
        }
    }

    /// Clears session min/max/average. History charts are unaffected.
    pub fn reset_stats(&mut self) {
        self.stats.clear();
    }

    pub fn stats(&self) -> BTreeMap<String, Stat> {
        self.stats
            .iter()
            .map(|(key, s)| {
                let stat = Stat {
                    min: s.min,
                    max: s.max,
                    avg: (s.sum / s.count.max(1) as f64) as f32,
                    samples: s.count,
                };
                (key.clone(), stat)
            })
            .collect()
    }

    /// Points for the last `window_s` seconds ending at `now_ms`.
    pub fn query(&self, key: &str, window_s: u64, now_ms: u64) -> Vec<Point> {
        let Some(series) = self.series.get(key) else {
            return Vec::new();
        };
        if window_s <= 60 {
            return series
                .fine
                .iter()
                .filter(|&&(t, _)| now_ms.saturating_sub(t) <= window_s * 1000)
                .map(|&(t, v)| Point { t, v, lo: v, hi: v })
                .collect();
        }

        let window_s = window_s.min(COARSE_CAP as u64);
        let step = window_s.div_ceil(MAX_POINTS).max(1);
        let first = (now_ms / 1000).saturating_sub(window_s);
        let mut points: Vec<Point> = Vec::new();
        let (mut group, mut sum, mut count) = (u64::MAX, 0.0f64, 0u32);
        for bucket in &series.coarse {
            let second = u64::from(bucket.second);
            if second < first {
                continue;
            }
            // Groups are aligned to absolute time so the chart does not shimmer.
            if second / step != group {
                group = second / step;
                (sum, count) = (0.0, 0);
                points.push(Point {
                    t: second * 1000,
                    v: 0.0,
                    lo: bucket.min,
                    hi: bucket.max,
                });
            }
            sum += f64::from(bucket.sum);
            count += u32::from(bucket.count);
            if let Some(point) = points.last_mut() {
                point.v = (sum / f64::from(count.max(1))) as f32;
                point.lo = point.lo.min(bucket.min);
                point.hi = point.hi.max(bucket.max);
            }
        }
        points
    }

    /// Per-second rows for export: `(second, values in the order of the keys)`.
    pub fn table(&self) -> (Vec<String>, BTreeMap<u32, Vec<Option<f32>>>) {
        let mut keys: Vec<String> = self.series.keys().cloned().collect();
        keys.sort();
        let mut rows: BTreeMap<u32, Vec<Option<f32>>> = BTreeMap::new();
        for (column, key) in keys.iter().enumerate() {
            for bucket in &self.series[key].coarse {
                let row = rows
                    .entry(bucket.second)
                    .or_insert_with(|| vec![None; keys.len()]);
                row[column] = Some(bucket.sum / f32::from(bucket.count.max(1)));
            }
        }
        (keys, rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(value: f32) -> Vec<(String, f32)> {
        vec![("cpu.tempC".to_string(), value)]
    }

    #[test]
    fn rings_stay_bounded_over_a_long_session() {
        let mut history = History::default();
        // Three hours at four samples per second.
        for i in 0..(3 * 3600 * 4u64) {
            history.record(1_000_000 + i * 250, &one(50.0));
        }
        let series = &history.series["cpu.tempC"];
        assert_eq!(series.coarse.len(), COARSE_CAP);
        assert!(series.fine.len() <= FINE_CAP);
        let now = 1_000_000 + 3 * 3600 * 1000;
        assert!(history.query("cpu.tempC", 3600, now).len() as u64 <= MAX_POINTS + 1);
        assert_eq!(history.stats()["cpu.tempC"].samples, 3 * 3600 * 4);
    }

    #[test]
    fn downsampling_keeps_the_extremes() {
        let mut history = History::default();
        for second in 0..900u64 {
            let value = if second == 450 { 99.0 } else { 40.0 };
            history.record(second * 1000, &one(value));
        }
        let points = history.query("cpu.tempC", 900, 899_000);
        assert!(points.iter().any(|p| p.hi == 99.0 && p.v < 99.0));
        let stat = history.stats()["cpu.tempC"];
        assert_eq!((stat.min, stat.max), (40.0, 99.0));
    }

    #[test]
    fn reset_clears_statistics_but_not_history() {
        let mut history = History::default();
        history.record(1000, &one(70.0));
        history.reset_stats();
        assert!(history.stats().is_empty());
        assert_eq!(history.query("cpu.tempC", 60, 1000).len(), 1);
    }

    #[test]
    fn per_thread_series_have_statistics_only() {
        let mut history = History::default();
        history.record(1000, &[("cpu.thread.0.loadPct".to_string(), 5.0)]);
        assert!(history.stats().contains_key("cpu.thread.0.loadPct"));
        assert!(history.query("cpu.thread.0.loadPct", 60, 1000).is_empty());
    }
}
