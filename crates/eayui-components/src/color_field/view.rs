//! [`ColorField`] builder and its four layouts.

use std::borrow::Cow;

use eayui_core::{
    ActionId, CursorStyle, EayTheme, NodeId, Rgba, UiArena, div, text_medium, text_mono,
};

use super::parts::{alpha_track, channel_track, hue_track, preview_chip, sv_area};
use super::*;
use crate::{BORDER_W, FOCUS_RING_W, Icon, IconKind};

/// Layout of a [`ColorField`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColorFieldVariant {
    /// Saturation/value area, hue + alpha tracks, readout and swatches.
    #[default]
    Panel,
    /// Narrow card: small SV area and hue track (alpha optional), no swatch grid.
    Compact,
    /// Preview bar plus R / G / B (and alpha) channel sliders.
    Sliders,
    /// Trigger chip that opens a floating `Panel` when `open`.
    Popover,
}

/// Per-instance style overrides for [`ColorField`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ColorFieldStyle {
    /// Card background.
    pub bg: Option<Rgba>,
    /// Card border.
    pub border: Option<Rgba>,
    /// Card corner radius.
    pub radius: Option<f32>,
}

/// Resolved visual properties for [`ColorField`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedColorFieldStyle {
    /// Card background.
    pub bg: Rgba,
    /// Card border.
    pub border: Rgba,
    /// Card corner radius.
    pub radius: f32,
    /// Inner padding.
    pub pad: f32,
    /// Gap between rows.
    pub gap: f32,
}

/// Pure style resolution for [`ColorField`].
#[must_use]
pub fn resolve_color_field_style(
    theme: &EayTheme,
    overrides: ColorFieldStyle,
) -> ResolvedColorFieldStyle {
    ResolvedColorFieldStyle {
        bg: overrides.bg.unwrap_or(theme.colors.surface),
        border: overrides.border.unwrap_or(theme.colors.border),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
        pad: theme.space.md,
        gap: theme.space.md,
    }
}

/// HSV colour picker. Controlled: pass the current colour and apply the
/// emitted actions (or use [`ColorFieldState`]).
///
/// ```ignore
/// ColorField::new(state.color, ACT_COLOR)
///     .variant(ColorFieldVariant::Panel)
///     .format(state.format)
///     .swatches([Rgba::hex(0x3B82F6), Rgba::hex(0x10B981)])
///     .build(arena, theme)
/// ```
#[derive(Debug, Clone)]
pub struct ColorField<'a> {
    color: HsvColor,
    base: ActionId,
    variant: ColorFieldVariant,
    format: ColorFormat,
    alpha: bool,
    open: bool,
    width: Option<f32>,
    label: Option<Cow<'a, str>>,
    swatches: Vec<Rgba>,
    style: ColorFieldStyle,
}

impl<'a> ColorField<'a> {
    /// Creates a field showing `color`; its actions are `make(i)` for each control `i` (see module docs).
    #[must_use]
    pub fn new<M: eayui_core::Message>(
        color: HsvColor,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        Self {
            color,
            base: eayui_core::indexed(make),
            variant: ColorFieldVariant::Panel,
            format: ColorFormat::Hex,
            alpha: true,
            open: false,
            width: None,
            label: None,
            swatches: Vec::new(),
            style: ColorFieldStyle::default(),
        }
    }

    /// Selects the layout.
    #[must_use]
    pub fn variant(mut self, variant: ColorFieldVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Readout format (clicking the readout emits `base + COLOR_FIELD_FORMAT`).
    #[must_use]
    pub fn format(mut self, format: ColorFormat) -> Self {
        self.format = format;
        self
    }

    /// Shows the alpha track (default `true`).
    #[must_use]
    pub fn alpha(mut self, alpha: bool) -> Self {
        self.alpha = alpha;
        self
    }

    /// Popover variant: whether the floating panel is shown.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Card width in logical pixels (defaults: Panel 248, Compact 208, Sliders 260).
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(160.0));
        self
    }

    /// Optional label above the picker.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Preset swatches (max 32); swatch `i` emits `base + COLOR_FIELD_SWATCH + i`.
    #[must_use]
    pub fn swatches(mut self, swatches: impl IntoIterator<Item = Rgba>) -> Self {
        self.swatches = swatches.into_iter().take(32).collect();
        self
    }

    /// Applies style overrides.
    #[must_use]
    pub fn style(mut self, style: ColorFieldStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the picker into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_color_field_style(theme, self.style);
        let body = match self.variant {
            ColorFieldVariant::Popover => return self.build_popover(arena, theme, s),
            ColorFieldVariant::Panel => {
                self.panel_rows(arena, theme, self.width.unwrap_or(248.0), s)
            }
            ColorFieldVariant::Compact => {
                self.compact_rows(arena, theme, self.width.unwrap_or(208.0), s)
            }
            ColorFieldVariant::Sliders => {
                self.slider_rows(arena, theme, self.width.unwrap_or(260.0), s)
            }
        };
        self.card(arena, theme, s, body)
    }

    fn inner(&self, w: f32, s: ResolvedColorFieldStyle) -> f32 {
        w - 2.0 * s.pad
    }

    fn card(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        s: ResolvedColorFieldStyle,
        mut rows: Vec<NodeId>,
    ) -> NodeId {
        if let Some(label) = &self.label {
            let l = text_medium(
                arena,
                label.as_ref(),
                theme.colors.text,
                theme.type_scale.small,
            );
            rows.insert(0, l);
        }
        div()
            .col()
            .shrink_0()
            .gap(s.gap)
            .p(s.pad)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .children(rows)
            .build(arena)
    }

    fn panel_rows(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        w: f32,
        s: ResolvedColorFieldStyle,
    ) -> Vec<NodeId> {
        let iw = self.inner(w, s);
        let b = self.base;
        let area = sv_area(
            arena,
            theme,
            self.color,
            iw,
            (iw * 0.62).round(),
            b + COLOR_FIELD_SV,
        );
        let track_w = iw - 40.0;
        let mut tracks = vec![hue_track(
            arena,
            theme,
            self.color,
            track_w,
            b + COLOR_FIELD_HUE,
        )];
        if self.alpha {
            tracks.push(alpha_track(
                arena,
                theme,
                self.color,
                track_w,
                b + COLOR_FIELD_ALPHA,
            ));
        }
        let chip = preview_chip(arena, theme, self.color, 30.0, 30.0, theme.radius.full);
        let tracks = div()
            .col()
            .gap(theme.space.sm)
            .children(tracks)
            .build(arena);
        let row = div()
            .row()
            .items_center()
            .gap(10.0)
            .children([chip, tracks])
            .build(arena);
        let mut rows = vec![area, row, self.readout(arena, theme)];
        if !self.swatches.is_empty() {
            rows.push(self.swatch_grid(arena, theme, iw));
        }
        rows
    }

    fn compact_rows(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        w: f32,
        s: ResolvedColorFieldStyle,
    ) -> Vec<NodeId> {
        let iw = self.inner(w, s);
        let b = self.base;
        let mut rows = vec![
            sv_area(
                arena,
                theme,
                self.color,
                iw,
                (iw * 0.55).round(),
                b + COLOR_FIELD_SV,
            ),
            hue_track(arena, theme, self.color, iw, b + COLOR_FIELD_HUE),
        ];
        if self.alpha {
            rows.push(alpha_track(
                arena,
                theme,
                self.color,
                iw,
                b + COLOR_FIELD_ALPHA,
            ));
        }
        rows.push(self.readout(arena, theme));
        rows
    }

    fn slider_rows(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        w: f32,
        s: ResolvedColorFieldStyle,
    ) -> Vec<NodeId> {
        let iw = self.inner(w, s);
        let b = self.base;
        let rgba = self.color.to_rgba();
        let bar = preview_chip(arena, theme, self.color, iw, 40.0, theme.radius.md);
        let mut rows = vec![bar];
        let track_w = iw - 56.0;
        let chans = [
            ("R", rgba.r, COLOR_FIELD_RED),
            ("G", rgba.g, COLOR_FIELD_GREEN),
            ("B", rgba.b, COLOR_FIELD_BLUE),
        ];
        for (i, (name, value, off)) in chans.into_iter().enumerate() {
            let track = channel_track(arena, theme, self.color, i, track_w, b + off);
            let v = format!("{}", (value.clamp(0.0, 1.0) * 255.0).round() as u8);
            rows.push(self.slider_row(arena, theme, name, track, v));
        }
        if self.alpha {
            let track = alpha_track(arena, theme, self.color, track_w, b + COLOR_FIELD_ALPHA);
            let v = format!("{:.0}%", self.color.a * 100.0);
            rows.push(self.slider_row(arena, theme, "A", track, v));
        }
        rows.push(self.readout(arena, theme));
        if !self.swatches.is_empty() {
            rows.push(self.swatch_grid(arena, theme, iw));
        }
        rows
    }

    fn slider_row(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        name: &str,
        track: NodeId,
        value: String,
    ) -> NodeId {
        let c = &theme.colors;
        let tag = div()
            .w(14.0)
            .shrink_0()
            .child(text_mono(
                arena,
                name,
                c.text_muted,
                theme.type_scale.caption,
            ))
            .build(arena);
        let val = div()
            .w(34.0)
            .shrink_0()
            .items_end()
            .child(text_mono(
                arena,
                value,
                c.text_secondary,
                theme.type_scale.caption,
            ))
            .build(arena);
        div()
            .row()
            .items_center()
            .gap(4.0)
            .children([tag, track, val])
            .build(arena)
    }

    /// Format badge + value; clicking cycles the format.
    fn readout(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let fmt = div()
            .px(6.0)
            .py(2.0)
            .rounded(theme.radius.sm)
            .bg(c.hover)
            .child(text_mono(
                arena,
                self.format.label(),
                c.text_secondary,
                theme.type_scale.caption,
            ))
            .build(arena);
        let value = text_mono(
            arena,
            self.color.format(self.format),
            c.text,
            theme.type_scale.small,
        );
        let cycle = Icon::new(IconKind::ChevronDown)
            .size(12.0)
            .color(c.text_muted)
            .build(arena, theme);
        let left = div()
            .row()
            .items_center()
            .gap(8.0)
            .children([fmt, value])
            .build(arena);
        div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(theme.space.sm)
            .py(6.0)
            .bg(c.elevated)
            .hover_bg(c.hover)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.md)
            .cursor(CursorStyle::Pointer)
            .on_click(Action::from_id(self.base + COLOR_FIELD_FORMAT))
            .accessible(
                eayui_core::Accessible::new(
                    eayui_core::AccessRole::Button,
                    format!("Color format: {}", self.format.label()),
                )
                .value(self.color.format(self.format)),
            )
            .children([left, cycle])
            .build(arena)
    }

    fn swatch_grid(&self, arena: &mut UiArena, theme: &EayTheme, iw: f32) -> NodeId {
        let c = &theme.colors;
        let size = 20.0;
        let current = self.color.to_rgba();
        let tiles: Vec<NodeId> = self
            .swatches
            .iter()
            .enumerate()
            .map(|(i, &sw)| {
                let d =
                    (sw.r - current.r).abs() + (sw.g - current.g).abs() + (sw.b - current.b).abs();
                let on = d < 0.02;
                div()
                    .w(size)
                    .h(size)
                    .shrink_0()
                    .bg(sw)
                    .border(
                        if on { FOCUS_RING_W } else { BORDER_W },
                        if on { c.focus_ring } else { c.border_strong },
                    )
                    .rounded(theme.radius.sm)
                    .cursor(CursorStyle::Pointer)
                    .on_click(Action::from_id(
                        self.base + COLOR_FIELD_SWATCH + i as ActionId,
                    ))
                    .accessible(
                        eayui_core::Accessible::new(
                            eayui_core::AccessRole::Button,
                            crate::format_rgba_hex(sw),
                        )
                        .selected(on),
                    )
                    .build(arena)
            })
            .collect();
        div()
            .row()
            .wrap()
            .w(iw)
            .gap(6.0)
            .children(tiles)
            .build(arena)
    }

    fn build_popover(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        s: ResolvedColorFieldStyle,
    ) -> NodeId {
        let c = &theme.colors;
        let chip = preview_chip(arena, theme, self.color, 18.0, 18.0, theme.radius.sm);
        let hex = text_mono(
            arena,
            self.color.format(ColorFormat::Hex),
            c.text,
            theme.type_scale.small,
        );
        let chevron = Icon::new(if self.open {
            IconKind::ChevronUp
        } else {
            IconKind::ChevronDown
        })
        .size(12.0)
        .color(c.text_muted)
        .build(arena, theme);
        let mut trigger_kids = vec![chip, hex, chevron];
        if let Some(label) = &self.label {
            let l = text_medium(
                arena,
                label.as_ref(),
                c.text_secondary,
                theme.type_scale.small,
            );
            trigger_kids.insert(0, l);
        }
        let trigger = div()
            .row()
            .items_center()
            .gap(8.0)
            .h(34.0)
            .px(10.0)
            .bg(c.elevated)
            .hover_bg(c.hover)
            .border(BORDER_W, if self.open { c.focus_ring } else { c.border })
            .rounded(theme.radius.md)
            .cursor(CursorStyle::Pointer)
            .on_click(Action::from_id(self.base + COLOR_FIELD_TOGGLE))
            .accessible(
                eayui_core::Accessible::new(
                    eayui_core::AccessRole::Button,
                    self.label.as_deref().unwrap_or("Choose color"),
                )
                .value(self.color.format(ColorFormat::Hex))
                .expanded(self.open),
            )
            .children(trigger_kids)
            .build(arena);
        let mut kids = vec![trigger];
        if self.open {
            let w = self.width.unwrap_or(248.0);
            let rows = self.panel_rows(arena, theme, w, s);
            let panel = div()
                .col()
                .w(w)
                .gap(s.gap)
                .p(s.pad)
                .bg(s.bg)
                .border(BORDER_W, s.border)
                .rounded(s.radius)
                .box_shadow(theme.shadow.lg)
                .blocks_pointer()
                .children(rows)
                .build(arena);
            let floating = div()
                .absolute()
                .inset(Some(40.0), None, None, Some(0.0))
                .z_index(crate::POPOVER_Z_INDEX)
                .child(panel)
                .build(arena);
            kids.push(floating);
        }
        div().col().shrink_0().children(kids).build(arena)
    }
}
