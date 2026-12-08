use crate::{Point, Rect, WorkspaceId};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FrameId {
    pub workspace: WorkspaceId,
    pub revision: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ViewMode {
    Work,
    Overview,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub frame: FrameId,
    pub mode: ViewMode,
    pub viewport: Rect,
    pub source: Rect,
}

impl View {
    pub fn output_to_workspace(self, point: Point) -> Option<Point> {
        if !self.viewport.contains(point) || self.viewport.is_empty() || self.source.is_empty() {
            return None;
        }
        Some(Point::new(
            f64::from(self.source.x)
                + (point.x - f64::from(self.viewport.x)) * f64::from(self.source.width)
                    / f64::from(self.viewport.width),
            f64::from(self.source.y)
                + (point.y - f64::from(self.viewport.y)) * f64::from(self.source.height)
                    / f64::from(self.viewport.height),
        ))
    }
}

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
