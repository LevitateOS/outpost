//! Trackpad-only desktop swipes, using libinput's recognized gesture stream.
use super::*;
use smithay::backend::input::{GestureBeginEvent, GestureEndEvent, GestureSwipeUpdateEvent};

const SWIPE_DISTANCE: f64 = 80.0;
const VERTICAL_DOMINANCE: f64 = 1.5;

#[derive(Default)]
pub(super) struct Gestures {
    swipe: Option<Swipe>,
    last_workspace: Option<usize>,
}

struct Swipe {
    device: String,
    from: ViewMode,
    dx: f64,
    dy: f64,
}

impl Gestures {
    pub fn cancel(&mut self) {
        self.swipe = None;
    }

    pub fn remember(&mut self, view: ViewMode) {
        if let ViewMode::Workspace(index) = view {
            self.last_workspace = Some(index);
        }
    }

    fn begin(&mut self, device: String, fingers: u32, from: ViewMode) {
        self.cancel();
        if fingers == 3 {
            self.swipe = Some(Swipe {
                device,
                from,
                dx: 0.0,
                dy: 0.0,
            });
        }
    }

    fn update(&mut self, device: &str, dx: f64, dy: f64) {
        if !dx.is_finite() || !dy.is_finite() {
            self.cancel();
            return;
        }
        if let Some(swipe) = &mut self.swipe
            && swipe.device == device
        {
            swipe.dx += dx;
            swipe.dy += dy;
        }
    }

    fn end(
        &mut self,
        device: &str,
        cancelled: bool,
        view: ViewMode,
        active: &[bool],
    ) -> Option<ViewMode> {
        if self.swipe.as_ref()?.device != device {
            return None;
        }
        let swipe = self.swipe.take()?;
        if cancelled
            || swipe.from != view
            || !swipe.dx.is_finite()
            || !swipe.dy.is_finite()
            || swipe.dy.abs() < SWIPE_DISTANCE
            || swipe.dy.abs() < swipe.dx.abs() * VERTICAL_DOMINANCE
        {
            return None;
        }
        match view {
            ViewMode::Workspace(_) if swipe.dy < 0.0 => Some(ViewMode::Overview),
            ViewMode::Overview if swipe.dy > 0.0 => self
                .last_workspace
                .filter(|index| active.get(*index) == Some(&true))
                .or_else(|| active.iter().position(|enabled| *enabled))
                .map(ViewMode::Workspace),
            _ => None,
        }
    }
}

impl State {
    pub(super) fn process_trackpad_gesture(
        &mut self,
        event: &InputEvent<LibinputInputBackend>,
        deliver: bool,
    ) {
        // A consumed wake gesture cannot become navigation on a later update.
        // Never dismiss dialogs, bypass a lock, or interrupt another interaction.
        if !deliver
            || self.greeter_mode
            || self.session_lock.is_some()
            || self.screensaver.is_covering()
            || self.screensaver_preview.is_some()
            || self.view_transition.is_some()
            || self.native_modal_visible()
            || self.workspace_title_edit.is_some()
            || self.workspace_close_confirmation.is_some()
            || self.workspace_creation.is_some()
            || self.overview_context_menu.is_some()
            || self.interactive_action.is_some()
            || self.dnd_icon.is_some()
            || self.pressed_serial.is_some()
            || !self.touch.entries.is_empty()
        {
            self.gestures.cancel();
            return;
        }
        match event {
            InputEvent::GestureSwipeBegin { event } => {
                self.gestures.begin(
                    event.device().sysname().into(),
                    event.fingers(),
                    self.view_mode,
                );
            }
            InputEvent::GestureSwipeUpdate { event } => {
                self.gestures
                    .update(event.device().sysname(), event.delta_x(), event.delta_y());
            }
            InputEvent::GestureSwipeEnd { event } => {
                if let Some(target) = self.gestures.end(
                    event.device().sysname(),
                    event.cancelled(),
                    self.view_mode,
                    &self.workspace_active,
                ) {
                    self.set_view_mode(target, Instant::now());
                }
            }
            InputEvent::Keyboard { .. } | InputEvent::PointerButton { .. } => {
                self.gestures.cancel();
            }
            // Pinch, hold and touchscreen contacts never become desktop swipes.
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_fingers_navigate_once_after_release_to_the_last_workspace() {
        let mut g = Gestures::default();
        g.remember(ViewMode::Workspace(2));
        g.begin("pad".into(), 3, ViewMode::Workspace(2));
        g.update("pad", 4.0, -40.0);
        g.update("pad", 4.0, -45.0);
        assert!(g.swipe.is_some());
        assert_eq!(
            g.end("pad", false, ViewMode::Workspace(2), &[true; 3]),
            Some(ViewMode::Overview)
        );
        assert_eq!(g.end("pad", false, ViewMode::Overview, &[true; 3]), None);
        g.begin("pad".into(), 3, ViewMode::Overview);
        g.update("pad", 0.0, 100.0);
        assert_eq!(
            g.end("pad", false, ViewMode::Overview, &[true; 3]),
            Some(ViewMode::Workspace(2))
        );
    }

    #[test]
    fn wrong_finger_counts_short_horizontal_and_reversed_swipes_do_nothing() {
        for (fingers, dx, dy) in [
            (1, 0.0, -100.0),
            (2, 0.0, -100.0),
            (4, 0.0, -100.0),
            (3, 0.0, -79.0),
            (3, 100.0, -90.0),
            (3, 0.0, 100.0),
        ] {
            let mut g = Gestures::default();
            g.begin("pad".into(), fingers, ViewMode::Workspace(0));
            g.update("pad", dx, dy);
            assert_eq!(g.end("pad", false, ViewMode::Workspace(0), &[true]), None);
        }
    }

    #[test]
    fn cancelled_interrupted_and_stale_sequences_cannot_navigate() {
        for reason in 0..4 {
            let mut g = Gestures::default();
            g.begin("pad".into(), 3, ViewMode::Workspace(0));
            g.update("pad", 0.0, -100.0);
            match reason {
                0 => g.cancel(), // lock, wake, seat pause, device loss or modal
                1 => g.update("pad", f64::NAN, 0.0),
                _ => {}
            }
            let view = if reason == 2 {
                ViewMode::Workspace(1)
            } else {
                ViewMode::Workspace(0)
            };
            assert_eq!(g.end("pad", reason == 3, view, &[true; 2]), None);
        }
        let mut g = Gestures::default();
        g.update("pad", 0.0, -100.0); // wake consumed the begin
        assert_eq!(g.end("pad", false, ViewMode::Workspace(0), &[true]), None);
    }

    #[test]
    fn devices_do_not_combine_and_closed_workspaces_are_not_selected() {
        let mut g = Gestures::default();
        g.remember(ViewMode::Workspace(2));
        g.begin("pad".into(), 3, ViewMode::Overview);
        g.update("other", 0.0, 100.0);
        assert_eq!(g.end("other", false, ViewMode::Overview, &[true]), None);
        g.update("pad", 0.0, 100.0);
        assert_eq!(
            g.end("pad", false, ViewMode::Overview, &[false, true, false]),
            Some(ViewMode::Workspace(1))
        );
        g.begin("pad".into(), 3, ViewMode::Overview);
        g.update("pad", 0.0, 100.0);
        assert_eq!(g.end("pad", false, ViewMode::Overview, &[false; 3]), None);
    }
}
