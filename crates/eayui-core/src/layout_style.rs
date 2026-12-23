//! Maps each arena node's eayui style onto a Taffy [`Style`].
//!
//! Split out of [`crate::layout`] so the retained layout tree (`layout_retain`) can
//! compare freshly built styles against the ones it already holds.

use crate::element::{
    Align, FlexDir, GridPlacement, GridTrack, Justify, NodeId, NodeKind, UiArena, UiNode,
};
use taffy::Overflow;
use taffy::prelude::{
    AlignItems, AvailableSpace, Display, FlexDirection, FlexWrap, JustifyContent, Position, Size,
    Style, TrackSizingFunction, auto, fr, length, line, percent, span,
};

pub(crate) fn to_taffy_track(track: GridTrack) -> TrackSizingFunction {
    match track {
        GridTrack::Px(px) => length(px),
        GridTrack::Fr(weight) => fr(weight),
        GridTrack::Auto => auto(),
    }
}

fn to_taffy_placement(p: GridPlacement) -> taffy::Line<taffy::GridPlacement> {
    match (p.start, p.span) {
        (Some(s), Some(n)) => taffy::Line {
            start: line(s),
            end: span(n),
        },
        (Some(s), None) => taffy::Line {
            start: line(s),
            end: auto(),
        },
        (None, Some(n)) => taffy::Line {
            start: span(n),
            end: auto(),
        },
        (None, None) => taffy::Line {
            start: auto(),
            end: auto(),
        },
    }
}

/// Marks each node that is a direct child of a scroll or measured container, so
/// Flexbox does not shrink it below its content.
pub(crate) fn non_shrinking_children(arena: &UiArena) -> Vec<bool> {
    let mut flags = vec![false; arena.nodes.len()];
    for node in &arena.nodes {
        if node.style.scroll_id.is_some()
            || node.style.scroll_x_id.is_some()
            || node.style.measure_key.is_some()
        {
            for &child in &node.children {
                if child < flags.len() {
                    flags[child] = true;
                }
            }
        }
    }
    flags
}

/// Marks each node that is a direct child of a `Column` whose `align_items` is unset
/// (`None`, which Taffy implicitly stretches).
pub(crate) fn implicit_col_stretch_children(arena: &UiArena) -> Vec<bool> {
    let mut flags = vec![false; arena.nodes.len()];
    for node in &arena.nodes {
        if node.style.direction == FlexDir::Column && node.style.align_items.is_none() {
            for &child in &node.children {
                if child < flags.len() {
                    flags[child] = true;
                }
            }
        }
    }
    flags
}

/// Builds the Taffy style for arena node `idx`. The root takes the viewport size
/// when it has no explicit size.
pub(crate) fn node_style(
    node: &UiNode,
    idx: NodeId,
    root: NodeId,
    viewport_width: f32,
    viewport_height: f32,
    non_shrinking: bool,
    implicit_col_stretch: bool,
) -> Style {
    let size = if idx == root {
        Size {
            width: node
                .style
                .width
                .map(length)
                .unwrap_or_else(|| length(viewport_width)),
            height: node
                .style
                .height
                .map(length)
                .unwrap_or_else(|| length(viewport_height)),
        }
    } else {
        Size {
            width: if let Some(w) = node.style.width {
                length(w)
            } else if node.style.width_full {
                percent(1.0_f32)
            } else {
                auto()
            },
            height: if let Some(h) = node.style.height {
                length(h)
            } else if node.style.height_full {
                percent(1.0_f32)
            } else {
                auto()
            },
        }
    };
    let max_size = Size {
        width: node.style.max_width.map(length).unwrap_or(auto()),
        height: if let Some(mh) = node.style.max_height {
            length(mh)
        } else if let Some(p) = node.style.max_height_percent {
            percent(p / 100.0)
        } else {
            auto()
        },
    };
    let min_size = Size {
        width: if let Some(mw) = node.style.min_width {
            length(mw)
        } else if node.style.text_layout.max_lines == Some(1) && !node.style.no_wrap {
            // One-line text is cut to the room there is, so it can shrink past its longest word.
            length(0.0_f32)
        } else if node.style.flex_grow > 0.0
            && (node.style.clip
                || node.style.scroll_id.is_some()
                || node.style.scroll_x_id.is_some())
        {
            length(0.0_f32)
        } else {
            auto()
        },
        height: if let Some(mh) = node.style.min_height {
            length(mh)
        } else if node.style.clip || node.style.scroll_id.is_some() {
            length(0.0_f32)
        } else {
            auto()
        },
    };
    let align_items = node.style.align_items.map(|a| match a {
        Align::Start => AlignItems::FlexStart,
        Align::Center => AlignItems::Center,
        Align::End => AlignItems::FlexEnd,
        Align::Stretch => AlignItems::Stretch,
    });
    let align_self = node
        .style
        .align_self
        .or_else(|| {
            (node.style.no_implicit_stretch && implicit_col_stretch).then_some(Align::Start)
        })
        .map(|a| match a {
            Align::Start => AlignItems::FlexStart,
            Align::Center => AlignItems::Center,
            Align::End => AlignItems::FlexEnd,
            Align::Stretch => AlignItems::Stretch,
        });
    let justify_content = node.style.justify_content.map(|j| match j {
        Justify::Start => JustifyContent::FlexStart,
        Justify::Center => JustifyContent::Center,
        Justify::End => JustifyContent::FlexEnd,
        Justify::SpaceBetween => JustifyContent::SpaceBetween,
    });
    let flex_basis = if let Some(b) = node.style.flex_basis {
        length(b)
    } else if node.style.scroll_id.is_some()
        && node.style.flex_grow > 0.0
        && node.style.height.is_none()
        && !node.style.height_full
    {
        length(0.0_f32)
    } else {
        auto()
    };
    let is_grid =
        !node.style.grid_template_columns.is_empty() || !node.style.grid_template_rows.is_empty();
    Style {
        display: if is_grid {
            Display::Grid
        } else {
            Display::Flex
        },
        position: if node.style.position_absolute {
            Position::Absolute
        } else {
            Position::Relative
        },
        inset: taffy::Rect {
            top: node.style.inset[0].map(length).unwrap_or(auto()),
            right: node.style.inset[1].map(length).unwrap_or(auto()),
            bottom: node.style.inset[2].map(length).unwrap_or(auto()),
            left: node.style.inset[3].map(length).unwrap_or(auto()),
        },
        flex_direction: match node.style.direction {
            FlexDir::Row => FlexDirection::Row,
            FlexDir::Column => FlexDirection::Column,
        },
        flex_wrap: if node.style.flex_wrap {
            FlexWrap::Wrap
        } else {
            FlexWrap::NoWrap
        },
        align_items,
        align_self,
        justify_content,
        gap: Size {
            width: length(node.style.grid_column_gap.unwrap_or(node.style.gap)),
            height: length(node.style.grid_row_gap.unwrap_or(node.style.gap)),
        },
        grid_template_columns: node
            .style
            .grid_template_columns
            .iter()
            .copied()
            .map(to_taffy_track)
            .collect(),
        grid_template_rows: node
            .style
            .grid_template_rows
            .iter()
            .copied()
            .map(to_taffy_track)
            .collect(),
        grid_column: to_taffy_placement(node.style.grid_column),
        grid_row: to_taffy_placement(node.style.grid_row),
        padding: taffy::Rect {
            left: length(node.style.padding.left),
            right: length(node.style.padding.right),
            top: length(node.style.padding.top),
            bottom: length(node.style.padding.bottom),
        },
        margin: taffy::Rect {
            left: length(node.style.margin.left),
            right: length(node.style.margin.right),
            top: length(node.style.margin.top),
            bottom: length(node.style.margin.bottom),
        },
        size,
        min_size,
        max_size,
        flex_grow: node.style.flex_grow,
        flex_shrink: node
            .style
            .flex_shrink
            .unwrap_or(if non_shrinking { 0.0 } else { 1.0 }),
        flex_basis,
        overflow: taffy::Point {
            x: if node.style.scroll_x_id.is_some() {
                Overflow::Scroll
            } else if node.style.clip || node.style.scroll_id.is_some() {
                Overflow::Hidden
            } else {
                Overflow::Visible
            },
            y: if node.style.scroll_id.is_some() {
                Overflow::Scroll
            } else if node.style.clip || node.style.scroll_x_id.is_some() {
                Overflow::Hidden
            } else {
                Overflow::Visible
            },
        },
        ..Default::default()
    }
}

/// Returns whether `node` is a text leaf (the only kind Taffy measures with text).
pub(crate) fn is_text(node: &UiNode) -> bool {
    matches!(node.kind, NodeKind::Text { .. })
}

/// Available space for the root, used by both the retained and fresh layout paths.
pub(crate) fn root_available(viewport_width: f32, viewport_height: f32) -> Size<AvailableSpace> {
    Size {
        width: AvailableSpace::Definite(viewport_width),
        height: AvailableSpace::Definite(viewport_height),
    }
}
