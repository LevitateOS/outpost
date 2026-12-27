use std::time::{Duration, Instant};

use outpost_platform::ScreensaverSettings;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    Awake,
    Active { started_at: Instant },
    Locked,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Advance {
    None,
    Started,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InputDisposition {
    Deliver,
    Consume,
    ConsumeAndLock,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Controller {
    phase: Phase,
    last_activity: Instant,
}

impl Controller {
    pub const fn new(now: Instant) -> Self {
        Self {
            phase: Phase::Awake,
            last_activity: now,
        }
    }

    pub const fn phase(self) -> Phase {
        self.phase
    }

    pub fn active_started_at(self) -> Option<Instant> {
        match self.phase {
            Phase::Active { started_at } => Some(started_at),
            Phase::Awake | Phase::Locked => None,
        }
    }

    pub const fn is_covering(self) -> bool {
        !matches!(self.phase, Phase::Awake)
    }

    pub fn next_deadline(self, settings: ScreensaverSettings) -> Option<Instant> {
        match self.phase {
            Phase::Awake => {
                Some(self.last_activity + Duration::from_secs(u64::from(settings.idle_seconds)))
            }
            // The lock threshold changes how the next wake input is handled;
            // it must not replace the screensaver with visible lock UI by
            // itself.
            Phase::Active { .. } => None,
            Phase::Locked => None,
        }
    }

    pub fn advance(&mut self, now: Instant, settings: ScreensaverSettings) -> Advance {
        match self.phase {
            Phase::Awake
                if now.saturating_duration_since(self.last_activity)
                    >= Duration::from_secs(u64::from(settings.idle_seconds)) =>
            {
                self.phase = Phase::Active { started_at: now };
                Advance::Started
            }
            Phase::Awake | Phase::Active { .. } | Phase::Locked => Advance::None,
        }
    }

    pub fn input(&mut self, now: Instant, settings: ScreensaverSettings) -> InputDisposition {
        match self.phase {
            Phase::Awake => {
                self.last_activity = now;
                InputDisposition::Deliver
            }
            Phase::Active { started_at }
                if settings.lock_delay_seconds.is_some_and(|seconds| {
                    now.saturating_duration_since(started_at)
                        >= Duration::from_secs(u64::from(seconds))
                }) =>
            {
                self.phase = Phase::Locked;
                InputDisposition::ConsumeAndLock
            }
            Phase::Active { .. } => {
                self.phase = Phase::Awake;
                self.last_activity = now;
                InputDisposition::Consume
            }
            Phase::Locked => InputDisposition::Deliver,
        }
    }

    pub fn activate(&mut self, now: Instant) {
        if self.phase == Phase::Awake {
            self.phase = Phase::Active { started_at: now };
        }
    }

    pub fn reset_idle(&mut self, now: Instant) {
        self.last_activity = now;
    }

    pub fn lock(&mut self) {
        self.phase = Phase::Locked;
    }

    pub fn unlock(&mut self, now: Instant) {
        self.phase = Phase::Awake;
        self.last_activity = now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use outpost_platform::ScreensaverKind;

    fn settings(lock_delay_seconds: Option<u32>) -> ScreensaverSettings {
        ScreensaverSettings {
            kind: ScreensaverKind::EmberField,
            idle_seconds: 60,
            lock_delay_seconds,
        }
    }

    #[test]
    fn explicit_activation_wakes_without_unlocking_and_never_restarts_an_active_scene() {
        let t = Instant::now();
        let mut c = Controller::new(t);
        c.activate(t);
        c.activate(t + Duration::from_secs(5));
        assert_eq!(c.active_started_at(), Some(t));
        assert_eq!(
            c.input(t + Duration::from_secs(6), settings(Some(0))),
            InputDisposition::ConsumeAndLock
        );
        c.activate(t + Duration::from_secs(7));
        assert_eq!(c.phase(), Phase::Locked);
        assert_eq!(
            c.input(t + Duration::from_secs(8), settings(None)),
            InputDisposition::Deliver
        );
        assert_eq!(c.phase(), Phase::Locked);
    }

    #[test]
    fn idle_start_and_delayed_lock_waits_for_wake_input() {
        let now = Instant::now();
        let mut controller = Controller::new(now);
        assert_eq!(
            controller.advance(now + Duration::from_secs(59), settings(Some(30))),
            Advance::None
        );
        assert_eq!(
            controller.advance(now + Duration::from_secs(60), settings(Some(30))),
            Advance::Started
        );
        let started_at = controller.active_started_at().unwrap();
        assert_eq!(
            controller.advance(started_at + Duration::from_secs(29), settings(Some(30))),
            Advance::None
        );
        assert_eq!(
            controller.advance(started_at + Duration::from_secs(30), settings(Some(30))),
            Advance::None
        );
        assert_eq!(controller.phase(), Phase::Active { started_at });
        assert_eq!(
            controller.input(started_at + Duration::from_secs(30), settings(Some(30))),
            InputDisposition::ConsumeAndLock
        );
        assert_eq!(controller.phase(), Phase::Locked);
    }

    #[test]
    fn first_wake_is_consumed_and_never_reaches_the_workspace() {
        let now = Instant::now();
        let mut controller = Controller::new(now);
        assert_eq!(
            controller.advance(now + Duration::from_secs(60), settings(None)),
            Advance::Started
        );
        assert_eq!(
            controller.input(now + Duration::from_secs(61), settings(None)),
            InputDisposition::Consume
        );
        assert_eq!(
            controller.input(now + Duration::from_secs(62), settings(None)),
            InputDisposition::Deliver
        );
    }

    #[test]
    fn input_at_the_lock_boundary_cannot_bypass_locking() {
        let now = Instant::now();
        let mut controller = Controller::new(now);
        assert_eq!(
            controller.advance(now + Duration::from_secs(60), settings(Some(5))),
            Advance::Started
        );
        assert_eq!(
            controller.input(now + Duration::from_secs(65), settings(Some(5))),
            InputDisposition::ConsumeAndLock
        );
        assert_eq!(controller.phase(), Phase::Locked);
    }

    #[test]
    fn immediate_and_never_are_exact_on_wake() {
        let now = Instant::now();
        let mut immediate = Controller::new(now);
        assert_eq!(
            immediate.advance(now + Duration::from_secs(60), settings(Some(0))),
            Advance::Started
        );
        assert_eq!(
            immediate.input(now + Duration::from_secs(60), settings(Some(0))),
            InputDisposition::ConsumeAndLock
        );

        let mut never = Controller::new(now);
        assert_eq!(
            never.advance(now + Duration::from_secs(60), settings(None)),
            Advance::Started
        );
        assert_eq!(
            never.advance(now + Duration::from_secs(86_400), settings(None)),
            Advance::None
        );
    }

    #[test]
    fn unlock_resets_the_idle_origin() {
        let now = Instant::now();
        let mut controller = Controller::new(now);
        controller.lock();
        controller.unlock(now + Duration::from_secs(120));
        assert_eq!(
            controller.advance(now + Duration::from_secs(179), settings(Some(30))),
            Advance::None
        );
        assert_eq!(
            controller.advance(now + Duration::from_secs(180), settings(Some(30))),
            Advance::Started
        );
    }
}
