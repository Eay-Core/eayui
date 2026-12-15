//! Flutter-style drag and drop: [`Draggable`] sources, [`DragTarget`] drop areas,
//! and list helpers ([`drop_position`], [`move_item`], [`drop_indicator`]).
//!
//! The engine tracks a live [`DragSession`] in [`eayui_core::UiArena::drag`] and
//! calls [`eayui_core::EayApp::on_drop`] on release, so apps only react to drops:
//!
//! ```ignore
//! fn on_drop(&mut self, drop: DragSession) {
//!     if let (true, Some(target)) = (drop.is_dragging(), drop.target) {
//!         self.board.move_card(drop.source, target);
//!     }
//! }
//! ```

mod draggable;
mod target;
#[cfg(test)]
mod tests;

pub use draggable::Draggable;
pub use target::DragTarget;

use eayui_core::{DragSession, EayTheme, NodeId, Rgba, UiArena, div};

/// Z-index of the floating drag feedback (above popovers and modals).
pub const DRAG_FEEDBACK_Z_INDEX: i32 = 400;

/// How the floating copy that follows the pointer looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DragFeedback {
    /// Lifted card: large shadow and slight scale-up.
    #[default]
    Lift,
    /// Lifted and tilted a few degrees, like picking up a card.
    Tilt,
    /// Translucent copy without elevation.
    Ghost,
    /// Exact copy, no extra styling.
    Plain,
}

/// What stays in the original slot while dragging.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DragPlaceholder {
    /// Dimmed copy of the child.
    #[default]
    Ghost,
    /// Empty slot with a dashed accent outline.
    Outline,
    /// Invisible slot that keeps its size.
    Hidden,
    /// Child stays fully visible.
    Keep,
}

/// Axis lock for [`Draggable`] feedback and list helpers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DragAxis {
    /// Free movement.
    #[default]
    Free,
    /// Horizontal only.
    Horizontal,
    /// Vertical only.
    Vertical,
}

/// Visual treatment of a [`DragTarget`] during a drag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DropZoneVariant {
    /// Dashed outline that turns solid accent on hover.
    #[default]
    Outline,
    /// Tinted fill that deepens on hover.
    Fill,
    /// Accent ring and glow on hover only.
    Glow,
    /// No decoration; the builder closure reacts to [`DropState`].
    Bare,
}

/// State a [`DragTarget`] builder receives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DropState {
    /// No drag in progress.
    #[default]
    Idle,
    /// A drag this target accepts is in progress elsewhere.
    Armed,
    /// An accepted drag hovers this target.
    Hover,
    /// A drag this target rejects hovers it.
    Reject,
}

/// Where a drop lands relative to the hovered item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropPosition {
    /// Before the hovered item (top or left half).
    Before,
    /// After the hovered item (bottom or right half).
    After,
}

/// Visual overrides shared by [`Draggable`] and [`DragTarget`].
#[derive(Debug, Clone, Copy, Default)]
pub struct DragDropStyle {
    /// Accent for outlines, rings and fills.
    pub accent: Option<Rgba>,
    /// Corner radius of placeholders and zones.
    pub radius: Option<f32>,
}

/// Resolved tokens for [`DragDropStyle`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedDragDropStyle {
    /// Accent colour.
    pub accent: Rgba,
    /// Danger colour for rejecting zones.
    pub danger: Rgba,
    /// Idle zone border.
    pub border: Rgba,
    /// Corner radius.
    pub radius: f32,
}

/// Resolves theme tokens for drag-and-drop visuals.
#[must_use]
pub fn resolve_drag_drop_style(theme: &EayTheme, style: DragDropStyle) -> ResolvedDragDropStyle {
    ResolvedDragDropStyle {
        accent: style.accent.unwrap_or(theme.colors.accent),
        danger: theme.colors.danger,
        border: theme.colors.border,
        radius: style.radius.unwrap_or(theme.radius.md),
    }
}

/// Before/after half of the hovered target, for insertion indicators.
#[must_use]
pub fn drop_position(drop: &DragSession, axis: DragAxis) -> Option<DropPosition> {
    let (rx, ry) = drop.target_ratio()?;
    let r = if axis == DragAxis::Horizontal { rx } else { ry };
    Some(if r < 0.5 {
        DropPosition::Before
    } else {
        DropPosition::After
    })
}

/// Moves `items[from]` so it lands before/after `items[to]`; returns the new index.
pub fn move_item<T>(items: &mut Vec<T>, from: usize, to: usize, pos: DropPosition) -> usize {
    if from >= items.len() || to >= items.len() {
        return from;
    }
    let mut dest = if pos == DropPosition::After {
        to + 1
    } else {
        to
    };
    let item = items.remove(from);
    if from < dest {
        dest -= 1;
    }
    items.insert(dest, item);
    dest
}

/// Thin accent bar marking where a dragged list item will land.
pub fn drop_indicator(arena: &mut UiArena, theme: &EayTheme, axis: DragAxis) -> NodeId {
    let bar = div().bg(theme.colors.accent).rounded(2.0);
    let bar = if axis == DragAxis::Horizontal {
        bar.w(3.0).h_full()
    } else {
        bar.h(3.0).w_full()
    };
    bar.build(arena)
}
