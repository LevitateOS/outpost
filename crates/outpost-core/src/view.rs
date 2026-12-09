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
    if count == 0 || area.width <= 0 || area.height <= 0 {
        return Vec::new();
    }
    let columns = if count == 1 { 1 } else { 2 };
    let rows = count.div_ceil(columns);
    let columns = columns as i32;
    let rows = rows as i32;
    let margin_x = (area.width * 82 / 1280).max(1);
    let gap_x = (area.width * 60 / 1280).max(1);
    let top = area.y + area.height * 210 / 800;
    let bottom_reserved = (area.height * 230 / 800).max(1);
    let row_gap = (area.height * 42 / 800).max(1);
    let width = ((area.width - margin_x * 2 - gap_x * (columns - 1)) / columns).max(1);
    let aspect_height = (width * 10 / 16).max(1);
    let available_height = (area.height - (top - area.y) - bottom_reserved
        - row_gap * (rows - 1))
        .max(1);
    let height = aspect_height.min((available_height / rows).max(1));
    (0..count)
        .map(|index| {
            let column = index as i32 % columns;
            let row = index as i32 / columns;
            Rect::new(
                area.x + margin_x + column * (width + gap_x),
                top + row * (height + row_gap),
                width,
                height,
            )
        })
        .collect()
}
