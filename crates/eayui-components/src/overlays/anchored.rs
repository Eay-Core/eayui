//! Shared anchored floating-overlay positioning and outside-click dismissal
//! helper for popups, menus, selects, comboboxes, date pickers, and hover cards
//! (#195, #196, #199, #200).
//!
//! ## Outside-click dismissal rule (#196)
//!
//! Every popup built with [`AnchoredOverlay`] emits a full-window transparent
//! scrim with `blocks_pointer()` underneath the floating panel. Clicking
//! anywhere outside the panel consumes the click and dispatches `on_dismiss`
//! without activating controls underneath. When popups are nested, the
//! innermost popup carries a higher relative `effective_z`, so only the
//! innermost layer closes on outside click or `Escape`.

use eayui_core::{AccessRole, Accessible, Action, ActionId, NodeId, Rect, UiArena, div};

/// Minimum breathing room kept between a floating overlay panel and the window edge.
const VIEWPORT_MARGIN: f32 = 8.0;
/// Fallback scrim half-extent used on frame 1 before `tracked_rect` is recorded.
const FALLBACK_SCRIM_EXTENT: f32 = 4096.0;

/// Preferred side and alignment for a floating panel anchored to a trigger.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AnchorPlacement {
    /// Below the trigger, aligned to its left edge.
    BottomStart,
    /// Below the trigger, aligned to its right edge.
    BottomEnd,
    /// Below the trigger, horizontally centred.
    BottomCenter,
    /// Above the trigger, aligned to its left edge.
    TopStart,
    /// Above the trigger, aligned to its right edge.
    TopEnd,
    /// Above the trigger, horizontally centred.
    TopCenter,
    /// To the left of the trigger, vertically centred.
    LeftCenter,
    /// To the right of the trigger, vertically centred.
    RightCenter,
    /// Anchored directly at a window-space `(x, y)` point (e.g. `ContextMenu`).
    AtPoint(f32, f32),
}

/// Configuration for [`wrap_anchored_overlay`].
#[derive(Debug, Clone, Copy)]
pub struct AnchoredOverlay {
    /// Stable tracking key used with `DivBuilder::track_bounds` to read the
    /// trigger's window-space rectangle from the previous layout pass.
    pub anchor_key: u64,
    /// Preferred placement relative to the trigger (or window point).
    pub placement: AnchorPlacement,
    /// Estimated `(width, height)` of the floating panel used for flip/clamp math.
    pub est_panel_size: (f32, f32),
    /// Gap in logical pixels between the trigger edge and the panel edge.
    pub gap: f32,
    /// Fallback trigger height used on frame 1 before `tracked_rect` is populated.
    pub fallback_trigger_h: f32,
    /// Base `z_index` for the dismiss scrim; the panel sits at `z_index + 1`.
    pub z_index: i32,
    /// Optional action dispatched when clicking outside the panel.
    pub on_dismiss: Option<ActionId>,
}

/// Computes wrapper-local `(left, top)` offsets for a floating panel so that it
/// opens on the preferred side, flips when it would overflow the viewport, and
/// shifts horizontally/vertically to stay inside `(vw, vh)`.
#[must_use]
pub fn compute_anchored_offset(
    trigger: Option<Rect>,
    viewport: (f32, f32),
    placement: AnchorPlacement,
    est_panel: (f32, f32),
    gap: f32,
    fallback_trigger_h: f32,
) -> (f32, f32) {
    let (vw, vh) = viewport;
    let (pw, ph) = (est_panel.0.max(1.0), est_panel.1.max(1.0));
    let has_vp = vw > VIEWPORT_MARGIN * 2.0 && vh > VIEWPORT_MARGIN * 2.0;

    let clamp_x = |x: f32| {
        if has_vp {
            x.clamp(
                VIEWPORT_MARGIN,
                (vw - VIEWPORT_MARGIN - pw).max(VIEWPORT_MARGIN),
            )
        } else {
            x
        }
    };
    let clamp_y = |y: f32| {
        if has_vp {
            y.clamp(
                VIEWPORT_MARGIN,
                (vh - VIEWPORT_MARGIN - ph).max(VIEWPORT_MARGIN),
            )
        } else {
            y
        }
    };

    if let AnchorPlacement::AtPoint(px, py) = placement {
        let wx = clamp_x(px);
        let wy = clamp_y(py);
        return match trigger {
            Some(tr) => (wx - tr.x, wy - tr.y),
            None => (wx, wy),
        };
    }

    let Some(tr) = trigger else {
        return match placement {
            AnchorPlacement::BottomStart | AnchorPlacement::BottomCenter => {
                (0.0, fallback_trigger_h + gap)
            }
            AnchorPlacement::BottomEnd => (0.0, fallback_trigger_h + gap),
            AnchorPlacement::TopStart | AnchorPlacement::TopEnd | AnchorPlacement::TopCenter => {
                (0.0, -(ph + gap))
            }
            AnchorPlacement::LeftCenter => (-(pw + gap), 0.0),
            AnchorPlacement::RightCenter => (pw.min(200.0) + gap, 0.0),
            AnchorPlacement::AtPoint(x, y) => (x, y),
        };
    };

    let (wx, wy) = match placement {
        AnchorPlacement::BottomStart
        | AnchorPlacement::BottomEnd
        | AnchorPlacement::BottomCenter => {
            let below_y = tr.y + tr.height + gap;
            let above_y = tr.y - gap - ph;
            let room_below = if has_vp {
                vh - VIEWPORT_MARGIN - below_y
            } else {
                ph
            };
            let room_above = tr.y - gap - VIEWPORT_MARGIN;
            let wy = if has_vp && room_below < ph && room_above > room_below {
                clamp_y(above_y)
            } else {
                clamp_y(below_y)
            };
            let raw_x = match placement {
                AnchorPlacement::BottomEnd => tr.x + tr.width - pw,
                AnchorPlacement::BottomCenter => tr.x + (tr.width - pw) * 0.5,
                _ => tr.x,
            };
            (clamp_x(raw_x), wy)
        }
        AnchorPlacement::TopStart | AnchorPlacement::TopEnd | AnchorPlacement::TopCenter => {
            let above_y = tr.y - gap - ph;
            let below_y = tr.y + tr.height + gap;
            let room_above = tr.y - gap - VIEWPORT_MARGIN;
            let room_below = if has_vp {
                vh - VIEWPORT_MARGIN - below_y
            } else {
                ph
            };
            let wy = if has_vp && room_above < ph && room_below > room_above {
                clamp_y(below_y)
            } else {
                clamp_y(above_y)
            };
            let raw_x = match placement {
                AnchorPlacement::TopEnd => tr.x + tr.width - pw,
                AnchorPlacement::TopCenter => tr.x + (tr.width - pw) * 0.5,
                _ => tr.x,
            };
            (clamp_x(raw_x), wy)
        }
        AnchorPlacement::LeftCenter => {
            let left_x = tr.x - gap - pw;
            let right_x = tr.x + tr.width + gap;
            let room_left = tr.x - gap - VIEWPORT_MARGIN;
            let room_right = if has_vp {
                vw - VIEWPORT_MARGIN - right_x
            } else {
                pw
            };
            let wx = if has_vp && room_left < pw && room_right > room_left {
                clamp_x(right_x)
            } else {
                clamp_x(left_x)
            };
            let wy = clamp_y(tr.y + (tr.height - ph) * 0.5);
            (wx, wy)
        }
        AnchorPlacement::RightCenter => {
            let right_x = tr.x + tr.width + gap;
            let left_x = tr.x - gap - pw;
            let room_right = if has_vp {
                vw - VIEWPORT_MARGIN - right_x
            } else {
                pw
            };
            let room_left = tr.x - gap - VIEWPORT_MARGIN;
            let wx = if has_vp && room_right < pw && room_left > room_right {
                clamp_x(left_x)
            } else {
                clamp_x(right_x)
            };
            let wy = clamp_y(tr.y + (tr.height - ph) * 0.5);
            (wx, wy)
        }
        AnchorPlacement::AtPoint(px, py) => (clamp_x(px), clamp_y(py)),
    };

    (wx - tr.x, wy - tr.y)
}

/// Builds a full-window transparent dismiss scrim positioned relative to `trigger`
/// (escaping any ancestor clip) so clicking anywhere outside an open popup
/// dispatches `dismiss`.
pub fn build_window_dismiss_scrim(
    arena: &mut UiArena,
    trigger: Option<Rect>,
    z_index: i32,
    dismiss: ActionId,
) -> NodeId {
    let (left, top, w, h) = if let Some(tr) = trigger
        && arena.viewport_width > 0.0
        && arena.viewport_height > 0.0
    {
        (-tr.x, -tr.y, arena.viewport_width, arena.viewport_height)
    } else {
        (
            -FALLBACK_SCRIM_EXTENT,
            -FALLBACK_SCRIM_EXTENT,
            FALLBACK_SCRIM_EXTENT * 2.0,
            FALLBACK_SCRIM_EXTENT * 2.0,
        )
    };
    div()
        .absolute()
        .escape_clip()
        .inset(Some(top), None, None, Some(left))
        .w(w)
        .h(h)
        .z_index(z_index)
        .blocks_pointer()
        .tab_stop(false)
        .accessible(Accessible::new(AccessRole::Button, "Dismiss overlay"))
        .on_click(Action::from_id(dismiss))
        .on_context_menu(Action::from_id(dismiss))
        .build(arena)
}

/// Wraps `trigger` with an optional out-of-flow floating `panel` positioned via
/// [`compute_anchored_offset`] and an optional full-window dismiss scrim.
///
/// Opening or closing the overlay never changes the trigger's or siblings'
/// layout bounds, and `.escape_clip()` keeps the floating panel visible even
/// when the trigger lives inside a clipped scroll view, card, or table cell.
pub fn wrap_anchored_overlay(
    arena: &mut UiArena,
    trigger: NodeId,
    panel: Option<NodeId>,
    cfg: AnchoredOverlay,
) -> NodeId {
    let mut kids = Vec::with_capacity(if panel.is_some() { 3 } else { 1 });
    kids.push(trigger);
    if let Some(panel_node) = panel {
        let tr = arena
            .pointer
            .tracked_rects
            .get(&cfg.anchor_key)
            .map(|(r, _)| *r);
        if let Some(dismiss) = cfg.on_dismiss {
            kids.push(build_window_dismiss_scrim(arena, tr, cfg.z_index, dismiss));
        }
        let (left, top) = compute_anchored_offset(
            tr,
            (arena.viewport_width, arena.viewport_height),
            cfg.placement,
            cfg.est_panel_size,
            cfg.gap,
            cfg.fallback_trigger_h,
        );
        let floating = div()
            .absolute()
            .escape_clip()
            .inset(Some(top), None, None, Some(left))
            .z_index(cfg.z_index + 1)
            .child(panel_node)
            .build(arena);
        kids.push(floating);
    }
    div()
        .col()
        .track_bounds(cfg.anchor_key)
        .children(kids)
        .build(arena)
}

/// Deterministic anchor key helper for components that do not carry a custom key.
#[inline]
pub(crate) fn overlay_anchor_key(salt: u64, id: u64) -> u64 {
    salt ^ id.wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

#[cfg(test)]
#[path = "anchored_tests.rs"]
mod tests;
