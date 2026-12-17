//! `SegmentedControl` (iOS/Linear-style segmented switch).

use crate::icons::{Icon, IconKind};
use crate::{Badge, BadgeTone};
use eayui_core::{
    ActionId, EayTheme, FocusNav, NodeId, UiArena, div, text_medium, text_no_wrap, text_semibold,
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
            .focus_nav(FocusNav::Horizontal)
            .focus_nav_activate(true)
            .children(items);
        if self.full_width {
            track = track.w_full();
        }
        track.build(arena)
    }
}
