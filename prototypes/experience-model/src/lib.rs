#![forbid(unsafe_code)]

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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SurfaceState {
    Normal,
    Active,
    Empty,
    Offline,
    Modal,
    Error,
    Recovery,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub const fn area(self) -> i64 {
        self.width as i64 * self.height as i64
    }

    pub const fn right(self) -> i32 {
        self.x + self.width
    }

    pub const fn bottom(self) -> i32 {
        self.y + self.height
    }

    pub const fn intersects(self, other: Self) -> bool {
        self.x < other.right()
            && self.right() > other.x
            && self.y < other.bottom()
            && self.bottom() > other.y
    }
}

/// Deterministic largest-tile bisection. The returned rectangles cover `area`
/// exactly for every positive `count`, without gaps or overlaps.
pub fn tiled_rects(area: Rect, count: usize) -> Vec<Rect> {
    if count == 0 || area.width <= 0 || area.height <= 0 {
        return Vec::new();
    }

    let mut rects = Vec::with_capacity(count);
    rects.push(area);

    while rects.len() < count {
        let largest_area = rects.iter().map(|rect| rect.area()).max().unwrap_or(0);
        let index = rects
            .iter()
            .rposition(|rect| rect.area() == largest_area)
            .expect("a nonempty tile set has a largest tile");
        let current = rects[index];
        let (first, second) = split(current);
        rects[index] = first;
        rects.push(second);
    }

    rects
}

fn split(rect: Rect) -> (Rect, Rect) {
    if rect.width >= rect.height {
        let first_width = rect.width / 2;
        (
            Rect::new(rect.x, rect.y, first_width, rect.height),
            Rect::new(
                rect.x + first_width,
                rect.y,
                rect.width - first_width,
                rect.height,
            ),
        )
    } else {
        let first_height = rect.height / 2;
        (
            Rect::new(rect.x, rect.y, rect.width, first_height),
            Rect::new(
                rect.x,
                rect.y + first_height,
                rect.width,
                rect.height - first_height,
            ),
        )
    }
}

/// Geometry shared by Overview rendering and hit testing. The rectangles are
/// flat, preserve the canonical 16:10 Workspace aspect ratio, and reserve label
/// space outside the live framebuffer pixels.
pub fn overview_viewports(area: Rect, count: usize) -> Vec<Rect> {
    const GAP: i32 = 24;
    const HEADER_HEIGHT: i32 = 88;
    const LABEL_HEIGHT: i32 = 36;
    if count == 0 || area.width <= 0 || area.height <= HEADER_HEIGHT + LABEL_HEIGHT {
        return Vec::new();
    }

    let columns = if count == 1 { 1 } else { 2 };
    let rows = count.div_ceil(columns);
    let columns = columns as i32;
    let rows = rows as i32;
    let content = Rect::new(
        area.x + GAP,
        area.y + HEADER_HEIGHT,
        area.width - GAP * 2,
        area.height - HEADER_HEIGHT - GAP,
    );
    let cell_width = (content.width - GAP * (columns - 1)) / columns;
    let cell_height = (content.height - GAP * (rows - 1)) / rows;

    (0..count)
        .map(|index| {
            let column = index as i32 % columns;
            let row = index as i32 / columns;
            let available_height = cell_height - LABEL_HEIGHT;
            let width_from_height = available_height * 16 / 10;
            let (width, height) = if width_from_height <= cell_width {
                let height = available_height - available_height.rem_euclid(10);
                (height / 10 * 16, height)
            } else {
                let width = cell_width - cell_width.rem_euclid(16);
                (width, width / 16 * 10)
            };
            let cell_x = content.x + column * (cell_width + GAP);
            let cell_y = content.y + row * (cell_height + GAP);
            Rect::new(
                cell_x + (cell_width - width) / 2,
                cell_y + (available_height - height) / 2,
                width,
                height,
            )
        })
        .collect()
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Workspace {
    pub name: String,
    pub window_count: usize,
    pub state: SurfaceState,
    pub revision: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Experience {
    pub workspaces: Vec<Workspace>,
    pub active_workspace: usize,
    pub overview_visible: bool,
    pub layout_mode: LayoutMode,
    pub focus_policy: FocusPolicy,
    pub reduced_motion: bool,
}

impl Default for Experience {
    fn default() -> Self {
        Self {
            workspaces: vec![
                Workspace {
                    name: "Workspace 1".into(),
                    window_count: 3,
                    state: SurfaceState::Active,
                    revision: 0,
                },
                Workspace {
                    name: "Workspace 2".into(),
                    window_count: 2,
                    state: SurfaceState::Offline,
                    revision: 0,
                },
                Workspace {
                    name: "Workspace 3".into(),
                    window_count: 1,
                    state: SurfaceState::Recovery,
                    revision: 0,
                },
            ],
            active_workspace: 0,
            overview_visible: false,
            layout_mode: LayoutMode::Tiled,
            focus_policy: FocusPolicy::Click,
            reduced_motion: false,
        }
    }
}

impl Experience {
    pub fn show_overview(&mut self) {
        self.overview_visible = true;
    }

    pub fn select_workspace(&mut self, index: usize) -> bool {
        if index >= self.workspaces.len() {
            return false;
        }
        self.active_workspace = index;
        self.overview_visible = false;
        true
    }

    pub fn set_layout_mode(&mut self, mode: LayoutMode) {
        self.layout_mode = mode;
    }

    pub fn set_focus_policy(&mut self, policy: FocusPolicy) {
        self.focus_policy = policy;
    }

    pub fn set_active_state(&mut self, state: SurfaceState) {
        self.workspaces[self.active_workspace].state = state;
        self.workspaces[self.active_workspace].revision += 1;
    }

    pub fn update_workspace(&mut self, index: usize) {
        if let Some(workspace) = self.workspaces.get_mut(index) {
            workspace.revision += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Rect = Rect::new(0, 0, 1600, 900);

    #[test]
    fn required_layouts_are_exact() {
        assert_eq!(tiled_rects(AREA, 1), vec![AREA]);
        assert_eq!(
            tiled_rects(AREA, 2),
            vec![Rect::new(0, 0, 800, 900), Rect::new(800, 0, 800, 900)]
        );
        assert_eq!(
            tiled_rects(AREA, 3),
            vec![
                Rect::new(0, 0, 800, 900),
                Rect::new(800, 0, 800, 450),
                Rect::new(800, 450, 800, 450),
            ]
        );
        assert_eq!(
            tiled_rects(AREA, 4),
            vec![
                Rect::new(0, 0, 800, 450),
                Rect::new(800, 0, 800, 450),
                Rect::new(800, 450, 800, 450),
                Rect::new(0, 450, 800, 450),
            ]
        );
    }

    #[test]
    fn every_positive_count_covers_without_overlap() {
        let area = Rect::new(11, 17, 1599, 899);
        for count in 1..=64 {
            let rects = tiled_rects(area, count);
            assert_eq!(rects.len(), count);
            assert_eq!(
                rects.iter().map(|rect| rect.area()).sum::<i64>(),
                area.area()
            );
            for (index, rect) in rects.iter().enumerate() {
                assert!(rect.width > 0 && rect.height > 0);
                assert!(rect.x >= area.x && rect.y >= area.y);
                assert!(rect.right() <= area.right() && rect.bottom() <= area.bottom());
                for other in rects.iter().skip(index + 1) {
                    assert!(!rect.intersects(*other), "{rect:?} overlaps {other:?}");
                }
            }
        }
    }

    #[test]
    fn zero_windows_has_no_tiles() {
        assert!(tiled_rects(AREA, 0).is_empty());
    }

    #[test]
    fn workspace_selection_is_bounded_and_leaves_overview() {
        let mut experience = Experience::default();
        experience.show_overview();
        assert!(!experience.select_workspace(99));
        assert!(experience.overview_visible);
        assert!(experience.select_workspace(2));
        assert_eq!(experience.active_workspace, 2);
        assert!(!experience.overview_visible);
    }

    #[test]
    fn overview_geometry_is_shared_flat_and_non_overlapping() {
        let area = Rect::new(0, 0, 1440, 900);
        let views = overview_viewports(area, 3);
        assert_eq!(views.len(), 3);
        for (index, view) in views.iter().enumerate() {
            assert_eq!(view.width * 10, view.height * 16);
            assert!(view.x >= area.x && view.y >= area.y);
            assert!(view.right() <= area.right() && view.bottom() <= area.bottom());
            for other in views.iter().skip(index + 1) {
                assert!(!view.intersects(*other));
            }
        }
    }

    #[test]
    fn changes_increment_only_the_authoritative_workspace_revision() {
        let mut experience = Experience::default();
        experience.update_workspace(1);
        assert_eq!(experience.workspaces[0].revision, 0);
        assert_eq!(experience.workspaces[1].revision, 1);
        assert_eq!(experience.workspaces[2].revision, 0);
    }
}
