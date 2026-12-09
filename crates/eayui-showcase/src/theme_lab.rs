use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, Card, ControlSize, Switch, TextInput,
};
use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div, text};

use crate::{ACT_THEME_BASE, ShowcaseApp};

impl ShowcaseApp {
    pub(crate) fn build_theme_lab(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let preset_buttons: Vec<NodeId> = self
            .themes
            .iter()
            .enumerate()
            .map(|(idx, preset)| {
                let variant = if idx == self.theme_index {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                };
                Button::new(preset.name)
                    .variant(variant)
                    .size(ControlSize::Sm)
                    .on_click(ACT_THEME_BASE + idx as ActionId)
                    .build(arena, theme)
            })
            .collect();

        let preset_row = div()
            .row()
            .gap(theme.space.sm)
            .children(preset_buttons)
            .build(arena);

        let c = &theme.colors;
        let swatches: [(&str, Rgba); 7] = [
            ("canvas", c.canvas),
            ("surface", c.surface),
            ("elevated", c.elevated),
            ("border", c.border),
            ("accent", c.accent),
            ("on_accent", c.on_accent),
            ("text", c.text),
        ];

        let swatch_nodes: Vec<NodeId> = swatches
            .into_iter()
            .map(|(name, color)| {
                let chip = div()
                    .w(28.0)
                    .h(20.0)
                    .bg(color)
                    .border(1.0, c.border_strong)
                    .rounded(theme.radius.sm)
                    .build(arena);
                let lbl = text(arena, name, c.text_muted, theme.type_scale.caption);
                div()
                    .col()
                    .gap(theme.space.xs)
                    .children([chip, lbl])
                    .build(arena)
            })
            .collect();

        let swatch_strip = div()
            .row()
            .gap(theme.space.md)
            .children(swatch_nodes)
            .build(arena);

        let tokens_card = Card::new("Theme Presets & Color Tokens")
            .subtitle("Switch presets live or inspect semantic monochrome roles")
            .child(preset_row)
            .child(swatch_strip)
            .build(arena, theme);

        let btn_matrix = div()
            .row()
            .gap(theme.space.sm)
            .children([
                Button::new("Primary")
                    .variant(ButtonVariant::Primary)
                    .build(arena, theme),
                Button::new("Secondary")
                    .variant(ButtonVariant::Secondary)
                    .build(arena, theme),
                Button::new("Ghost")
                    .variant(ButtonVariant::Ghost)
                    .build(arena, theme),
                Button::new("Danger")
                    .variant(ButtonVariant::Danger)
                    .build(arena, theme),
                Button::new("Focused")
                    .variant(ButtonVariant::Secondary)
                    .focused(true)
                    .build(arena, theme),
                Button::new("Disabled")
                    .variant(ButtonVariant::Primary)
                    .disabled(true)
                    .build(arena, theme),
            ])
            .build(arena);

        let switch_matrix = div()
            .row()
            .gap(theme.space.lg)
            .children([
                Switch::new("Enabled", true)
                    .size(ControlSize::Sm)
                    .build(arena, theme),
                Switch::new("Focused", false)
                    .focused(true)
                    .build(arena, theme),
                Switch::new("Disabled", true)
                    .disabled(true)
                    .build(arena, theme),
            ])
            .build(arena);

        let input_matrix = div()
            .row()
            .gap(theme.space.md)
            .children([
                TextInput::new("Valid value")
                    .label("Default")
                    .width(180.0)
                    .build(arena, theme),
                TextInput::new("Focus ring")
                    .label("Focused")
                    .focused(true)
                    .width(180.0)
                    .build(arena, theme),
                TextInput::new("Bad path")
                    .label("Invalid")
                    .invalid(true)
                    .hint("Must be absolute")
                    .width(180.0)
                    .build(arena, theme),
            ])
            .build(arena);

        let badge_matrix = div()
            .row()
            .gap(theme.space.sm)
            .children([
                Badge::new("Neutral")
                    .tone(BadgeTone::Neutral)
                    .build(arena, theme),
                Badge::new("Accent")
                    .tone(BadgeTone::Accent)
                    .build(arena, theme),
                Badge::new("Success")
                    .tone(BadgeTone::Success)
                    .build(arena, theme),
                Badge::new("Warning")
                    .tone(BadgeTone::Warning)
                    .build(arena, theme),
                Badge::new("Danger")
                    .tone(BadgeTone::Danger)
                    .build(arena, theme),
            ])
            .build(arena);

        let matrix_card = Card::new("Component State Matrix")
            .subtitle("Buttons, switches, inputs, and badges across interactive states")
            .child(btn_matrix)
            .child(switch_matrix)
            .child(input_matrix)
            .child(badge_matrix)
            .build(arena, theme);

        div()
            .col()
            .gap(theme.space.lg)
            .children([tokens_card, matrix_card])
            .build(arena)
    }
}
