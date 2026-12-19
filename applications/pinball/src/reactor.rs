//! Charge each of the three left pop bumpers to double scoring.
use super::*;
pub const BONUS: u32 = 15 * 240;
#[derive(Default)]
pub struct State {
    pub charge: u8,
    pub remaining: u32,
}
impl State {
    pub fn tick(&mut self) {
        self.remaining = self.remaining.saturating_sub(1);
    }
}
impl Rules {
    pub(super) fn strike(&mut self, j: usize) {
        self.award(750, AudioCue::PowerBumper, "");
        let s = &mut self.reactor;
        if s.remaining == 0 {
            s.charge |= 1 << j;
            if s.charge == 7 {
                s.charge = 0;
                s.remaining = BONUS;
                self.burst = 144;
                self.award(0, AudioCue::PowerUp, "POPS 2X");
            }
        }
    }
}
#[test]
fn reactor_multiplier() {
    let mut r = Rules::default();
    for j in [0, 0, 2] {
        r.strike(j);
    }
    assert_eq!((r.reactor.charge, r.reactor.remaining), (5, 0));
    r.strike(1);
    assert_eq!(r.score, 3000);
    assert_eq!(r.reactor.remaining, BONUS);
    r.award(1000, AudioCue::Switch, "");
    assert_eq!(r.score, 5000);
    for _ in 0..BONUS {
        r.tick();
    }
    r.award(1000, AudioCue::Switch, "");
    assert_eq!(r.score, 6000);
    assert_eq!(r.reactor.charge, 0);
}
