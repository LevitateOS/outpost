use std::collections::{BTreeMap, BTreeSet};

use crate::{Rect, WorkspaceId};

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct PendingFrame {
    damage: Option<Rect>,
    callback: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FrameResult {
    pub rendered: Vec<(WorkspaceId, Rect)>,
    pub callbacks: Vec<WorkspaceId>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FrameScheduler {
    pending: BTreeMap<WorkspaceId, PendingFrame>,
    visible: BTreeSet<WorkspaceId>,
}

impl FrameScheduler {
    pub fn set_visible(&mut self, visible: impl IntoIterator<Item = WorkspaceId>) {
        self.visible = visible.into_iter().collect();
    }

    pub fn damage(&mut self, workspace: WorkspaceId, damage: Rect, callback: bool) {
        let pending = self.pending.entry(workspace).or_default();
        pending.damage = Some(match pending.damage.take() {
            Some(existing) => existing.union(damage),
            None => damage,
        });
        pending.callback |= callback;
    }

    pub fn frame_needed(&self) -> bool {
        self.visible.iter().any(|workspace| {
            self.pending
                .get(workspace)
                .is_some_and(|pending| pending.damage.is_some())
        })
    }

    pub fn finish_frame(&mut self) -> FrameResult {
        let mut result = FrameResult::default();
        for workspace in self.visible.iter().copied() {
            let Some(pending) = self.pending.get_mut(&workspace) else {
                continue;
            };
            if let Some(damage) = pending.damage.take() {
                result.rendered.push((workspace, damage));
                if pending.callback {
                    result.callbacks.push(workspace);
                    pending.callback = false;
                }
            }
        }
        self.pending
            .retain(|_, pending| pending.damage.is_some() || pending.callback);
        result
    }
}
