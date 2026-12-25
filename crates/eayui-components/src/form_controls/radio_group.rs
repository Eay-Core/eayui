use std::borrow::Cow;

use eayui_core::{
    Action, ActionId, EayTheme, FocusNav, NodeId, Rgba, Spring, UiArena, div, text, text_medium,
};

use crate::{BORDER_W, ControlSize, ControlState, FOCUS_RING_W};

/// Radio outer ring dimensions per [`ControlSize`].
const RADIO_SIZE_SM: f32 = 14.0;
const RADIO_SIZE_MD: f32 = 18.0;
pub(super) const RADIO_SIZE_LG: f32 = 22.0;

const RADIO_KEY: u64 = 0x5241_4449_0000_0000;
/// Slightly under-damped, so the dot lands with a small pop (~6% overshoot).
const DOT_SPRING: Spring = Spring::new(500.0, 30.0);

/// Layout orientation for [`RadioGroup`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RadioOrientation {
    /// Stack radio options vertically.
    #[default]
    Vertical,
    /// Lay out radio options horizontally in a row.
    Horizontal,
}

/// A single selectable item inside a [`RadioGroup`].
#[derive(Debug, Clone)]
pub struct RadioItem<'a> {
    /// Display label for this option.
    pub label: Cow<'a, str>,
    /// Optional supporting description rendered below the label.
    pub description: Option<Cow<'a, str>>,
    /// Action dispatched when this option is clicked.
    pub on_select: ActionId,
    /// Whether this individual option is disabled.
    pub disabled: bool,
}

impl<'a> RadioItem<'a> {
    /// Creates a new enabled [`RadioItem`].
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, on_select: impl Into<Action>) -> Self {
        Self {
            label: label.into(),
            description: None,
            on_select: on_select.into().id(),
            disabled: false,
        }
    }

    /// Attaches a muted secondary description line.
    #[must_use]
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Marks this individual radio item as disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Per-instance style overrides for [`RadioGroup`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RadioGroupStyle {
    /// Override radio ring background colour.
    pub ring_bg: Option<Rgba>,
    /// Override active radio ring border colour.
    pub active_border: Option<Rgba>,
    /// Override inactive radio ring border colour.
    pub inactive_border: Option<Rgba>,
    /// Override active inner dot colour.
    pub dot_bg: Option<Rgba>,
    /// Override item label colour.
    pub fg: Option<Rgba>,
    /// Override outer ring diameter in logical pixels.
    pub ring_size: Option<f32>,
    /// Override label font size in logical pixels.
    pub font_size: Option<f32>,
    /// Override spacing between items in logical pixels.
    pub gap: Option<f32>,
}

/// Fully resolved visual properties for [`RadioGroup`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedRadioGroupStyle {
    /// Radio ring background colour.
    pub ring_bg: Rgba,
    /// Active radio ring border colour.
    pub active_border: Rgba,
    /// Inactive radio ring border colour.
    pub inactive_border: Rgba,
    /// Border thickness for active/focused ring.
    pub border_width: f32,
    /// Active inner dot colour.
    pub dot_bg: Rgba,
    /// Item label text colour.
    pub fg: Rgba,
    /// Outer ring diameter in logical pixels.
    pub ring_size: f32,
    /// Label font size in logical pixels.
    pub font_size: f32,
    /// Spacing between items in logical pixels.
    pub gap: f32,
}

/// Pure style-resolution function for [`RadioGroup`].
#[must_use]
pub fn resolve_radio_group_style(
    theme: &EayTheme,
    size: ControlSize,
    state: ControlState,
    overrides: RadioGroupStyle,
) -> ResolvedRadioGroupStyle {
    let c = &theme.colors;
    let (default_ring, default_font) = match size {
        ControlSize::Sm => (RADIO_SIZE_SM, theme.type_scale.small),
        ControlSize::Md => (RADIO_SIZE_MD, theme.type_scale.body),
        ControlSize::Lg => (RADIO_SIZE_LG, theme.type_scale.label),
    };

    let (default_ring_bg, default_active_border, default_inactive_border, default_dot, default_fg) =
        if state.disabled {
            (c.surface, c.border, c.border, c.text_muted, c.text_muted)
        } else {
            (c.elevated, c.accent, c.input_border, c.accent, c.text)
        };

    let border_width = if state.focused && !state.disabled {
        FOCUS_RING_W
    } else {
        BORDER_W
    };

    let active_border = if state.focused && !state.disabled {
        overrides.active_border.unwrap_or(c.focus_ring)
    } else {
        overrides.active_border.unwrap_or(default_active_border)
    };

    ResolvedRadioGroupStyle {
        ring_bg: overrides.ring_bg.unwrap_or(default_ring_bg),
        active_border,
        inactive_border: overrides.inactive_border.unwrap_or(default_inactive_border),
        border_width,
        dot_bg: overrides.dot_bg.unwrap_or(default_dot),
        fg: overrides.fg.unwrap_or(default_fg),
        ring_size: overrides.ring_size.unwrap_or(default_ring),
        font_size: overrides.font_size.unwrap_or(default_font),
        gap: overrides.gap.unwrap_or(theme.space.sm),
    }
}

/// Single-select group of radio items arranged vertically or horizontally.
#[derive(Debug, Clone)]
pub struct RadioGroup<'a> {
    items: Vec<RadioItem<'a>>,
    selected: Option<usize>,
    orientation: RadioOrientation,
    size: ControlSize,
    state: ControlState,
    style: RadioGroupStyle,
}

impl<'a> RadioGroup<'a> {
    /// Creates a new [`RadioGroup`] from `items` with the currently `selected` index.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = RadioItem<'a>>, selected: Option<usize>) -> Self {
        Self {
            items: items.into_iter().collect(),
            selected,
            orientation: RadioOrientation::Vertical,
            size: ControlSize::Md,
            state: ControlState::default(),
            style: RadioGroupStyle::default(),
        }
    }

    /// Sets vertical or horizontal layout orientation.
    #[must_use]
    pub fn orientation(mut self, orientation: RadioOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets the control size tier (`Sm`, `Md`, `Lg`).
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the interactive [`ControlState`] (`focused`, `disabled`).
    #[must_use]
    pub fn state(mut self, state: ControlState) -> Self {
        self.state = state;
        self
    }

    /// Marks the radio group as keyboard-focused.
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.state.focused = focused;
        self
    }

    /// Marks the entire radio group as disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.state.disabled = disabled;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: RadioGroupStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the radio group node tree into `arena`.
    /// Items whose `on_select` is [`eayui_core::AUTO_ACTION`] make the group uncontrolled.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let labels: Vec<String> = self.items.iter().map(|i| i.label.to_string()).collect();
        crate::auto::pick(
            arena,
            self.items.iter_mut().map(|i| &mut i.on_select).collect(),
            &mut self.selected,
            ("radio", &labels),
        );
        let s = resolve_radio_group_style(theme, self.size, self.state, self.style);
        let mut item_nodes = Vec::with_capacity(self.items.len());

        for (idx, item) in self.items.into_iter().enumerate() {
            let is_selected = self.selected == Some(idx);
            let item_disabled = self.state.disabled || item.disabled;

            // Selection progress: the ring colour, its width and the dot all follow it.
            let key = RADIO_KEY ^ crate::auto::key(arena, ("radio-dot", &labels, idx));
            let target = if is_selected { 1.0 } else { 0.0 };
            let pop = arena.animate_spring_with(key, target, DOT_SPRING);
            let t = pop.clamp(0.0, 1.0);

            let ring_border = if item_disabled {
                theme.colors.border
            } else {
                s.inactive_border.lerp(s.active_border, t)
            };
            let ring_border_w = BORDER_W + (s.border_width.max(BORDER_W) - BORDER_W) * t;

            let mut ring_builder = div()
                .row()
                .items_center()
                .justify_center()
                .shrink_0()
                .w(s.ring_size)
                .h(s.ring_size)
                .bg(if item_disabled {
                    theme.colors.surface
                } else {
                    s.ring_bg
                })
                .border(ring_border_w, ring_border)
                .rounded(theme.radius.full);

            if t > 0.02 {
                let dot_size = (s.ring_size * 0.44).round().max(4.0);
                let dot = div()
                    .w(dot_size)
                    .h(dot_size)
                    .shrink_0()
                    .scale(pop.max(0.05))
                    .opacity(t)
                    .bg(if item_disabled {
                        theme.colors.text_muted
                    } else {
                        s.dot_bg
                    })
                    .rounded(theme.radius.full)
                    .build(arena);
                ring_builder = ring_builder.child(dot);
            }

            if !item_disabled {
                ring_builder = ring_builder.press_effect(Action::from_id(item.on_select));
            }
            let ring = ring_builder.build(arena);

            let label_color = if item_disabled {
                theme.colors.text_muted
            } else {
                s.fg
            };
            let item_label = item.label.to_string();
            let lbl = text_medium(arena, item.label, label_color, s.font_size);

            let has_desc = item.description.is_some();
            let text_col = if let Some(desc) = item.description {
                let d = text(
                    arena,
                    desc,
                    theme.colors.text_muted,
                    theme.type_scale.caption,
                );
                div().col().gap(2.0).children([lbl, d]).build(arena)
            } else {
                lbl
            };

            let ring_slot = if has_desc {
                div().py(2.0).shrink_0().child(ring).build(arena)
            } else {
                ring
            };

            let mut row = div()
                .row()
                .gap(theme.space.sm)
                .py(5.0)
                .px(6.0)
                .rounded(theme.radius.sm)
                .children([ring_slot, text_col]);
            row = if has_desc {
                row.items_start()
            } else {
                row.items_center()
            };

            if !item_disabled {
                row = row
                    .hover_bg(theme.colors.hover)
                    .on_click(Action::from_id(item.on_select));
            }
            row = row.accessible(
                eayui_core::Accessible::new(eayui_core::AccessRole::RadioButton, item_label)
                    .selected(is_selected)
                    .disabled(item_disabled),
            );

            item_nodes.push(row.build(arena));
        }

        let group = match self.orientation {
            RadioOrientation::Vertical => div()
                .col()
                .focus_nav(FocusNav::Vertical)
                .focus_nav_activate(true),
            RadioOrientation::Horizontal => div()
                .row()
                .focus_nav(FocusNav::Horizontal)
                .focus_nav_activate(true),
        };

        group
            .gap(s.gap)
            .accessible(
                eayui_core::Accessible::new(eayui_core::AccessRole::Group, "Radio group")
                    .disabled(self.state.disabled),
            )
            .children(item_nodes)
            .build(arena)
    }
}
