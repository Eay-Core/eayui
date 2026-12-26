//! The Button preview matrix on the Button component page.

#![allow(unused_imports)]
use super::state::PreviewState;
use eayui_components::ui;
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
                ui!(arena, theme =>
                    Button(
                        lbl,
                        variant: v,
                        size: state.size,
                        focused: state.control_state.focused,
                        disabled: state.control_state.disabled,
                        on_click: act,
                    )
                )
            };
        ui!(arena, theme =>
            Column(
                w_full,
                items_center,
                gap: theme.space.md,
                children: [
                    Row(
                        items_center,
                        gap: theme.space.xs,
                        children: [
                            make_btn(
                                arena,
                                "Button",
                                ButtonVariant::Outline,
                                eayui_core::Action::from(crate::Msg::Preview(
                                    crate::PreviewMsg::Primary,
                                )),
                            ),
                            Button(
                                "",
                                a11y_label: "Continue",
                                variant: ButtonVariant::Outline,
                                size: icon_sz,
                                leading_icon: IconKind::ArrowRight,
                                focused: state.control_state.focused,
                                disabled: state.control_state.disabled,
                                on_click: eayui_core::Action::from(crate::Msg::Preview(
                                    crate::PreviewMsg::Primary,
                                )),
                            ),
                        ],
                    ),
                    Row(
                        w_full,
                        wrap,
                        items_center,
                        justify_center,
                        gap: theme.space.sm,
                        children: [
                            make_btn(
                                arena,
                                "Primary",
                                ButtonVariant::Primary,
                                eayui_core::Action::from(crate::Msg::Preview(
                                    crate::PreviewMsg::Primary,
                                )),
                            ),
                            make_btn(
                                arena,
                                "Secondary",
                                ButtonVariant::Secondary,
                                crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                            make_btn(
                                arena,
                                "Ghost",
                                ButtonVariant::Ghost,
                                crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                            make_btn(
                                arena,
                                "Destructive",
                                ButtonVariant::Danger,
                                crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                            make_btn(
                                arena,
                                "Link",
                                ButtonVariant::Link,
                                crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                        ],
                    ),
                    Text(
                        format!("Clicks: {}", state.button_clicks),
                        color: theme.colors.text_muted,
                        size: theme.type_scale.small,
                    ),
                ],
            )
        )
    }
}
