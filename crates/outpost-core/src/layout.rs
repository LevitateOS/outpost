use crate::{Rect, WindowId};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Axis {
    Horizontal,
    Vertical,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum Node {
    Leaf {
        window: WindowId,
        sequence: u64,
    },
    Split {
        axis: Axis,
        first: Box<Node>,
        second: Box<Node>,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LayoutError {
    DuplicateWindow,
    UnknownWindow,
    NoSpace,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TileTree {
    root: Option<Node>,
    next_sequence: u64,
}

impl TileTree {
    pub fn len(&self) -> usize {
        self.layout(Rect::new(0, 0, 1, 1)).len()
    }

    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }

    pub fn contains(&self, window: WindowId) -> bool {
        self.root.as_ref().is_some_and(|node| node.contains(window))
    }

    pub fn insert(&mut self, window: WindowId, area: Rect) -> Result<(), LayoutError> {
        if self.contains(window) {
            return Err(LayoutError::DuplicateWindow);
        }
        if area.is_empty() {
            return Err(LayoutError::NoSpace);
        }
        let sequence = self.next_sequence;
        self.next_sequence += 1;
        let Some(root) = &mut self.root else {
            self.root = Some(Node::Leaf { window, sequence });
            return Ok(());
        };

        let mut leaves = Vec::new();
        root.collect_leaves(area, &mut Vec::new(), &mut leaves);
        let (_, target_rect, path) = leaves
            .into_iter()
            .max_by_key(|(leaf_sequence, rect, _)| (rect.area(), *leaf_sequence))
            .expect("a tile tree has a leaf");
        if (target_rect.width >= target_rect.height && target_rect.width < 2)
            || (target_rect.height > target_rect.width && target_rect.height < 2)
        {
            return Err(LayoutError::NoSpace);
        }
        let target = root.node_at_path_mut(&path);
        let old = target.clone();
        let axis = if target_rect.width >= target_rect.height {
            Axis::Horizontal
        } else {
            Axis::Vertical
        };
        *target = Node::Split {
            axis,
            first: Box::new(old),
            second: Box::new(Node::Leaf { window, sequence }),
        };
        Ok(())
    }

    pub fn remove(&mut self, window: WindowId) -> Result<(), LayoutError> {
        let Some(root) = self.root.take() else {
            return Err(LayoutError::UnknownWindow);
        };
        let (root, removed) = root.remove(window);
        self.root = root;
        removed.then_some(()).ok_or(LayoutError::UnknownWindow)
    }

    pub fn swap(&mut self, first: WindowId, second: WindowId) -> Result<(), LayoutError> {
        if first == second {
            return self
                .contains(first)
                .then_some(())
                .ok_or(LayoutError::UnknownWindow);
        }
        if !self.contains(first) || !self.contains(second) {
            return Err(LayoutError::UnknownWindow);
        }
        self.root
            .as_mut()
            .expect("known windows require a root")
            .swap(first, second);
        Ok(())
    }

    pub fn layout(&self, area: Rect) -> Vec<(WindowId, Rect)> {
        let mut result = Vec::new();
        if let Some(root) = &self.root {
            root.layout(area, &mut result);
        }
        result
    }

    pub fn layout_visible(
        &self,
        area: Rect,
        mut visible: impl FnMut(WindowId) -> bool,
    ) -> Vec<(WindowId, Rect)> {
        let mut result = Vec::new();
        if let Some(root) = &self.root {
            root.layout_visible(area, &mut visible, &mut result);
        }
        result
    }
}

impl Node {
    fn contains(&self, target: WindowId) -> bool {
        match self {
            Self::Leaf { window, .. } => *window == target,
            Self::Split { first, second, .. } => first.contains(target) || second.contains(target),
        }
    }

    fn collect_leaves(
        &self,
        area: Rect,
        path: &mut Vec<bool>,
        leaves: &mut Vec<(u64, Rect, Vec<bool>)>,
    ) {
        match self {
            Self::Leaf { sequence, .. } => leaves.push((*sequence, area, path.clone())),
            Self::Split {
                axis,
                first,
                second,
            } => {
                let (first_area, second_area) = split(area, *axis);
                path.push(false);
                first.collect_leaves(first_area, path, leaves);
                path.pop();
                path.push(true);
                second.collect_leaves(second_area, path, leaves);
                path.pop();
            }
        }
    }

    fn node_at_path_mut(&mut self, path: &[bool]) -> &mut Self {
        let Some((step, rest)) = path.split_first() else {
            return self;
        };
        match self {
            Self::Split { first, second, .. } => {
                if *step {
                    second.node_at_path_mut(rest)
                } else {
                    first.node_at_path_mut(rest)
                }
            }
            Self::Leaf { .. } => unreachable!("a collected path ends at a leaf"),
        }
    }

    fn remove(self, target: WindowId) -> (Option<Self>, bool) {
        match self {
            Self::Leaf { window, sequence } => {
                if window == target {
                    (None, true)
                } else {
                    (Some(Self::Leaf { window, sequence }), false)
                }
            }
            Self::Split {
                axis,
                first,
                second,
            } => {
                let (first, first_removed) = first.remove(target);
                let (second, second_removed) = second.remove(target);
                let removed = first_removed || second_removed;
                let node = match (first, second) {
                    (Some(first), Some(second)) => Some(Self::Split {
                        axis,
                        first: Box::new(first),
                        second: Box::new(second),
                    }),
                    (Some(remaining), None) | (None, Some(remaining)) => Some(remaining),
                    (None, None) => None,
                };
                (node, removed)
            }
        }
    }

    fn swap(&mut self, first: WindowId, second: WindowId) {
        match self {
            Self::Leaf { window, .. } if *window == first => *window = second,
            Self::Leaf { window, .. } if *window == second => *window = first,
            Self::Leaf { .. } => {}
            Self::Split {
                first: left,
                second: right,
                ..
            } => {
                left.swap(first, second);
                right.swap(first, second);
            }
        }
    }

    fn layout(&self, area: Rect, result: &mut Vec<(WindowId, Rect)>) {
        match self {
            Self::Leaf { window, .. } => result.push((*window, area)),
            Self::Split {
                axis,
                first,
                second,
            } => {
                let (first_area, second_area) = split(area, *axis);
                first.layout(first_area, result);
                second.layout(second_area, result);
            }
        }
    }

    fn has_visible(&self, visible: &mut impl FnMut(WindowId) -> bool) -> bool {
        match self {
            Self::Leaf { window, .. } => visible(*window),
            Self::Split { first, second, .. } => {
                first.has_visible(visible) || second.has_visible(visible)
            }
        }
    }

    fn layout_visible(
        &self,
        area: Rect,
        visible: &mut impl FnMut(WindowId) -> bool,
        result: &mut Vec<(WindowId, Rect)>,
    ) {
        match self {
            Self::Leaf { window, .. } => {
                if visible(*window) {
                    result.push((*window, area));
                }
            }
            Self::Split {
                axis,
                first,
                second,
            } => {
                let first_visible = first.has_visible(visible);
                let second_visible = second.has_visible(visible);
                match (first_visible, second_visible) {
                    (true, true) => {
                        let (first_area, second_area) = split(area, *axis);
                        first.layout_visible(first_area, visible, result);
                        second.layout_visible(second_area, visible, result);
                    }
                    (true, false) => first.layout_visible(area, visible, result),
                    (false, true) => second.layout_visible(area, visible, result),
                    (false, false) => {}
                }
            }
        }
    }
}

fn split(area: Rect, axis: Axis) -> (Rect, Rect) {
    match axis {
        Axis::Horizontal => {
            let first_width = area.width / 2;
            (
                Rect::new(area.x, area.y, first_width, area.height),
                Rect::new(
                    area.x + first_width,
                    area.y,
                    area.width - first_width,
                    area.height,
                ),
            )
        }
        Axis::Vertical => {
            let first_height = area.height / 2;
            (
                Rect::new(area.x, area.y, area.width, first_height),
                Rect::new(
                    area.x,
                    area.y + first_height,
                    area.width,
                    area.height - first_height,
                ),
            )
        }
    }
}
