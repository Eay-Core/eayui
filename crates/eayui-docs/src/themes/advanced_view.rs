//! "Advanced Tokens" studio panel: custom accent hex, `theme.toml` import, and
//! chip rows for spacing, type, status colours, shadows, motion, font and charts.

use super::advanced::*;
use crate::{DocsApp, FocusedField};
use eayui_components::{
    AlertBanner, Animate, AnimatePreset, Badge, BadgeTone, Button, ButtonVariant, ControlSize,
    IconKind, Separator, TextArea, TextInput,
};
use eayui_core::{NodeId, Rgba, UiArena, div, text, text_medium, text_semibold, text_weighted};

impl DocsApp {
    /// Renders the Advanced Tokens card under the Visual Theme Studio.
    pub(super) fn render_theme_advanced(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let adv = &self.theme_studio.adv;

        let header = div()
            .col()
            .gap(2.0)
            .children([
                text_semibold(arena, "Advanced Tokens", c.text, t.type_scale.heading),
                text(
                    arena,
                    "Custom accent, theme.toml import, and every non-colour token: spacing, type, status, shadow, motion, font and chart palette.",
                    c.text_muted,
                    t.type_scale.small,
                ),
            ])
            .build(arena);

        // --- Custom accent hex ---
        let hex_focused = self.focused_field == Some(FocusedField::ThemeAccentHex);
        let current_hex = c.accent.to_hex_string();
        let hex_value = if hex_focused || !adv.hex_draft.is_empty() {
            adv.hex_draft.clone()
        } else {
            current_hex
        };
        let hex_input = TextInput::new(hex_value)
            .placeholder("#3E63DD")
            .width(150.0)
            .size(ControlSize::Sm)
            .focused(hex_focused)
            .invalid(adv.hex_error)
            .field_id(crate::fields_bridge::fid(FocusedField::ThemeAccentHex))
            .on_click(crate::Msg::from(crate::page_msg::MiscPageMsg::ThHexFocus))
            .build(arena, t);
        let apply_hex = Button::new("Apply accent")
            .size(ControlSize::Sm)
            .on_click(crate::Msg::from(crate::page_msg::MiscPageMsg::ThHexApply))
            .build(arena, t);
        let swatch = div()
            .w(22.0)
            .h(22.0)
            .bg(c.accent)
            .border(1.0, c.border_strong)
            .rounded(t.radius.sm)
            .build(arena);
        let hex_note = text(
            arena,
            if adv.hex_error {
                "Use #RGB, #RRGGBB or #RRGGBBAA."
            } else {
                "on_accent, hover and subtle are derived automatically."
            },
            if adv.hex_error {
                c.danger
            } else {
                c.text_muted
            },
            t.type_scale.caption,
        );
        let hex_row = div()
            .row()
            .wrap()
            .items_center()
            .gap(t.space.sm)
            .children([swatch, hex_input, apply_hex, hex_note])
            .build(arena);

        // --- Chip rows ---
        let mut rows = vec![
            header,
            Separator::horizontal().build(arena, t),
            label(arena, self, "Custom accent (any hex)"),
            hex_row,
        ];
        for (row, row_title) in ROW_TITLES.iter().enumerate() {
            if row == ROW_SUCCESS {
                rows.push(label(
                    arena,
                    self,
                    "Status colours (success · warning · danger · info)",
                ));
            }
            let title = if (ROW_SUCCESS..=ROW_INFO).contains(&row) {
                None
            } else {
                Some(*row_title)
            };
            rows.push(self.chip_row(arena, row, title));
        }

        // --- Import theme.toml ---
        let import_focused = self.focused_field == Some(FocusedField::ThemeImport);
        let area = TextArea::new(adv.import_draft.as_str())
            .placeholder("Paste a theme.toml here (Cmd/Ctrl+V), then Apply.\nbase = \"zinc-dark\"\n[colors]\naccent = \"#3E63DD\"")
            .min_rows(6)
            .focused(import_focused)
            .invalid(adv.import_error.is_some())
            .field_id(crate::fields_bridge::fid(FocusedField::ThemeImport))
            .on_click(crate::Msg::from(crate::page_msg::MiscPageMsg::ThImportFocus))
            .build(arena, t);
        let import_btns = div()
            .row()
            .wrap()
            .items_center()
            .gap(6.0)
            .children([
                Button::new("Apply theme.toml")
                    .leading_icon(IconKind::Check)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(
                        crate::page_msg::MiscPageMsg::ThImportApply,
                    ))
                    .build(arena, t),
                Button::new("Load current theme")
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(crate::page_msg::MiscPageMsg::ThImportFill))
                    .build(arena, t),
                Button::new("Clear import")
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(
                        crate::page_msg::MiscPageMsg::ThImportClear,
                    ))
                    .build(arena, t),
                Badge::new(if adv.imported.is_some() {
                    "Imported theme active"
                } else {
                    "Studio palette"
                })
                .tone(if adv.imported.is_some() {
                    BadgeTone::Success
                } else {
                    BadgeTone::Neutral
                })
                .build(arena, t),
            ])
            .build(arena);
        rows.push(Separator::horizontal().build(arena, t));
        rows.push(label(arena, self, "Import theme.toml"));
        rows.push(area);
        if let Some(err) = &adv.import_error {
            rows.push(text(arena, err.as_str(), c.danger, t.type_scale.caption));
        }
        rows.push(import_btns);
        rows.push(Separator::horizontal().build(arena, t));
        rows.push(self.render_token_samples(arena));

        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .p(t.space.lg)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children(rows)
            .build(arena)
    }

    fn chip_row(&self, arena: &mut UiArena, row: usize, title: Option<&str>) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let active = self.theme_studio.adv.opts[row];
        let status = (ROW_SUCCESS..=ROW_INFO).contains(&row);
        let chips: Vec<NodeId> = ROW_OPTIONS[row]
            .iter()
            .enumerate()
            .map(|(i, &name)| {
                let on = active == i;
                let mut parts = Vec::new();
                if status && i > 0 {
                    let col = Rgba::hex(STATUS_SWATCHES[row - ROW_SUCCESS][i - 1]);
                    parts.push(
                        div()
                            .w(10.0)
                            .h(10.0)
                            .bg(col)
                            .rounded(t.radius.full)
                            .build(arena),
                    );
                }
                let lbl_color = if on { c.text } else { c.text_secondary };
                parts.push(text_medium(arena, name, lbl_color, t.type_scale.caption));
                div()
                    .row()
                    .shrink_0()
                    .items_center()
                    .gap(6.0)
                    .px(10.0)
                    .py(5.0)
                    .bg(if on { c.elevated } else { c.canvas })
                    .hover_bg(c.hover)
                    .border(
                        if on { 1.5 } else { 1.0 },
                        if on { c.accent } else { c.border },
                    )
                    .rounded(t.radius.md)
                    .on_click(crate::Msg::from(crate::page_msg::MiscPageMsg::ThOptBase(
                        row * 16 + i,
                    )))
                    .children(parts)
                    .build(arena)
            })
            .collect();
        let lead = if status {
            ["Success", "Warning", "Danger", "Info"][row - ROW_SUCCESS]
        } else {
            ""
        };
        let mut col = Vec::new();
        if let Some(title) = title {
            col.push(label(arena, self, title));
        }
        let chips = div().row().wrap().gap(6.0).children(chips).build(arena);
        if status {
            let tag = div()
                .w(64.0)
                .shrink_0()
                .child(text(arena, lead, c.text_muted, t.type_scale.caption))
                .build(arena);
            col.push(
                div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .children([tag, chips])
                    .build(arena),
            );
        } else {
            col.push(chips);
        }
        div().col().w_full().gap(6.0).children(col).build(arena)
    }

    /// Live samples proving every new token is wired: tones, chart, shadow, motion, font.
    fn render_token_samples(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let adv = &self.theme_studio.adv;
        let tones = [
            ("Info", BadgeTone::Info),
            ("Success", BadgeTone::Success),
            ("Warning", BadgeTone::Warning),
            ("Danger", BadgeTone::Danger),
        ];
        let badges: Vec<NodeId> = tones
            .iter()
            .map(|(l, tone)| Badge::new(*l).tone(*tone).build(arena, t))
            .collect();
        let badges = div().row().wrap().gap(6.0).children(badges).build(arena);
        let banner = AlertBanner::new("Heads up", "BadgeTone::Info now uses colors.info.")
            .tone(BadgeTone::Info)
            .build(arena, t);

        let bars: Vec<NodeId> = t
            .colors
            .chart
            .iter()
            .enumerate()
            .map(|(i, &col)| {
                div()
                    .w(18.0)
                    .h(26.0 + 12.0 * ((i * 3 + 1) % 5) as f32)
                    .bg(col)
                    .rounded(t.radius.sm)
                    .build(arena)
            })
            .collect();
        let chart = div()
            .row()
            .items_end()
            .gap(6.0)
            .h(80.0)
            .children(bars)
            .build(arena);

        let shadow_card = |arena: &mut UiArena, name: &str, sh| {
            div()
                .w(84.0)
                .h(56.0)
                .bg(c.elevated)
                .rounded(t.radius.md)
                .box_shadow(sh)
                .items_center()
                .justify_center()
                .child(text(arena, name, c.text_secondary, t.type_scale.caption))
                .build(arena)
        };
        let shadows = [
            shadow_card(arena, "shadow.sm", t.shadow.sm),
            shadow_card(arena, "shadow.md", t.shadow.md),
            shadow_card(arena, "shadow.lg", t.shadow.lg),
        ];
        let shadows = div()
            .row()
            .wrap()
            .gap(t.space.lg)
            .p(8.0)
            .children(shadows)
            .build(arena);

        let mover = div()
            .px(12.0)
            .py(6.0)
            .bg(c.accent)
            .rounded(t.radius.md)
            .child(text_medium(
                arena,
                format!("{} ms", t.motion.normal_ms),
                c.on_accent,
                t.type_scale.small,
            ))
            .build(arena);
        let mover = Animate::new(0x54_484D_0000 + adv.motion_replay, mover)
            .preset(AnimatePreset::SlideRight)
            .motion(t.motion)
            .build(arena);
        let replay = Button::new("Replay motion")
            .leading_icon(IconKind::ArrowRight)
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::from(
                crate::page_msg::MiscPageMsg::ThMotionReplay,
            ))
            .build(arena, t);
        let motion = div()
            .row()
            .items_center()
            .gap(t.space.md)
            .children([replay, mover])
            .build(arena);

        let font = div()
            .col()
            .gap(2.0)
            .children([
                text_weighted(arena, "Heading weight sample", c.text, t.type_scale.label, t.font.heading_weight),
                text(
                    arena,
                    "Body copy wraps with font.line_height so multi-line paragraphs breathe the way your theme says they should.",
                    c.text_muted,
                    t.type_scale.small,
                ),
            ])
            .build(arena);

        let cells = [
            ("Status tones", badges),
            ("Info banner", banner),
            ("colors.chart", chart),
            ("Elevation", shadows),
            ("Motion", motion),
            ("Typography", font),
        ];
        let mut out = vec![label(arena, self, "Live token samples")];
        for (name, node) in cells {
            let tag = text(arena, name, c.text_muted, t.type_scale.caption);
            out.push(
                div()
                    .col()
                    .w_full()
                    .gap(6.0)
                    .children([tag, node])
                    .build(arena),
            );
        }
        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children(out)
            .build(arena)
    }
}

fn label(arena: &mut UiArena, app: &DocsApp, s: &str) -> NodeId {
    let t = &app.theme;
    text_medium(arena, s, t.colors.text_secondary, t.type_scale.caption)
}
