//! Deterministic Gate 3 model for Outpost's owned scene and scheduler contract.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub fn contains(self, x: f64, y: f64) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.width && y < self.y + self.height
    }

    pub fn union(self, other: Self) -> Self {
        let x = self.x.min(other.x);
        let y = self.y.min(other.y);
        let right = (self.x + self.width).max(other.x + other.width);
        let bottom = (self.y + self.height).max(other.y + other.height);
        Self {
            x,
            y,
            width: right - x,
            height: bottom - y,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct WorkspaceId(pub u32);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SceneFrame {
    pub workspace: WorkspaceId,
    pub revision: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    pub scale: f64,
    pub x: f64,
    pub y: f64,
}

impl Transform {
    pub fn scene_to_output(self, x: f64, y: f64) -> (f64, f64) {
        (self.x + x * self.scale, self.y + y * self.scale)
    }

    pub fn output_to_scene(self, x: f64, y: f64) -> (f64, f64) {
        ((x - self.x) / self.scale, (y - self.y) / self.scale)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneView {
    pub frame: SceneFrame,
    pub transform: Transform,
    pub bounds: Rect,
}

#[derive(Clone, Debug)]
struct Workspace {
    frame: SceneFrame,
    damage: Option<Rect>,
}

#[derive(Clone, Debug, Default)]
pub struct ScenePlan {
    workspaces: BTreeMap<WorkspaceId, Workspace>,
    overview_visible: bool,
    active: Option<WorkspaceId>,
    frame_callbacks: BTreeSet<WorkspaceId>,
}

impl ScenePlan {
    pub fn add_workspace(&mut self, id: WorkspaceId) {
        self.workspaces.insert(
            id,
            Workspace {
                frame: SceneFrame {
                    workspace: id,
                    revision: 0,
                },
                damage: Some(Rect {
                    x: 0.0,
                    y: 0.0,
                    width: 1.0,
                    height: 1.0,
                }),
            },
        );
        self.active.get_or_insert(id);
    }

    pub fn set_overview_visible(&mut self, visible: bool) {
        self.overview_visible = visible;
    }

    pub fn commit(&mut self, id: WorkspaceId, damage: Rect, requests_frame: bool) {
        let workspace = self.workspaces.get_mut(&id).expect("known Workspace");
        workspace.frame.revision += 1;
        workspace.damage = Some(match workspace.damage.take() {
            Some(existing) => existing.union(damage),
            None => damage,
        });
        if requests_frame {
            self.frame_callbacks.insert(id);
        }
    }

    pub fn work_view(&self, bounds: Rect) -> Option<SceneView> {
        let workspace = self.workspaces.get(&self.active?)?;
        Some(SceneView {
            frame: workspace.frame,
            transform: Transform {
                scale: 1.0,
                x: bounds.x,
                y: bounds.y,
            },
            bounds,
        })
    }

    pub fn overview_views(&self, bounds: &[Rect]) -> Vec<SceneView> {
        if !self.overview_visible {
            return Vec::new();
        }
        self.workspaces
            .values()
            .zip(bounds.iter().copied())
            .map(|(workspace, bounds)| SceneView {
                frame: workspace.frame,
                transform: Transform {
                    scale: bounds.width,
                    x: bounds.x,
                    y: bounds.y,
                },
                bounds,
            })
            .collect()
    }

    pub fn hit_test(views: &[SceneView], x: f64, y: f64) -> Option<(WorkspaceId, f64, f64)> {
        views.iter().rev().find_map(|view| {
            view.bounds.contains(x, y).then(|| {
                let (scene_x, scene_y) = view.transform.output_to_scene(x, y);
                (view.frame.workspace, scene_x, scene_y)
            })
        })
    }

    pub fn frame_needed(&self) -> bool {
        self.visible_workspace_ids().any(|id| {
            self.workspaces
                .get(&id)
                .is_some_and(|workspace| workspace.damage.is_some())
        })
    }

    pub fn finish_frame(&mut self) -> Vec<WorkspaceId> {
        let visible: BTreeSet<_> = self.visible_workspace_ids().collect();
        for id in &visible {
            if let Some(workspace) = self.workspaces.get_mut(id) {
                workspace.damage = None;
            }
        }
        let delivered: Vec<_> = self
            .frame_callbacks
            .iter()
            .copied()
            .filter(|id| visible.contains(id))
            .collect();
        self.frame_callbacks.retain(|id| !visible.contains(id));
        delivered
    }

    fn visible_workspace_ids(&self) -> impl Iterator<Item = WorkspaceId> + '_ {
        self.workspaces.keys().copied().filter(|id| {
            self.overview_visible || self.active.is_some_and(|active| active == *id)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 1.0,
        height: 1.0,
    };

    fn two_workspaces() -> ScenePlan {
        let mut plan = ScenePlan::default();
        plan.add_workspace(WorkspaceId(1));
        plan.add_workspace(WorkspaceId(2));
        plan.finish_frame();
        plan
    }

    #[test]
    fn work_and_overview_sample_the_same_scene_frame() {
        let mut plan = two_workspaces();
        plan.set_overview_visible(true);
        plan.commit(WorkspaceId(1), FULL, false);
        let work = plan.work_view(FULL).unwrap();
        let overview = plan.overview_views(&[FULL, FULL]);
        assert_eq!(work.frame, overview[0].frame);
    }

    #[test]
    fn simultaneous_workspace_changes_are_independent_and_live() {
        let mut plan = two_workspaces();
        plan.set_overview_visible(true);
        plan.commit(WorkspaceId(1), FULL, false);
        plan.commit(WorkspaceId(2), FULL, false);
        let overview = plan.overview_views(&[FULL, FULL]);
        assert_eq!(overview[0].frame.revision, 1);
        assert_eq!(overview[1].frame.revision, 1);
        assert!(plan.frame_needed());
    }

    #[test]
    fn hit_test_inverts_the_render_transform() {
        let mut plan = two_workspaces();
        plan.set_overview_visible(true);
        let views = plan.overview_views(&[
            Rect {
                x: 100.0,
                y: 50.0,
                width: 400.0,
                height: 300.0,
            },
            Rect {
                x: 600.0,
                y: 50.0,
                width: 400.0,
                height: 300.0,
            },
        ]);
        assert_eq!(
            ScenePlan::hit_test(&views, 700.0, 150.0),
            Some((WorkspaceId(2), 0.25, 0.25))
        );
    }

    #[test]
    fn idle_does_not_schedule_another_frame() {
        let mut plan = two_workspaces();
        assert!(!plan.frame_needed());
        assert!(plan.finish_frame().is_empty());
        assert!(!plan.frame_needed());
    }

    #[test]
    fn damage_is_coalesced_until_the_frame_finishes() {
        let mut plan = two_workspaces();
        plan.commit(
            WorkspaceId(1),
            Rect {
                x: 0.0,
                y: 0.0,
                width: 0.1,
                height: 0.1,
            },
            false,
        );
        plan.commit(
            WorkspaceId(1),
            Rect {
                x: 0.9,
                y: 0.9,
                width: 0.1,
                height: 0.1,
            },
            false,
        );
        assert!(plan.frame_needed());
        plan.finish_frame();
        assert!(!plan.frame_needed());
    }

    #[test]
    fn callbacks_are_delivered_only_for_visible_workspaces() {
        let mut plan = two_workspaces();
        plan.commit(WorkspaceId(1), FULL, true);
        plan.commit(WorkspaceId(2), FULL, true);
        assert_eq!(plan.finish_frame(), vec![WorkspaceId(1)]);
        plan.set_overview_visible(true);
        assert_eq!(plan.finish_frame(), vec![WorkspaceId(2)]);
    }
}

