//! Additional interactive examples for `/docs/components/input-group`:
//! Button, Kbd, Dropdown, Spinner, Textarea, Custom Input, and RTL.

use crate::DocsApp;
use crate::anchors::*;
use crate::fields::{FIELD_IG_BASE, field_focused};
use eayui_components::{
    ButtonVariant, Icon, IconKind, InputGroup, InputGroupAddon, InputGroupAlign, InputGroupButton,
    InputGroupButtonSize, InputGroupDirection, InputGroupInput, InputGroupText, InputGroupTextarea,
    Kbd, Spinner, ui,
};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    pub(super) fn examples_input_group_extra(&self, arena: &mut UiArena) -> Vec<NodeId> {
        vec![
            self.ig_ex_button(arena),
            self.ig_ex_kbd(arena),
            self.ig_ex_dropdown(arena),
            self.ig_ex_spinner(arena),
            self.ig_ex_textarea(arena),
            self.ig_ex_custom_input(arena),
            self.ig_ex_rtl(arena),
        ]
    }

    fn ig_ex_button(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let s = &self.preview.ig_item;
        let w = 360.0;

        // 1. Copy button
        let copy_btn = InputGroupButton::icon_only(if s.ig_copied {
            IconKind::Check
        } else {
            IconKind::Copy
        })
        .on_click(crate::Msg::Demo(crate::DemoMsg::Ig(
            crate::IgMsg::CopyToggle,
        )))
        .build(arena, t);

        // 2. Favorite star toggle button
        let star_btn = ui!(arena, t =>
            InputGroupButton(
                if s.ig_starred { "Starred" } else { "Star" },
                leading_icon: IconKind::Star,
                variant: if s.ig_starred { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                on_click: crate::Msg::Demo(crate::DemoMsg::Ig(crate::IgMsg::StarToggle)),
            )
        );

        // 3. Inline Search button
        let search_btn = ui!(arena, t =>
            InputGroupButton(
                "Search",
                variant: ButtonVariant::Secondary,
                on_click: crate::Msg::Demo(crate::DemoMsg::Ig(crate::demo_msg::IgMsg::Focus(0))),
            )
        );

        let body = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.sm,
                children: [
                    InputGroup(
                        InputGroupInput("https://github.com/Eay-Core/eayui"),
                        width: w,
                        addon: InputGroupAddon::single(copy_btn).align(InputGroupAlign::InlineEnd),
                    ),
                    InputGroup(
                        InputGroupInput("eayui/components"),
                        width: w,
                        addon: InputGroupAddon::single(ui!(arena, t =>
                            InputGroupText("https://", mono: true)
                        )),
                        addon: InputGroupAddon::single(star_btn).align(InputGroupAlign::InlineEnd),
                    ),
                    InputGroup(
                        InputGroupInput("", placeholder: "Type to search..."),
                        width: w,
                        addon: InputGroupAddon::single(search_btn).align(InputGroupAlign::InlineEnd),
                    ),
                    Text(
                        if s.ig_copied {
                            "Copied URL to clipboard."
                        } else {
                            "Click Copy or Star to toggle inline InputGroupButton state."
                        },
                        color: c.text_muted,
                        size: t.type_scale.caption,
                    ),
                ],
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_IG_BUTTON,
                child: self.example_frame(
                    arena,
                    "Button",
                    "Add compact InputGroupButton actions (`xs`, `icon-xs`, `sm`, `icon-sm`) inside addons.",
                    body,
                ),
            )
        )
    }

    fn ig_ex_kbd(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let w = 360.0;

        let g = ui!(arena, t =>
            InputGroup(
                InputGroupInput("", placeholder: "Search documentation..."),
                width: w,
                addon: InputGroupAddon::single(ui!(arena, t =>
                    Icon(IconKind::Search, size: 14.0, color: c.text_muted)
                )),
                addon: InputGroupAddon::single(ui!(arena, t => Kbd("Cmd+K"))).align(InputGroupAlign::InlineEnd),
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_IG_KBD,
                child: self.example_frame(
                    arena,
                    "Kbd",
                    "Pair InputGroup with Kbd keycaps for command-bar style search inputs.",
                    g,
                ),
            )
        )
    }

    fn ig_ex_dropdown(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let s = &self.preview.ig_item;
        let w = 360.0;

        let dd_trigger = ui!(arena, t =>
            InputGroupButton(
                s.ig_dropdown_choice,
                trailing_icon: IconKind::ChevronDown,
                on_click: crate::Msg::Demo(crate::DemoMsg::Ig(crate::IgMsg::DdToggle)),
            )
        );

        let body = ui!(arena, t =>
            Column(
                items_center,
                gap: 6.0,
                children: [
                    InputGroup(
                        InputGroupInput("", placeholder: "Enter search query"),
                        width: w,
                        addon: InputGroupAddon::single(dd_trigger).align(InputGroupAlign::InlineEnd),
                    ),
                    if s.ig_dropdown_open {
                        let items = ["Documentation", "Blog Posts", "Changelog"];
                        let menu = ui!(arena, t =>
                            Row(
                                w: w,
                                justify_end,
                                child: Column(
                                    w: 180.0,
                                    p: 4.0,
                                    gap: 2.0,
                                    bg: c.surface,
                                    border: (1.0, c.border_strong),
                                    rounded: t.radius.md,
                                    children: [
                                        for (i, &lbl) in items.iter().enumerate() {
                                            let active = s.ig_dropdown_choice == lbl;
                                            InputGroupButton(
                                                lbl,
                                                variant: if active {
                                                    ButtonVariant::Secondary
                                                } else {
                                                    ButtonVariant::Ghost
                                                },
                                                size: InputGroupButtonSize::Sm,
                                                on_click: crate::Msg::Demo(crate::DemoMsg::Ig(
                                                    crate::IgMsg::DdOpt(i),
                                                )),
                                            )
                                        }
                                    ],
                                ),
                            )
                        );
                        menu
                    }
                ],
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_IG_DROPDOWN,
                child: self.example_frame(
                    arena,
                    "Dropdown",
                    "Pair InputGroupButton with a scoped dropdown menu to filter search targets.",
                    body,
                ),
            )
        )
    }

    fn ig_ex_spinner(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let w = 360.0;

        let body = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.sm,
                children: [
                    InputGroup(
                        InputGroupInput("", placeholder: "Searching...", disabled: true),
                        disabled: true,
                        width: w,
                        addon: InputGroupAddon::single(ui!(arena, t => Spinner(size: 14.0)))
                            .align(InputGroupAlign::InlineEnd),
                    ),
                    InputGroup(
                        InputGroupInput("", placeholder: "Saving changes...", disabled: true),
                        disabled: true,
                        width: w,
                        addon: InputGroupAddon::new([ui!(arena, t => InputGroupText("Saving...")), ui!(arena, t =>
                            Spinner(size: 14.0)
                        )])
                            .align(InputGroupAlign::InlineEnd),
                    ),
                    InputGroup(
                        InputGroupInput("", placeholder: "Refreshing data...", disabled: true),
                        disabled: true,
                        width: w,
                        addon: InputGroupAddon::single(ui!(arena, t => Spinner(size: 14.0))),
                        addon: InputGroupAddon::single(ui!(arena, t =>
                            InputGroupText("Please wait...")
                        ))
                            .align(InputGroupAlign::InlineEnd),
                    ),
                ],
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_IG_SPINNER,
                child: self.example_frame(
                arena,
                "Spinner",
                "Show animated GPU loading indicators inside inline addons while async work runs.",
                body,
                ),
            )
        )
    }

    fn ig_ex_textarea(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let s = &self.preview.ig_item;
        let w = 420.0;

        let hdr_lbl = ui!(arena, t =>
            InputGroupText("script.js", mono: true, icon: IconKind::File)
        );
        let hdr_copy = InputGroupButton::icon_only(if s.ig_code_copied {
            IconKind::Check
        } else {
            IconKind::Copy
        })
        .on_click(crate::Msg::Demo(crate::DemoMsg::Ig(crate::IgMsg::CodeCopy)))
        .build(arena, t);

        let ftr_pos = ui!(arena, t =>
            InputGroupText(
                if s.ig_code_ran { "Executed · 0 errors" } else { "Line 1, Column 1" },
                mono: true,
                color: if s.ig_code_ran { c.success } else { c.text_muted },
            )
        );
        let run_btn = ui!(arena, t =>
            InputGroupButton(
                if s.ig_code_ran { "Ran" } else { "Run" },
                variant: ButtonVariant::Primary,
                size: InputGroupButtonSize::Sm,
                trailing_icon: IconKind::ArrowRight,
                on_click: crate::Msg::Demo(crate::DemoMsg::Ig(crate::IgMsg::CodeRun)),
            )
        );

        let editor = ui!(arena, t =>
            InputGroup(
                InputGroupTextarea(
                    s.ig_code_text.as_str(),
                    placeholder: "console.log('Hello, world!');",
                    min_height: 92.0,
                    field_id: FIELD_IG_BASE + 3,
                ),
                focused: field_focused(arena, FIELD_IG_BASE + 3),
                width: w,
                addon: InputGroupAddon::new([hdr_lbl, hdr_copy])
                    .align(InputGroupAlign::BlockStart)
                    .bordered(true)
                    .space_between(true),
                addon: InputGroupAddon::new([ftr_pos, run_btn])
                    .align(InputGroupAlign::BlockEnd)
                    .bordered(true)
                    .space_between(true),
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_IG_TEXTAREA,
                child: self.example_frame(
                    arena,
                    "Textarea",
                    "Combine InputGroupTextarea with bordered block-start and block-end toolbars.",
                    editor,
                ),
            )
        )
    }

    fn ig_ex_custom_input(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let s = &self.preview.ig_item;
        let w = 420.0;
        let min_h = if s.ig_custom_expanded { 128.0 } else { 64.0 };

        let toggle_h = ui!(arena, t =>
            InputGroupButton(
                if s.ig_custom_expanded { "Compact" } else { "Expand" },
                variant: ButtonVariant::Outline,
                on_click: crate::Msg::Demo(crate::DemoMsg::Ig(crate::IgMsg::CustomExpand)),
            )
        );

        let submit = ui!(arena, t =>
            InputGroupButton(
                "Submit",
                variant: ButtonVariant::Primary,
                size: InputGroupButtonSize::Sm,
                on_click: crate::Msg::Demo(crate::DemoMsg::Ig(crate::IgMsg::SendPrompt)),
            )
        );

        let g = ui!(arena, t =>
            InputGroup(
                InputGroupTextarea(
                    s.ig_custom_note.as_str(),
                    placeholder: "Autoresize textarea...",
                    min_height: min_h,
                    field_id: FIELD_IG_BASE + 4,
                ),
                focused: field_focused(arena, FIELD_IG_BASE + 4),
                width: w,
                addon: InputGroupAddon::new([toggle_h, submit])
                    .align(InputGroupAlign::BlockEnd)
                    .space_between(true),
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_IG_CUSTOM,
                child: self.example_frame(
                    arena,
                    "Custom Input",
                    "Wrap any custom control (like an auto-resizing textarea) directly inside InputGroup::new(...).",
                    g,
                ),
            )
        )
    }

    fn ig_ex_rtl(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let s = &self.preview.ig_item;
        let w = 360.0;

        let body = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.sm,
                children: [
                    InputGroup(
                        InputGroupInput(
                            s.ig_rtl_query.as_str(),
                            placeholder: "بحث...",
                            rtl: true,
                            field_id: FIELD_IG_BASE + 5,
                        ),
                        direction: InputGroupDirection::Rtl,
                        focused: field_focused(arena, FIELD_IG_BASE + 5),
                        width: w,
                        addon: InputGroupAddon::single(ui!(arena, t =>
                            Icon(IconKind::Search, size: 14.0, color: c.text_muted)
                        )),
                        addon: InputGroupAddon::single(ui!(arena, t => InputGroupText("١٢ نتيجة")))
                            .align(InputGroupAlign::InlineEnd),
                    ),
                    InputGroup(
                        InputGroupInput("250.00", rtl: true),
                        direction: InputGroupDirection::Rtl,
                        width: w,
                        addon: InputGroupAddon::single(ui!(arena, t => InputGroupText("ر.س"))),
                        addon: InputGroupAddon::single(ui!(arena, t =>
                            InputGroupText("SAR", mono: true)
                        ))
                            .align(InputGroupAlign::InlineEnd),
                    ),
                ],
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_IG_RTL,
                child: self.example_frame(
                    arena,
                    "RTL",
                    "InputGroupDirection::Rtl mirrors inline-start and inline-end addons and right-aligns input text.",
                    body,
                ),
            )
        )
    }
}
