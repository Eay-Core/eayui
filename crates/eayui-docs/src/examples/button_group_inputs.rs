//! ButtonGroup docs sections 9–14 (input, input group, dropdown, select, popover, RTL).

use crate::DocsApp;
use crate::anchors::{
    ANCHOR_BG_DROPDOWN, ANCHOR_BG_INPUT, ANCHOR_BG_INPUT_GROUP, ANCHOR_BG_POPOVER, ANCHOR_BG_RTL,
    ANCHOR_BG_SELECT,
};
use eayui_components::{
    Button, ButtonDirection, ButtonGroup, ButtonGroupDirection, ButtonSize, ButtonVariant,
    ControlSize, DropdownMenu, IconKind, InputGroup, MenuItem, Popover, Select, SelectOption,
    TextInput,
};
use eayui_core::{NodeId, UiArena, div, text, text_mono, text_semibold};

impl DocsApp {
    pub(super) fn examples_button_group_inputs(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let st = &self.preview;

        // 9. Input
        let search_inp = TextInput::new("")
            .placeholder("Search...")
            .size(ControlSize::Sm)
            .build(arena, t);
        let search_wrap = div().w(200.0).child(search_inp).build(arena);
        let search_btn = Button::new("")
            .a11y_label("Search")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::IconSm)
            .leading_icon(IconKind::Search)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
            .build(arena, t);
        let input_grp = ButtonGroup::new([search_wrap, search_btn])
            .auto_dividers(false)
            .build(arena, t);
        let sec_input = self.bg_section(
            arena,
            ANCHOR_BG_INPUT,
            "Input",
            "Wrap a TextInput together with an action Button inside ButtonGroup.",
            input_grp,
        );

        // 10. Input Group
        let add_btn = ButtonGroup::new([Button::new("")
            .a11y_label("Add attachment")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconSm)
            .leading_icon(IconKind::Plus)
            .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
            .build(arena, t)])
        .build(arena, t);
        let msg_in = TextInput::new("")
            .placeholder("Send a message...")
            .size(ControlSize::Sm)
            .build(arena, t);
        let msg_group = InputGroup::new(msg_in)
            .leading_icon(IconKind::Sparkles)
            .trailing(
                Button::new("Send")
                    .variant(ButtonVariant::Primary)
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
                    .build(arena, t),
            )
            .width(260.0)
            .build(arena, t);
        let ig_nested = ButtonGroup::new([add_btn, msg_group])
            .nested(true)
            .build(arena, t);
        let sec_ig = self.bg_section(
            arena,
            ANCHOR_BG_INPUT_GROUP,
            "Input Group",
            "Combine a nested ButtonGroup with InputGroup for rich chat or command composer bars.",
            ig_nested,
        );

        // 11. Dropdown Menu
        let dd_follow = Button::new("Follow")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
            .build(arena, t);
        let dd_menu = DropdownMenu::new(
            "More",
            [
                MenuItem::new(
                    "Mute Conversation",
                    crate::Msg::Preview(crate::PreviewMsg::DropdownToggle),
                ),
                MenuItem::new(
                    "Mark as Read",
                    crate::Msg::Preview(crate::PreviewMsg::DropdownToggle),
                ),
                MenuItem::new(
                    "Add to List",
                    crate::Msg::Preview(crate::PreviewMsg::DropdownToggle),
                ),
                MenuItem::new(
                    "Delete Conversation",
                    crate::Msg::Preview(crate::PreviewMsg::DropdownToggle),
                )
                .destructive(true),
            ],
        )
        .open(st.dropdown_open)
        .on_toggle(crate::Msg::Preview(crate::PreviewMsg::DropdownToggle))
        .on_dismiss(crate::Msg::Preview(crate::PreviewMsg::DropdownToggle))
        .build(arena, t);
        let dd_grp = ButtonGroup::new([dd_follow, dd_menu])
            .auto_dividers(false)
            .build(arena, t);
        let sec_dd = self.bg_section(
            arena,
            ANCHOR_BG_DROPDOWN,
            "Dropdown Menu",
            "Pair a primary button with an interactive DropdownMenu for overflow actions.",
            dd_grp,
        );

        // 12. Select
        let currency_sel = Select::new(
            [
                SelectOption::new(
                    "$ USD",
                    crate::Msg::Preview(crate::PreviewMsg::SelectOpt(0)),
                ),
                SelectOption::new("EUR", crate::Msg::Preview(crate::PreviewMsg::SelectOpt(1))),
                SelectOption::new("GBP", crate::Msg::Preview(crate::PreviewMsg::SelectOpt(2))),
            ],
            st.select_selected,
        )
        .open(st.select_open)
        .size(ControlSize::Sm)
        .on_toggle(crate::Msg::Preview(crate::PreviewMsg::SelectToggle))
        .on_dismiss(crate::Msg::Preview(crate::PreviewMsg::SelectDismiss))
        .build(arena, t);
        let amount_in = TextInput::new("10.00")
            .placeholder("0.00")
            .size(ControlSize::Sm)
            .build(arena, t);
        let amount_wrap = div().w(120.0).child(amount_in).build(arena);
        let send_pay = Button::new("")
            .a11y_label("Send payment")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::IconSm)
            .leading_icon(IconKind::ArrowRight)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
            .build(arena, t);
        let sel_grp = ButtonGroup::new([
            ButtonGroup::new([currency_sel, amount_wrap])
                .auto_dividers(false)
                .build(arena, t),
            ButtonGroup::new([send_pay]).build(arena, t),
        ])
        .nested(true)
        .build(arena, t);
        let sec_select = self.bg_section(
            arena,
            ANCHOR_BG_SELECT,
            "Select",
            "Pair an interactive Select currency picker with an amount TextInput and submit button.",
            sel_grp,
        );

        // 13. Popover
        let copilot_btn = Button::new("Copilot")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Sm)
            .leading_icon(IconKind::Sparkles)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
            .build(arena, t);
        let pop_trig = Button::new("")
            .a11y_label("More Copilot options")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::IconSm)
            .leading_icon(IconKind::ChevronDown)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::PopoverToggle))
            .build(arena, t);
        let pop_body = div()
            .col()
            .gap(4.0)
            .children([
                text_semibold(arena, "Agent Tasks", c.text, t.type_scale.small),
                text(
                    arena,
                    "Describe your task in natural language. Copilot works in the background and opens a pull request for review.",
                    c.text_muted,
                    t.type_scale.caption,
                ),
            ])
            .build(arena);
        let pop = Popover::new(pop_trig, pop_body)
            .open(st.popover_open)
            .on_dismiss(crate::Msg::Preview(crate::PreviewMsg::PopoverToggle))
            .build(arena, t);
        let pop_grp = ButtonGroup::new([copilot_btn, pop])
            .auto_dividers(false)
            .build(arena, t);
        let sec_pop = self.bg_section(
            arena,
            ANCHOR_BG_POPOVER,
            "Popover",
            "Attach an interactive Popover panel to a split ButtonGroup trigger.",
            pop_grp,
        );

        // 14. RTL
        let rtl_nav = ButtonGroup::new([
            Button::new("")
                .a11y_label("Back")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSm)
                .direction(ButtonDirection::Rtl)
                .leading_icon(IconKind::ArrowLeft)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, t),
            Button::new("Archive")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, t),
            Button::new("Report")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, t),
            Button::new("Snooze")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .direction(ButtonDirection::Rtl)
                .trailing_icon(IconKind::ChevronRight)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
                .build(arena, t),
        ])
        .direction(ButtonGroupDirection::Rtl)
        .build(arena, t);
        let rtl_note = text_mono(
            arena,
            "ButtonGroupDirection::Rtl reverses horizontal child order while ButtonDirection::Rtl mirrors arrows.",
            c.text_muted,
            11.0,
        );
        let rtl_body = div()
            .col()
            .items_end()
            .gap(t.space.sm)
            .children([rtl_nav, rtl_note])
            .build(arena);
        let sec_rtl = self.bg_section(
            arena,
            ANCHOR_BG_RTL,
            "RTL",
            "Right-to-left button group with reversed horizontal order and mirrored directional icons.",
            rtl_body,
        );
        vec![sec_input, sec_ig, sec_dd, sec_select, sec_pop, sec_rtl]
    }
}
