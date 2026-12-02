//! High-temperature alerts with debouncing and hysteresis.

use std::time::{Duration, Instant};

/// Consecutive samples above the threshold before alerting.
const SUSTAIN: u32 = 3;
/// Degrees below the threshold needed to re-arm.
const HYSTERESIS_C: f32 = 5.0;
const COOLDOWN: Duration = Duration::from_secs(120);

#[derive(Debug, Default)]
pub struct Alarm {
    over: u32,
    latched: bool,
    last_fired: Option<Instant>,
}

impl Alarm {
    /// Returns true when a notification should be sent for this sample.
    pub fn update(&mut self, temp_c: Option<f32>, threshold_c: f32, now: Instant) -> bool {
        let Some(temp) = temp_c else {
            self.over = 0;
            return false;
        };
        if temp < threshold_c - HYSTERESIS_C {
            self.latched = false;
        }
        if temp < threshold_c {
            self.over = 0;
            return false;
        }
        self.over = self.over.saturating_add(1);
        let cooling = self
            .last_fired
            .is_some_and(|at| now.duration_since(at) < COOLDOWN);
        if self.over < SUSTAIN || self.latched || cooling {
            return false;
        }
        self.latched = true;
        self.last_fired = Some(now);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fires_once_after_sustained_heat_and_rearms_after_cooling() {
        let mut alarm = Alarm::default();
        let start = Instant::now();
        let hot = Some(90.0);
        assert!(!alarm.update(hot, 85.0, start));
        assert!(!alarm.update(hot, 85.0, start));
        assert!(alarm.update(hot, 85.0, start));
        assert!(!alarm.update(hot, 85.0, start));

        // Dipping just under the threshold does not re-arm.
        let later = start + COOLDOWN * 2;
        alarm.update(Some(83.0), 85.0, later);
        for _ in 0..5 {
            assert!(!alarm.update(hot, 85.0, later));
        }

        alarm.update(Some(70.0), 85.0, later);
        let fired = (0..3).filter(|_| alarm.update(hot, 85.0, later)).count();
        assert_eq!(fired, 1);
    }

    #[test]
    fn ignores_missing_readings() {
        let mut alarm = Alarm::default();
        let now = Instant::now();
        for _ in 0..10 {
            assert!(!alarm.update(None, 85.0, now));
        }
    }
}
