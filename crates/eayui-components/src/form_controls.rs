//! Foundational form controls: [`Checkbox`], [`RadioGroup`], and [`Separator`].

use std::borrow::Cow;

use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div, text};

use crate::{BORDER_W, ControlSize, ControlState, FOCUS_RING_W};

/// Checkbox box dimensions per [`ControlSize`].
const CHECKBOX_SIZE_SM: f32 = 14.0;
const CHECKBOX_SIZE_MD: f32 = 18.0;
const CHECKBOX_SIZE_LG: f32 = 22.0;

/// Radio outer ring dimensions per [`ControlSize`].
const RADIO_SIZE_SM: f32 = 14.0;
const RADIO_SIZE_MD: f32 = 18.0;
const RADIO_SIZE_LG: f32 = 22.0;

/// Indeterminate horizontal bar height in logical pixels.
const INDETERMINATE_BAR_H: f32 = 2.0;

// ---------------------------------------------------------------------------
// Checkbox
// ---------------------------------------------------------------------------

/// Tri-state value of a [`Checkbox`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CheckboxState {
    /// Not selected.
    #[default]
    Unchecked,
    /// Selected (displays an active fill and check indicator).
    Checked,
    /// Partially selected (displays an active fill and horizontal dash).
    Indeterminate,
}

impl CheckboxState {
    /// Returns `true` when the checkbox is [`CheckboxState::Checked`] or
    /// [`CheckboxState::Indeterminate`].
    #[must_use]
    pub const fn is_active(self) -> bool {
        matches!(self, Self::Checked | Self::Indeterminate)
    }
}

/// Per-instance style overrides for [`Checkbox`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CheckboxStyle {
    /// Override box fill colour.
    pub box_bg: Option<Rgba>,
    /// Override box hover fill colour.
    pub hover_bg: Option<Rgba>,
    /// Override indicator (checkmark/dash) colour.
    pub indicator_fg: Option<Rgba>,
    /// Override border or focus ring colour.
    pub border: Option<Rgba>,
    /// Override border or focus ring thickness in logical pixels.
    pub border_width: Option<f32>,
    /// Override label text colour.
    pub fg: Option<Rgba>,
    /// Override box corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override box side length in logical pixels.
    pub box_size: Option<f32>,
    /// Override label font size in logical pixels.
    pub font_size: Option<f32>,
}

/// Fully resolved visual properties for [`Checkbox`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedCheckboxStyle {
    /// Box fill colour.
    pub box_bg: Rgba,
    /// Box hover fill colour, if interactive.
    pub hover_bg: Option<Rgba>,
    /// Indicator (checkmark or indeterminate dash) colour.
    pub indicator_fg: Rgba,
    /// Border or focus ring colour.
    pub border: Rgba,
    /// Border or focus ring thickness in logical pixels.
    pub border_width: f32,
    /// Label text colour.
    pub fg: Rgba,
    /// Box corner radius in logical pixels.
    pub radius: f32,
    /// Box side length in logical pixels.
    pub box_size: f32,
    /// Label font size in logical pixels.
    pub font_size: f32,
}

/// Pure style-resolution function for [`Checkbox`].
#[must_use]
pub fn resolve_checkbox_style(
    theme: &EayTheme,
    checked: CheckboxState,
    size: ControlSize,
    state: ControlState,
    overrides: CheckboxStyle,
) -> ResolvedCheckboxStyle {
    let c = &theme.colors;
    let (default_box_size, default_font) = match size {
        ControlSize::Sm => (CHECKBOX_SIZE_SM, theme.type_scale.small),
        ControlSize::Md => (CHECKBOX_SIZE_MD, theme.type_scale.body),
        ControlSize::Lg => (CHECKBOX_SIZE_LG, theme.type_scale.label),
    };

    let active = checked.is_active();
    let (default_bg, default_hover, default_indicator, default_fg) = if state.disabled {
        (c.surface, None, c.text_muted, c.text_muted)
    } else if active {
        (c.accent, Some(c.accent_hover), c.on_accent, c.text)
    } else {
        (c.elevated, Some(c.hover), c.on_accent, c.text)
    };

    let (default_border, default_border_w) = if state.focused && !state.disabled {
        (c.focus_ring, FOCUS_RING_W)
    } else if active && !state.disabled {
        (c.accent, BORDER_W)
    } else {
        (c.border_strong, BORDER_W)
    };

    ResolvedCheckboxStyle {
        box_bg: overrides.box_bg.unwrap_or(default_bg),
        hover_bg: overrides.hover_bg.or(default_hover),
        indicator_fg: overrides.indicator_fg.unwrap_or(default_indicator),
        border: overrides.border.unwrap_or(default_border),
        border_width: overrides.border_width.unwrap_or(default_border_w),
        fg: overrides.fg.unwrap_or(default_fg),
        radius: overrides.radius.unwrap_or(theme.radius.sm),
        box_size: overrides.box_size.unwrap_or(default_box_size),
        font_size: overrides.font_size.unwrap_or(default_font),
    }
}

/// Tri-state checkbox (`Unchecked`, `Checked`, `Indeterminate`) with optional label.
#[derive(Debug, Clone)]
pub struct Checkbox<'a> {
    checked: CheckboxState,
    label: Option<Cow<'a, str>>,
    size: ControlSize,
    state: ControlState,
    on_click: Option<ActionId>,
    style: CheckboxStyle,
}

impl<'a> Checkbox<'a> {
    /// Creates a new [`Checkbox`] with the given [`CheckboxState`].
    #[must_use]
    pub fn new(checked: CheckboxState) -> Self {
        Self {
            checked,
            label: None,
            size: ControlSize::Md,
            state: ControlState::default(),
            on_click: None,
            style: CheckboxStyle::default(),
        }
    }

    /// Creates a new [`Checkbox`] from a boolean (`true` -> `Checked`, `false` -> `Unchecked`).
    #[must_use]
    pub fn from_bool(checked: bool) -> Self {
        Self::new(if checked {
            CheckboxState::Checked
        } else {
            CheckboxState::Unchecked
        })
    }

    /// Attaches an optional trailing label next to the checkbox box.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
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

    /// Marks the checkbox as keyboard-focused (2px `focus_ring` border).
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.state.focused = focused;
        self
    }

    /// Marks the checkbox as disabled (muted and non-interactive).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.state.disabled = disabled;
        self
    }

    /// Attaches a click action ID (ignored when disabled).
    #[must_use]
    pub fn on_click(mut self, action: ActionId) -> Self {
        self.on_click = Some(action);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: CheckboxStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the checkbox node tree into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_checkbox_style(theme, self.checked, self.size, self.state, self.style);

        let mut box_builder = div()
            .row()
            .w(s.box_size)
            .h(s.box_size)
            .bg(s.box_bg)
            .border(s.border_width, s.border)
            .rounded(s.radius);

        if let Some(hbg) = s.hover_bg {
            box_builder = box_builder.hover_bg(hbg);
        }

        match self.checked {
            CheckboxState::Unchecked => {}
            CheckboxState::Checked => {
                let inset = (s.box_size * 0.25).max(3.0);
                let mark_size = (s.box_size - inset * 2.0).max(4.0);
                let mark = div()
                    .w(mark_size)
                    .h(mark_size)
                    .bg(s.indicator_fg)
                    .rounded(2.0)
                    .build(arena);
                box_builder = box_builder.p(inset).child(mark);
            }
            CheckboxState::Indeterminate => {
                let pad_x = (s.box_size * 0.22).max(3.0);
                let pad_y = ((s.box_size - INDETERMINATE_BAR_H) * 0.5).max(1.0);
                let bar_w = (s.box_size - pad_x * 2.0).max(4.0);
                let dash = div()
                    .w(bar_w)
                    .h(INDETERMINATE_BAR_H)
                    .bg(s.indicator_fg)
                    .rounded(1.0)
                    .build(arena);
                box_builder = box_builder.px(pad_x).py(pad_y).child(dash);
            }
        }

        let box_node = box_builder.build(arena);

        let mut root = div()
            .row()
            .items_center()
            .gap(theme.space.sm)
            .py(theme.space.xs)
            .child(box_node);

        if let Some(lbl) = self.label {
            let txt = text(arena, lbl, s.fg, s.font_size);
            root = root.child(txt);
        }

        if !self.state.disabled
            && let Some(action) = self.on_click
        {
            root = root.on_click(action);
        }

        root.build(arena)
    }
}

// ---------------------------------------------------------------------------
// RadioGroup
// ---------------------------------------------------------------------------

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
    pub fn new(label: impl Into<Cow<'a, str>>, on_select: ActionId) -> Self {
        Self {
            label: label.into(),
            description: None,
            on_select,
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
            (c.elevated, c.accent, c.border_strong, c.accent, c.text)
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
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_radio_group_style(theme, self.size, self.state, self.style);
        let mut item_nodes = Vec::with_capacity(self.items.len());

        for (idx, item) in self.items.into_iter().enumerate() {
            let is_selected = self.selected == Some(idx);
            let item_disabled = self.state.disabled || item.disabled;

            let ring_border = if item_disabled {
                theme.colors.border
            } else if is_selected {
                s.active_border
            } else {
                s.inactive_border
            };

            let ring_border_w = if is_selected {
                s.border_width.max(BORDER_W)
            } else {
                BORDER_W
            };

            let mut ring_builder = div()
                .row()
                .w(s.ring_size)
                .h(s.ring_size)
                .bg(if item_disabled {
                    theme.colors.surface
                } else {
                    s.ring_bg
                })
                .border(ring_border_w, ring_border)
                .rounded(theme.radius.full);

            if is_selected {
                let inset = (s.ring_size * 0.25).max(3.0);
                let dot_size = (s.ring_size - inset * 2.0).max(4.0);
                let dot = div()
                    .w(dot_size)
                    .h(dot_size)
                    .bg(if item_disabled {
                        theme.colors.text_muted
                    } else {
                        s.dot_bg
                    })
                    .rounded(theme.radius.full)
                    .build(arena);
                ring_builder = ring_builder.p(inset).child(dot);
            }

            let ring = ring_builder.build(arena);

            let label_color = if item_disabled {
                theme.colors.text_muted
            } else {
                s.fg
            };
            let lbl = text(arena, item.label, label_color, s.font_size);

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

            let mut row = div()
                .row()
                .items_center()
                .gap(theme.space.sm)
                .py(theme.space.xs)
                .px(theme.space.xs)
                .rounded(theme.radius.sm)
                .children([ring, text_col]);

            if !item_disabled {
                row = row.hover_bg(theme.colors.hover).on_click(item.on_select);
            }

            item_nodes.push(row.build(arena));
        }

        let group = match self.orientation {
            RadioOrientation::Vertical => div().col(),
            RadioOrientation::Horizontal => div().row(),
        };

        group.gap(s.gap).children(item_nodes).build(arena)
    }
}

// ---------------------------------------------------------------------------
// Separator
// ---------------------------------------------------------------------------

/// Orientation of a [`Separator`] divider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SeparatorOrientation {
    /// Horizontal hairline spanning available width.
    #[default]
    Horizontal,
    /// Vertical hairline spanning an explicit height (or parent cross-axis).
    Vertical,
}

/// Per-instance style overrides for [`Separator`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SeparatorStyle {
    /// Override divider stroke colour.
    pub color: Option<Rgba>,
    /// Override divider thickness in logical pixels (default `1.0`).
    pub thickness: Option<f32>,
    /// Override outer margin along the cross axis in logical pixels.
    pub margin: Option<f32>,
    /// Override explicit length in logical pixels (optional).
    pub length: Option<f32>,
}

/// Fully resolved visual properties for [`Separator`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedSeparatorStyle {
    /// Divider stroke colour.
    pub color: Rgba,
    /// Divider thickness in logical pixels.
    pub thickness: f32,
    /// Margin applied around the divider along the cross axis.
    pub margin: f32,
    /// Optional explicit length in logical pixels.
    pub length: Option<f32>,
}

/// Pure style-resolution function for [`Separator`].
#[must_use]
pub fn resolve_separator_style(
    theme: &EayTheme,
    overrides: SeparatorStyle,
) -> ResolvedSeparatorStyle {
    ResolvedSeparatorStyle {
        color: overrides.color.unwrap_or(theme.colors.border),
        thickness: overrides.thickness.unwrap_or(BORDER_W).max(0.5),
        margin: overrides.margin.unwrap_or(0.0).max(0.0),
        length: overrides.length,
    }
}

/// Horizontal or vertical hairline divider using `theme.colors.border`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Separator {
    orientation: SeparatorOrientation,
    style: SeparatorStyle,
}

impl Separator {
    /// Creates a new horizontal [`Separator`].
    #[must_use]
    pub const fn horizontal() -> Self {
        Self {
            orientation: SeparatorOrientation::Horizontal,
            style: SeparatorStyle {
                color: None,
                thickness: None,
                margin: None,
                length: None,
            },
        }
    }

    /// Creates a new vertical [`Separator`] with an optional height in logical pixels.
    #[must_use]
    pub const fn vertical() -> Self {
        Self {
            orientation: SeparatorOrientation::Vertical,
            style: SeparatorStyle {
                color: None,
                thickness: None,
                margin: None,
                length: None,
            },
        }
    }

    /// Sets the divider thickness in logical pixels.
    #[must_use]
    pub fn thickness(mut self, thickness: f32) -> Self {
        self.style.thickness = Some(thickness);
        self
    }

    /// Sets outer margin around the divider in logical pixels.
    #[must_use]
    pub fn margin(mut self, margin: f32) -> Self {
        self.style.margin = Some(margin);
        self
    }

    /// Sets an explicit length (width for horizontal, height for vertical).
    #[must_use]
    pub fn length(mut self, length: f32) -> Self {
        self.style.length = Some(length);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: SeparatorStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the separator into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_separator_style(theme, self.style);
        let mut line = div().bg(s.color);
        match self.orientation {
            SeparatorOrientation::Horizontal => {
                line = line.h(s.thickness);
                if let Some(len) = s.length {
                    line = line.w(len);
                } else {
                    line = line.grow(1.0);
                }
            }
            SeparatorOrientation::Vertical => {
                line = line.w(s.thickness);
                if let Some(len) = s.length {
                    line = line.h(len);
                } else {
                    line = line.h(theme.space.lg);
                }
            }
        }
        let line_id = line.build(arena);

        if s.margin <= 0.0 {
            return line_id;
        }

        match self.orientation {
            SeparatorOrientation::Horizontal => {
                div().row().py(s.margin).child(line_id).build(arena)
            }
            SeparatorOrientation::Vertical => div().col().px(s.margin).child(line_id).build(arena),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checkbox_checked_and_indeterminate_should_use_accent_fill() {
        let t = EayTheme::dark();
        let checked = resolve_checkbox_style(
            &t,
            CheckboxState::Checked,
            ControlSize::Md,
            ControlState::default(),
            CheckboxStyle::default(),
        );
        let indet = resolve_checkbox_style(
            &t,
            CheckboxState::Indeterminate,
            ControlSize::Md,
            ControlState::default(),
            CheckboxStyle::default(),
        );
        assert_eq!(checked.box_bg, t.colors.accent);
        assert_eq!(checked.indicator_fg, t.colors.on_accent);
        assert_eq!(indet.box_bg, t.colors.accent);
    }

    #[test]
    fn checkbox_focused_should_apply_focus_ring_and_disabled_should_drop_click() {
        let t = EayTheme::dark();
        let focused = resolve_checkbox_style(
            &t,
            CheckboxState::Unchecked,
            ControlSize::Sm,
            ControlState {
                focused: true,
                disabled: false,
            },
            CheckboxStyle::default(),
        );
        assert_eq!(focused.border, t.colors.focus_ring);
        assert_eq!(focused.border_width, FOCUS_RING_W);
        assert_eq!(focused.box_size, CHECKBOX_SIZE_SM);

        let mut arena = UiArena::default();
        let id = Checkbox::from_bool(true)
            .label("Accept terms")
            .disabled(true)
            .on_click(77)
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[id].on_click, None);
    }

    #[test]
    fn radio_group_should_resolve_focus_and_render_selected_dot() {
        let t = EayTheme::light();
        let s = resolve_radio_group_style(
            &t,
            ControlSize::Lg,
            ControlState {
                focused: true,
                disabled: false,
            },
            RadioGroupStyle::default(),
        );
        assert_eq!(s.active_border, t.colors.focus_ring);
        assert_eq!(s.border_width, FOCUS_RING_W);
        assert_eq!(s.ring_size, RADIO_SIZE_LG);

        let mut arena = UiArena::default();
        let group = RadioGroup::new(
            [RadioItem::new("Alpha", 10), RadioItem::new("Beta", 11)],
            Some(1),
        )
        .orientation(RadioOrientation::Horizontal)
        .build(&mut arena, &t);
        assert_eq!(arena.nodes[group].children.len(), 2);
        let first_row = arena.nodes[group].children[0];
        let second_row = arena.nodes[group].children[1];
        assert_eq!(arena.nodes[first_row].on_click, Some(10));
        assert_eq!(arena.nodes[second_row].on_click, Some(11));
        // Second item's ring has the active dot child; first item's ring does not.
        let first_ring = arena.nodes[first_row].children[0];
        let second_ring = arena.nodes[second_row].children[0];
        assert!(arena.nodes[first_ring].children.is_empty());
        assert_eq!(arena.nodes[second_ring].children.len(), 1);
    }

    #[test]
    fn separator_should_use_theme_border_and_respect_thickness_and_margin() {
        let t = EayTheme::dark();
        let s = resolve_separator_style(
            &t,
            SeparatorStyle {
                thickness: Some(2.0),
                margin: Some(8.0),
                ..Default::default()
            },
        );
        assert_eq!(s.color, t.colors.border);
        assert_eq!(s.thickness, 2.0);
        assert_eq!(s.margin, 8.0);

        let mut arena = UiArena::default();
        let id = Separator::horizontal().margin(6.0).build(&mut arena, &t);
        assert_eq!(arena.nodes[id].style.padding_y, 6.0);
        assert_eq!(arena.nodes[id].children.len(), 1);
    }
}
