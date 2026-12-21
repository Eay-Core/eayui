//! Layout and navigation components: [`AspectRatio`], [`Collapsible`], [`Pagination`],
//! [`Resizable`], [`ScrollArea`], and [`Sidebar`].

use std::borrow::Cow;

use eayui_core::{
    AUTO_ACTION, AccessRole, Accessible, Action, ActionId, EayTheme, Message, NodeId, Rgba,
    ScrollId, UiArena, div, text_semibold,
};

use crate::{BORDER_W, Button, ButtonVariant, ControlSize};

pub use crate::resizable::{
    RESIZABLE_HANDLE_GRIP, RESIZABLE_HANDLE_THIN, Resizable, ResizableDirection,
    compute_split_sizes,
};
pub use crate::sidebar::{
    ResolvedSidebarStyle, SIDEBAR_COLLAPSED_WIDTH, SIDEBAR_MAX_WIDTH, SIDEBAR_MIN_WIDTH,
    SIDEBAR_WIDTH, Sidebar, SidebarGroup, SidebarItem, SidebarResizeState, SidebarSide,
    SidebarStyle, SidebarSubItem, build_sidebar_resize_divider, build_sidebar_resize_handle,
    resolve_sidebar_resize, resolve_sidebar_style,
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
    pub fn new(title: impl Into<Cow<'a, str>>, open: bool, on_toggle: impl Into<Action>) -> Self {
        Self {
            title: title.into(),
            open,
            on_toggle: on_toggle.into().id(),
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
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let seed = ("collapsible", &*self.title);
        crate::auto::bool_req(arena, &mut self.on_toggle, &mut self.open, seed);
        let c = &theme.colors;
        let toggle_btn = Button::new(if self.open { "Hide" } else { "Show" })
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .on_click(Action::from_id(self.on_toggle))
            .build(arena, theme);
        arena.set_accessible(
            toggle_btn,
            Accessible::new(AccessRole::Button, self.title.as_ref()).expanded(self.open),
        );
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

/// Page slots for [`PaginationVariant::Ellipsis`]: `Some(page)` (1-based) or `None` for a gap.
///
/// Always shows the first and last page plus `siblings` pages on each side of
/// `current`, keeping the strip a constant `2 * siblings + 5` slots wide.
#[must_use]
pub fn pagination_items(current: usize, total: usize, siblings: usize) -> Vec<Option<usize>> {
    let width = 2 * siblings + 5;
    if total <= width {
        return (1..=total).map(Some).collect();
    }
    let cur = current.clamp(1, total);
    let left = cur.saturating_sub(siblings).max(1);
    let right = (cur + siblings).min(total);
    let mut out = Vec::with_capacity(width);
    match (left > 3, right + 2 < total) {
        (false, _) => {
            out.extend((1..=3 + 2 * siblings).map(Some));
            out.extend([None, Some(total)]);
        }
        (true, false) => {
            out.extend([Some(1), None]);
            out.extend((total - 2 - 2 * siblings..=total).map(Some));
        }
        (true, true) => {
            out.extend([Some(1), None]);
            out.extend((left..=right).map(Some));
            out.extend([None, Some(total)]);
        }
    }
    out
}

/// Layout of a [`Pagination`] strip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PaginationVariant {
    /// Previous, a sliding window of page numbers, Next.
    #[default]
    Numbered,
    /// First and last page always visible with `…` gaps (`1 … 4 5 6 … 20`).
    Ellipsis,
    /// Arrow buttons around a "Page 3 of 10" label.
    Compact,
    /// One dot per page; the current page is a wider accent pill (carousels, onboarding).
    Dots,
}

/// Page navigation strip with Previous, numbered page buttons, and Next.
#[derive(Debug, Clone, Copy)]
pub struct Pagination {
    current: usize,
    total: usize,
    on_prev: ActionId,
    on_next: ActionId,
    on_page_base: ActionId,
    /// Arena key when uncontrolled (`on_page_base == AUTO_ACTION`).
    auto_key: Option<u64>,
    variant: PaginationVariant,
    max_visible: usize,
    siblings: usize,
}

impl Pagination {
    /// Creates a [`Pagination`] bar (`current` and `total` are 1-based).
    ///
    /// Clicking page `n` delivers `make(n)`.
    #[must_use]
    pub fn new<M: Message>(
        current: usize,
        total: usize,
        on_prev: impl Into<Action>,
        on_next: impl Into<Action>,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        Self::with_page_base(current, total, on_prev, on_next, eayui_core::indexed(make))
    }

    /// Creates an uncontrolled [`Pagination`] bar: its page and arrow state
    /// live in the arena, so the app does not handle its clicks.
    #[must_use]
    pub fn uncontrolled(current: usize, total: usize) -> Self {
        let auto = Action::from_id(AUTO_ACTION);
        Self::with_page_base(current, total, auto, auto, AUTO_ACTION)
    }

    /// Shared constructor; page `n` dispatches `on_page_base + (n - 1)`.
    fn with_page_base(
        current: usize,
        total: usize,
        on_prev: impl Into<Action>,
        on_next: impl Into<Action>,
        on_page_base: ActionId,
    ) -> Self {
        Self {
            current: current.max(1),
            total: total.max(1),
            on_prev: on_prev.into().id(),
            on_next: on_next.into().id(),
            on_page_base,
            variant: PaginationVariant::default(),
            max_visible: 5,
            siblings: 1,
            auto_key: None,
        }
    }

    /// Sets the strip layout.
    #[must_use]
    pub fn variant(mut self, variant: PaginationVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Page buttons shown by [`PaginationVariant::Numbered`] (default 5).
    #[must_use]
    pub fn max_visible(mut self, n: usize) -> Self {
        self.max_visible = n.max(1);
        self
    }

    /// Pages on each side of the current one for [`PaginationVariant::Ellipsis`] (default 1).
    #[must_use]
    pub fn siblings(mut self, n: usize) -> Self {
        self.siblings = n;
        self
    }

    fn page_btn(&self, arena: &mut UiArena, theme: &EayTheme, page: usize, cur: usize) -> NodeId {
        let label = page.to_string();
        let id = Button::new(label.clone())
            .variant(if page == cur {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Ghost
            })
            .size(ControlSize::Sm)
            .on_click(Action::from_id(self.page_action(page)))
            .build(arena, theme);
        if page == cur {
            arena.set_accessible(id, Accessible::new(AccessRole::Button, label).current(true));
        }
        id
    }

    fn step_btn(
        arena: &mut UiArena,
        theme: &EayTheme,
        label: &str,
        a11y_label: Option<&str>,
        variant: ButtonVariant,
        disabled: bool,
        action: ActionId,
    ) -> NodeId {
        let mut btn = Button::new(label.to_string())
            .variant(variant)
            .size(ControlSize::Sm)
            .disabled(disabled)
            .on_click(Action::from_id(action));
        if let Some(a11y) = a11y_label {
            btn = btn.a11y_label(a11y.to_string());
        }
        btn.build(arena, theme)
    }

    /// Click action for page `page` (1-based).
    fn page_action(&self, page: usize) -> ActionId {
        match self.auto_key {
            Some(k) => crate::auto::set(k, page),
            None => self.on_page_base + (page - 1) as u64,
        }
    }

    /// Emits the pagination bar into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        if crate::auto::is_auto(Some(self.on_page_base)) {
            let mut page = self.current as i64;
            let total = self.total.max(1) as i64;
            let k = crate::auto::int(arena, &mut page, 1, total, ("pagination", self.total));
            self.current = page as usize;
            self.auto_key = Some(k);
            self.on_prev = crate::auto::step(k, -1);
            self.on_next = crate::auto::step(k, 1);
        }
        let cur = self.current.clamp(1, self.total);
        let (first, last) = (cur <= 1, cur >= self.total);
        let c = &theme.colors;
        let mut items = Vec::new();
        match self.variant {
            PaginationVariant::Numbered | PaginationVariant::Ellipsis => {
                let ghost = ButtonVariant::Ghost;
                items.push(Self::step_btn(
                    arena,
                    theme,
                    "<- Previous",
                    None,
                    ghost,
                    first,
                    self.on_prev,
                ));
                let slots = if self.variant == PaginationVariant::Ellipsis {
                    pagination_items(cur, self.total, self.siblings)
                } else {
                    pagination_window(cur, self.total, self.max_visible)
                        .into_iter()
                        .map(Some)
                        .collect()
                };
                for slot in slots {
                    items.push(match slot {
                        Some(page) => self.page_btn(arena, theme, page, cur),
                        None => div()
                            .w(28.0)
                            .row()
                            .justify_center()
                            .child(text_semibold(arena, "…", c.text_muted, 13.0))
                            .build(arena),
                    });
                }
                items.push(Self::step_btn(
                    arena,
                    theme,
                    "Next ->",
                    None,
                    ghost,
                    last,
                    self.on_next,
                ));
            }
            PaginationVariant::Compact => {
                let outline = ButtonVariant::Outline;
                items.push(Self::step_btn(
                    arena,
                    theme,
                    "<",
                    Some("Previous page"),
                    outline,
                    first,
                    self.on_prev,
                ));
                items.push(
                    div()
                        .px(theme.space.sm)
                        .child(text_semibold(
                            arena,
                            format!("Page {cur} of {}", self.total),
                            c.text,
                            theme.type_scale.small,
                        ))
                        .build(arena),
                );
                items.push(Self::step_btn(
                    arena,
                    theme,
                    ">",
                    Some("Next page"),
                    outline,
                    last,
                    self.on_next,
                ));
            }
            PaginationVariant::Dots => {
                for page in 1..=self.total {
                    let on = page == cur;
                    items.push(
                        div()
                            .w(if on { 22.0 } else { 8.0 })
                            .h(8.0)
                            .rounded(theme.radius.full)
                            .bg(if on { c.accent } else { c.border_strong })
                            .hover_bg(if on { c.accent } else { c.text_muted })
                            .cursor(eayui_core::CursorStyle::Pointer)
                            .on_click(Action::from_id(self.page_action(page)))
                            .accessible(
                                Accessible::new(AccessRole::Button, format!("Page {page}"))
                                    .current(on),
                            )
                            .build(arena),
                    );
                }
            }
        }
        div()
            .row()
            .wrap()
            .items_center()
            .gap(theme.space.xs)
            .accessible(Accessible::new(AccessRole::Navigation, "Pagination"))
            .children(items)
            .build(arena)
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

    #[test]
    fn pagination_items_should_keep_edges_and_constant_width() {
        let p = |v: &[usize]| v.iter().map(|&n| (n > 0).then_some(n)).collect::<Vec<_>>();
        assert_eq!(pagination_items(1, 20, 1), p(&[1, 2, 3, 4, 5, 0, 20]));
        assert_eq!(pagination_items(10, 20, 1), p(&[1, 0, 9, 10, 11, 0, 20]));
        assert_eq!(pagination_items(20, 20, 1), p(&[1, 0, 16, 17, 18, 19, 20]));
        assert_eq!(pagination_items(4, 20, 1), p(&[1, 2, 3, 4, 5, 0, 20]));
        assert_eq!(pagination_items(17, 20, 1), p(&[1, 0, 16, 17, 18, 19, 20]));
        assert_eq!(pagination_items(3, 6, 1), p(&[1, 2, 3, 4, 5, 6]));
        assert_eq!(pagination_items(1, 0, 1), p(&[]));
    }
}
