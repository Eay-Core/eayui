//! Interactive hero preview and core examples for `/docs/components/input-group`.

use crate::DocsApp;
use crate::anchors::*;
use crate::fields::{FIELD_IG_BASE, field_focused};
use crate::previews::*;
use eayui_components::{
    AlertBanner, Badge, BadgeTone, ButtonVariant, Icon, IconKind, InputGroup, InputGroupAddon,
    InputGroupAlign, InputGroupButton, InputGroupButtonSize, InputGroupInput, InputGroupText,
    InputGroupTextarea, Separator,
};
use eayui_core::{EayTheme, NodeId, UiArena, div, text, text_medium, text_mono};

/// Hero preview matching shadcn Base-Nova `input-group-demo`.
pub(crate) fn build_input_group_hero_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &PreviewState,
) -> NodeId {
    let c = &theme.colors;
    let s = &state.ig_item;
    let w = (arena.viewport_width - 540.0).clamp(300.0, 440.0);

    // 1. Search with icon & live result count
    let search_in = InputGroupInput::new(s.ig_search.as_str())
        .placeholder("Search...")
        .field_id(FIELD_IG_BASE)
        .build(arena, theme);
    let results_lbl = if s.ig_search.is_empty() {
        "12 results".to_string()
    } else {
        format!("{} matches", (s.ig_search.len() % 7) + 1)
    };
    let g_search = InputGroup::new(search_in)
        .focused(field_focused(arena, FIELD_IG_BASE))
        .width(w)
        .addon(InputGroupAddon::single(
            Icon::new(IconKind::Search)
                .size(14.0)
                .color(c.text_muted)
                .build(arena, theme),
        ))
        .addon(
            InputGroupAddon::single(InputGroupText::new(results_lbl).build(arena, theme))
                .align(InputGroupAlign::InlineEnd),
        )
        .build(arena, theme);

    // 2. URL input with https:// prefix and trailing info icon
    let url_in = InputGroupInput::new(s.ig_url.as_str())
        .placeholder("example.com")
        .field_id(FIELD_IG_BASE + 1)
        .build(arena, theme);
    let g_url = InputGroup::new(url_in)
        .focused(field_focused(arena, FIELD_IG_BASE + 1))
        .width(w)
        .addon(InputGroupAddon::single(
            InputGroupText::new("https://")
                .mono(true)
                .build(arena, theme),
        ))
        .addon(
            InputGroupAddon::single(
                Icon::new(IconKind::Info)
                    .size(14.0)
                    .color(c.text_muted)
                    .build(arena, theme),
            )
            .align(InputGroupAlign::InlineEnd),
        )
        .build(arena, theme);

    // 3. AI prompt composer with block-end toolbar & mode switcher
    let modes = ["Auto", "Agent", "Manual"];
    let mode_lbl = modes[s.ig_mode_idx.min(modes.len() - 1)];
    let prompt_ta = InputGroupTextarea::new(s.ig_prompt.as_str())
        .placeholder("Ask, Search or Chat...")
        .min_height(64.0)
        .field_id(FIELD_IG_BASE + 2)
        .submit_on_enter(true)
        .build(arena, theme);

    // "+" inserts an `@` context mention into the prompt (focuses it, undoable).
    let prompt_key = eayui_core::auto_field_of(eayui_core::auto_field_action(FIELD_IG_BASE + 2))
        .unwrap_or(FIELD_IG_BASE + 2);
    let plus_btn = InputGroupButton::icon_only(IconKind::Plus)
        .variant(ButtonVariant::Outline)
        .rounded_full(true)
        .on_click(eayui_core::Action::from_id(
            arena.auto_field_wrap_action(prompt_key, "@", ""),
        ))
        .build(arena, theme);
    let mode_btn = InputGroupButton::new(mode_lbl)
        .trailing_icon(IconKind::ChevronDown)
        .on_click(crate::Msg::Demo(crate::DemoMsg::Ig(
            crate::IgMsg::ModeToggle,
        )))
        .build(arena, theme);
    let left_tools = div()
        .row()
        .items_center()
        .gap(6.0)
        .children([plus_btn, mode_btn])
        .build(arena);

    let quota = InputGroupText::new(if s.ig_send_count > 0 {
        format!("Sent ({})", s.ig_send_count)
    } else {
        "52% used".to_string()
    })
    .build(arena, theme);
    let vsep = Separator::vertical().build(arena, theme);
    let send_btn = InputGroupButton::icon_only(IconKind::ArrowRight)
        .variant(ButtonVariant::Primary)
        .rounded_full(true)
        .on_click(crate::Msg::Demo(crate::DemoMsg::Ig(
            crate::IgMsg::SendPrompt,
        )))
        .build(arena, theme);
    let right_tools = div()
        .row()
        .items_center()
        .gap(8.0)
        .children([quota, vsep, send_btn])
        .build(arena);

    let g_prompt = InputGroup::new(prompt_ta)
        .focused(field_focused(arena, FIELD_IG_BASE + 2))
        .width(w)
        .addon(
            InputGroupAddon::new([left_tools, right_tools])
                .align(InputGroupAlign::BlockEnd)
                .space_between(true),
        )
        .build(arena, theme);

    let mut stack = vec![g_search, g_url, g_prompt];

    if s.ig_mode_open {
        let opts: Vec<NodeId> = modes
            .iter()
            .enumerate()
            .map(|(idx, &lbl)| {
                let active = s.ig_mode_idx == idx;
                InputGroupButton::new(lbl)
                    .variant(if active {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(InputGroupButtonSize::Sm)
                    .on_click(crate::Msg::Demo(crate::DemoMsg::Ig(crate::IgMsg::ModeOpt(
                        idx,
                    ))))
                    .build(arena, theme)
            })
            .collect();
        let mode_menu = div()
            .row()
            .w(w)
            .items_center()
            .gap(6.0)
            .px(10.0)
            .py(6.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(theme.radius.md)
            .children([
                text(arena, "Mode:", c.text_muted, theme.type_scale.caption),
                div().row().gap(4.0).children(opts).build(arena),
            ])
            .build(arena);
        stack.push(mode_menu);
    }

    // 4. Verified handle with check indicator
    let handle_in = InputGroupInput::new("@nannndev").build(arena, theme);
    let check_badge = div()
        .row()
        .w(18.0)
        .h(18.0)
        .items_center()
        .justify_center()
        .bg(c.success)
        .rounded(theme.radius.full)
        .child(
            Icon::new(IconKind::Check)
                .size(11.0)
                .color(c.canvas)
                .build(arena, theme),
        )
        .build(arena);
    let g_verified = InputGroup::new(handle_in)
        .width(w)
        .addon(InputGroupAddon::single(check_badge).align(InputGroupAlign::InlineEnd))
        .build(arena, theme);
    stack.push(g_verified);

    div()
        .col()
        .w(w)
        .gap(theme.space.sm)
        .children(stack)
        .build(arena)
}

impl DocsApp {
    pub(crate) fn examples_input_group(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let mut cards = vec![
            self.ig_ex_composition(arena),
            self.ig_ex_align(arena),
            self.ig_ex_icon(arena),
            self.ig_ex_text(arena),
        ];
        cards.extend(self.examples_input_group_extra(arena));
        cards
    }

    fn ig_ex_composition(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let tree = concat!(
            "InputGroup\n",
            "├── InputGroupInput or InputGroupTextarea\n",
            "├── InputGroupAddon (inline-start | inline-end | block-start | block-end)\n",
            "├── InputGroupButton (xs | icon-xs | sm | icon-sm)\n",
            "└── InputGroupText"
        );
        let box_el = div()
            .col()
            .w_full()
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .child(text_mono(arena, tree, c.text_secondary, t.type_scale.small))
            .build(arena);

        let card = self.example_frame(
            arena,
            "Composition",
            "Use this component tree to pair borderless inputs with aligned addons and compact actions.",
            box_el,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_IG_COMPOSITION)
            .child(card)
            .build(arena)
    }

    fn ig_ex_align(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let w = 360.0;

        let note = AlertBanner::new(
            "Addon Alignment",
            "InputGroupAddon supports inline-start (default), inline-end, block-start, and block-end so addons align cleanly without breaking Tab focus order.",
        )
        .build(arena, t);

        let g_start = InputGroup::new(
            InputGroupInput::new("")
                .placeholder("Search...")
                .build(arena, t),
        )
        .width(w)
        .addon(
            InputGroupAddon::single(
                Icon::new(IconKind::Search)
                    .size(14.0)
                    .color(c.text_muted)
                    .build(arena, t),
            )
            .align(InputGroupAlign::InlineStart),
        )
        .build(arena, t);

        let g_end = InputGroup::new(
            InputGroupInput::new("")
                .placeholder("Enter password")
                .build(arena, t),
        )
        .width(w)
        .addon(
            InputGroupAddon::single(
                Icon::new(IconKind::EyeOff)
                    .size(14.0)
                    .color(c.text_muted)
                    .build(arena, t),
            )
            .align(InputGroupAlign::InlineEnd),
        )
        .build(arena, t);

        let g_block_start = InputGroup::new(InputGroupInput::new("hello-world.rs").build(arena, t))
            .width(w)
            .addon(
                InputGroupAddon::new([
                    InputGroupText::new("File path")
                        .icon(IconKind::File)
                        .build(arena, t),
                    Badge::new("block-start")
                        .tone(BadgeTone::Neutral)
                        .build(arena, t),
                ])
                .align(InputGroupAlign::BlockStart)
                .bordered(true)
                .space_between(true),
            )
            .build(arena, t);

        let g_block_end = InputGroup::new(InputGroupInput::new("280.00").build(arena, t))
            .width(w)
            .addon(
                InputGroupAddon::new([
                    InputGroupText::new("USD · billed monthly").build(arena, t),
                    Badge::new("block-end")
                        .tone(BadgeTone::Neutral)
                        .build(arena, t),
                ])
                .align(InputGroupAlign::BlockEnd)
                .bordered(true)
                .space_between(true),
            )
            .build(arena, t);

        let body = div()
            .col()
            .w_full()
            .items_center()
            .gap(t.space.sm)
            .children([
                note,
                labeled_row(arena, t, "inline-start", g_start),
                labeled_row(arena, t, "inline-end", g_end),
                labeled_row(arena, t, "block-start", g_block_start),
                labeled_row(arena, t, "block-end", g_block_end),
            ])
            .build(arena);

        let card = self.example_frame(
            arena,
            "Align",
            "Position InputGroupAddon along inline or block edges relative to the input control.",
            body,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_IG_ALIGN)
            .child(card)
            .build(arena)
    }

    fn ig_ex_icon(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let w = 360.0;

        let g1 = InputGroup::new(
            InputGroupInput::new("")
                .placeholder("Search...")
                .build(arena, t),
        )
        .width(w)
        .addon(InputGroupAddon::single(
            Icon::new(IconKind::Search)
                .size(14.0)
                .color(c.text_muted)
                .build(arena, t),
        ))
        .build(arena, t);

        let g2 = InputGroup::new(
            InputGroupInput::new("")
                .placeholder("Enter your email")
                .build(arena, t),
        )
        .width(w)
        .addon(InputGroupAddon::single(
            Icon::new(IconKind::Info)
                .size(14.0)
                .color(c.text_muted)
                .build(arena, t),
        ))
        .build(arena, t);

        let g3 = InputGroup::new(
            InputGroupInput::new("")
                .placeholder("Card number")
                .build(arena, t),
        )
        .width(w)
        .addon(InputGroupAddon::single(
            Icon::new(IconKind::Command)
                .size(14.0)
                .color(c.text_muted)
                .build(arena, t),
        ))
        .addon(
            InputGroupAddon::single(
                Icon::new(IconKind::Check)
                    .size(14.0)
                    .color(c.success)
                    .build(arena, t),
            )
            .align(InputGroupAlign::InlineEnd),
        )
        .build(arena, t);

        let g4 = InputGroup::new(
            InputGroupInput::new("")
                .placeholder("Verified token")
                .build(arena, t),
        )
        .width(w)
        .addon(
            InputGroupAddon::new([
                Icon::new(IconKind::Star)
                    .size(14.0)
                    .color(c.warning)
                    .build(arena, t),
                Icon::new(IconKind::Info)
                    .size(14.0)
                    .color(c.text_muted)
                    .build(arena, t),
            ])
            .align(InputGroupAlign::InlineEnd),
        )
        .build(arena, t);

        let body = div()
            .col()
            .items_center()
            .gap(t.space.sm)
            .children([g1, g2, g3, g4])
            .build(arena);

        let card = self.example_frame(
            arena,
            "Icon",
            "Place GPU icons in inline-start or inline-end addons for visual context.",
            body,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_IG_ICON)
            .child(card)
            .build(arena)
    }

    fn ig_ex_text(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let w = 360.0;

        let g_currency =
            InputGroup::new(InputGroupInput::new("").placeholder("0.00").build(arena, t))
                .width(w)
                .addon(InputGroupAddon::single(
                    InputGroupText::new("$").build(arena, t),
                ))
                .addon(
                    InputGroupAddon::single(InputGroupText::new("USD").mono(true).build(arena, t))
                        .align(InputGroupAlign::InlineEnd),
                )
                .build(arena, t);

        let g_domain = InputGroup::new(
            InputGroupInput::new("")
                .placeholder("example.com")
                .build(arena, t),
        )
        .width(w)
        .addon(InputGroupAddon::single(
            InputGroupText::new("https://").mono(true).build(arena, t),
        ))
        .addon(
            InputGroupAddon::single(InputGroupText::new(".com").mono(true).build(arena, t))
                .align(InputGroupAlign::InlineEnd),
        )
        .build(arena, t);

        let g_email = InputGroup::new(
            InputGroupInput::new("")
                .placeholder("Enter your username")
                .build(arena, t),
        )
        .width(w)
        .addon(
            InputGroupAddon::single(InputGroupText::new("@company.com").build(arena, t))
                .align(InputGroupAlign::InlineEnd),
        )
        .build(arena, t);

        let g_counter = InputGroup::new(
            InputGroupTextarea::new("")
                .placeholder("Enter your message")
                .min_height(64.0)
                .build(arena, t),
        )
        .width(w)
        .addon(
            InputGroupAddon::single(InputGroupText::new("120 characters left").build(arena, t))
                .align(InputGroupAlign::BlockEnd),
        )
        .build(arena, t);

        let body = div()
            .col()
            .items_center()
            .gap(t.space.sm)
            .children([g_currency, g_domain, g_email, g_counter])
            .build(arena);

        let card = self.example_frame(
            arena,
            "Text",
            "Display additional text information like currency prefixes, domains, or character counters.",
            body,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_IG_TEXT)
            .child(card)
            .build(arena)
    }
}

fn labeled_row(arena: &mut UiArena, t: &EayTheme, lbl: &str, node: NodeId) -> NodeId {
    div()
        .col()
        .items_start()
        .gap(4.0)
        .children([
            text_medium(arena, lbl, t.colors.text_secondary, t.type_scale.caption),
            node,
        ])
        .build(arena)
}

#[allow(dead_code)]
fn _keep_semibold(_: fn(&mut UiArena, &str, eayui_core::Rgba, f32) -> NodeId) {}
