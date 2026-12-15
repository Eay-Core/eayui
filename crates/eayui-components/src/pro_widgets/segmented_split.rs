//! `SegmentedControl` (iOS/Linear-style segmented switch) and `DockPanel`
//! (multi-pane dockable IDE/workspace container).

use crate::icons::{Icon, IconKind};
use crate::{Badge, BadgeTone, Button, ButtonSize, ButtonVariant, Separator};
use eayui_core::{
    ActionId, EayTheme, NodeId, UiArena, div, text, text_medium, text_no_wrap, text_semibold,
};

/// Size variant for [`SegmentedControl`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SegmentedSize {
    /// Compact 28px height strip.
    Sm,
    /// Standard 34px height strip.
    #[default]
    Md,
    /// Prominent 40px height strip.
    Lg,
}

/// Single selectable segment inside a [`SegmentedControl`].
#[derive(Debug, Clone, Copy)]
pub struct SegmentOption<'a> {
    /// Segment display label.
    pub label: &'a str,
    /// Optional leading GPU icon.
    pub icon: Option<IconKind>,
    /// Optional trailing count or badge label.
    pub badge: Option<&'a str>,
    /// Action dispatched when this segment is clicked.
    pub action: ActionId,
}

impl<'a> SegmentOption<'a> {
    /// Creates a new segment option with `label` and `action`.
    #[must_use]
    pub const fn new(label: &'a str, action: ActionId) -> Self {
        Self {
            label,
            icon: None,
            badge: None,
            action,
        }
    }

    /// Attaches a leading icon to this segment.
    #[must_use]
    pub const fn icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Attaches a compact trailing badge string to this segment.
    #[must_use]
    pub const fn badge(mut self, badge: &'a str) -> Self {
        self.badge = Some(badge);
        self
    }
}

/// iOS / Linear-style segmented control with elevated active pill and optional icons/badges.
#[derive(Debug, Clone)]
pub struct SegmentedControl<'a> {
    options: Vec<SegmentOption<'a>>,
    active: usize,
    size: SegmentedSize,
    full_width: bool,
    disabled: bool,
}

impl<'a> SegmentedControl<'a> {
    /// Creates a new [`SegmentedControl`] from `options` with `active` index selected.
    #[must_use]
    pub fn new(options: impl IntoIterator<Item = SegmentOption<'a>>, active: usize) -> Self {
        Self {
            options: options.into_iter().collect(),
            active,
            size: SegmentedSize::Md,
            full_width: false,
            disabled: false,
        }
    }

    /// Sets the visual size (`Sm`, `Md`, `Lg`).
    #[must_use]
    pub const fn size(mut self, size: SegmentedSize) -> Self {
        self.size = size;
        self
    }

    /// Stretches segments evenly to fill the container width.
    #[must_use]
    pub const fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    /// Disables pointer interaction on all segments.
    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Builds the GPU segmented control tree.
    /// Options whose action is [`eayui_core::AUTO_ACTION`] make it uncontrolled.
    #[must_use]
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let labels: Vec<&str> = self.options.iter().map(|o| o.label).collect();
        let mut active = Some(self.active);
        crate::auto::pick(
            arena,
            self.options.iter_mut().map(|o| &mut o.action).collect(),
            &mut active,
            ("segmented", &labels),
        );
        self.active = active.unwrap_or(self.active);
        let c = &theme.colors;
        let (pad_x, pad_y, font_sz, icon_sz) = match self.size {
            SegmentedSize::Sm => (10.0, 4.0, theme.type_scale.caption, 12.0),
            SegmentedSize::Md => (13.0, 6.0, theme.type_scale.small, 13.0),
            SegmentedSize::Lg => (16.0, 8.0, theme.type_scale.body, 14.0),
        };

        let mut items = Vec::with_capacity(self.options.len());
        for (idx, opt) in self.options.into_iter().enumerate() {
            let is_active = idx == self.active;
            let fg = if self.disabled {
                c.text_muted.with_alpha(0.55)
            } else if is_active {
                c.text
            } else {
                c.text_muted
            };

            let mut parts = Vec::with_capacity(3);
            if let Some(ic) = opt.icon {
                parts.push(Icon::new(ic).size(icon_sz).color(fg).build(arena, theme));
            }
            let lbl = if is_active {
                text_semibold(arena, opt.label, fg, font_sz)
            } else {
                text_medium(arena, opt.label, fg, font_sz)
            };
            parts.push(text_no_wrap(arena, lbl));
            if let Some(b) = opt.badge {
                parts.push(
                    Badge::new(b)
                        .tone(if is_active {
                            BadgeTone::Accent
                        } else {
                            BadgeTone::Neutral
                        })
                        .build(arena, theme),
                );
            }

            let mut seg = div()
                .row()
                .items_center()
                .justify_center()
                .gap(6.0)
                .px(pad_x)
                .py(pad_y)
                .rounded(theme.radius.sm)
                .children(parts);

            if self.full_width {
                seg = seg.grow(1.0).basis_0().min_w(0.0);
            }
            if is_active {
                seg = seg
                    .bg(c.surface)
                    .border(1.0, c.border_strong)
                    .box_shadow(theme.shadow.md);
            } else if !self.disabled {
                seg = seg.hover_bg(c.hover);
            }
            if !self.disabled {
                seg = seg.on_click(opt.action);
            }
            items.push(seg.build(arena));
        }

        let mut track = div()
            .row()
            .items_center()
            .gap(3.0)
            .p(3.0)
            .bg(c.elevated)
            .border(1.0, c.border)
            .rounded(theme.radius.md)
            .children(items);
        if self.full_width {
            track = track.w_full();
        }
        track.build(arena)
    }
}

/// Dockable region identifier for [`DockPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockRegion {
    /// Left collapsible explorer/navigation pane.
    Left,
    /// Right collapsible inspector/properties pane.
    Right,
    /// Bottom collapsible console/terminal pane.
    Bottom,
}

/// Content descriptor for one collapsible pane inside [`DockPanel`].
#[derive(Debug, Clone, Copy)]
pub struct DockPane<'a> {
    /// Pane header title.
    pub title: &'a str,
    /// Whether this pane is currently visible.
    pub open: bool,
    /// Preferred pane dimension (width for left/right, height for bottom).
    pub size: f32,
    /// Pre-built content node rendered inside this pane.
    pub body: NodeId,
    /// Action dispatched when the pane toggle/close control is clicked.
    pub on_toggle: ActionId,
}

impl<'a> DockPane<'a> {
    /// Creates a new [`DockPane`] descriptor.
    #[must_use]
    pub const fn new(
        title: &'a str,
        open: bool,
        size: f32,
        body: NodeId,
        on_toggle: ActionId,
    ) -> Self {
        Self {
            title,
            open,
            size,
            body,
            on_toggle,
        }
    }
}

/// Multi-pane dockable IDE/workspace frame (`Left` explorer, `Center` editor,
/// `Right` inspector, and `Bottom` console) with collapsible panes and tab headers.
#[derive(Debug, Clone)]
pub struct DockPanel<'a> {
    title: &'a str,
    center_title: &'a str,
    center_body: NodeId,
    left: Option<DockPane<'a>>,
    right: Option<DockPane<'a>>,
    bottom: Option<DockPane<'a>>,
    height: f32,
}

impl<'a> DockPanel<'a> {
    /// Creates a new [`DockPanel`] with a workspace `title` and central document body.
    #[must_use]
    pub const fn new(title: &'a str, center_title: &'a str, center_body: NodeId) -> Self {
        Self {
            title,
            center_title,
            center_body,
            left: None,
            right: None,
            bottom: None,
            height: 320.0,
        }
    }

    /// Attaches a collapsible left dock pane.
    #[must_use]
    pub const fn left_pane(mut self, pane: DockPane<'a>) -> Self {
        self.left = Some(pane);
        self
    }

    /// Attaches a collapsible right dock pane.
    #[must_use]
    pub const fn right_pane(mut self, pane: DockPane<'a>) -> Self {
        self.right = Some(pane);
        self
    }

    /// Attaches a collapsible bottom dock pane.
    #[must_use]
    pub const fn bottom_pane(mut self, pane: DockPane<'a>) -> Self {
        self.bottom = Some(pane);
        self
    }

    /// Sets the total height of the dock workspace frame.
    #[must_use]
    pub const fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Builds the multi-pane dockable GPU workspace frame.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;

        // Top workspace chrome with pane toggles
        let mut toggle_btns = Vec::new();
        if let Some(lp) = self.left {
            toggle_btns.push(
                Button::new(lp.title)
                    .variant(if lp.open {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ButtonSize::Xs)
                    .on_click(lp.on_toggle)
                    .build(arena, theme),
            );
        }
        if let Some(bp) = self.bottom {
            toggle_btns.push(
                Button::new(bp.title)
                    .variant(if bp.open {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ButtonSize::Xs)
                    .on_click(bp.on_toggle)
                    .build(arena, theme),
            );
        }
        if let Some(rp) = self.right {
            toggle_btns.push(
                Button::new(rp.title)
                    .variant(if rp.open {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ButtonSize::Xs)
                    .on_click(rp.on_toggle)
                    .build(arena, theme),
            );
        }

        let top_bar = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(12.0)
            .py(7.0)
            .bg(c.elevated)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children([
                        Icon::new(IconKind::Grid)
                            .size(13.0)
                            .color(c.accent)
                            .build(arena, theme),
                        text_semibold(arena, self.title, c.text, theme.type_scale.small),
                    ])
                    .build(arena),
                div().row().gap(4.0).children(toggle_btns).build(arena),
            ])
            .build(arena);

        let pane_header = |arena: &mut UiArena, lbl: &str, close_act: Option<ActionId>| {
            let mut kids = vec![text_medium(arena, lbl, c.text_secondary, 11.0)];
            if let Some(act) = close_act {
                kids.push(
                    Button::new("×")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Xs)
                        .on_click(act)
                        .build(arena, theme),
                );
            }
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .px(10.0)
                .py(5.0)
                .bg(c.surface)
                .children(kids)
                .build(arena)
        };

        let mut mid_cols = Vec::new();
        if let Some(lp) = self.left
            && lp.open
        {
            let hdr = pane_header(arena, lp.title, Some(lp.on_toggle));
            let sep_h = Separator::horizontal().build(arena, theme);
            let body = div()
                .col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .p(8.0)
                .clip()
                .child(lp.body)
                .build(arena);
            mid_cols.push(
                div()
                    .col()
                    .w(lp.size.max(120.0))
                    .shrink_0()
                    .h_full()
                    .bg(c.canvas)
                    .children([hdr, sep_h, body])
                    .build(arena),
            );
            mid_cols.push(div().w(1.0).shrink_0().h_full().bg(c.border).build(arena));
        }

        // Center column (editor + optional bottom console)
        let center_hdr = pane_header(arena, self.center_title, None);
        let center_sep = Separator::horizontal().build(arena, theme);
        let center_area = div()
            .col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .p(12.0)
            .clip()
            .child(self.center_body)
            .build(arena);
        let mut center_stack = vec![center_hdr, center_sep, center_area];

        if let Some(bp) = self.bottom
            && bp.open
        {
            let sep_b = Separator::horizontal().build(arena, theme);
            let bhdr = pane_header(arena, bp.title, Some(bp.on_toggle));
            let bsep = Separator::horizontal().build(arena, theme);
            let bbody = div()
                .col()
                .w_full()
                .h(bp.size.max(64.0))
                .shrink_0()
                .p(8.0)
                .clip()
                .bg(c.canvas)
                .child(bp.body)
                .build(arena);
            center_stack.extend([sep_b, bhdr, bsep, bbody]);
        }

        mid_cols.push(
            div()
                .col()
                .grow(1.0)
                .min_w(0.0)
                .h_full()
                .bg(c.canvas)
                .children(center_stack)
                .build(arena),
        );

        if let Some(rp) = self.right
            && rp.open
        {
            mid_cols.push(div().w(1.0).shrink_0().h_full().bg(c.border).build(arena));
            let hdr = pane_header(arena, rp.title, Some(rp.on_toggle));
            let sep_h = Separator::horizontal().build(arena, theme);
            let body = div()
                .col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .p(8.0)
                .clip()
                .child(rp.body)
                .build(arena);
            mid_cols.push(
                div()
                    .col()
                    .w(rp.size.max(120.0))
                    .shrink_0()
                    .h_full()
                    .bg(c.canvas)
                    .children([hdr, sep_h, body])
                    .build(arena),
            );
        }

        let workspace_row = div()
            .row()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .children(mid_cols)
            .build(arena);

        let status_foot = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(12.0)
            .py(4.0)
            .bg(c.elevated)
            .children([
                text(arena, "DockPanel · Pure Rust GPU", c.text_muted, 10.5),
                text(
                    arena,
                    format!(
                        "{} panes active",
                        1 + usize::from(self.left.is_some_and(|p| p.open))
                            + usize::from(self.right.is_some_and(|p| p.open))
                            + usize::from(self.bottom.is_some_and(|p| p.open))
                    ),
                    c.text_muted,
                    10.5,
                ),
            ])
            .build(arena);

        div()
            .col()
            .w_full()
            .h(self.height.max(180.0))
            .clip()
            .bg(c.surface)
            .border(1.0, c.border_strong)
            .rounded(theme.radius.lg)
            .children([
                top_bar,
                Separator::horizontal().build(arena, theme),
                workspace_row,
                Separator::horizontal().build(arena, theme),
                status_foot,
            ])
            .build(arena)
    }
}
