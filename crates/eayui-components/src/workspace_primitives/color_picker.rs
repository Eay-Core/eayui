use eayui_core::Action;
use std::borrow::Cow;

use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, UiArena, div, text_medium, text_mono, text_semibold,
};

use crate::{BORDER_W, FOCUS_RING_W, Icon, IconKind};

/// Formats an [`Rgba`] colour as an uppercase `#RRGGBB` hex string.
#[must_use]
pub fn format_rgba_hex(color: Rgba) -> String {
    let r = (color.r.clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (color.g.clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (color.b.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{r:02X}{g:02X}{b:02X}")
}

/// A named colour swatch inside a [`ColorPicker`].
#[derive(Debug, Clone)]
pub struct ColorSwatch<'a> {
    /// Human-readable swatch name (e.g. `"Zinc"`, `"Cobalt"`, `"Emerald"`).
    pub name: Cow<'a, str>,
    /// Swatch colour value.
    pub color: Rgba,
}

impl<'a> ColorSwatch<'a> {
    /// Creates a new [`ColorSwatch`].
    #[must_use]
    pub fn new(name: impl Into<Cow<'a, str>>, color: Rgba) -> Self {
        Self {
            name: name.into(),
            color,
        }
    }
}

/// Per-instance style overrides for [`ColorPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ColorPickerStyle {
    /// Override outer card background colour.
    pub bg: Option<Rgba>,
    /// Override outer card border colour.
    pub border: Option<Rgba>,
    /// Override swatch tile diameter in logical pixels.
    pub swatch_size: Option<f32>,
}

/// Fully resolved visual properties for [`ColorPicker`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedColorPickerStyle {
    /// Outer container background.
    pub bg: Rgba,
    /// Outer container border.
    pub border: Rgba,
    /// Swatch square size in logical pixels.
    pub swatch_size: f32,
}

/// Pure style-resolution function for [`ColorPicker`].
#[must_use]
pub fn resolve_color_picker_style(
    theme: &EayTheme,
    overrides: ColorPickerStyle,
) -> ResolvedColorPickerStyle {
    let c = &theme.colors;
    ResolvedColorPickerStyle {
        bg: overrides.bg.unwrap_or(c.surface),
        border: overrides.border.unwrap_or(c.border),
        swatch_size: overrides.swatch_size.unwrap_or(28.0).max(18.0),
    }
}

/// Swatch-based [`ColorPicker`] displaying curated theme tokens, active selection ring,
/// and live uppercase `#RRGGBB` monospace readout.
#[derive(Debug, Clone)]
pub struct ColorPicker<'a> {
    swatches: Vec<ColorSwatch<'a>>,
    selected: usize,
    label: Option<Cow<'a, str>>,
    on_select_base: ActionId,
    style: ColorPickerStyle,
}

impl<'a> ColorPicker<'a> {
    /// Creates a new [`ColorPicker`] with `swatches`, active `selected` index, and `on_select`.
    #[must_use]
    pub fn new<M: eayui_core::Message>(
        swatches: impl IntoIterator<Item = ColorSwatch<'a>>,
        selected: usize,
        on_select: impl Fn(usize) -> M + 'static,
    ) -> Self {
        Self {
            swatches: swatches.into_iter().collect(),
            selected,
            label: None,
            on_select_base: eayui_core::indexed(on_select),
            style: ColorPickerStyle::default(),
        }
    }

    /// Sets an optional header label above the swatch grid.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: ColorPickerStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the colour picker into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_color_picker_style(theme, self.style);
        let c = &theme.colors;
        let active = self
            .swatches
            .get(self.selected)
            .or_else(|| self.swatches.first());

        let mut children = Vec::new();
        let a11y_label = self.label.as_deref().unwrap_or("Color picker").to_owned();
        if let Some(lbl) = self.label {
            children.push(text_medium(arena, lbl, c.text, theme.type_scale.small));
        }

        if let Some(cur) = active {
            let preview_dot = div()
                .w(20.0)
                .h(20.0)
                .bg(cur.color)
                .border(BORDER_W, c.border_strong)
                .rounded(theme.radius.sm)
                .build(arena);
            let hex = format_rgba_hex(cur.color);
            let summary = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .px(theme.space.sm)
                .py(theme.space.xs)
                .bg(c.elevated)
                .border(BORDER_W, c.border)
                .rounded(theme.radius.sm)
                .children([
                    div()
                        .row()
                        .items_center()
                        .gap(theme.space.xs)
                        .children([
                            preview_dot,
                            text_semibold(arena, cur.name.as_ref(), c.text, theme.type_scale.small),
                        ])
                        .build(arena),
                    text_mono(arena, hex, c.text_muted, theme.type_scale.caption),
                ])
                .build(arena);
            children.push(summary);
        }

        let tiles: Vec<NodeId> = self
            .swatches
            .iter()
            .enumerate()
            .map(|(idx, sw)| {
                let is_sel = idx == self.selected;
                let mut tile = div()
                    .row()
                    .w(s.swatch_size)
                    .h(s.swatch_size)
                    .items_center()
                    .justify_center()
                    .bg(sw.color)
                    .border(
                        if is_sel { FOCUS_RING_W } else { BORDER_W },
                        if is_sel {
                            c.focus_ring
                        } else {
                            c.border_strong
                        },
                    )
                    .rounded(theme.radius.sm)
                    .on_click(Action::from_id(self.on_select_base + idx as u64))
                    .accessible(
                        eayui_core::Accessible::new(
                            eayui_core::AccessRole::Button,
                            sw.name.as_ref(),
                        )
                        .selected(is_sel),
                    );
                if is_sel {
                    let check_col = if (sw.color.r + sw.color.g + sw.color.b) > 1.65 {
                        Rgba::hex(0x09090B)
                    } else {
                        Rgba::hex(0xFAFAFA)
                    };
                    tile = tile.child(
                        Icon::new(IconKind::Check)
                            .size(12.0)
                            .color(check_col)
                            .build(arena, theme),
                    );
                }
                tile.build(arena)
            })
            .collect();

        children.push(
            div()
                .row()
                .items_center()
                .gap(theme.space.xs)
                .children(tiles)
                .build(arena),
        );

        div()
            .col()
            .gap(theme.space.sm)
            .p(theme.space.md)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(theme.radius.md)
            .accessible(
                eayui_core::Accessible::new(eayui_core::AccessRole::Group, a11y_label).maybe_value(
                    self.swatches
                        .get(self.selected)
                        .map(|sw| sw.name.to_string()),
                ),
            )
            .children(children)
            .build(arena)
    }
}
