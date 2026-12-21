//! Resizable split-panel group with live pointer drag, optional 6-dot GPU SDF
//! grip handle, nested composition, vertical orientation, and RTL mirroring.

use eayui_core::{AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, UiArena, div};

use crate::BORDER_W;

/// Split orientation for [`Resizable`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ResizableDirection {
    /// Side-by-side left/right panels (or right/left when `rtl(true)`).
    #[default]
    Horizontal,
    /// Stacked top/bottom panels.
    Vertical,
}

/// Computes `(first_size, second_size)` in logical pixels for a split container.
#[must_use]
pub fn compute_split_sizes(total: f32, ratio: f32, handle_size: f32) -> (f32, f32) {
    let usable = (total - handle_size).max(0.0);
    let r = ratio.clamp(0.15, 0.85);
    let first = usable * r;
    (first, (usable - first).max(0.0))
}

/// Default divider handle track thickness in logical pixels when `with_handle` is `false`.
pub const RESIZABLE_HANDLE_THIN: f32 = 8.0;

/// Divider handle track thickness in logical pixels when `with_handle` is `true`.
pub const RESIZABLE_HANDLE_GRIP: f32 = 14.0;

/// Two-pane resizable panel group supporting live pointer dragging, nested
/// splits, optional raised 6-dot grip handles, vertical orientation, and RTL.
#[derive(Debug, Clone, Copy)]
pub struct Resizable {
    direction: ResizableDirection,
    width: f32,
    height: f32,
    ratio: f32,
    first: NodeId,
    second: NodeId,
    with_handle: bool,
    rtl: bool,
    bordered: bool,
    padded: bool,
    radius: Option<f32>,
    active_drag: bool,
    on_drag: Option<ActionId>,
    on_step_split: Option<ActionId>,
}

impl Resizable {
    /// Creates a new horizontal [`Resizable`] panel group.
    #[must_use]
    pub fn new(width: f32, height: f32, ratio: f32, first: NodeId, second: NodeId) -> Self {
        Self {
            direction: ResizableDirection::Horizontal,
            width: width.max(80.0),
            height: height.max(60.0),
            ratio,
            first,
            second,
            with_handle: false,
            rtl: false,
            bordered: true,
            padded: true,
            radius: None,
            active_drag: false,
            on_drag: None,
            on_step_split: None,
        }
    }

    /// Sets horizontal or vertical split direction.
    #[must_use]
    pub fn direction(mut self, direction: ResizableDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Alias for [`Self::direction`] matching `react-resizable-panels` v4 `orientation`.
    #[must_use]
    pub fn orientation(self, orientation: ResizableDirection) -> Self {
        self.direction(orientation)
    }

    /// Displays a visible raised pill with a pure-GPU 6-dot grip pattern on the divider.
    #[must_use]
    pub fn with_handle(mut self, with_handle: bool) -> Self {
        self.with_handle = with_handle;
        self
    }

    /// Mirrors panel order for right-to-left (`dir="rtl"`) horizontal layouts.
    #[must_use]
    pub fn rtl(mut self, rtl: bool) -> Self {
        self.rtl = rtl;
        self
    }

    /// Toggles the 1px outer border and rounded frame (set `false` on nested inner groups).
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Toggles inner padding on both panes (set `false` when nesting another [`Resizable`]).
    #[must_use]
    pub fn padded(mut self, padded: bool) -> Self {
        self.padded = padded;
        self
    }

    /// Overrides the outer corner radius in logical pixels.
    #[must_use]
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// Highlights the divider hairline and grip pill while actively dragging.
    #[must_use]
    pub fn active_drag(mut self, active: bool) -> Self {
        self.active_drag = active;
        self
    }

    /// Enables live pointer drag-to-resize across the panel group container.
    ///
    /// Receives normalized `(ratio_x, ratio_y)` in `0.0..=1.0` via `EayApp::on_drag`.
    #[must_use]
    pub fn on_drag(mut self, action: impl Into<Action>) -> Self {
        self.on_drag = Some(action.into().id());
        self
    }

    /// Attaches a fallback click action on the divider handle to cycle split ratios.
    #[must_use]
    pub fn on_step_split(mut self, action: impl Into<Action>) -> Self {
        self.on_step_split = Some(action.into().id());
        self
    }

    /// Returns the divider track thickness in logical pixels for this configuration.
    #[must_use]
    pub fn handle_thickness(&self) -> f32 {
        if self.with_handle {
            RESIZABLE_HANDLE_GRIP
        } else {
            RESIZABLE_HANDLE_THIN
        }
    }

    /// Emits the resizable panel group into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let handle_thickness = self.handle_thickness();
        let clamped_ratio = self.ratio.clamp(0.15, 0.85);
        // Use direct ratio during live drag so tracking stays 1:1 with pointer;
        // smoothly interpolate when stepping via discrete click action.
        let eff_ratio = if self.on_drag.is_some() {
            clamped_ratio
        } else if let Some(act) = self.on_step_split {
            arena.animate_value(0x525A_0000_0000_0000 | act, clamped_ratio)
        } else {
            clamped_ratio
        };

        let handle_node = self.build_handle(arena, theme, handle_thickness);

        let mut root = match self.direction {
            ResizableDirection::Horizontal => {
                let (w1, w2) = compute_split_sizes(self.width, eff_ratio, handle_thickness);
                let p1 = self.build_pane(arena, theme, w1, self.height, self.first);
                let p2 = self.build_pane(arena, theme, w2, self.height, self.second);
                let ordered = if self.rtl {
                    [p2, handle_node, p1]
                } else {
                    [p1, handle_node, p2]
                };
                div()
                    .row()
                    .w(self.width)
                    .h(self.height)
                    .clip()
                    .children(ordered)
            }
            ResizableDirection::Vertical => {
                let (h1, h2) = compute_split_sizes(self.height, eff_ratio, handle_thickness);
                let p1 = self.build_pane(arena, theme, self.width, h1, self.first);
                let p2 = self.build_pane(arena, theme, self.width, h2, self.second);
                div()
                    .col()
                    .w(self.width)
                    .h(self.height)
                    .clip()
                    .children([p1, handle_node, p2])
            }
        };

        if self.bordered {
            root = root
                .bg(c.surface)
                .border(BORDER_W, c.border)
                .rounded(self.radius.unwrap_or(theme.radius.lg));
        }
        if let Some(drag_act) = self.on_drag {
            let label = match self.direction {
                ResizableDirection::Horizontal => "Resize horizontal panels",
                ResizableDirection::Vertical => "Resize vertical panels",
            };
            root = root
                .accessible(Accessible::new(AccessRole::Slider, label).numeric_range(
                    f64::from(eff_ratio),
                    0.15,
                    0.85,
                ))
                .on_drag(Action::from_id(drag_act));
        }
        root.build(arena)
    }

    fn build_pane(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        w: f32,
        h: f32,
        child: NodeId,
    ) -> NodeId {
        let mut pane = div().col().w(w).h(h).items_center().justify_center().clip();
        if self.padded {
            pane = pane.p(theme.space.md);
        }
        pane.child(child).build(arena)
    }

    fn build_handle(&self, arena: &mut UiArena, theme: &EayTheme, thickness: f32) -> NodeId {
        let c = &theme.colors;
        let is_horiz = self.direction == ResizableDirection::Horizontal;

        let line_color = if self.active_drag { c.accent } else { c.border };
        let line_size = if self.active_drag { 2.0 } else { 1.0 };
        let hairline = if is_horiz {
            div()
                .absolute()
                .inset(
                    Some(0.0),
                    None,
                    Some(0.0),
                    Some((thickness - line_size) * 0.5),
                )
                .w(line_size)
                .bg(line_color)
                .build(arena)
        } else {
            div()
                .absolute()
                .inset(
                    Some((thickness - line_size) * 0.5),
                    Some(0.0),
                    None,
                    Some(0.0),
                )
                .h(line_size)
                .bg(line_color)
                .build(arena)
        };

        let mut children = vec![hairline];
        if self.with_handle {
            children.push(build_grip_pill(arena, theme, is_horiz, self.active_drag));
        }

        let mut handle = div()
            .items_center()
            .justify_center()
            .hover_bg(c.hover.with_alpha(0.55))
            .children(children);

        if self.active_drag {
            handle = handle.bg(c.accent.with_alpha(0.10));
        }

        handle = if is_horiz {
            handle.col().w(thickness).h(self.height)
        } else {
            handle.row().w(self.width).h(thickness)
        };

        if self.on_drag.is_none()
            && let Some(step_act) = self.on_step_split
        {
            let label = if is_horiz {
                "Resize horizontal panels"
            } else {
                "Resize vertical panels"
            };
            handle = handle
                .accessible(Accessible::new(AccessRole::Slider, label).numeric_range(
                    f64::from(self.ratio.clamp(0.15, 0.85)),
                    0.15,
                    0.85,
                ))
                .on_click(Action::from_id(step_act));
        }

        handle.build(arena)
    }
}

/// Builds a pure-GPU SDF 6-dot grip pill (`2x3` for horizontal split, `3x2` for vertical split).
fn build_grip_pill(
    arena: &mut UiArena,
    theme: &EayTheme,
    horizontal_split: bool,
    active_drag: bool,
) -> NodeId {
    let c = &theme.colors;
    let dot_color = if active_drag { c.accent } else { c.text_muted };
    let border_color = if active_drag {
        c.accent
    } else {
        c.border_strong
    };
    let dot = |arena: &mut UiArena| div().w(2.0).h(2.0).bg(dot_color).rounded(1.0).build(arena);

    let (rows, cols, pill_w, pill_h) = if horizontal_split {
        (3usize, 2usize, 12.0, 22.0)
    } else {
        (2usize, 3usize, 22.0, 12.0)
    };

    let mut grid_rows = Vec::with_capacity(rows);
    for _ in 0..rows {
        let mut dots = Vec::with_capacity(cols);
        for _ in 0..cols {
            dots.push(dot(arena));
        }
        grid_rows.push(div().row().gap(2.0).children(dots).build(arena));
    }

    div()
        .col()
        .w(pill_w)
        .h(pill_h)
        .items_center()
        .justify_center()
        .gap(2.0)
        .bg(c.elevated)
        .border(BORDER_W, border_color)
        .rounded(4.0)
        .children(grid_rows)
        .build(arena)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute_split_sizes_should_clamp_and_preserve_total() {
        let (a, b) = compute_split_sizes(206.0, 0.5, 6.0);
        assert!((a - 100.0).abs() < 1e-3);
        assert!((b - 100.0).abs() < 1e-3);

        let (lo, hi) = compute_split_sizes(408.0, 0.02, 8.0);
        assert!((lo - 60.0).abs() < 1e-3);
        assert!((hi - 340.0).abs() < 1e-3);
    }
}
