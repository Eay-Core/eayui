use crate::{BORDER_W, Button, ButtonSize, ButtonVariant, IconKind};
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, ScrollId, UiArena, div, text,
};

// ---------------------------------------------------------------------------
// PageView (Horizontal / Vertical Snap-Paging Viewport)
// ---------------------------------------------------------------------------

/// Scroll/paging axis for [`PageView`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PageAxis {
    /// Pages glide left-to-right (default).
    #[default]
    Horizontal,
    /// Pages glide top-to-bottom.
    Vertical,
}

/// Clamps `current` to a valid `0..total` page index.
#[must_use]
pub fn clamp_page_index(current: usize, total: usize) -> usize {
    if total == 0 {
        0
    } else {
        current.min(total - 1)
    }
}

/// Steps a [`PageView`] page index by `delta` with optional loop wrapping.
#[must_use]
pub fn step_page_index(current: usize, delta: isize, total: usize, wrap: bool) -> usize {
    if total <= 1 {
        return 0;
    }
    let next = current as isize + delta;
    if wrap {
        next.rem_euclid(total as isize) as usize
    } else {
        next.clamp(0, (total - 1) as isize) as usize
    }
}

/// Flutter-inspired snap-paging viewport with smooth GPU spring transitions,
/// horizontal or vertical axes, optional peek `viewport_fraction`, and dot indicators.
pub struct PageView {
    pages: Vec<NodeId>,
    current: usize,
    on_prev: ActionId,
    on_next: ActionId,
    on_select_page: Option<ActionId>,
    axis: PageAxis,
    width: f32,
    height: f32,
    viewport_fraction: f32,
    show_controls: bool,
    show_dots: bool,
    anim_id: u64,
}

impl PageView {
    /// Creates a new [`PageView`] over `pages` with active index `current`.
    #[must_use]
    pub fn new(
        pages: impl IntoIterator<Item = NodeId>,
        current: usize,
        on_prev: impl Into<Action>,
        on_next: impl Into<Action>,
    ) -> Self {
        Self {
            pages: pages.into_iter().collect(),
            current,
            on_prev: on_prev.into().id(),
            on_next: on_next.into().id(),
            on_select_page: None,
            axis: PageAxis::Horizontal,
            width: 380.0,
            height: 200.0,
            viewport_fraction: 1.0,
            show_controls: true,
            show_dots: true,
            anim_id: 0x5A6E_0001,
        }
    }

    /// Sets the paging direction (`Horizontal` or `Vertical`).
    #[must_use]
    pub fn axis(mut self, axis: PageAxis) -> Self {
        self.axis = axis;
        self
    }

    /// Sets viewport dimensions `(width, height)` in logical pixels.
    #[must_use]
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width.max(120.0);
        self.height = height.max(80.0);
        self
    }

    /// Sets fraction of viewport occupied by each page (`0.6..=1.0`, e.g. `0.85` to peek adjacent pages).
    #[must_use]
    pub fn viewport_fraction(mut self, fraction: f32) -> Self {
        self.viewport_fraction = fraction.clamp(0.6, 1.0);
        self
    }

    /// Shows or hides previous/next navigation buttons.
    #[must_use]
    pub fn show_controls(mut self, show: bool) -> Self {
        self.show_controls = show;
        self
    }

    /// Shows or hides bottom dot indicators and page counter.
    #[must_use]
    pub fn show_dots(mut self, show: bool) -> Self {
        self.show_dots = show;
        self
    }

    /// Sets the message for clicking page indicator dots: `make(page_idx)`.
    #[must_use]
    pub fn on_select_page<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_select_page = Some(eayui_core::indexed(make));
        self
    }

    /// Sets a unique spring animation key so multiple [`PageView`]s animate independently.
    #[must_use]
    pub fn id(mut self, anim_id: u64) -> Self {
        self.anim_id = anim_id;
        self
    }

    /// Builds the spring-animated [`PageView`] into `arena`.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let total = self.pages.len();
        let active = clamp_page_index(self.current, total);
        let gap = if self.viewport_fraction < 0.99 {
            12.0
        } else {
            0.0
        };

        let page_w = (self.width * self.viewport_fraction).round();
        let page_h = (self.height * self.viewport_fraction).round();
        let stride = match self.axis {
            PageAxis::Horizontal => page_w + gap,
            PageAxis::Vertical => page_h + gap,
        };
        let lead_pad = match self.axis {
            PageAxis::Horizontal => ((self.width - page_w) * 0.5).max(0.0),
            PageAxis::Vertical => ((self.height - page_h) * 0.5).max(0.0),
        };

        let target_offset = -(active as f32) * stride + lead_pad;
        let animated = arena.animate_spring(self.anim_id, target_offset);

        let wrapped_pages: Vec<NodeId> = self
            .pages
            .into_iter()
            .map(|p| {
                let (w, h) = match self.axis {
                    PageAxis::Horizontal => (page_w, self.height),
                    PageAxis::Vertical => (self.width, page_h),
                };
                div()
                    .col()
                    .w(w)
                    .h(h)
                    .shrink_0()
                    .items_center()
                    .justify_center()
                    .child(p)
                    .build(arena)
            })
            .collect();

        let track = match self.axis {
            PageAxis::Horizontal => div()
                .row()
                .h(self.height)
                .gap(gap)
                .translate(animated, 0.0)
                .children(wrapped_pages)
                .build(arena),
            PageAxis::Vertical => div()
                .col()
                .w(self.width)
                .gap(gap)
                .translate(0.0, animated)
                .children(wrapped_pages)
                .build(arena),
        };

        let viewport = div()
            .col()
            .w(self.width)
            .h(self.height)
            .clip()
            .bg(c.surface)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.lg)
            .child(track)
            .build(arena);

        let mut footer_parts = Vec::new();
        if self.show_controls {
            let prev_icon = match self.axis {
                PageAxis::Horizontal => IconKind::ChevronLeft,
                PageAxis::Vertical => IconKind::ChevronUp,
            };
            let next_icon = match self.axis {
                PageAxis::Horizontal => IconKind::ChevronRight,
                PageAxis::Vertical => IconKind::ChevronDown,
            };
            let prev_btn = Button::new("")
                .a11y_label("Previous page")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::IconSm)
                .leading_icon(prev_icon)
                .disabled(active == 0)
                .on_click(Action::from_id(self.on_prev))
                .build(arena, theme);
            let next_btn = Button::new("")
                .a11y_label("Next page")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::IconSm)
                .leading_icon(next_icon)
                .disabled(total == 0 || active + 1 >= total)
                .on_click(Action::from_id(self.on_next))
                .build(arena, theme);
            footer_parts.push(prev_btn);
            footer_parts.push(next_btn);
        }

        let mut rows = vec![viewport];
        if self.show_controls || self.show_dots {
            let dots = if self.show_dots && total > 0 {
                let mut dot_nodes = Vec::with_capacity(total);
                for idx in 0..total {
                    let is_cur = idx == active;
                    let mut dot = div()
                        .w(if is_cur { 18.0 } else { 7.0 })
                        .h(7.0)
                        .rounded(999.0)
                        .bg(if is_cur { c.accent } else { c.border });
                    if let Some(base) = self.on_select_page {
                        dot = dot
                            .accessible(
                                Accessible::new(AccessRole::Button, format!("Page {}", idx + 1))
                                    .current(is_cur),
                            )
                            .on_click(Action::from_id(base + idx as ActionId));
                    }
                    dot_nodes.push(dot.build(arena));
                }
                Some(
                    div()
                        .row()
                        .items_center()
                        .gap(6.0)
                        .children(dot_nodes)
                        .build(arena),
                )
            } else {
                None
            };

            let counter = text(
                arena,
                format!("{} / {}", if total == 0 { 0 } else { active + 1 }, total),
                c.text_muted,
                theme.type_scale.caption,
            );

            let mut bar_kids = Vec::new();
            if self.show_controls {
                bar_kids.push(footer_parts[0]);
            }
            if let Some(d) = dots {
                bar_kids.push(d);
            }
            bar_kids.push(counter);
            if self.show_controls {
                bar_kids.push(footer_parts[1]);
            }

            rows.push(
                div()
                    .row()
                    .w(self.width)
                    .items_center()
                    .justify_between()
                    .children(bar_kids)
                    .build(arena),
            );
        }

        div()
            .col()
            .items_center()
            .gap(theme.space.sm)
            .children(rows)
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// MasonryGrid (Staggered Multi-Column Layout)
// ---------------------------------------------------------------------------

/// Item paired with its estimated height for balanced [`MasonryGrid`] placement.
#[derive(Debug, Clone, Copy)]
pub struct MasonryItem {
    /// Child node to render inside a masonry column.
    pub node: NodeId,
    /// Estimated logical height used to assign the item to the shortest column.
    pub estimated_height: f32,
}

impl MasonryItem {
    /// Creates a [`MasonryItem`] with an explicit height hint.
    #[must_use]
    pub fn new(node: NodeId, estimated_height: f32) -> Self {
        Self {
            node,
            estimated_height: estimated_height.max(1.0),
        }
    }
}

/// Distributes item indices into `columns` buckets by greedily placing each item
/// in the currently shortest column.
#[must_use]
pub fn distribute_masonry_columns(heights: &[f32], columns: usize) -> Vec<Vec<usize>> {
    let cols = columns.max(1);
    let mut buckets: Vec<Vec<usize>> = (0..cols).map(|_| Vec::new()).collect();
    let mut totals = vec![0.0_f32; cols];

    for (idx, &h) in heights.iter().enumerate() {
        let mut best_col = 0;
        let mut best_h = totals[0];
        for (c, &tot) in totals.iter().enumerate().skip(1) {
            if tot < best_h {
                best_h = tot;
                best_col = c;
            }
        }
        buckets[best_col].push(idx);
        totals[best_col] += h.max(1.0);
    }
    buckets
}

/// Flutter-inspired staggered multi-column layout (Pinterest-style masonry grid)
/// that packs variable-height cards into balanced vertical columns.
pub struct MasonryGrid {
    columns: usize,
    items: Vec<MasonryItem>,
    spacing: f32,
    padding: Option<f32>,
    width: Option<f32>,
    height: Option<f32>,
    scroll_id: Option<ScrollId>,
    bordered: bool,
}

impl MasonryGrid {
    /// Creates a height-balanced [`MasonryGrid`] across `columns` vertical lanes.
    #[must_use]
    pub fn new(columns: usize, items: impl IntoIterator<Item = MasonryItem>) -> Self {
        Self {
            columns: columns.max(1),
            items: items.into_iter().collect(),
            spacing: 10.0,
            padding: None,
            width: None,
            height: None,
            scroll_id: None,
            bordered: false,
        }
    }

    /// Creates a [`MasonryGrid`] from uniform-weight nodes (round-robin column distribution).
    #[must_use]
    pub fn from_nodes(columns: usize, nodes: impl IntoIterator<Item = NodeId>) -> Self {
        Self::new(
            columns,
            nodes.into_iter().map(|n| MasonryItem::new(n, 100.0)),
        )
    }

    /// Sets spacing between columns and stacked items in logical pixels.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing.max(0.0);
        self
    }

    /// Sets inner padding in logical pixels.
    #[must_use]
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = Some(padding.max(0.0));
        self
    }

    /// Sets an explicit container width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(80.0));
        self
    }

    /// Sets an explicit viewport height (combine with `.scroll_id(...)` for scrollable masonry).
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(80.0));
        self
    }

    /// Enables vertical scrolling keyed by `scroll_id`.
    #[must_use]
    pub fn scroll_id(mut self, scroll_id: ScrollId) -> Self {
        self.scroll_id = Some(scroll_id);
        self
    }

    /// Enables or disables container background and border styling.
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Builds the staggered [`MasonryGrid`] into `arena`.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let heights: Vec<f32> = self.items.iter().map(|it| it.estimated_height).collect();
        let buckets = distribute_masonry_columns(&heights, self.columns);

        let mut col_nodes = Vec::with_capacity(self.columns);
        for bucket in buckets {
            let col_items: Vec<NodeId> = bucket.into_iter().map(|i| self.items[i].node).collect();
            col_nodes.push(
                div()
                    .col()
                    .grow(1.0)
                    .basis_0()
                    .min_w(0.0)
                    .gap(self.spacing)
                    .children(col_items)
                    .build(arena),
            );
        }

        let row = div()
            .row()
            .w_full()
            .items_start()
            .gap(self.spacing)
            .children(col_nodes)
            .build(arena);

        let mut root =
            div().col().p(self
                .padding
                .unwrap_or(if self.bordered { theme.space.sm } else { 0.0 }));
        if let Some(w) = self.width {
            root = root.w(w);
        } else {
            root = root.w_full();
        }
        if let Some(h) = self.height {
            root = root.h(h);
        }
        if self.bordered {
            root = root
                .bg(theme.colors.canvas)
                .border(BORDER_W, theme.colors.border)
                .rounded(theme.radius.md);
        }
        if let Some(sid) = self.scroll_id {
            root = root.scroll_y(sid);
        }
        root.child(row).build(arena)
    }
}
