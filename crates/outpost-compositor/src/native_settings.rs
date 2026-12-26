//! Native GTK Overview settings, composed as ordinary Wayland surfaces above Overview.
use super::*;

#[derive(Default)]
pub struct NativeSettings {
    pub child: Option<std::process::Child>,
    pub windows: Vec<(ToplevelSurface, CoreRect)>,
    pub popups: Vec<(PopupSurface, CoreRect)>,
}
impl NativeSettings {
    pub fn owns(&self, surface: &WlSurface) -> bool {
        self.windows
            .iter()
            .any(|(window, _)| window.wl_surface() == surface)
            || self
                .popups
                .iter()
                .any(|(popup, _)| popup.wl_surface() == surface)
    }
    pub fn surfaces(&self) -> Vec<(WlSurface, CoreRect)> {
        self.popups
            .iter()
            .rev()
            .filter(|(p, _)| p.wl_surface().is_alive())
            .map(|(p, r)| (p.wl_surface().clone(), *r))
            .chain(
                self.windows
                    .iter()
                    .rev()
                    .filter(|(w, _)| w.wl_surface().is_alive())
                    .map(|(w, r)| (w.wl_surface().clone(), *r)),
            )
            .collect()
    }
}
impl State {
    pub fn reconfigure_native_settings(&mut self) {
        // Popup anchors are invalid after a logical-output change.
        for (popup, _) in self.native_settings.popups.drain(..) {
            popup.send_popup_done();
        }
        for (index, (window, rect)) in self.native_settings.windows.iter_mut().enumerate() {
            *rect = native_window_geometry(self.output.size, index == 0);
            with_states(window.wl_surface(), |states| {
                fractional_scale::with_fractional_scale(states, |fractional_scale| {
                    fractional_scale.set_preferred_scale(self.output.scale);
                });
            });
            window.with_pending_state(|state| {
                state.size = Some((rect.width, rect.height).into());
            });
            window.send_configure();
        }
    }
    pub fn native_settings_visible(&self) -> bool {
        self.view_mode == ViewMode::Overview
            && self.native_settings.child.is_some()
            && self.session_lock.is_none()
    }
    pub fn open_native_settings(&mut self) -> Result<(), String> {
        self.open_native_settings_page("")
    }
    pub fn open_native_settings_page(&mut self, page: &str) -> Result<(), String> {
        if !page.is_empty() && !outpost_tokens::GLOBAL_SETTINGS_PAGES.contains(&page) {
            return Err("That global settings page is unavailable.".into());
        }
        fs::write(
            outpost_tokens::runtime_path("outpost-system-settings-page"),
            page,
        )
        .map_err(|error| format!("Settings could not open: {error}"))?;
        self.set_view_mode(ViewMode::Overview, Instant::now());
        if self.native_settings.child.is_some() {
            let focus = self
                .native_settings
                .windows
                .last()
                .map(|(window, _)| window.wl_surface().clone());
            if self.native_settings_visible()
                && let Some(keyboard) = self.seat.get_keyboard()
            {
                keyboard.set_focus(self, focus, SERIAL_COUNTER.next_serial());
            }
            self.output_dirty = true;
            self.full_output_damage = true;
            return Ok(());
        }
        self.native_settings.child = Some(
            workspace_shell_command(
                0,
                &self.wayland_display,
                &self.preferences,
                self.effective_screensaver_settings(),
                &self.machine_policy,
                self.legacy_lock_idle_seconds,
            )
            .and_then(|mut command| {
                command
                    .env(
                        "OUTPOST_SETTINGS_WIDTH",
                        (self.output.size.w - 64)
                            .clamp(1, outpost_tokens::PANEL_WIDTH)
                            .to_string(),
                    )
                    .env(
                        "OUTPOST_SETTINGS_HEIGHT",
                        (self.output.size.h - 64)
                            .clamp(1, outpost_tokens::PANEL_HEIGHT)
                            .to_string(),
                    )
                    .spawn()
            })
            .map_err(|e| format!("Settings could not start: {e}"))?,
        );
        self.overview_interaction = OverviewInteraction::default();
        self.set_overview_hovered(None);
        self.output_dirty = true;
        self.full_output_damage = true;
        Ok(())
    }
    pub fn classify_native_settings(&mut self, surface: &ToplevelSurface) -> bool {
        if self.native_settings.owns(surface.wl_surface()) {
            return true;
        }
        let Some(child) = self.native_settings.child.as_ref() else {
            return false;
        };
        let Some(client) = surface.wl_surface().client() else {
            return false;
        };
        if !client
            .get_credentials(&self.display_handle)
            .is_ok_and(|credentials| credentials.pid as u32 == child.id())
        {
            return false;
        }
        let geometry =
            native_window_geometry(self.output.size, self.native_settings.windows.is_empty());
        surface.with_pending_state(|state| {
            state.states.set(xdg_toplevel::State::Activated);
            state.size = Some((geometry.width, geometry.height).into());
        });
        surface.send_configure();
        self.native_settings
            .windows
            .push((surface.clone(), geometry));
        if self.native_settings_visible()
            && let Some(keyboard) = self.seat.get_keyboard()
        {
            keyboard.set_focus(
                self,
                Some(surface.wl_surface().clone()),
                SERIAL_COUNTER.next_serial(),
            );
        }
        self.output_dirty = true;
        self.full_output_damage = true;
        true
    }
    pub fn native_popup(&mut self, popup: &PopupSurface, positioner: PositionerState) -> bool {
        let Some(parent) = popup.get_parent_surface() else {
            return false;
        };
        let Some((_, parent_rect)) = self
            .native_settings
            .surfaces()
            .into_iter()
            .find(|(s, _)| *s == parent)
        else {
            return false;
        };
        let parent_origin = surface_tree_origin(parent_rect, xdg_window_geometry(&parent));
        let (geometry, configured_local) = constrain_popup_geometry(
            CorePoint::new(f64::from(parent_origin.0), f64::from(parent_origin.1)),
            positioner.get_geometry(),
            core_rect(self.output.size),
        );
        self.native_settings.popups.retain(|(p, _)| p != popup);
        self.native_settings.popups.push((popup.clone(), geometry));
        popup.with_pending_state(|state| {
            state.positioner = positioner;
            state.geometry = configured_local;
        });
        let _ = popup.send_configure();
        self.output_dirty = true;
        self.full_output_damage = true;
        true
    }
    pub fn native_pointer_target(&self) -> Option<(WlSurface, Point<f64, Logical>)> {
        if !self.native_settings_visible() {
            return None;
        }
        self.native_settings
            .surfaces()
            .into_iter()
            .find_map(|(surface, geometry)| {
                if !geometry.contains(CorePoint::new(
                    self.pointer_location.x,
                    self.pointer_location.y,
                )) {
                    return None;
                }
                let origin = surface_tree_origin(geometry, xdg_window_geometry(&surface));
                Some((surface, (f64::from(origin.0), f64::from(origin.1)).into()))
            })
    }
    pub fn advance_native_settings(&mut self) {
        let exited = self
            .native_settings
            .child
            .as_mut()
            .is_some_and(|child| child.try_wait().ok().flatten().is_some());
        if exited {
            let owned_focus = self.native_settings_visible();
            self.native_settings = NativeSettings::default();
            if owned_focus && let Some(keyboard) = self.seat.get_keyboard() {
                keyboard.set_focus(self, None, SERIAL_COUNTER.next_serial());
            }
            self.output_dirty = true;
            self.full_output_damage = true;
        } else {
            self.native_settings
                .popups
                .retain(|(p, _)| p.wl_surface().is_alive());
            self.native_settings
                .windows
                .retain(|(w, _)| w.wl_surface().is_alive());
        }
    }
}

fn native_window_geometry(size: Size<i32, Physical>, primary: bool) -> CoreRect {
    if primary {
        return core_rect(size);
    }
    let width = (size.w - 48).clamp(1, 800);
    let height = (size.h - 48).clamp(1, 560);
    CoreRect::new((size.w - width) / 2, (size.h - height) / 2, width, height)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_settings_root_and_child_dialogs_fit_output() {
        for (w, h) in [
            (3840, 2160),
            (1920, 1080),
            (1280, 800),
            (1024, 768),
            (800, 600),
            (640, 360),
        ] {
            let size = (w, h).into();
            assert_eq!(
                native_window_geometry(size, true),
                CoreRect::new(0, 0, w, h)
            );
            let child = native_window_geometry(size, false);
            assert_eq!(child.x, (w - child.width) / 2);
            assert_eq!(child.y, (h - child.height) / 2);
            assert!(child.x >= 0 && child.y >= 0 && child.right() <= w && child.bottom() <= h);
        }
    }
}
