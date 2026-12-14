//! When a screen falls asleep by itself, and when a black screen goes on to standby. Times are
//! seconds on any steady clock the caller keeps.

use crate::settings::{ScreenSettings, SleepHow};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Asleep {
    pub since: u64,
    /// The monitor is in standby (else only black).
    pub standby: bool,
}

/// One screen's clock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Clock {
    pub last_use: u64,
    pub asleep: Option<Asleep>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Due {
    /// Unused for its auto-sleep time: sleep it the way its settings say.
    Sleep,
    /// Black for its black-to-standby time: put the monitor in standby too.
    Standby,
}

impl Clock {
    pub fn new(now: u64) -> Clock {
        Clock {
            last_use: now,
            asleep: None,
        }
    }

    pub fn used(&mut self, now: u64) {
        self.last_use = now;
    }

    pub fn idle(&self, now: u64) -> u64 {
        now.saturating_sub(self.last_use)
    }

    pub fn sleep(&mut self, now: u64, standby: bool) {
        self.asleep = Some(Asleep {
            since: now,
            standby,
        });
    }

    pub fn wake(&mut self, now: u64) {
        self.asleep = None;
        self.last_use = now;
    }

    /// What is due now. `can_standby`: the monitor takes the DDC/CI power command.
    pub fn due(&self, now: u64, s: &ScreenSettings, can_standby: bool) -> Option<Due> {
        match self.asleep {
            None if s.auto_sleep > 0 && self.idle(now) >= u64::from(s.auto_sleep) * 60 => {
                Some(Due::Sleep)
            }
            Some(a)
                if !a.standby
                    && can_standby
                    && s.how == SleepHow::Black
                    && s.black_to_standby > 0
                    && now.saturating_sub(a.since) >= u64::from(s.black_to_standby) * 60 =>
            {
                Some(Due::Standby)
            }
            _ => None,
        }
    }

    /// Seconds until something may be due, for the next timer; None = nothing to wait for.
    pub fn wait(&self, now: u64, s: &ScreenSettings, can_standby: bool) -> Option<u64> {
        let at = match self.asleep {
            None if s.auto_sleep > 0 => self.last_use + u64::from(s.auto_sleep) * 60,
            Some(a)
                if !a.standby
                    && can_standby
                    && s.how == SleepHow::Black
                    && s.black_to_standby > 0 =>
            {
                a.since + u64::from(s.black_to_standby) * 60
            }
            _ => return None,
        };
        Some(at.saturating_sub(now))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(auto: u32, b2s: u32) -> ScreenSettings {
        ScreenSettings {
            auto_sleep: auto,
            black_to_standby: b2s,
            ..Default::default()
        }
    }

    #[test]
    fn sleeps_after_its_time_unless_used() {
        let s = screen(10, 0);
        let mut c = Clock::new(0);
        assert_eq!(c.due(599, &s, true), None);
        assert_eq!(c.wait(100, &s, true), Some(500));
        c.used(300);
        assert_eq!(c.due(600, &s, true), None);
        assert_eq!(c.due(900, &s, true), Some(Due::Sleep));
        assert_eq!(c.due(10_000, &screen(0, 0), true), None);
        assert_eq!(c.wait(10_000, &screen(0, 0), true), None);
    }

    #[test]
    fn black_goes_to_standby() {
        let s = screen(0, 60);
        let mut c = Clock::new(0);
        c.sleep(100, false);
        assert_eq!(c.due(100 + 3599, &s, true), None);
        assert_eq!(c.due(100 + 3600, &s, true), Some(Due::Standby));
        assert_eq!(c.due(100 + 3600, &s, false), None, "no DDC/CI, stays black");
        c.sleep(100, true);
        assert_eq!(c.due(100_000, &s, true), None);
        c.wake(200_000);
        assert_eq!(c.idle(200_000), 0);
    }
}
