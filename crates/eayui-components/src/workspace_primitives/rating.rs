use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text_medium,
    text_mono,
};

use crate::{ControlSize, Icon, IconKind};

/// Per-instance style overrides for [`Rating`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RatingStyle {
    /// Override active (filled) star colour.
    pub active_color: Option<Rgba>,
    /// Override inactive (empty) star colour.
    pub inactive_color: Option<Rgba>,
    /// Override spacing between stars.
    pub gap: Option<f32>,
}

/// Fully resolved visual properties for [`Rating`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedRatingStyle {
    /// Filled star colour.
    pub active_color: Rgba,
    /// Unfilled star colour.
    pub inactive_color: Rgba,
    /// Spacing between stars in logical pixels.
    pub gap: f32,
}

/// Pure style-resolution function for [`Rating`].
#[must_use]
pub fn resolve_rating_style(theme: &EayTheme, overrides: RatingStyle) -> ResolvedRatingStyle {
    let c = &theme.colors;
    ResolvedRatingStyle {
        active_color: overrides.active_color.unwrap_or(c.warning),
        inactive_color: overrides.inactive_color.unwrap_or(c.border_strong),
        gap: overrides.gap.unwrap_or(4.0),
    }
}

/// Interactive GPU star [`Rating`] control (`1..=max`) rendered with SDF stars.
#[derive(Debug, Clone)]
pub struct Rating<'a> {
    value: usize,
    max: usize,
    size: ControlSize,
    label: Option<Cow<'a, str>>,
    show_value: bool,
    read_only: bool,
    on_select_base: Option<ActionId>,
    style: RatingStyle,
}

impl<'a> Rating<'a> {
    /// Creates a new [`Rating`] showing `value` filled stars out of `max`.
    #[must_use]
    pub fn new(value: usize, max: usize) -> Self {
        let clamped_max = max.clamp(1, 10);
        Self {
            value: value.min(clamped_max),
            max: clamped_max,
            size: ControlSize::Md,
            label: None,
            show_value: true,
            read_only: false,
            on_select_base: None,
            style: RatingStyle::default(),
        }
    }

    /// Sets the star size tier (`Sm`, `Md`, `Lg`).
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Sets an optional leading label.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Shows or hides the numeric readout (e.g. `"4 / 5"`).
    #[must_use]
    pub fn show_value(mut self, show: bool) -> Self {
        self.show_value = show;
        self
    }

    /// Disables click interaction when `true`.
    #[must_use]
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Dispatches `base + index` (`0..max`) when star `index + 1` is clicked.
    #[must_use]
    pub fn on_select<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_select_base = Some(eayui_core::indexed(make));
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: RatingStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the star rating row into `arena`. Without `on_select` an
    /// editable rating is uncontrolled: clicking a star sets it.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let mut auto_key = None;
        if self.on_select_base.is_none() && !self.read_only {
            let mut v = self.value as i64;
            let seed = ("rating", self.max, self.label.as_deref());
            auto_key = Some(crate::auto::int(arena, &mut v, 0, self.max as i64, seed));
            self.value = v as usize;
        }
        let s = resolve_rating_style(theme, self.style);
        let c = &theme.colors;
        let star_px = match self.size {
            ControlSize::Sm => 14.0,
            ControlSize::Md => 18.0,
            ControlSize::Lg => 24.0,
        };

        let stars: Vec<NodeId> = (0..self.max)
            .map(|idx| {
                let filled = idx < self.value;
                let col = if filled {
                    s.active_color
                } else {
                    s.inactive_color
                };
                let icon = Icon::new(IconKind::Star)
                    .size(star_px)
                    .color(col)
                    .build(arena, theme);
                let mut cell = div()
                    .row()
                    .items_center()
                    .justify_center()
                    .p(3.0)
                    .rounded(theme.radius.sm)
                    .child(icon);
                if !self.read_only {
                    cell = cell.hover_bg(c.hover);
                    if let Some(base) = self.on_select_base {
                        cell = cell.on_click(Action::from_id(base + idx as u64));
                    } else if let Some(k) = auto_key {
                        cell = cell.on_click(Action::from_id(crate::auto::set(k, idx + 1)));
                    }
                }
                cell.accessible(
                    Accessible::new(
                        AccessRole::Button,
                        format!("Rate {} out of {}", idx + 1, self.max),
                    )
                    .selected(idx + 1 == self.value)
                    .disabled(self.read_only),
                )
                .build(arena)
            })
            .collect();

        let mut parts = Vec::new();
        if let Some(lbl) = self.label {
            parts.push(text_medium(arena, lbl, c.text, theme.type_scale.small));
        }
        parts.push(
            div()
                .row()
                .items_center()
                .gap(s.gap)
                .children(stars)
                .build(arena),
        );
        if self.show_value {
            parts.push(text_mono(
                arena,
                format!("{} / {}", self.value, self.max),
                c.text_muted,
                theme.type_scale.caption,
            ));
        }

        div()
            .row()
            .items_center()
            .gap(theme.space.sm)
            .accessible(
                eayui_core::Accessible::new(eayui_core::AccessRole::Slider, "Rating")
                    .value(format!("{}/{}", self.value, self.max))
                    .numeric_range(self.value as f64, 0.0, self.max as f64)
                    .disabled(self.read_only),
            )
            .children(parts)
            .build(arena)
    }
}
