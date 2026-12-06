//! GPU-instanced treemap canvas component for hierarchical disk/memory visualization.

use crate::BORDER_W;
use eayui_core::{ActionId, EayTheme, NodeId, Rect, Rgba, UiArena, div, text};
use std::borrow::Cow;

/// Default gap between treemap cells in logical pixels.
const CELL_GAP: f32 = 2.0;

/// Semantic tone or category for a [`TreemapItem`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TreemapTone {
    /// Neutral elevated surface.
    #[default]
    Neutral,
    /// Accent highlight.
    Accent,
    /// Healthy / reclaimable space.
    Success,
    /// Caution / large directory.
    Warning,
    /// Critical / protected or oversized item.
    Danger,
}

/// Input entry for [`TreemapCanvas`].
#[derive(Debug, Clone)]
pub struct TreemapItem<'a> {
    /// Display label for the cell (e.g. directory or crate name).
    pub label: Cow<'a, str>,
    /// Positive weight determining area proportion (e.g. bytes).
    pub weight: f64,
    /// Visual tone for the cell tint.
    pub tone: TreemapTone,
    /// Optional action dispatched when the cell is clicked.
    pub action_id: Option<ActionId>,
}

impl<'a> TreemapItem<'a> {
    /// Create a new treemap item with a label and positive weight.
    pub fn new(label: impl Into<Cow<'a, str>>, weight: f64) -> Self {
        Self {
            label: label.into(),
            weight: weight.max(0.0),
            tone: TreemapTone::Neutral,
            action_id: None,
        }
    }

    /// Set the cell's semantic tone.
    pub const fn tone(mut self, tone: TreemapTone) -> Self {
        self.tone = tone;
        self
    }

    /// Attach a click action ID to inspect/select this cell.
    pub const fn on_click(mut self, action_id: ActionId) -> Self {
        self.action_id = Some(action_id);
        self
    }
}

/// Computed rectangle and metadata for a laid-out treemap cell.
#[derive(Debug, Clone, PartialEq)]
pub struct TreemapCell {
    /// Index into the original slice of [`TreemapItem`]s.
    pub item_index: usize,
    /// Computed logical bounds within the canvas.
    pub rect: Rect,
}

/// Slice-and-dice treemap layout that partitions `bounds` proportionally by item weight.
///
/// Sorts items descending by weight and alternates horizontal/vertical splits
/// for balanced cell aspect ratios.
pub fn layout_treemap(items: &[TreemapItem<'_>], bounds: Rect, gap: f32) -> Vec<TreemapCell> {
    if items.is_empty() || bounds.width <= 0.0 || bounds.height <= 0.0 {
        return Vec::new();
    }

    let mut indices: Vec<usize> = (0..items.len())
        .filter(|&i| items[i].weight > 0.0)
        .collect();
    indices.sort_by(|&a, &b| {
        items[b]
            .weight
            .partial_cmp(&items[a].weight)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let total_weight: f64 = indices.iter().map(|&i| items[i].weight).sum();
    if total_weight <= 0.0 {
        return Vec::new();
    }

    let mut out = Vec::with_capacity(indices.len());
    partition_slice(
        items,
        &indices,
        total_weight,
        bounds,
        gap.max(0.0),
        bounds.width >= bounds.height,
        &mut out,
    );
    out
}

fn partition_slice(
    items: &[TreemapItem<'_>],
    indices: &[usize],
    total_weight: f64,
    bounds: Rect,
    gap: f32,
    split_horizontal: bool,
    out: &mut Vec<TreemapCell>,
) {
    if indices.is_empty() || bounds.width <= 0.0 || bounds.height <= 0.0 {
        return;
    }
    if indices.len() == 1 {
        let inset = gap * 0.5;
        out.push(TreemapCell {
            item_index: indices[0],
            rect: Rect {
                x: bounds.x + inset,
                y: bounds.y + inset,
                width: (bounds.width - gap).max(1.0),
                height: (bounds.height - gap).max(1.0),
            },
        });
        return;
    }

    // Split into two balanced halves by cumulative weight.
    let half_target = total_weight * 0.5;
    let mut running = 0.0;
    let mut split_at = 1;
    for (pos, &idx) in indices.iter().enumerate() {
        running += items[idx].weight;
        if running >= half_target && pos + 1 < indices.len() {
            split_at = pos + 1;
            break;
        }
    }

    let left_indices = &indices[..split_at];
    let right_indices = &indices[split_at..];
    let left_weight: f64 = left_indices.iter().map(|&i| items[i].weight).sum();
    let right_weight = (total_weight - left_weight).max(0.0);
    let ratio = (left_weight / total_weight).clamp(0.05, 0.95) as f32;

    let (left_bounds, right_bounds) = if split_horizontal {
        let lw = bounds.width * ratio;
        (
            Rect {
                x: bounds.x,
                y: bounds.y,
                width: lw,
                height: bounds.height,
            },
            Rect {
                x: bounds.x + lw,
                y: bounds.y,
                width: (bounds.width - lw).max(0.0),
                height: bounds.height,
            },
        )
    } else {
        let lh = bounds.height * ratio;
        (
            Rect {
                x: bounds.x,
                y: bounds.y,
                width: bounds.width,
                height: lh,
            },
            Rect {
                x: bounds.x,
                y: bounds.y + lh,
                width: bounds.width,
                height: (bounds.height - lh).max(0.0),
            },
        )
    };

    partition_slice(
        items,
        left_indices,
        left_weight,
        left_bounds,
        gap,
        left_bounds.width >= left_bounds.height,
        out,
    );
    partition_slice(
        items,
        right_indices,
        right_weight,
        right_bounds,
        gap,
        right_bounds.width >= right_bounds.height,
        out,
    );
}

fn cell_colors(theme: &EayTheme, tone: TreemapTone, selected: bool) -> (Rgba, Rgba) {
    let c = &theme.colors;
    let bg = match tone {
        TreemapTone::Neutral => c.elevated,
        TreemapTone::Accent => c.accent_subtle,
        TreemapTone::Success => c.success.with_alpha(0.18),
        TreemapTone::Warning => c.warning.with_alpha(0.18),
        TreemapTone::Danger => c.danger.with_alpha(0.18),
    };
    let border = if selected {
        c.focus_ring
    } else {
        match tone {
            TreemapTone::Neutral => c.border,
            TreemapTone::Accent => c.accent,
            TreemapTone::Success => c.success.with_alpha(0.5),
            TreemapTone::Warning => c.warning.with_alpha(0.5),
            TreemapTone::Danger => c.danger.with_alpha(0.5),
        }
    };
    (bg, border)
}

/// Interactive treemap canvas builder rendering weighted cells as GPU-instanced SDF quads.
pub struct TreemapCanvas<'a> {
    items: &'a [TreemapItem<'a>],
    width: f32,
    height: f32,
    selected_index: Option<usize>,
}

impl<'a> TreemapCanvas<'a> {
    /// Create a new treemap canvas of explicit logical dimensions `(width, height)`.
    pub fn new(items: &'a [TreemapItem<'a>], width: f32, height: f32) -> Self {
        Self {
            items,
            width: width.max(1.0),
            height: height.max(1.0),
            selected_index: None,
        }
    }

    /// Highlight the cell at `selected_index` with a focus border.
    pub const fn selected(mut self, index: Option<usize>) -> Self {
        self.selected_index = index;
        self
    }

    /// Build the treemap canvas into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: self.width,
            height: self.height,
        };
        let cells = layout_treemap(self.items, bounds, CELL_GAP);
        let mut cell_nodes = Vec::with_capacity(cells.len());

        for cell in cells {
            let item = &self.items[cell.item_index];
            let is_selected = self.selected_index == Some(cell.item_index);
            let (bg, border) = cell_colors(theme, item.tone, is_selected);

            let mut node = div()
                .col()
                .absolute()
                .inset(
                    Some(cell.rect.y),
                    None,
                    None,
                    Some(cell.rect.x),
                )
                .w(cell.rect.width)
                .h(cell.rect.height)
                .p(theme.space.xs)
                .bg(bg)
                .hover_bg(theme.colors.hover)
                .border(if is_selected { 2.0 } else { BORDER_W }, border)
                .rounded(theme.radius.sm)
                .clip();

            if let Some(action) = item.action_id {
                node = node.on_click(action);
            }

            if cell.rect.width >= 56.0 && cell.rect.height >= 24.0 {
                let lbl = text(
                    arena,
                    item.label.as_ref(),
                    theme.colors.text,
                    theme.type_scale.caption,
                );
                node = node.child(lbl);
            }

            cell_nodes.push(node.build(arena));
        }

        div()
            .w(self.width)
            .h(self.height)
            .bg(theme.colors.canvas)
            .border(BORDER_W, theme.colors.border)
            .rounded(theme.radius.md)
            .clip()
            .children(cell_nodes)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_treemap_should_stay_within_bounds_and_preserve_total_area() {
        let items = [
            TreemapItem::new("target", 60.0),
            TreemapItem::new("node_modules", 30.0),
            TreemapItem::new(".git", 10.0),
        ];
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: 400.0,
            height: 200.0,
        };

        let cells = layout_treemap(&items, bounds, 0.0);
        assert_eq!(cells.len(), 3);

        let total_area: f32 = cells.iter().map(|c| c.rect.width * c.rect.height).sum();
        assert!((total_area - 80_000.0).abs() < 1.0);
        for cell in &cells {
            assert!(cell.rect.x >= 0.0);
            assert!(cell.rect.y >= 0.0);
            assert!(cell.rect.x + cell.rect.width <= bounds.width + 0.01);
            assert!(cell.rect.y + cell.rect.height <= bounds.height + 0.01);
        }
    }

    #[test]
    fn treemap_canvas_should_attach_click_actions_to_cells() {
        let mut arena = UiArena::default();
        let theme = EayTheme::default();
        let items = [
            TreemapItem::new("src", 70.0)
                .tone(TreemapTone::Accent)
                .on_click(501),
            TreemapItem::new("assets", 30.0)
                .tone(TreemapTone::Warning)
                .on_click(502),
        ];

        let root = TreemapCanvas::new(&items, 320.0, 160.0)
            .selected(Some(0))
            .build(&mut arena, &theme);

        assert_eq!(arena.nodes[root].children.len(), 2);
        let first_cell = arena.nodes[root].children[0];
        assert_eq!(arena.nodes[first_cell].on_click, Some(501));
    }
}
