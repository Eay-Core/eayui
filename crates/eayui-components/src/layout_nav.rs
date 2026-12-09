//! Layout and navigation components: [`AspectRatio`], [`Collapsible`], [`Pagination`],
//! [`Resizable`], [`ScrollArea`], and [`Sidebar`].

use std::borrow::Cow;

use eayui_core::{ActionId, EayTheme, NodeId, Rgba, ScrollId, UiArena, div, text_semibold};

use crate::{BORDER_W, Button, ButtonVariant, ControlSize};

pub use crate::sidebar::{
    ResolvedSidebarStyle, SIDEBAR_COLLAPSED_WIDTH, SIDEBAR_WIDTH, Sidebar, SidebarGroup,
    SidebarItem, SidebarStyle, SidebarSubItem, resolve_sidebar_style,
};

// ---------------------------------------------------------------------------
// AspectRatio
// ---------------------------------------------------------------------------

/// Computes container height from `width` and `ratio` (`width / height`).
#[must_use]
pub fn compute_aspect_height(width: f32, ratio: f32) -> f32 {
    if !width.is_finite() || !ratio.is_finite() || ratio <= 0.0 {
        return width.max(1.0);
    }
    (width / ratio).max(1.0)
}

/// Container enforcing a fixed `width / ratio` aspect ratio (e.g. `16.0 / 9.0`).
#[derive(Debug, Clone, Copy)]
pub struct AspectRatio {
    width: f32,
    ratio: f32,
    child: NodeId,
    radius: Option<f32>,
    bg: Option<Rgba>,
    show_border: bool,
}

impl AspectRatio {
    /// Creates a new [`AspectRatio`] box wrapping `child`.
    #[must_use]
    pub fn new(width: f32, ratio: f32, child: NodeId) -> Self {
        Self {
            width: width.max(16.0),
            ratio,
            child,
            radius: None,
            bg: None,
            show_border: true,
        }
    }

    /// Overrides the corner radius in logical pixels.
    #[must_use]
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// Overrides the background surface colour.
    #[must_use]
    pub fn bg(mut self, bg: Rgba) -> Self {
        self.bg = Some(bg);
        self
    }

    /// Toggles the 1px outer border (defaults to `true`).
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.show_border = bordered;
        self
    }

    /// Emits the aspect-ratio container into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let h = compute_aspect_height(self.width, self.ratio);
        let mut frame = div()
            .col()
            .w(self.width)
            .h(h)
            .items_center()
            .justify_center()
            .bg(self.bg.unwrap_or(theme.colors.elevated))
            .rounded(self.radius.unwrap_or(theme.radius.md))
            .clip()
            .child(self.child);
        if self.show_border {
            frame = frame.border(BORDER_W, theme.colors.border);
        }
        frame.build(arena)
    }
}

// ---------------------------------------------------------------------------
// Collapsible
// ---------------------------------------------------------------------------

/// Single expandable/collapsible disclosure panel with trigger header and body slot.
#[derive(Debug, Clone)]
pub struct Collapsible<'a> {
    title: Cow<'a, str>,
    open: bool,
    on_toggle: ActionId,
    body: Option<NodeId>,
}

impl<'a> Collapsible<'a> {
    /// Creates a new [`Collapsible`].
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, open: bool, on_toggle: ActionId) -> Self {
        Self {
            title: title.into(),
            open,
            on_toggle,
            body: None,
        }
    }

    /// Sets the body node shown when `open == true`.
    #[must_use]
    pub fn body(mut self, body: NodeId) -> Self {
        self.body = Some(body);
        self
    }

    /// Emits the collapsible container into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let toggle_btn = Button::new(if self.open { "Hide" } else { "Show" })
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .on_click(self.on_toggle)
            .build(arena, theme);
        let hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                text_semibold(arena, self.title, c.text, theme.type_scale.small),
                toggle_btn,
            ])
            .build(arena);

        let mut children = vec![hdr];
        if let Some(body_id) = self.body
            && let Some(animated_body) =
                arena.collapsible_box(0xC011_0000_0000_0000 ^ self.on_toggle, self.open, |_| {
                    body_id
                })
        {
            children.push(animated_body);
        }
        div()
            .col()
            .w_full()
            .gap(theme.space.sm)
            .children(children)
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// Pagination
// ---------------------------------------------------------------------------

/// Computes a clamped visible window of 1-based page numbers around `current`.
#[must_use]
pub fn pagination_window(current: usize, total: usize, max_visible: usize) -> Vec<usize> {
    if total == 0 {
        return Vec::new();
    }
    let cap = max_visible.max(1).min(total);
    let cur = current.clamp(1, total);
    let half = cap / 2;
    let start = cur.saturating_sub(half).max(1).min(total - cap + 1);
    (start..start + cap).collect()
}

/// Page navigation strip with Previous, numbered page buttons, and Next.
#[derive(Debug, Clone, Copy)]
pub struct Pagination {
    current: usize,
    total: usize,
    on_prev: ActionId,
    on_next: ActionId,
    on_page_base: ActionId,
}

impl Pagination {
    /// Creates a new [`Pagination`] bar (`current` and `total` are 1-based).
    #[must_use]
    pub fn new(
        current: usize,
        total: usize,
        on_prev: ActionId,
        on_next: ActionId,
        on_page_base: ActionId,
    ) -> Self {
        Self {
            current: current.max(1),
            total: total.max(1),
            on_prev,
            on_next,
            on_page_base,
        }
    }

    /// Emits the pagination bar into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let cur = self.current.clamp(1, self.total);
        let prev = Button::new("<- Previous")
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .disabled(cur <= 1)
            .on_click(self.on_prev)
            .build(arena, theme);

        let mut items = vec![prev];
        for page in pagination_window(cur, self.total, 5) {
            let btn = Button::new(page.to_string())
                .variant(if page == cur {
                    ButtonVariant::Secondary
                } else {
                    ButtonVariant::Ghost
                })
                .size(ControlSize::Sm)
                .on_click(self.on_page_base + (page - 1) as u64)
                .build(arena, theme);
            items.push(btn);
        }

        let next = Button::new("Next ->")
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .disabled(cur >= self.total)
            .on_click(self.on_next)
            .build(arena, theme);
        items.push(next);

        div()
            .row()
            .items_center()
            .gap(theme.space.xs)
            .children(items)
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// Resizable
// ---------------------------------------------------------------------------

/// Split orientation for [`Resizable`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ResizableDirection {
    /// Side-by-side left/right panels.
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

/// Two-pane split container with a clickable/steppable divider handle.
#[derive(Debug, Clone, Copy)]
pub struct Resizable {
    direction: ResizableDirection,
    width: f32,
    height: f32,
    ratio: f32,
    first: NodeId,
    second: NodeId,
    on_step_split: Option<ActionId>,
}

impl Resizable {
    /// Creates a new horizontal [`Resizable`] split container.
    #[must_use]
    pub fn new(width: f32, height: f32, ratio: f32, first: NodeId, second: NodeId) -> Self {
        Self {
            direction: ResizableDirection::Horizontal,
            width: width.max(120.0),
            height: height.max(80.0),
            ratio,
            first,
            second,
            on_step_split: None,
        }
    }

    /// Sets horizontal or vertical split direction.
    #[must_use]
    pub fn direction(mut self, direction: ResizableDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Attaches an action when clicking the divider handle to cycle split ratios.
    #[must_use]
    pub fn on_step_split(mut self, action: ActionId) -> Self {
        self.on_step_split = Some(action);
        self
    }

    /// Emits the resizable split container into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let handle_thickness = 6.0;
        let anim_ratio = if let Some(act) = self.on_step_split {
            arena.animate_value(0x525A_0000_0000_0000 | act, self.ratio.clamp(0.15, 0.85))
        } else {
            self.ratio.clamp(0.15, 0.85)
        };

        let mut handle = div()
            .bg(c.border)
            .hover_bg(c.border_strong)
            .items_center()
            .justify_center();
        if let Some(act) = self.on_step_split {
            handle = handle.on_click(act);
        }

        match self.direction {
            ResizableDirection::Horizontal => {
                let (w1, w2) = compute_split_sizes(self.width, anim_ratio, handle_thickness);
                let p1 = div()
                    .col()
                    .w(w1)
                    .h(self.height)
                    .items_center()
                    .justify_center()
                    .p(theme.space.md)
                    .child(self.first)
                    .build(arena);
                let p2 = div()
                    .col()
                    .w(w2)
                    .h(self.height)
                    .items_center()
                    .justify_center()
                    .p(theme.space.md)
                    .child(self.second)
                    .build(arena);
                let h = handle.w(handle_thickness).h(self.height).build(arena);
                div()
                    .row()
                    .w(self.width)
                    .h(self.height)
                    .bg(c.surface)
                    .border(BORDER_W, c.border)
                    .rounded(theme.radius.lg)
                    .clip()
                    .children([p1, h, p2])
                    .build(arena)
            }
            ResizableDirection::Vertical => {
                let (h1, h2) = compute_split_sizes(self.height, anim_ratio, handle_thickness);
                let p1 = div()
                    .col()
                    .w(self.width)
                    .h(h1)
                    .items_center()
                    .justify_center()
                    .p(theme.space.md)
                    .child(self.first)
                    .build(arena);
                let p2 = div()
                    .col()
                    .w(self.width)
                    .h(h2)
                    .items_center()
                    .justify_center()
                    .p(theme.space.md)
                    .child(self.second)
                    .build(arena);
                let h = handle.w(self.width).h(handle_thickness).build(arena);
                div()
                    .col()
                    .w(self.width)
                    .h(self.height)
                    .bg(c.surface)
                    .border(BORDER_W, c.border)
                    .rounded(theme.radius.lg)
                    .clip()
                    .children([p1, h, p2])
                    .build(arena)
            }
        }
    }
}

// ---------------------------------------------------------------------------
// ScrollArea
// ---------------------------------------------------------------------------

/// Bordered vertical scroll container with persistent [`ScrollId`].
#[derive(Debug, Clone)]
pub struct ScrollArea {
    scroll_id: ScrollId,
    width: Option<f32>,
    height: f32,
    children: Vec<NodeId>,
    bg: Option<Rgba>,
}

impl ScrollArea {
    /// Creates a new [`ScrollArea`] with fixed `height` and persistent `scroll_id`.
    #[must_use]
    pub fn new(scroll_id: ScrollId, height: f32) -> Self {
        Self {
            scroll_id,
            width: None,
            height: height.max(40.0),
            children: Vec::new(),
            bg: None,
        }
    }

    /// Sets an explicit width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Appends child nodes inside the scrollable viewport.
    #[must_use]
    pub fn children(mut self, children: impl IntoIterator<Item = NodeId>) -> Self {
        self.children.extend(children);
        self
    }

    /// Overrides background colour.
    #[must_use]
    pub fn bg(mut self, bg: Rgba) -> Self {
        self.bg = Some(bg);
        self
    }

    /// Emits the scroll area into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let mut box_b = div()
            .col()
            .h(self.height)
            .gap(theme.space.xs)
            .p(theme.space.md)
            .bg(self.bg.unwrap_or(theme.colors.surface))
            .border(BORDER_W, theme.colors.border)
            .rounded(theme.radius.md)
            .scroll_y(self.scroll_id)
            .children(self.children);
        if let Some(w) = self.width {
            box_b = box_b.w(w);
        } else {
            box_b = box_b.w_full();
        }
        box_b.build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aspect_ratio_and_split_sizes_should_compute_expected_bounds() {
        assert!((compute_aspect_height(320.0, 16.0 / 9.0) - 180.0).abs() < 1e-3);
        let (a, b) = compute_split_sizes(206.0, 0.5, 6.0);
        assert!((a - 100.0).abs() < 1e-3);
        assert!((b - 100.0).abs() < 1e-3);
    }

    #[test]
    fn pagination_window_should_clamp_around_current_page() {
        assert_eq!(pagination_window(1, 10, 5), vec![1, 2, 3, 4, 5]);
        assert_eq!(pagination_window(10, 10, 5), vec![6, 7, 8, 9, 10]);
        assert_eq!(pagination_window(5, 10, 5), vec![3, 4, 5, 6, 7]);
    }
}
