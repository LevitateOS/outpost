use std::collections::BTreeMap;

use crate::{LayoutError, Point, Rect, TileTree};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct WorkspaceId(pub u32);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct WindowId(pub u64);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct SurfaceId(pub u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LayoutMode {
    Tiled,
    Floating,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FocusPolicy {
    Click,
    Pointer,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FloatingPlacement {
    #[default]
    Normal,
    Maximized,
    LeftHalf,
    RightHalf,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WorkspaceError {
    DuplicateWindow,
    UnknownWindow,
    UnknownSurface,
    InvalidGeometry,
    LayoutFull,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Window {
    floating: Rect,
    restore: Option<Rect>,
    placement: FloatingPlacement,
    minimized: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Workspace {
    id: WorkspaceId,
    name: String,
    output: Rect,
    rail_width: i32,
    layout_mode: LayoutMode,
    focus_policy: FocusPolicy,
    windows: BTreeMap<WindowId, Window>,
    stack: Vec<WindowId>,
    tiled: TileTree,
    focused: Option<WindowId>,
    popups: Vec<(SurfaceId, WindowId, Rect)>,
    overlays: Vec<(SurfaceId, Rect)>,
    modal: Option<(SurfaceId, Rect)>,
    revision: u64,
}

impl Workspace {
    pub fn new(id: WorkspaceId, name: impl Into<String>, output: Rect, rail_width: i32) -> Self {
        assert!(!output.is_empty(), "Workspace output must be nonempty");
        assert!(rail_width >= 0 && rail_width < output.width);
        Self {
            id,
            name: name.into(),
            output,
            rail_width,
            layout_mode: LayoutMode::Floating,
            focus_policy: FocusPolicy::Click,
            windows: BTreeMap::new(),
            stack: Vec::new(),
            tiled: TileTree::default(),
            focused: None,
            popups: Vec::new(),
            overlays: Vec::new(),
            modal: None,
            revision: 0,
        }
    }

    pub const fn id(&self) -> WorkspaceId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub const fn output(&self) -> Rect {
        self.output
    }

    pub const fn work_area(&self) -> Rect {
        Rect::new(
            self.output.x + self.rail_width,
            self.output.y,
            self.output.width - self.rail_width,
            self.output.height,
        )
    }

    pub fn resize_output(&mut self, output: Rect) {
        assert!(!output.is_empty(), "Workspace output must be nonempty");
        assert!(self.rail_width >= 0 && self.rail_width < output.width);
        if self.output == output {
            return;
        }
        self.output = output;
        let work_area = self.work_area();
        for window in self.windows.values_mut() {
            window.floating = match window.placement {
                FloatingPlacement::Normal => window.floating.clamp_within(work_area),
                placement => floating_placement_geometry(work_area, placement),
            };
            window.restore = window
                .restore
                .map(|restore| restore.clamp_within(work_area));
        }
        self.popups
            .iter_mut()
            .for_each(|(_, _, geometry)| *geometry = geometry.clamp_within(work_area));
        self.overlays
            .iter_mut()
            .for_each(|(_, geometry)| *geometry = geometry.clamp_within(output));
        if let Some((_, geometry)) = self.modal.as_mut() {
            *geometry = geometry.clamp_within(work_area);
        }
        self.bump();
    }

    pub const fn revision(&self) -> u64 {
        self.revision
    }

    pub fn mark_content_changed(&mut self) {
        self.bump();
    }

    pub const fn layout_mode(&self) -> LayoutMode {
        self.layout_mode
    }

    pub const fn focus_policy(&self) -> FocusPolicy {
        self.focus_policy
    }

    pub const fn focused(&self) -> Option<WindowId> {
        self.focused
    }

    pub fn stack(&self) -> &[WindowId] {
        &self.stack
    }

    pub fn map_window(&mut self, id: WindowId, floating: Rect) -> Result<(), WorkspaceError> {
        if self.windows.contains_key(&id) {
            return Err(WorkspaceError::DuplicateWindow);
        }
        if floating.is_empty() {
            return Err(WorkspaceError::InvalidGeometry);
        }
        self.tiled
            .insert(id, self.work_area())
            .map_err(map_layout_error)?;
        self.windows.insert(
            id,
            Window {
                floating: floating.clamp_within(self.work_area()),
                restore: None,
                placement: FloatingPlacement::Normal,
                minimized: false,
            },
        );
        self.stack.push(id);
        self.focused = Some(id);
        self.bump();
        Ok(())
    }

    pub fn unmap_window(&mut self, id: WindowId) -> Result<(), WorkspaceError> {
        if self.windows.remove(&id).is_none() {
            return Err(WorkspaceError::UnknownWindow);
        }
        self.tiled.remove(id).map_err(map_layout_error)?;
        self.stack.retain(|window| *window != id);
        self.popups.retain(|(_, owner, _)| *owner != id);
        if self.focused == Some(id) {
            self.focused = self.stack.last().copied();
        }
        self.bump();
        Ok(())
    }

    pub fn set_layout_mode(&mut self, mode: LayoutMode) {
        if self.layout_mode != mode {
            self.layout_mode = mode;
            self.bump();
        }
    }

    pub fn set_focus_policy(&mut self, policy: FocusPolicy) {
        if self.focus_policy != policy {
            self.focus_policy = policy;
            self.bump();
        }
    }

    pub fn set_floating_geometry(
        &mut self,
        id: WindowId,
        geometry: Rect,
    ) -> Result<(), WorkspaceError> {
        if geometry.is_empty() {
            return Err(WorkspaceError::InvalidGeometry);
        }
        let work_area = self.work_area();
        let window = self
            .windows
            .get_mut(&id)
            .ok_or(WorkspaceError::UnknownWindow)?;
        window.floating = geometry.clamp_within(work_area);
        window.restore = None;
        window.placement = FloatingPlacement::Normal;
        self.bump();
        Ok(())
    }

    pub fn set_floating_placement(
        &mut self,
        id: WindowId,
        placement: FloatingPlacement,
    ) -> Result<(), WorkspaceError> {
        let work_area = self.work_area();
        let window = self
            .windows
            .get_mut(&id)
            .ok_or(WorkspaceError::UnknownWindow)?;
        if placement == FloatingPlacement::Normal {
            if let Some(restore) = window.restore.take() {
                window.floating = restore.clamp_within(work_area);
            }
            window.placement = FloatingPlacement::Normal;
        } else {
            if window.placement == FloatingPlacement::Normal {
                window.restore = Some(window.floating);
            }
            window.floating = floating_placement_geometry(work_area, placement);
            window.placement = placement;
        }
        self.bump();
        Ok(())
    }

    pub fn floating_placement(&self, id: WindowId) -> Option<FloatingPlacement> {
        self.windows.get(&id).map(|window| window.placement)
    }

    pub fn is_minimized(&self, id: WindowId) -> Option<bool> {
        self.windows.get(&id).map(|window| window.minimized)
    }

    pub fn set_minimized(&mut self, id: WindowId, minimized: bool) -> Result<(), WorkspaceError> {
        let window = self
            .windows
            .get_mut(&id)
            .ok_or(WorkspaceError::UnknownWindow)?;
        if window.minimized == minimized {
            return Ok(());
        }
        window.minimized = minimized;
        if minimized {
            self.popups.retain(|(_, owner, _)| *owner != id);
            if self.focused == Some(id) {
                self.focused = self.stack.iter().rev().copied().find(|candidate| {
                    self.windows
                        .get(candidate)
                        .is_some_and(|window| !window.minimized)
                });
            }
        } else {
            self.focused = Some(id);
            if self.layout_mode == LayoutMode::Floating {
                self.raise(id);
            }
        }
        self.bump();
        Ok(())
    }

    pub fn has_visible_windows(&self) -> bool {
        self.windows.values().any(|window| !window.minimized)
    }

    pub fn swap_tiled(&mut self, first: WindowId, second: WindowId) -> Result<(), WorkspaceError> {
        self.tiled.swap(first, second).map_err(map_layout_error)?;
        self.bump();
        Ok(())
    }

    pub fn click_window(&mut self, id: WindowId) -> Result<(), WorkspaceError> {
        if !self.windows.contains_key(&id) {
            return Err(WorkspaceError::UnknownWindow);
        }
        self.focused = Some(id);
        if self.layout_mode == LayoutMode::Floating {
            self.raise(id);
        }
        self.bump();
        Ok(())
    }

    pub fn pointer_enter(&mut self, id: WindowId) -> Result<(), WorkspaceError> {
        if !self.windows.contains_key(&id) {
            return Err(WorkspaceError::UnknownWindow);
        }
        if self.focus_policy == FocusPolicy::Pointer && self.focused != Some(id) {
            self.focused = Some(id);
            self.bump();
        }
        Ok(())
    }

    pub fn add_popup(
        &mut self,
        surface: SurfaceId,
        owner: WindowId,
        geometry: Rect,
    ) -> Result<(), WorkspaceError> {
        if !self.windows.contains_key(&owner) {
            return Err(WorkspaceError::UnknownWindow);
        }
        self.popups.push((surface, owner, geometry));
        self.bump();
        Ok(())
    }

    pub fn update_popup(
        &mut self,
        surface: SurfaceId,
        geometry: Rect,
    ) -> Result<(), WorkspaceError> {
        let Some((_, _, current)) = self
            .popups
            .iter_mut()
            .find(|(candidate, _, _)| *candidate == surface)
        else {
            return Err(WorkspaceError::UnknownSurface);
        };
        if *current != geometry {
            *current = geometry;
            self.bump();
        }
        Ok(())
    }

    pub fn remove_popup(&mut self, surface: SurfaceId) -> Result<(), WorkspaceError> {
        let previous_len = self.popups.len();
        self.popups
            .retain(|(candidate, _, _)| *candidate != surface);
        if self.popups.len() == previous_len {
            return Err(WorkspaceError::UnknownSurface);
        }
        self.bump();
        Ok(())
    }

    pub fn add_overlay(&mut self, surface: SurfaceId, geometry: Rect) {
        self.overlays.push((surface, geometry));
        self.bump();
    }

    pub fn update_overlay(
        &mut self,
        surface: SurfaceId,
        geometry: Rect,
    ) -> Result<(), WorkspaceError> {
        let Some((_, current)) = self
            .overlays
            .iter_mut()
            .find(|(candidate, _)| *candidate == surface)
        else {
            return Err(WorkspaceError::UnknownSurface);
        };
        if *current != geometry {
            *current = geometry;
            self.bump();
        }
        Ok(())
    }

    pub fn remove_overlay(&mut self, surface: SurfaceId) -> Result<(), WorkspaceError> {
        let previous_len = self.overlays.len();
        self.overlays.retain(|(candidate, _)| *candidate != surface);
        if self.overlays.len() == previous_len {
            return Err(WorkspaceError::UnknownSurface);
        }
        self.bump();
        Ok(())
    }

    pub fn set_modal(&mut self, modal: Option<(SurfaceId, Rect)>) {
        if self.modal != modal {
            self.modal = modal;
            self.bump();
        }
    }

    pub fn window_geometry(&self, id: WindowId) -> Option<Rect> {
        if self.windows.get(&id)?.minimized {
            return None;
        }
        match self.layout_mode {
            LayoutMode::Tiled => self
                .tiled
                .layout_visible(self.work_area(), |window| {
                    self.windows
                        .get(&window)
                        .is_some_and(|window| !window.minimized)
                })
                .into_iter()
                .find_map(|(window, geometry)| (window == id).then_some(geometry)),
            LayoutMode::Floating => Some(self.windows.get(&id)?.floating),
        }
    }

    pub fn window_at(&self, point: Point) -> Option<WindowId> {
        self.scene_plan()
            .hit_test(point)
            .and_then(|target| match target {
                crate::SceneTarget::Client(id) => Some(id),
                crate::SceneTarget::Popup { owner, .. } => Some(owner),
                _ => None,
            })
    }

    pub(crate) fn window_geometries(&self) -> BTreeMap<WindowId, Rect> {
        self.stack
            .iter()
            .filter_map(|id| self.window_geometry(*id).map(|rect| (*id, rect)))
            .collect()
    }

    pub(crate) fn popups(&self) -> &[(SurfaceId, WindowId, Rect)] {
        &self.popups
    }

    pub(crate) fn overlays(&self) -> &[(SurfaceId, Rect)] {
        &self.overlays
    }

    pub(crate) const fn modal(&self) -> Option<(SurfaceId, Rect)> {
        self.modal
    }

    fn raise(&mut self, id: WindowId) {
        self.stack.retain(|window| *window != id);
        self.stack.push(id);
    }

    fn bump(&mut self) {
        self.revision += 1;
    }
}

fn map_layout_error(error: LayoutError) -> WorkspaceError {
    match error {
        LayoutError::DuplicateWindow => WorkspaceError::DuplicateWindow,
        LayoutError::UnknownWindow => WorkspaceError::UnknownWindow,
        LayoutError::NoSpace => WorkspaceError::LayoutFull,
    }
}

fn floating_placement_geometry(work_area: Rect, placement: FloatingPlacement) -> Rect {
    match placement {
        FloatingPlacement::Normal | FloatingPlacement::Maximized => work_area,
        FloatingPlacement::LeftHalf => Rect::new(
            work_area.x,
            work_area.y,
            work_area.width / 2,
            work_area.height,
        ),
        FloatingPlacement::RightHalf => {
            let left_width = work_area.width / 2;
            Rect::new(
                work_area.x + left_width,
                work_area.y,
                work_area.width - left_width,
                work_area.height,
            )
        }
    }
}
