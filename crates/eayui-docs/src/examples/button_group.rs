//! Complete shadcn-compatible ButtonGroup documentation sections for `/docs/components/button-group`.

use crate::DocsApp;
use crate::anchors::{
    ACT_SELECT_COMPONENT_BASE, ANCHOR_BG_ACCESSIBILITY, ANCHOR_BG_COMPOSITION, ANCHOR_BG_DROPDOWN,
    ANCHOR_BG_INPUT, ANCHOR_BG_INPUT_GROUP, ANCHOR_BG_NESTED, ANCHOR_BG_ORIENTATION,
    ANCHOR_BG_POPOVER, ANCHOR_BG_RTL, ANCHOR_BG_SELECT, ANCHOR_BG_SEPARATOR, ANCHOR_BG_SIZE,
    ANCHOR_BG_SPLIT, ANCHOR_BG_VS_TOGGLE,
};
use crate::catalog::{self, ComponentId};
use crate::previews::{
    ACT_PREVIEW_DROPDOWN_TOGGLE, ACT_PREVIEW_POPOVER_TOGGLE, ACT_PREVIEW_PRIMARY,
    ACT_PREVIEW_SECONDARY, ACT_PREVIEW_SELECT_DISMISS, ACT_PREVIEW_SELECT_OPT_BASE,
    ACT_PREVIEW_SELECT_TOGGLE,
};
use eayui_components::{
    Button, ButtonDirection, ButtonGroup, ButtonGroupDirection, ButtonGroupOrientation,
    ButtonGroupSeparator, ButtonGroupText, ButtonSize, ButtonVariant, ControlSize, DropdownMenu,
    IconKind, InputGroup, Kbd, Label, MenuItem, Popover, Select, SelectOption, TextInput,
    ToggleGroup, ToggleGroupItem,
};
use eayui_core::{NodeId, UiArena, div, text, text_medium, text_mono, text_semibold};

impl DocsApp {
    fn bg_section(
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

    pub(super) fn examples_button_group(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let st = &self.preview;

        // 1. Composition
        let tree_box = div()
            .col()
            .gap(4.0)
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children([
                text_mono(arena, "ButtonGroup", c.text, t.type_scale.small),
                text_mono(
                    arena,
                    "  |-- Button or TextInput",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
                text_mono(
                    arena,
                    "  |-- ButtonGroupSeparator",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
                text_mono(
                    arena,
                    "  `-- ButtonGroupText (text or custom Label node)",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
            ])
            .build(arena);
        let custom_lbl = Label::new("URL").build(arena, t);
        let txt_addon = ButtonGroupText::custom(custom_lbl)
            .size(ControlSize::Sm)
            .build(arena, t);
        let url_in = TextInput::new("eayui.dev")
            .placeholder("Type something here...")
            .size(ControlSize::Sm)
            .build(arena, t);
        let url_in_wrap = div().w(190.0).child(url_in).build(arena);
        let text_demo = ButtonGroup::new([txt_addon, url_in_wrap])
            .auto_dividers(false)
            .build(arena, t);
        let comp_body = div()
            .col()
            .items_center()
            .gap(t.space.md)
            .children([tree_box, text_demo])
            .build(arena);
        let sec_comp = self.bg_section(
            arena,
            ANCHOR_BG_COMPOSITION,
            "Composition",
            "Compose ButtonGroup with Buttons, TextInputs, ButtonGroupSeparator, and ButtonGroupText (or custom Label nodes).",
            comp_body,
        );

        // 2. Accessibility
        let tab_row = div()
            .row()
            .items_center()
            .gap(6.0)
            .children([
                text(arena, "Use", c.text_muted, t.type_scale.caption),
                Kbd::new("Tab").build(arena, t),
                text(
                    arena,
                    "to navigate between grouped controls; set .aria_label(\"Button group\") for role=\"group\".",
                    c.text_muted,
                    t.type_scale.caption,
                ),
            ])
            .build(arena);
        let a11y_grp = ButtonGroup::new([
            Button::new("Button 1")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(ACT_PREVIEW_PRIMARY)
                .build(arena, t),
            Button::new("Button 2")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, t),
        ])
        .aria_label("Button group")
        .build(arena, t);
        let a11y_body = div()
            .col()
            .items_center()
            .gap(t.space.sm)
            .children([a11y_grp, tab_row])
            .build(arena);
        let sec_a11y = self.bg_section(
            arena,
            ANCHOR_BG_ACCESSIBILITY,
            "Accessibility",
            "Groups related actions semantically with role=\"group\", keyboard Tab traversal, and aria_label.",
            a11y_body,
        );

        // 3. ButtonGroup vs ToggleGroup
        let tg_act = ACT_SELECT_COMPONENT_BASE + catalog::index_of(ComponentId::ToggleGroup) as u64;
        let action_grp = ButtonGroup::new([
            Button::new("Cut")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, t),
            Button::new("Copy")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, t),
            Button::new("Paste")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, t),
        ])
        .build(arena, t);
        let state_grp = ToggleGroup::new([
            ToggleGroupItem::new("Day", true, ACT_PREVIEW_PRIMARY),
            ToggleGroupItem::new("Week", false, ACT_PREVIEW_SECONDARY),
            ToggleGroupItem::new("Month", false, ACT_PREVIEW_SECONDARY),
        ])
        .build(arena, t);
        let vs_cols = div()
            .row()
            .items_center()
            .gap(t.space.lg)
            .children([
                div()
                    .col()
                    .items_center()
                    .gap(6.0)
                    .children([
                        text_medium(arena, "ButtonGroup (Actions)", c.text, t.type_scale.caption),
                        action_grp,
                    ])
                    .build(arena),
                div()
                    .col()
                    .items_center()
                    .gap(6.0)
                    .children([
                        text_medium(arena, "ToggleGroup (State)", c.text, t.type_scale.caption),
                        state_grp,
                    ])
                    .build(arena),
            ])
            .build(arena);
        let tg_link = Button::new("Explore ToggleGroup")
            .variant(ButtonVariant::Link)
            .size(ButtonSize::Sm)
            .trailing_icon(IconKind::ArrowRight)
            .on_click(tg_act)
            .build(arena, t);
        let vs_body = div()
            .col()
            .items_center()
            .gap(t.space.sm)
            .children([vs_cols, tg_link])
            .build(arena);
        let sec_vs = self.bg_section(
            arena,
            ANCHOR_BG_VS_TOGGLE,
            "ButtonGroup vs ToggleGroup",
            "Use ButtonGroup for triggers that perform actions; use ToggleGroup when toggling persistent selection state.",
            vs_body,
        );

        // 4. Orientation (Vertical & Horizontal)
        let vert_grp = ButtonGroup::new([
            Button::new("")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSm)
                .leading_icon(IconKind::Plus)
                .on_click(ACT_PREVIEW_PRIMARY)
                .build(arena, t),
            Button::new("")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSm)
                .leading_icon(IconKind::Minus)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, t),
        ])
        .orientation(ButtonGroupOrientation::Vertical)
        .aria_label("Media controls")
        .build(arena, t);
        let horiz_grp = ButtonGroup::new([
            Button::new("")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSm)
                .leading_icon(IconKind::Plus)
                .on_click(ACT_PREVIEW_PRIMARY)
                .build(arena, t),
            Button::new("")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSm)
                .leading_icon(IconKind::Minus)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, t),
        ])
        .orientation(ButtonGroupOrientation::Horizontal)
        .build(arena, t);
        let orient_row = div()
            .row()
            .items_center()
            .gap(t.space.lg)
            .children([vert_grp, horiz_grp])
            .build(arena);
        let sec_orient = self.bg_section(
            arena,
            ANCHOR_BG_ORIENTATION,
            "Orientation",
            "Set .orientation(ButtonGroupOrientation::Vertical) or Horizontal to switch group layout axis.",
            orient_row,
        );

        // 5. Size
        let make_sized = |arena: &mut UiArena, lbl: &str, sz: ButtonSize, ic_sz: ButtonSize| {
            let b1 = Button::new(lbl)
                .variant(ButtonVariant::Ghost)
                .size(sz)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, t);
            let b2 = Button::new("Button")
                .variant(ButtonVariant::Ghost)
                .size(sz)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, t);
            let b3 = Button::new("")
                .variant(ButtonVariant::Ghost)
                .size(ic_sz)
                .leading_icon(IconKind::Plus)
                .on_click(ACT_PREVIEW_PRIMARY)
                .build(arena, t);
            ButtonGroup::new([b1, b2, b3]).build(arena, t)
        };
        let sz_sm = make_sized(arena, "Small", ButtonSize::Sm, ButtonSize::IconSm);
        let sz_md = make_sized(arena, "Default", ButtonSize::Default, ButtonSize::Icon);
        let sz_lg = make_sized(arena, "Large", ButtonSize::Lg, ButtonSize::IconLg);
        let size_col = div()
            .col()
            .items_start()
            .gap(t.space.sm)
            .children([sz_sm, sz_md, sz_lg])
            .build(arena);
        let sec_size = self.bg_section(
            arena,
            ANCHOR_BG_SIZE,
            "Size",
            "Control group density by passing ButtonSize::Sm, Default, or Lg to individual child buttons.",
            size_col,
        );

        // 6. Nested
        let pages_grp = ButtonGroup::new([
            Button::new("1")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, t),
            Button::new("2")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Sm)
                .on_click(ACT_PREVIEW_PRIMARY)
                .build(arena, t),
            Button::new("3")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, t),
            Button::new("4")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, t),
            Button::new("5")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, t),
        ])
        .build(arena, t);
        let arrows_grp = ButtonGroup::new([
            Button::new("")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSm)
                .leading_icon(IconKind::ArrowLeft)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, t),
            Button::new("")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSm)
                .leading_icon(IconKind::ArrowRight)
                .on_click(ACT_PREVIEW_PRIMARY)
                .build(arena, t),
        ])
        .build(arena, t);
        let nested_grp = ButtonGroup::new([pages_grp, arrows_grp])
            .nested(true)
            .build(arena, t);
        let sec_nested = self.bg_section(
            arena,
            ANCHOR_BG_NESTED,
            "Nested",
            "Nest multiple ButtonGroup containers inside an outer .nested(true) ButtonGroup for spaced toolbars.",
            nested_grp,
        );

        // 7. Separator
        let sep_grp = ButtonGroup::new([
            Button::new("Copy")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Sm)
                .on_click(ACT_PREVIEW_PRIMARY)
                .build(arena, t),
            ButtonGroupSeparator::new().build(arena, t),
            Button::new("Paste")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Sm)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, t),
        ])
        .auto_dividers(false)
        .build(arena, t);
        let sec_sep = self.bg_section(
            arena,
            ANCHOR_BG_SEPARATOR,
            "Separator",
            "Use explicit ButtonGroupSeparator dividers with Secondary or Primary fills for clear visual hierarchy.",
            sep_grp,
        );

        // 8. Split
        let split_grp = ButtonGroup::new([
            Button::new("Button")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Sm)
                .on_click(ACT_PREVIEW_PRIMARY)
                .build(arena, t),
            ButtonGroupSeparator::new().build(arena, t),
            Button::new("")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::IconSm)
                .leading_icon(IconKind::Plus)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, t),
        ])
        .auto_dividers(false)
        .build(arena, t);
        let sec_split = self.bg_section(
            arena,
            ANCHOR_BG_SPLIT,
            "Split",
            "Create a split action button by separating a primary label trigger and icon trigger with ButtonGroupSeparator.",
            split_grp,
        );

        // 9. Input
        let search_inp = TextInput::new("")
            .placeholder("Search...")
            .size(ControlSize::Sm)
            .build(arena, t);
        let search_wrap = div().w(200.0).child(search_inp).build(arena);
        let search_btn = Button::new("")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::IconSm)
            .leading_icon(IconKind::Search)
            .on_click(ACT_PREVIEW_PRIMARY)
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
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconSm)
            .leading_icon(IconKind::Plus)
            .on_click(ACT_PREVIEW_SECONDARY)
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
                    .on_click(ACT_PREVIEW_PRIMARY)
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
            .on_click(ACT_PREVIEW_PRIMARY)
            .build(arena, t);
        let dd_menu = DropdownMenu::new(
            "More",
            [
                MenuItem::new("Mute Conversation", ACT_PREVIEW_DROPDOWN_TOGGLE),
                MenuItem::new("Mark as Read", ACT_PREVIEW_DROPDOWN_TOGGLE),
                MenuItem::new("Add to List", ACT_PREVIEW_DROPDOWN_TOGGLE),
                MenuItem::new("Delete Conversation", ACT_PREVIEW_DROPDOWN_TOGGLE).destructive(true),
            ],
        )
        .open(st.dropdown_open)
        .on_toggle(ACT_PREVIEW_DROPDOWN_TOGGLE)
        .on_dismiss(ACT_PREVIEW_DROPDOWN_TOGGLE)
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
                SelectOption::new("$ USD", ACT_PREVIEW_SELECT_OPT_BASE),
                SelectOption::new("EUR", ACT_PREVIEW_SELECT_OPT_BASE + 1),
                SelectOption::new("GBP", ACT_PREVIEW_SELECT_OPT_BASE + 2),
            ],
            st.select_selected,
        )
        .open(st.select_open)
        .size(ControlSize::Sm)
        .on_toggle(ACT_PREVIEW_SELECT_TOGGLE)
        .on_dismiss(ACT_PREVIEW_SELECT_DISMISS)
        .build(arena, t);
        let amount_in = TextInput::new("10.00")
            .placeholder("0.00")
            .size(ControlSize::Sm)
            .build(arena, t);
        let amount_wrap = div().w(120.0).child(amount_in).build(arena);
        let send_pay = Button::new("")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::IconSm)
            .leading_icon(IconKind::ArrowRight)
            .on_click(ACT_PREVIEW_PRIMARY)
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
            .on_click(ACT_PREVIEW_PRIMARY)
            .build(arena, t);
        let pop_trig = Button::new("")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::IconSm)
            .leading_icon(IconKind::ChevronDown)
            .on_click(ACT_PREVIEW_POPOVER_TOGGLE)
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
            .on_dismiss(ACT_PREVIEW_POPOVER_TOGGLE)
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
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSm)
                .direction(ButtonDirection::Rtl)
                .leading_icon(IconKind::ArrowLeft)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, t),
            Button::new("Archive")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, t),
            Button::new("Report")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, t),
            Button::new("Snooze")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .direction(ButtonDirection::Rtl)
                .trailing_icon(IconKind::ChevronRight)
                .on_click(ACT_PREVIEW_PRIMARY)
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

        vec![
            sec_comp, sec_a11y, sec_vs, sec_orient, sec_size, sec_nested, sec_sep, sec_split,
            sec_input, sec_ig, sec_dd, sec_select, sec_pop, sec_rtl,
        ]
    }
}
