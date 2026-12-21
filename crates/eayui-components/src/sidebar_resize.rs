//! Drag-to-resize state and edge handle helpers for [`crate::Sidebar`] and custom sidebar layouts.

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, CursorStyle, EayTheme, NodeId, UiArena, div,
};

/// Default minimum expanded width in logical pixels when a [`crate::Sidebar`] is resizable.
pub const SIDEBAR_MIN_WIDTH: f32 = 180.0;
/// Default maximum expanded width in logical pixels when a [`crate::Sidebar`] is resizable.
pub const SIDEBAR_MAX_WIDTH: f32 = 420.0;

/// Edge of the viewport or container that a [`crate::Sidebar`] anchors to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SidebarSide {
    /// Anchored to the left edge; drag-resize handle sits on the trailing (right) edge.
    #[default]
    Left,
    /// Anchored to the right edge; drag-resize handle sits on the leading (left) edge.
    Right,
}

/// Resolved drag-to-resize state for a single sidebar frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SidebarResizeState {
    /// Current target expanded width in logical pixels (live while dragging, persisted afterwards).
    pub width: f32,
    /// `true` while the pointer is actively dragging the resize handle.
    pub dragging: bool,
    /// [`ActionId`] attached to the drag handle node.
    pub action: ActionId,
}

/// Resolves persisted and live pointer-dragged width for a resizable sidebar.
///
/// Tracks `preferred` changes (for example preset buttons or Reset) and resets the stored
/// width whenever `preferred` changes externally, while preserving user-dragged widths
/// across frames with zero boilerplate.
pub fn resolve_sidebar_resize(
    arena: &mut UiArena,
    key: u64,
    preferred: f32,
    min_w: f32,
    max_w: f32,
    side: SidebarSide,
    custom_action: Option<ActionId>,
) -> SidebarResizeState {
    let lo = min_w.max(100.0);
    let hi = max_w.max(lo);
    let pref = preferred.clamp(lo, hi);

    let width_key = key ^ 0x51DB_512E_0000_0001;
    let live_key = key ^ 0x51DB_11FE_0000_0002;
    let pref_key = key ^ 0x51DB_9E01_0000_0003;
    let act = custom_action.unwrap_or(0x51DB_D4A6_0000_0000 ^ (key & 0xFFFF_FFFF));

    let prev_pref = arena.auto_f32(pref_key, pref);
    if (prev_pref - pref).abs() > 0.5 {
        arena.set_auto_f32(pref_key, pref);
        arena.set_auto_f32(width_key, pref);
        let _ = arena.take_auto_f32(live_key);
    }

    let committed = arena.auto_f32(width_key, pref).clamp(lo, hi);
    if let Some(drag) = arena.drag.filter(|d| d.source == act) {
        let (dx, _) = drag.delta();
        let delta = match side {
            SidebarSide::Left => dx,
            SidebarSide::Right => -dx,
        };
        let live = (committed + delta).clamp(lo, hi);
        arena.set_auto_f32(live_key, live);
        return SidebarResizeState {
            width: live,
            dragging: true,
            action: act,
        };
    }

    if let Some(live) = arena.take_auto_f32(live_key) {
        let clamped = live.clamp(lo, hi);
        arena.set_auto_f32(width_key, clamped);
        return SidebarResizeState {
            width: clamped,
            dragging: false,
            action: act,
        };
    }

    SidebarResizeState {
        width: committed,
        dragging: false,
        action: act,
    }
}

/// Builds a tactile overlay drag-to-resize grip strip along the active sidebar edge.
pub fn build_sidebar_resize_handle(
    arena: &mut UiArena,
    theme: &EayTheme,
    side: SidebarSide,
    action: impl Into<Action>,
    dragging: bool,
) -> NodeId {
    let action = action.into().id();
    let c = &theme.colors;
    let bar = if dragging {
        div().w(2.0).h_full().bg(c.accent).build(arena)
    } else {
        div()
            .w(2.0)
            .h(32.0)
            .rounded(1.0)
            .bg(c.border_strong.with_alpha(0.55))
            .build(arena)
    };

    let (left, right) = match side {
        SidebarSide::Left => (None, Some(0.0)),
        SidebarSide::Right => (Some(0.0), None),
    };

    let mut strip = div()
        .absolute()
        .inset(Some(0.0), right, Some(0.0), left)
        .z_index(12)
        .row()
        .w(8.0)
        .h_full()
        .items_center()
        .justify_center()
        .hover_bg(c.accent.with_alpha(0.16))
        .cursor(CursorStyle::ColResize)
        .accessible(Accessible::new(AccessRole::Slider, "Resize sidebar"))
        .on_drag(Action::from_id(action))
        .child(bar);

    if dragging {
        strip = strip.bg(c.accent.with_alpha(0.18));
    }

    strip.build(arena)
}

/// Builds an inline (flex sibling) vertical drag-to-resize divider between a sidebar and main pane.
pub fn build_sidebar_resize_divider(
    arena: &mut UiArena,
    theme: &EayTheme,
    action: impl Into<Action>,
    dragging: bool,
) -> NodeId {
    let action = action.into().id();
    let c = &theme.colors;
    let line_w = if dragging { 2.0 } else { 1.0 };
    let line_color = if dragging { c.accent } else { c.border };
    let line = div().w(line_w).h_full().bg(line_color).build(arena);

    let mut grip = div()
        .row()
        .w(7.0)
        .min_w(7.0)
        .max_w(7.0)
        .shrink_0()
        .h_full()
        .items_center()
        .justify_center()
        .hover_bg(c.accent.with_alpha(0.14))
        .cursor(CursorStyle::ColResize)
        .accessible(Accessible::new(AccessRole::Slider, "Resize sidebar"))
        .on_drag(Action::from_id(action))
        .child(line);

    if dragging {
        grip = grip.bg(c.accent.with_alpha(0.16));
    }

    grip.build(arena)
}
