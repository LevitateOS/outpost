//! Production domain model for the Outpost compositor and shell.
//!
//! Platform adapters consume these types. This crate deliberately has no
//! Smithay, GTK, renderer, or process-control dependency.

#![forbid(unsafe_code)]

mod geometry;
mod layout;
mod model;
mod scene;
mod scheduler;
mod view;

pub use geometry::{Point, Rect};
pub use layout::{LayoutError, TileTree};
pub use model::{
    FloatingPlacement, FocusPolicy, LayoutMode, NewWindowPlacement, RailEdge, SurfaceId, WindowId,
    Workspace, WorkspaceError, WorkspaceId,
};
pub use scene::{SceneEntry, ScenePlan, SceneTarget};
pub use scheduler::{FrameResult, FrameScheduler};
pub use view::{FrameId, View, ViewMode, overview_viewports};
