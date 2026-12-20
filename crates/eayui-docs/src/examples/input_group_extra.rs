//! Additional interactive examples for `/docs/components/input-group`:
//! Button, Kbd, Dropdown, Spinner, Textarea, Custom Input, and RTL.

use crate::DocsApp;
use crate::anchors::*;
use crate::fields::{FIELD_IG_BASE, field_focused};
use eayui_components::{
    ButtonVariant, Icon, IconKind, InputGroup, InputGroupAddon, InputGroupAlign, InputGroupButton,
    InputGroupButtonSize, InputGroupDirection, InputGroupInput, InputGroupText, InputGroupTextarea,
    Kbd, Spinner,
};
use eayui_core::{NodeId, UiArena, div, text};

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
        let g_copy = InputGroup::new(
            InputGroupInput::new("https://github.com/Eay-Core/eayui").build(arena, t),
        )
        .width(w)
        .addon(InputGroupAddon::single(copy_btn).align(InputGroupAlign::InlineEnd))
        .build(arena, t);

        // 2. Favorite star toggle button
        let star_btn = InputGroupButton::new(if s.ig_starred { "Starred" } else { "Star" })
            .leading_icon(IconKind::Star)
            .variant(if s.ig_starred {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Ghost
            })
            .on_click(crate::Msg::Demo(crate::DemoMsg::Ig(
                crate::IgMsg::StarToggle,
            )))
            .build(arena, t);
        let g_star = InputGroup::new(InputGroupInput::new("eayui/components").build(arena, t))
            .width(w)
            .addon(InputGroupAddon::single(
                InputGroupText::new("https://").mono(true).build(arena, t),
            ))
            .addon(InputGroupAddon::single(star_btn).align(InputGroupAlign::InlineEnd))
            .build(arena, t);

        // 3. Inline Search button
        let search_btn = InputGroupButton::new("Search")
            .variant(ButtonVariant::Secondary)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Ig(
                crate::demo_msg::IgMsg::Focus(0),
            )))
            .build(arena, t);
        let g_search = InputGroup::new(
            InputGroupInput::new("")
                .placeholder("Type to search...")
                .build(arena, t),
        )
        .width(w)
        .addon(InputGroupAddon::single(search_btn).align(InputGroupAlign::InlineEnd))
        .build(arena, t);

        let status = text(
            arena,
            if s.ig_copied {
                "Copied URL to clipboard."
            } else {
                "Click Copy or Star to toggle inline InputGroupButton state."
            },
            c.text_muted,
            t.type_scale.caption,
        );

        let body = div()
            .col()
            .items_center()
            .gap(t.space.sm)
            .children([g_copy, g_star, g_search, status])
            .build(arena);

        let card = self.example_frame(
            arena,
            "Button",
            "Add compact InputGroupButton actions (`xs`, `icon-xs`, `sm`, `icon-sm`) inside addons.",
            body,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_IG_BUTTON)
            .child(card)
            .build(arena)
    }

    fn ig_ex_kbd(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let w = 360.0;

        let g = InputGroup::new(
            InputGroupInput::new("")
                .placeholder("Search documentation...")
                .build(arena, t),
        )
        .width(w)
        .addon(InputGroupAddon::single(
            Icon::new(IconKind::Search)
                .size(14.0)
                .color(c.text_muted)
                .build(arena, t),
        ))
        .addon(
            InputGroupAddon::single(Kbd::new("Cmd+K").build(arena, t))
                .align(InputGroupAlign::InlineEnd),
        )
        .build(arena, t);

        let card = self.example_frame(
            arena,
            "Kbd",
            "Pair InputGroup with Kbd keycaps for command-bar style search inputs.",
            g,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_IG_KBD)
            .child(card)
            .build(arena)
    }

    fn ig_ex_dropdown(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let s = &self.preview.ig_item;
        let w = 360.0;

        let dd_trigger = InputGroupButton::new(s.ig_dropdown_choice)
            .trailing_icon(IconKind::ChevronDown)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Ig(crate::IgMsg::DdToggle)))
            .build(arena, t);
        let g = InputGroup::new(
            InputGroupInput::new("")
                .placeholder("Enter search query")
                .build(arena, t),
        )
        .width(w)
        .addon(InputGroupAddon::single(dd_trigger).align(InputGroupAlign::InlineEnd))
        .build(arena, t);

        let mut parts = vec![g];
        if s.ig_dropdown_open {
            let items = ["Documentation", "Blog Posts", "Changelog"];
            let rows: Vec<NodeId> = items
                .iter()
                .enumerate()
                .map(|(i, &lbl)| {
                    let active = s.ig_dropdown_choice == lbl;
                    InputGroupButton::new(lbl)
                        .variant(if active {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(InputGroupButtonSize::Sm)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Ig(crate::IgMsg::DdOpt(i))))
                        .build(arena, t)
                })
                .collect();
            let menu = div()
                .row()
                .w(w)
                .justify_end()
                .child(
                    div()
                        .col()
                        .w(180.0)
                        .p(4.0)
                        .gap(2.0)
                        .bg(c.surface)
                        .border(1.0, c.border_strong)
                        .rounded(t.radius.md)
                        .children(rows)
                        .build(arena),
                )
                .build(arena);
            parts.push(menu);
        }

        let body = div()
            .col()
            .items_center()
            .gap(6.0)
            .children(parts)
            .build(arena);

        let card = self.example_frame(
            arena,
            "Dropdown",
            "Pair InputGroupButton with a scoped dropdown menu to filter search targets.",
            body,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_IG_DROPDOWN)
            .child(card)
            .build(arena)
    }

    fn ig_ex_spinner(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let w = 360.0;

        let g1 = InputGroup::new(
            InputGroupInput::new("")
                .placeholder("Searching...")
                .disabled(true)
                .build(arena, t),
        )
        .disabled(true)
        .width(w)
        .addon(
            InputGroupAddon::single(Spinner::new().size(14.0).build(arena, t))
                .align(InputGroupAlign::InlineEnd),
        )
        .build(arena, t);

        let g2 = InputGroup::new(
            InputGroupInput::new("")
                .placeholder("Saving changes...")
                .disabled(true)
                .build(arena, t),
        )
        .disabled(true)
        .width(w)
        .addon(
            InputGroupAddon::new([
                InputGroupText::new("Saving...").build(arena, t),
                Spinner::new().size(14.0).build(arena, t),
            ])
            .align(InputGroupAlign::InlineEnd),
        )
        .build(arena, t);

        let g3 = InputGroup::new(
            InputGroupInput::new("")
                .placeholder("Refreshing data...")
                .disabled(true)
                .build(arena, t),
        )
        .disabled(true)
        .width(w)
        .addon(InputGroupAddon::single(
            Spinner::new().size(14.0).build(arena, t),
        ))
        .addon(
            InputGroupAddon::single(InputGroupText::new("Please wait...").build(arena, t))
                .align(InputGroupAlign::InlineEnd),
        )
        .build(arena, t);

        let body = div()
            .col()
            .items_center()
            .gap(t.space.sm)
            .children([g1, g2, g3])
            .build(arena);

        let card = self.example_frame(
            arena,
            "Spinner",
            "Show animated GPU loading indicators inside inline addons while async work runs.",
            body,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_IG_SPINNER)
            .child(card)
            .build(arena)
    }

    fn ig_ex_textarea(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let s = &self.preview.ig_item;
        let w = 420.0;

        let ta = InputGroupTextarea::new(s.ig_code_text.as_str())
            .placeholder("console.log('Hello, world!');")
            .min_height(92.0)
            .field_id(FIELD_IG_BASE + 3)
            .build(arena, t);

        let hdr_lbl = InputGroupText::new("script.js")
            .mono(true)
            .icon(IconKind::File)
            .build(arena, t);
        let hdr_copy = InputGroupButton::icon_only(if s.ig_code_copied {
            IconKind::Check
        } else {
            IconKind::Copy
        })
        .on_click(crate::Msg::Demo(crate::DemoMsg::Ig(crate::IgMsg::CodeCopy)))
        .build(arena, t);

        let ftr_pos = InputGroupText::new(if s.ig_code_ran {
            "Executed · 0 errors"
        } else {
            "Line 1, Column 1"
        })
        .mono(true)
        .color(if s.ig_code_ran {
            c.success
        } else {
            c.text_muted
        })
        .build(arena, t);
        let run_btn = InputGroupButton::new(if s.ig_code_ran { "Ran" } else { "Run" })
            .variant(ButtonVariant::Primary)
            .size(InputGroupButtonSize::Sm)
            .trailing_icon(IconKind::ArrowRight)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Ig(crate::IgMsg::CodeRun)))
            .build(arena, t);

        let editor = InputGroup::new(ta)
            .focused(field_focused(arena, FIELD_IG_BASE + 3))
            .width(w)
            .addon(
                InputGroupAddon::new([hdr_lbl, hdr_copy])
                    .align(InputGroupAlign::BlockStart)
                    .bordered(true)
                    .space_between(true),
            )
            .addon(
                InputGroupAddon::new([ftr_pos, run_btn])
                    .align(InputGroupAlign::BlockEnd)
                    .bordered(true)
                    .space_between(true),
            )
            .build(arena, t);

        let card = self.example_frame(
            arena,
            "Textarea",
            "Combine InputGroupTextarea with bordered block-start and block-end toolbars.",
            editor,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_IG_TEXTAREA)
            .child(card)
            .build(arena)
    }

    fn ig_ex_custom_input(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let s = &self.preview.ig_item;
        let w = 420.0;
        let min_h = if s.ig_custom_expanded { 128.0 } else { 64.0 };

        let custom_ta = InputGroupTextarea::new(s.ig_custom_note.as_str())
            .placeholder("Autoresize textarea...")
            .min_height(min_h)
            .field_id(FIELD_IG_BASE + 4)
            .build(arena, t);

        let toggle_h = InputGroupButton::new(if s.ig_custom_expanded {
            "Compact"
        } else {
            "Expand"
        })
        .variant(ButtonVariant::Outline)
        .on_click(crate::Msg::Demo(crate::DemoMsg::Ig(
            crate::IgMsg::CustomExpand,
        )))
        .build(arena, t);

        let submit = InputGroupButton::new("Submit")
            .variant(ButtonVariant::Primary)
            .size(InputGroupButtonSize::Sm)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Ig(
                crate::IgMsg::SendPrompt,
            )))
            .build(arena, t);

        let g = InputGroup::new(custom_ta)
            .focused(field_focused(arena, FIELD_IG_BASE + 4))
            .width(w)
            .addon(
                InputGroupAddon::new([toggle_h, submit])
                    .align(InputGroupAlign::BlockEnd)
                    .space_between(true),
            )
            .build(arena, t);

        let card = self.example_frame(
            arena,
            "Custom Input",
            "Wrap any custom control (like an auto-resizing textarea) directly inside InputGroup::new(...).",
            g,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_IG_CUSTOM)
            .child(card)
            .build(arena)
    }

    fn ig_ex_rtl(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let s = &self.preview.ig_item;
        let w = 360.0;

        let rtl_in = InputGroupInput::new(s.ig_rtl_query.as_str())
            .placeholder("بحث...")
            .rtl(true)
            .field_id(FIELD_IG_BASE + 5)
            .build(arena, t);

        let g_rtl = InputGroup::new(rtl_in)
            .direction(InputGroupDirection::Rtl)
            .focused(field_focused(arena, FIELD_IG_BASE + 5))
            .width(w)
            .addon(InputGroupAddon::single(
                Icon::new(IconKind::Search)
                    .size(14.0)
                    .color(c.text_muted)
                    .build(arena, t),
            ))
            .addon(
                InputGroupAddon::single(InputGroupText::new("١٢ نتيجة").build(arena, t))
                    .align(InputGroupAlign::InlineEnd),
            )
            .build(arena, t);

        let g_rtl_currency =
            InputGroup::new(InputGroupInput::new("250.00").rtl(true).build(arena, t))
                .direction(InputGroupDirection::Rtl)
                .width(w)
                .addon(InputGroupAddon::single(
                    InputGroupText::new("ر.س").build(arena, t),
                ))
                .addon(
                    InputGroupAddon::single(InputGroupText::new("SAR").mono(true).build(arena, t))
                        .align(InputGroupAlign::InlineEnd),
                )
                .build(arena, t);

        let body = div()
            .col()
            .items_center()
            .gap(t.space.sm)
            .children([g_rtl, g_rtl_currency])
            .build(arena);

        let card = self.example_frame(
            arena,
            "RTL",
            "InputGroupDirection::Rtl mirrors inline-start and inline-end addons and right-aligns input text.",
            body,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_IG_RTL)
            .child(card)
            .build(arena)
    }
}
