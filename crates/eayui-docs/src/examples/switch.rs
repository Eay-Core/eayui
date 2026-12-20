//! Complete shadcn Base-Nova Switch documentation sections for `/docs/components/switch`.

use crate::DocsApp;
use crate::anchors::{
    ANCHOR_SW_CHOICE_CARD, ANCHOR_SW_DESCRIPTION, ANCHOR_SW_DISABLED, ANCHOR_SW_INVALID,
    ANCHOR_SW_RTL, ANCHOR_SW_SIZE,
};
use crate::previews::PreviewState;
use eayui_components::{
    Badge, BadgeTone, ControlSize, FieldError, Separator, Switch, SwitchDirection,
};
use eayui_core::{EayTheme, NodeId, UiArena, div, text, text_mono};

/// Builds the main shadcn Base-Nova `switch-demo` hero preview (`Airplane Mode`)
/// synced with the Preview Stage Control Matrix (Size / Default / Focused / Disabled / Invalid).
pub(crate) fn build_switch_hero_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &PreviewState,
) -> NodeId {
    let sw = Switch::new("Airplane Mode", state.switch_on)
        .size(state.size)
        .state(state.control_state)
        .invalid(state.input_invalid)
        .on_click(crate::Msg::Preview(crate::PreviewMsg::Switch))
        .build(arena, theme);
    let status = Badge::new(if state.switch_on { "On" } else { "Off" })
        .tone(if state.input_invalid {
            BadgeTone::Danger
        } else if state.switch_on {
            BadgeTone::Success
        } else {
            BadgeTone::Neutral
        })
        .build(arena, theme);
    div()
        .row()
        .wrap()
        .items_center()
        .justify_center()
        .gap(theme.space.md)
        .children([sw, status])
        .build(arena)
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
        let frame = self.example_frame(arena, title, desc, body);
        div()
            .col()
            .w_full()
            .anchor(anchor)
            .child(frame)
            .build(arena)
    }

    pub(super) fn examples_switch(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let fd = &self.preview.forms_demo;
        let card_w = (arena.viewport_width - 140.0).clamp(260.0, 420.0);

        // 1. Description (`switch-description`)
        let sw_desc = Switch::new("Share across devices", fd.sw_desc)
            .description("Focus is shared across devices, and turns off when you leave the app.")
            .full_width(true)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Sw(crate::SwMsg::Desc)))
            .build(arena, t);
        let desc_body = div().col().w(card_w).child(sw_desc).build(arena);
        let sec_desc = self.switch_section(
            arena,
            ANCHOR_SW_DESCRIPTION,
            "Description",
            "Pair a Switch with helper description text in a horizontal Field layout where the label sits at inline-start and the toggle aligns to inline-end.",
            desc_body,
        );

        // 2. Choice Card (`switch-choice-card`)
        let card_1 = Switch::new("Share across devices", fd.sw_cards[0])
            .description("Focus is shared across devices, and turns off when you leave the app.")
            .card(true)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Sw(
                crate::demo_msg::SwMsg::Card(0),
            )))
            .build(arena, t);
        let card_2 = Switch::new("Enable notifications", fd.sw_cards[1])
            .description(
                "Receive real-time alerts for workspace builds, mentions, and deployments.",
            )
            .card(true)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Sw(crate::SwMsg::Card(1))))
            .build(arena, t);
        let card_3 = Switch::new("Security emails", fd.sw_cards[2])
            .description("Receive emails about your account security and active sign-in sessions.")
            .card(true)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Sw(crate::SwMsg::Card(2))))
            .build(arena, t);
        let card_body = div()
            .col()
            .w(card_w)
            .gap(t.space.sm)
            .children([card_1, card_2, card_3])
            .build(arena);
        let sec_card = self.switch_section(
            arena,
            ANCHOR_SW_CHOICE_CARD,
            "Choice Card",
            "Card-style selection where `.card(true)` wraps the entire Field so clicking anywhere on the card toggles the switch and highlights the border.",
            card_body,
        );

        // 3. Disabled (`switch-disabled`)
        let dis_off = Switch::new("Disabled", false)
            .disabled(true)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Sw(crate::SwMsg::Desc)))
            .build(arena, t);
        let dis_on = Switch::new("Always-on audit logging", true)
            .description("Managed by organization policy and cannot be turned off.")
            .disabled(true)
            .full_width(true)
            .build(arena, t);
        let dis_body = div()
            .col()
            .w(card_w)
            .gap(t.space.sm)
            .children([dis_off, Separator::horizontal().build(arena, t), dis_on])
            .build(arena);
        let sec_disabled = self.switch_section(
            arena,
            ANCHOR_SW_DISABLED,
            "Disabled",
            "Add `.disabled(true)` to mute the switch track, label, and description while suppressing click events.",
            dis_body,
        );

        // 4. Invalid (`switch-invalid`)
        let is_invalid = !fd.sw_invalid_accepted;
        let inv_sw = Switch::new("Accept terms and conditions", fd.sw_invalid_accepted)
            .description("You must accept the terms and conditions to continue.")
            .invalid(is_invalid)
            .full_width(true)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Sw(crate::SwMsg::Invalid)))
            .build(arena, t);
        let mut inv_nodes = vec![inv_sw];
        if is_invalid {
            inv_nodes.push(
                FieldError::new("Please enable this switch to acknowledge the terms.")
                    .build(arena, t),
            );
        } else {
            inv_nodes.push(
                Badge::new("Terms accepted")
                    .tone(BadgeTone::Success)
                    .build(arena, t),
            );
        }
        let inv_body = div()
            .col()
            .w(card_w)
            .gap(t.space.xs)
            .children(inv_nodes)
            .build(arena);
        let sec_invalid = self.switch_section(
            arena,
            ANCHOR_SW_INVALID,
            "Invalid",
            "Add `.invalid(true)` for `aria-invalid` / `data-invalid` danger ring and label styling; toggle the switch on to clear the validation error.",
            inv_body,
        );

        // 5. Size (`switch-sizes`)
        let sz_sm = Switch::new("Small", fd.sw_sizes[0])
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Sw(
                crate::demo_msg::SwMsg::Size(0),
            )))
            .build(arena, t);
        let sz_md = Switch::new("Default", fd.sw_sizes[1])
            .size(ControlSize::Md)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Sw(crate::SwMsg::Size(1))))
            .build(arena, t);
        let sz_lg = Switch::new("Large", fd.sw_sizes[2])
            .size(ControlSize::Lg)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Sw(crate::SwMsg::Size(2))))
            .build(arena, t);
        let sz_row = div()
            .row()
            .wrap()
            .items_center()
            .justify_center()
            .gap(t.space.lg)
            .children([sz_sm, sz_md, sz_lg])
            .build(arena);
        let sz_caption = text(
            arena,
            "ControlSize::Sm (28x16), ControlSize::Md (36x20), and ControlSize::Lg (44x24) scale track, knob, and typography together.",
            c.text_muted,
            t.type_scale.caption,
        );
        let sz_body = div()
            .col()
            .items_center()
            .gap(t.space.sm)
            .children([sz_row, sz_caption])
            .build(arena);
        let sec_size = self.switch_section(
            arena,
            ANCHOR_SW_SIZE,
            "Size",
            "Use `.size(ControlSize::Sm | Md | Lg)` to change the physical dimensions of the switch track and thumb.",
            sz_body,
        );

        // 6. RTL (`switch-rtl`)
        let rtl_basic = Switch::new("Airplane Mode (RTL)", fd.sw_rtl[0])
            .direction(SwitchDirection::Rtl)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Sw(
                crate::demo_msg::SwMsg::Rtl(0),
            )))
            .build(arena, t);
        let rtl_desc = Switch::new("Share across devices (RTL)", fd.sw_rtl[1])
            .description("Knob starts on the right and slides right-to-left when toggled on.")
            .direction(SwitchDirection::Rtl)
            .full_width(true)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Sw(crate::SwMsg::Rtl(1))))
            .build(arena, t);
        let rtl_card = Switch::new("Enable notifications (RTL)", fd.sw_rtl[2])
            .description("Clickable Choice Card with right-aligned typography and mirrored track.")
            .card(true)
            .direction(SwitchDirection::Rtl)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Sw(crate::SwMsg::Rtl(2))))
            .build(arena, t);
        let rtl_code = text_mono(
            arena,
            "Switch::new(\"Airplane Mode\", on).direction(SwitchDirection::Rtl)",
            c.text_muted,
            11.0,
        );
        let rtl_body = div()
            .col()
            .w(card_w)
            .items_end()
            .gap(t.space.sm)
            .children([rtl_basic, rtl_desc, rtl_card, rtl_code])
            .build(arena);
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
