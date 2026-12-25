//! Complete shadcn Base-Nova Switch documentation sections for `/docs/components/switch`.

use crate::DocsApp;
use crate::anchors::{
    ANCHOR_SW_CHOICE_CARD, ANCHOR_SW_DESCRIPTION, ANCHOR_SW_DISABLED, ANCHOR_SW_INVALID,
    ANCHOR_SW_RTL, ANCHOR_SW_SIZE,
};
use crate::previews::PreviewState;
use eayui_components::{
    Badge, BadgeTone, ControlSize, FieldError, Separator, Switch, SwitchDirection, ui,
};
use eayui_core::{EayTheme, NodeId, UiArena};

/// Builds the main shadcn Base-Nova `switch-demo` hero preview (`Airplane Mode`)
/// synced with the Preview Stage Control Matrix (Size / Default / Focused / Disabled / Invalid).
pub(crate) fn build_switch_hero_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &PreviewState,
) -> NodeId {
    ui!(arena, theme =>
        Row(
            wrap,
            items_center,
            justify_center,
            gap: theme.space.md,
            children: [
                Switch(
                    "Airplane Mode",
                    state.switch_on,
                    size: state.size,
                    state: state.control_state,
                    invalid: state.input_invalid,
                    on_click: crate::Msg::Preview(crate::PreviewMsg::Switch),
                ),
                Badge(
                    if state.switch_on { "On" } else { "Off" },
                    tone: if state.input_invalid {
                        BadgeTone::Danger
                    } else if state.switch_on {
                        BadgeTone::Success
                    } else {
                        BadgeTone::Neutral
                    },
                ),
            ],
        )
    )
}

impl DocsApp {
    fn switch_section(
        &self,
        arena: &mut UiArena,
        anchor: u64,
        title: &str,
        desc: &str,
        body: NodeId,
    ) -> NodeId {
        ui!(arena =>
            Column(
                w_full,
                anchor: anchor,
                child: self.example_frame(arena, title, desc, body),
            )
        )
    }

    pub(super) fn examples_switch(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let fd = &self.preview.forms_demo;
        let card_w = (arena.viewport_width - 140.0).clamp(260.0, 420.0);

        // 1. Description (`switch-description`)
        let sw_desc = ui!(arena, t =>
            Switch(
                "Share across devices",
                fd.sw_desc,
                description: "Focus is shared across devices, and turns off when you leave the app.",
                full_width: true,
                on_click: crate::Msg::Demo(crate::DemoMsg::Sw(crate::SwMsg::Desc)),
            )
        );
        let desc_body = ui!(arena, t => Column(w: card_w, child: sw_desc));
        let sec_desc = self.switch_section(
            arena,
            ANCHOR_SW_DESCRIPTION,
            "Description",
            "Pair a Switch with helper description text in a horizontal Field layout where the label sits at inline-start and the toggle aligns to inline-end.",
            desc_body,
        );
        let card_body = ui!(arena, t =>
            Column(
                w: card_w,
                gap: t.space.sm,
                children: [
                    // 2. Choice Card (`switch-choice-card`)
                    Switch(
                        "Share across devices",
                        fd.sw_cards[0],
                        description: "Focus is shared across devices, and turns off when you leave the app.",
                        card: true,
                        on_click: crate::Msg::Demo(crate::DemoMsg::Sw(crate::demo_msg::SwMsg::Card(0))),
                    ),
                    Switch(
                        "Enable notifications",
                        fd.sw_cards[1],
                        description: "Receive real-time alerts for workspace builds, mentions, and deployments.",
                        card: true,
                        on_click: crate::Msg::Demo(crate::DemoMsg::Sw(crate::SwMsg::Card(1))),
                    ),
                    Switch(
                        "Security emails",
                        fd.sw_cards[2],
                        description: "Receive emails about your account security and active sign-in sessions.",
                        card: true,
                        on_click: crate::Msg::Demo(crate::DemoMsg::Sw(crate::SwMsg::Card(2))),
                    ),
                ],
            )
        );
        let sec_card = self.switch_section(
            arena,
            ANCHOR_SW_CHOICE_CARD,
            "Choice Card",
            "Card-style selection where `.card(true)` wraps the entire Field so clicking anywhere on the card toggles the switch and highlights the border.",
            card_body,
        );
        let dis_body = ui!(arena, t =>
            Column(
                w: card_w,
                gap: t.space.sm,
                children: [
                    // 3. Disabled (`switch-disabled`)
                    Switch(
                        "Disabled",
                        false,
                        disabled: true,
                        on_click: crate::Msg::Demo(crate::DemoMsg::Sw(crate::SwMsg::Desc)),
                    ),
                    Separator::horizontal(),
                    Switch(
                        "Always-on audit logging",
                        true,
                        description: "Managed by organization policy and cannot be turned off.",
                        disabled: true,
                        full_width: true,
                    ),
                ],
            )
        );
        let sec_disabled = self.switch_section(
            arena,
            ANCHOR_SW_DISABLED,
            "Disabled",
            "Add `.disabled(true)` to mute the switch track, label, and description while suppressing click events.",
            dis_body,
        );

        // 4. Invalid (`switch-invalid`)
        let is_invalid = !fd.sw_invalid_accepted;
        let inv_body = ui!(arena, t =>
            Column(
                w: card_w,
                gap: t.space.xs,
                children: [
                    Switch(
                        "Accept terms and conditions",
                        fd.sw_invalid_accepted,
                        description: "You must accept the terms and conditions to continue.",
                        invalid: is_invalid,
                        full_width: true,
                        on_click: crate::Msg::Demo(crate::DemoMsg::Sw(crate::SwMsg::Invalid)),
                    ),
                    if is_invalid {
                        FieldError("Please enable this switch to acknowledge the terms.")
                    } else {
                        Badge("Terms accepted", tone: BadgeTone::Success)
                    }
                ],
            )
        );
        let sec_invalid = self.switch_section(
            arena,
            ANCHOR_SW_INVALID,
            "Invalid",
            "Add `.invalid(true)` for `aria-invalid` / `data-invalid` danger ring and label styling; toggle the switch on to clear the validation error.",
            inv_body,
        );
        let sz_body = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.sm,
                children: [
                    Row(
                        wrap,
                        items_center,
                        justify_center,
                        gap: t.space.lg,
                        children: [
                            // 5. Size (`switch-sizes`)
                            Switch(
                                "Small",
                                fd.sw_sizes[0],
                                size: ControlSize::Sm,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Sw(
                                    crate::demo_msg::SwMsg::Size(0),
                                )),
                            ),
                            Switch(
                                "Default",
                                fd.sw_sizes[1],
                                size: ControlSize::Md,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Sw(crate::SwMsg::Size(1))),
                            ),
                            Switch(
                                "Large",
                                fd.sw_sizes[2],
                                size: ControlSize::Lg,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Sw(crate::SwMsg::Size(2))),
                            ),
                        ],
                    ),
                    Text(
                        "ControlSize::Sm (28x16), ControlSize::Md (36x20), and ControlSize::Lg (44x24) scale track, knob, and typography together.",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                    ),
                ],
            )
        );
        let sec_size = self.switch_section(
            arena,
            ANCHOR_SW_SIZE,
            "Size",
            "Use `.size(ControlSize::Sm | Md | Lg)` to change the physical dimensions of the switch track and thumb.",
            sz_body,
        );
        let rtl_body = ui!(arena, t =>
            Column(
                w: card_w,
                items_end,
                gap: t.space.sm,
                children: [
                    // 6. RTL (`switch-rtl`)
                    Switch(
                        "Airplane Mode (RTL)",
                        fd.sw_rtl[0],
                        direction: SwitchDirection::Rtl,
                        on_click: crate::Msg::Demo(crate::DemoMsg::Sw(crate::demo_msg::SwMsg::Rtl(0))),
                    ),
                    Switch(
                        "Share across devices (RTL)",
                        fd.sw_rtl[1],
                        description: "Knob starts on the right and slides right-to-left when toggled on.",
                        direction: SwitchDirection::Rtl,
                        full_width: true,
                        on_click: crate::Msg::Demo(crate::DemoMsg::Sw(crate::SwMsg::Rtl(1))),
                    ),
                    Switch(
                        "Enable notifications (RTL)",
                        fd.sw_rtl[2],
                        description: "Clickable Choice Card with right-aligned typography and mirrored track.",
                        card: true,
                        direction: SwitchDirection::Rtl,
                        on_click: crate::Msg::Demo(crate::DemoMsg::Sw(crate::SwMsg::Rtl(2))),
                    ),
                    Text(
                        "Switch::new(\"Airplane Mode\", on).direction(SwitchDirection::Rtl)",
                        color: c.text_muted,
                        size: 11.0,
                        family: Mono,
                    ),
                ],
            )
        );
        let sec_rtl = self.switch_section(
            arena,
            ANCHOR_SW_RTL,
            "RTL",
            "Right-to-left switch composition reversing label/track order, text alignment, and spring knob travel direction.",
            rtl_body,
        );

        vec![
            sec_desc,
            sec_card,
            sec_disabled,
            sec_invalid,
            sec_size,
            sec_rtl,
        ]
    }
}
