//! The Button preview matrix on the Button component page.

#![allow(unused_imports)]
use super::state::PreviewState;
use eayui_components::*;
use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div, text, text_medium};

/// The hero button and the variant, size, and state matrix.
pub(super) fn button_matrix(arena: &mut UiArena, theme: &EayTheme, state: &PreviewState) -> NodeId {
    {
        let icon_sz = match state.size {
            ControlSize::Sm => ButtonSize::IconSm,
            ControlSize::Md => ButtonSize::Icon,
            ControlSize::Lg => ButtonSize::IconLg,
        };
        let make_btn =
            |arena: &mut UiArena, lbl: &str, v: ButtonVariant, act: eayui_core::Action| {
                Button::new(lbl)
                    .variant(v)
                    .size(state.size)
                    .focused(state.control_state.focused)
                    .disabled(state.control_state.disabled)
                    .on_click(act)
                    .build(arena, theme)
            };
        let hero_out = make_btn(
            arena,
            "Button",
            ButtonVariant::Outline,
            eayui_core::Action::from(crate::Msg::Preview(crate::PreviewMsg::Primary)),
        );
        let hero_icon = Button::new("")
            .variant(ButtonVariant::Outline)
            .size(icon_sz)
            .leading_icon(IconKind::ArrowRight)
            .focused(state.control_state.focused)
            .disabled(state.control_state.disabled)
            .on_click(eayui_core::Action::from(crate::Msg::Preview(
                crate::PreviewMsg::Primary,
            )))
            .build(arena, theme);
        let b_pri = make_btn(
            arena,
            "Primary",
            ButtonVariant::Primary,
            eayui_core::Action::from(crate::Msg::Preview(crate::PreviewMsg::Primary)),
        );
        let b_sec = make_btn(
            arena,
            "Secondary",
            ButtonVariant::Secondary,
            eayui_core::Action::from(crate::previews::ACT_PREVIEW_SECONDARY),
        );
        let b_gh = make_btn(
            arena,
            "Ghost",
            ButtonVariant::Ghost,
            eayui_core::Action::from(crate::previews::ACT_PREVIEW_SECONDARY),
        );
        let b_dn = make_btn(
            arena,
            "Destructive",
            ButtonVariant::Danger,
            eayui_core::Action::from(crate::previews::ACT_PREVIEW_SECONDARY),
        );
        let b_ln = make_btn(
            arena,
            "Link",
            ButtonVariant::Link,
            eayui_core::Action::from(crate::previews::ACT_PREVIEW_SECONDARY),
        );
        let top_row = div()
            .row()
            .items_center()
            .gap(theme.space.xs)
            .children([hero_out, hero_icon])
            .build(arena);
        let variants_row = div()
            .row()
            .items_center()
            .gap(theme.space.sm)
            .children([b_pri, b_sec, b_gh, b_dn, b_ln])
            .build(arena);
        let counter = text(
            arena,
            format!("Clicks: {}", state.button_clicks),
            theme.colors.text_muted,
            theme.type_scale.small,
        );
        div()
            .col()
            .items_center()
            .gap(theme.space.md)
            .children([top_row, variants_row, counter])
            .build(arena)
    }
}
