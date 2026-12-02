//! Alert rules: a condition must hold for a duration before it notifies, and the
//! reading must clearly recover before the same rule can fire again.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

const COOLDOWN: Duration = Duration::from_secs(120);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rule {
    pub id: String,
    /// A key from `Snapshot::metrics`, e.g. `cpu.tempC`.
    pub metric: String,
    /// Fire when the value is at or above (`true`) or at or below `value`.
    pub above: bool,
    pub value: f32,
    pub for_s: u32,
    pub enabled: bool,
}

impl Rule {
    fn active(&self, reading: f32) -> bool {
        if self.above {
            reading >= self.value
        } else {
            reading <= self.value
        }
    }

    /// Far enough back on the safe side to re-arm.
    fn recovered(&self, reading: f32) -> bool {
        let margin = if self.metric.ends_with('C') || self.metric.ends_with("Pct") {
            5.0
        } else {
            self.value.abs() * 0.05
        };
        if self.above {
            reading < self.value - margin
        } else {
            reading > self.value + margin
        }
    }
}

#[derive(Debug, Default)]
pub struct Alarm {
    since: Option<Instant>,
    latched: bool,
    last_fired: Option<Instant>,
}

impl Alarm {
    /// Returns true when a notification should be sent for this sample.
    pub fn update(
        &mut self,
        active: bool,
        recovered: bool,
        sustain: Duration,
        now: Instant,
    ) -> bool {
        if recovered {
            self.latched = false;
        }
        if !active {
            self.since = None;
            return false;
        }
        let since = *self.since.get_or_insert(now);
        let cooling = self
            .last_fired
            .is_some_and(|at| now.duration_since(at) < COOLDOWN);
        if now.duration_since(since) < sustain || self.latched || cooling {
            return false;
        }
        self.latched = true;
        self.last_fired = Some(now);
        true
    }
}

#[derive(Default)]
pub struct Engine {
    alarms: HashMap<String, Alarm>,
}

impl Engine {
    /// Returns the rules that fired, with the reading that triggered each.
    pub fn evaluate<'a>(
        &mut self,
        rules: &'a [Rule],
        metrics: &[(String, f32)],
        now: Instant,
    ) -> Vec<(&'a Rule, f32)> {
        self.alarms
            .retain(|id, _| rules.iter().any(|r| r.enabled && &r.id == id));
        let mut fired = Vec::new();
        for rule in rules.iter().filter(|r| r.enabled) {
            let reading = metrics
                .iter()
                .find(|(key, _)| *key == rule.metric)
                .map(|(_, v)| *v);
            let alarm = self.alarms.entry(rule.id.clone()).or_default();
            let Some(reading) = reading else {
                // A missing reading breaks the sustain period.
                alarm.since = None;
                continue;
            };
            let sustain = Duration::from_secs(u64::from(rule.for_s));
            if alarm.update(rule.active(reading), rule.recovered(reading), sustain, now) {
                fired.push((rule, reading));
            }
        }
        fired
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(for_s: u32) -> Vec<Rule> {
        vec![Rule {
            id: "cpu".into(),
            metric: "cpu.tempC".into(),
            above: true,
            value: 85.0,
            for_s,
            enabled: true,
        }]
    }

    fn at(temp: f32) -> Vec<(String, f32)> {
        vec![("cpu.tempC".into(), temp)]
    }

    #[test]
    fn fires_after_the_duration_and_rearms_after_recovery() {
        let rules = rule(10);
        let mut engine = Engine::default();
        let start = Instant::now();
        let second = |s: u64| start + Duration::from_secs(s);
        let mut count = |t: u64, temp: f32| engine.evaluate(&rules, &at(temp), second(t)).len();

        assert_eq!(count(0, 90.0), 0);
        assert_eq!(count(9, 90.0), 0);
        assert_eq!(count(10, 90.0), 1);
        assert_eq!(count(11, 90.0), 0);
        // Dipping just under the limit does not re-arm.
        assert_eq!(count(300, 83.0), 0);
        assert_eq!(count(301, 90.0), 0);
        assert_eq!(count(320, 90.0), 0);
        // A real recovery does.
        assert_eq!(count(400, 70.0), 0);
        assert_eq!(count(401, 90.0), 0);
        assert_eq!(count(411, 90.0), 1);
    }

    #[test]
    fn an_interruption_restarts_the_duration() {
        let rules = rule(10);
        let mut engine = Engine::default();
        let start = Instant::now();
        let second = |s: u64| start + Duration::from_secs(s);
        engine.evaluate(&rules, &at(90.0), second(0));
        engine.evaluate(&rules, &[], second(5));
        assert!(engine.evaluate(&rules, &at(90.0), second(10)).is_empty());
        assert_eq!(engine.evaluate(&rules, &at(90.0), second(20)).len(), 1);
    }

    #[test]
    fn disabled_rules_are_ignored() {
        let mut rules = rule(0);
        rules[0].enabled = false;
        let fired = Engine::default()
            .evaluate(&rules, &at(100.0), Instant::now())
            .len();
        assert_eq!(fired, 0);
    }
}
