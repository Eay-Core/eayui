//! ButtonGroup docs sections 9–14 (input, input group, dropdown, select, popover, RTL).

use crate::DocsApp;
use crate::anchors::{
    ANCHOR_BG_DROPDOWN, ANCHOR_BG_INPUT, ANCHOR_BG_INPUT_GROUP, ANCHOR_BG_POPOVER, ANCHOR_BG_RTL,
    ANCHOR_BG_SELECT,
};
use eayui_components::{
    Button, ButtonDirection, ButtonGroup, ButtonGroupDirection, ButtonSize, ButtonVariant,
    ControlSize, DropdownMenu, IconKind, InputGroup, MenuItem, Popover, Select, SelectOption,
    TextInput, ui,
};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    pub(super) fn examples_button_group_inputs(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let st = &self.preview;

        // 9. Input
        let search_inp = ui!(arena, t =>
            TextInput("", placeholder: "Search...", size: ControlSize::Sm)
        );
        let search_wrap = ui!(arena, t => Container(w: 200.0, child: search_inp));
        let search_btn = ui!(arena, t =>
            Button(
                "",
                a11y_label: "Search",
                variant: ButtonVariant::Outline,
                size: ButtonSize::IconSm,
                leading_icon: IconKind::Search,
                on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
            )
        );
        let input_grp = ui!(arena, t =>
            ButtonGroup([search_wrap, search_btn], auto_dividers: false)
        );
        let sec_input = self.bg_section(
            arena,
            ANCHOR_BG_INPUT,
            "Input",
            "Wrap a TextInput together with an action Button inside ButtonGroup.",
            input_grp,
        );

        // 10. Input Group
        let add_btn = ui!(arena, t =>
            ButtonGroup(
                [
                    Button(
                        "",
                        a11y_label: "Add attachment",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        leading_icon: IconKind::Plus,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                ],
            )
        );
        let msg_group = ui!(arena, t =>
            InputGroup(
                TextInput("", placeholder: "Send a message...", size: ControlSize::Sm),
                leading_icon: IconKind::Sparkles,
                trailing: Button(
                    "Send",
                    variant: ButtonVariant::Primary,
                    size: ButtonSize::Xs,
                    on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                ),
                width: 260.0,
            )
        );
        let ig_nested = ui!(arena, t => ButtonGroup([add_btn, msg_group], nested: true));
        let sec_ig = self.bg_section(
            arena,
            ANCHOR_BG_INPUT_GROUP,
            "Input Group",
            "Combine a nested ButtonGroup with InputGroup for rich chat or command composer bars.",
            ig_nested,
        );

        // 11. Dropdown Menu
        let dd_follow = ui!(arena, t =>
            Button(
                "Follow",
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
            )
        );
        let dd_menu = ui!(arena, t =>
            DropdownMenu(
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
                open: st.dropdown_open,
                on_toggle: crate::Msg::Preview(crate::PreviewMsg::DropdownToggle),
                on_dismiss: crate::Msg::Preview(crate::PreviewMsg::DropdownToggle),
            )
        );
        let dd_grp = ui!(arena, t => ButtonGroup([dd_follow, dd_menu], auto_dividers: false));
        let sec_dd = self.bg_section(
            arena,
            ANCHOR_BG_DROPDOWN,
            "Dropdown Menu",
            "Pair a primary button with an interactive DropdownMenu for overflow actions.",
            dd_grp,
        );

        // 12. Select
        let currency_sel = ui!(arena, t =>
            Select(
                [
                    SelectOption::new(
                        "$ USD",
                        crate::Msg::Preview(crate::PreviewMsg::SelectOpt(0)),
                    ),
                    SelectOption::new("EUR", crate::Msg::Preview(crate::PreviewMsg::SelectOpt(1))),
                    SelectOption::new("GBP", crate::Msg::Preview(crate::PreviewMsg::SelectOpt(2))),
                ],
                st.select_selected,
                open: st.select_open,
                size: ControlSize::Sm,
                on_toggle: crate::Msg::Preview(crate::PreviewMsg::SelectToggle),
                on_dismiss: crate::Msg::Preview(crate::PreviewMsg::SelectDismiss),
            )
        );
        let amount_wrap = ui!(arena, t =>
            Container(
                w: 120.0,
                child: TextInput("10.00", placeholder: "0.00", size: ControlSize::Sm),
            )
        );
        let send_pay = ui!(arena, t =>
            Button(
                "",
                a11y_label: "Send payment",
                variant: ButtonVariant::Outline,
                size: ButtonSize::IconSm,
                leading_icon: IconKind::ArrowRight,
                on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
            )
        );
        let sel_grp = ui!(arena, t =>
            ButtonGroup(
                [
                    ButtonGroup([currency_sel, amount_wrap], auto_dividers: false),
                    ButtonGroup([send_pay]),
                ],
                nested: true,
            )
        );
        let sec_select = self.bg_section(
            arena,
            ANCHOR_BG_SELECT,
            "Select",
            "Pair an interactive Select currency picker with an amount TextInput and submit button.",
            sel_grp,
        );

        // 13. Popover
        let copilot_btn = ui!(arena, t =>
            Button(
                "Copilot",
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                leading_icon: IconKind::Sparkles,
                on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
            )
        );
        let pop = ui!(arena, t =>
            Popover(
                Button(
                    "",
                    a11y_label: "More Copilot options",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::IconSm,
                    leading_icon: IconKind::ChevronDown,
                    on_click: crate::Msg::Preview(crate::PreviewMsg::PopoverToggle),
                ),
                Column(
                    gap: 4.0,
                    children: [
                        Text(
                            "Agent Tasks",
                            color: c.text,
                            size: t.type_scale.small,
                            weight: SemiBold,
                        ),
                        Text(
                            "Describe your task in natural language. Copilot works in the background and opens a pull request for review.",
                            color: c.text_muted,
                            size: t.type_scale.caption,
                        ),
                    ],
                ),
                open: st.popover_open,
                on_dismiss: crate::Msg::Preview(crate::PreviewMsg::PopoverToggle),
            )
        );
        let pop_grp = ui!(arena, t => ButtonGroup([copilot_btn, pop], auto_dividers: false));
        let sec_pop = self.bg_section(
            arena,
            ANCHOR_BG_POPOVER,
            "Popover",
            "Attach an interactive Popover panel to a split ButtonGroup trigger.",
            pop_grp,
        );
        let rtl_body = ui!(arena, t =>
            Column(
                items_end,
                gap: t.space.sm,
                children: [
                    // 14. RTL
                    ButtonGroup(
                        [
                            Button(
                                "",
                                a11y_label: "Back",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::IconSm,
                                direction: ButtonDirection::Rtl,
                                leading_icon: IconKind::ArrowLeft,
                                on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                            Button(
                                "Archive",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                            Button(
                                "Report",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                            Button(
                                "Snooze",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                direction: ButtonDirection::Rtl,
                                trailing_icon: IconKind::ChevronRight,
                                on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                            ),
                        ],
                        direction: ButtonGroupDirection::Rtl,
                    ),
                    Text(
                        "ButtonGroupDirection::Rtl reverses horizontal child order while ButtonDirection::Rtl mirrors arrows.",
                        color: c.text_muted,
                        size: 11.0,
                        family: Mono,
                    ),
                ],
            )
        );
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
