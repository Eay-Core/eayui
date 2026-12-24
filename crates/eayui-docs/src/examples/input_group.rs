//! Interactive hero preview and core examples for `/docs/components/input-group`.

use crate::DocsApp;
use crate::anchors::*;
use crate::fields::{FIELD_IG_BASE, field_focused};
use crate::previews::*;
use eayui_components::{
    AlertBanner, Badge, BadgeTone, ButtonVariant, Icon, IconKind, InputGroup, InputGroupAddon,
    InputGroupAlign, InputGroupButton, InputGroupButtonSize, InputGroupInput, InputGroupText,
    InputGroupTextarea, Separator, ui,
};
use eayui_core::{EayTheme, NodeId, UiArena};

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
    let search_in = ui!(arena, theme =>
        InputGroupInput(s.ig_search.as_str(), placeholder: "Search...", field_id: FIELD_IG_BASE)
    );
    let results_lbl = if s.ig_search.is_empty() {
        "12 results".to_string()
    } else {
        format!("{} matches", (s.ig_search.len() % 7) + 1)
    };

    // 2. URL input with https:// prefix and trailing info icon
    let url_in = ui!(arena, theme =>
        InputGroupInput(
            s.ig_url.as_str(),
            placeholder: "example.com",
            field_id: FIELD_IG_BASE + 1,
        )
    );

    // 3. AI prompt composer with block-end toolbar & mode switcher
    let modes = ["Auto", "Agent", "Manual"];
    let mode_lbl = modes[s.ig_mode_idx.min(modes.len() - 1)];

    // "+" inserts an `@` context mention into the prompt (focuses it, undoable).
    let prompt_key = eayui_core::auto_field_of(eayui_core::auto_field_action(FIELD_IG_BASE + 2))
        .unwrap_or(FIELD_IG_BASE + 2);
    let left_tools = ui!(arena, theme =>
        Row(
            items_center,
            gap: 6.0,
            children: [
                InputGroupButton::icon_only(IconKind::Plus)
                    .variant(ButtonVariant::Outline)
                    .rounded_full(true)
                    .on_click(eayui_core::Action::from_id(
                        arena.auto_field_wrap_action(prompt_key, "@", ""),
                    )),
                InputGroupButton(
                    mode_lbl,
                    trailing_icon: IconKind::ChevronDown,
                    on_click: crate::Msg::Demo(crate::DemoMsg::Ig(crate::IgMsg::ModeToggle)),
                ),
            ],
        )
    );
    let right_tools = ui!(arena, theme =>
        Row(
            items_center,
            gap: 8.0,
            children: [
                InputGroupText(
                    if s.ig_send_count > 0 {
                        format!("Sent ({})", s.ig_send_count)
                    } else {
                        "52% used".to_string()
                    },
                ),
                Separator::vertical(),
                InputGroupButton::icon_only(IconKind::ArrowRight)
                    .variant(ButtonVariant::Primary)
                    .rounded_full(true)
                    .on_click(crate::Msg::Demo(crate::DemoMsg::Ig(
                        crate::IgMsg::SendPrompt,
                    ))),
            ],
        )
    );

    // 4. Verified handle with check indicator
    let handle_in = ui!(arena, theme => InputGroupInput("@nannndev"));
    let check_badge = ui!(arena, theme =>
        Row(
            w: 18.0,
            h: 18.0,
            items_center,
            justify_center,
            bg: c.success,
            rounded: theme.radius.full,
            child: Icon(IconKind::Check, size: 11.0, color: c.canvas),
        )
    );

    ui!(arena, theme =>
        Column(
            w: w,
            gap: theme.space.sm,
            children: [
                InputGroup(
                    search_in,
                    focused: field_focused(arena, FIELD_IG_BASE),
                    width: w,
                    addon: InputGroupAddon::single(ui!(arena, theme =>
                        Icon(IconKind::Search, size: 14.0, color: c.text_muted)
                    )),
                    addon: InputGroupAddon::single(ui!(arena, theme => InputGroupText(results_lbl))).align(InputGroupAlign::InlineEnd),
                ),
                InputGroup(
                    url_in,
                    focused: field_focused(arena, FIELD_IG_BASE + 1),
                    width: w,
                    addon: InputGroupAddon::single(ui!(arena, theme =>
                        InputGroupText("https://", mono: true)
                    )),
                    addon: InputGroupAddon::single(ui!(arena, theme =>
                        Icon(IconKind::Info, size: 14.0, color: c.text_muted)
                    )).align(InputGroupAlign::InlineEnd),
                ),
                InputGroup(
                    InputGroupTextarea(
                        s.ig_prompt.as_str(),
                        placeholder: "Ask, Search or Chat...",
                        min_height: 64.0,
                        field_id: FIELD_IG_BASE + 2,
                        submit_on_enter: true,
                    ),
                    focused: field_focused(arena, FIELD_IG_BASE + 2),
                    width: w,
                    addon: InputGroupAddon::new([left_tools, right_tools])
                        .align(InputGroupAlign::BlockEnd)
                        .space_between(true),
                ),
                if s.ig_mode_open {
                    let mode_menu = ui!(arena, theme =>
                        Row(
                            w: w,
                            items_center,
                            gap: 6.0,
                            px: 10.0,
                            py: 6.0,
                            bg: c.surface,
                            border: (1.0, c.border),
                            rounded: theme.radius.md,
                            children: [
                                Text("Mode:", color: c.text_muted, size: theme.type_scale.caption),
                                Row(
                                    gap: 4.0,
                                    children: [
                                        for (idx, &lbl) in modes.iter().enumerate() {
                                            let active = s.ig_mode_idx == idx;
                                            InputGroupButton(
                                                lbl,
                                                variant: if active {
                                                    ButtonVariant::Secondary
                                                } else {
                                                    ButtonVariant::Ghost
                                                },
                                                size: InputGroupButtonSize::Sm,
                                                on_click: crate::Msg::Demo(crate::DemoMsg::Ig(
                                                    crate::IgMsg::ModeOpt(idx),
                                                )),
                                            )
                                        }
                                    ],
                                ),
                            ],
                        )
                    );
                    mode_menu
                }
                InputGroup(
                    handle_in,
                    width: w,
                    addon: InputGroupAddon::single(check_badge).align(InputGroupAlign::InlineEnd),
                ),
            ],
        )
    )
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
        let box_el = ui!(arena, t =>
            Column(
                w_full,
                p: t.space.md,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.md,
                child: Text(tree, color: c.text_secondary, size: t.type_scale.small, family: Mono),
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_IG_COMPOSITION,
                child: self.example_frame(
                    arena,
                    "Composition",
                    "Use this component tree to pair borderless inputs with aligned addons and compact actions.",
                    box_el,
                ),
            )
        )
    }

    fn ig_ex_align(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let w = 360.0;

        let g_start = ui!(arena, t =>
            InputGroup(
                InputGroupInput("", placeholder: "Search..."),
                width: w,
                addon: InputGroupAddon::single(ui!(arena, t =>
                    Icon(IconKind::Search, size: 14.0, color: c.text_muted)
                )).align(InputGroupAlign::InlineStart),
            )
        );

        let g_end = ui!(arena, t =>
            InputGroup(
                InputGroupInput("", placeholder: "Enter password"),
                width: w,
                addon: InputGroupAddon::single(ui!(arena, t =>
                    Icon(IconKind::EyeOff, size: 14.0, color: c.text_muted)
                )).align(InputGroupAlign::InlineEnd),
            )
        );

        let g_block_start = ui!(arena, t =>
            InputGroup(
                InputGroupInput("hello-world.rs"),
                width: w,
                addon: InputGroupAddon::new([ui!(arena, t =>
                    InputGroupText("File path", icon: IconKind::File)
                ), ui!(arena, t => Badge("block-start", tone: BadgeTone::Neutral))])
                    .align(InputGroupAlign::BlockStart)
                    .bordered(true)
                    .space_between(true),
            )
        );

        let g_block_end = ui!(arena, t =>
            InputGroup(
                InputGroupInput("280.00"),
                width: w,
                addon: InputGroupAddon::new([ui!(arena, t =>
                    InputGroupText("USD · billed monthly")
                ), ui!(arena, t => Badge("block-end", tone: BadgeTone::Neutral))])
                    .align(InputGroupAlign::BlockEnd)
                    .bordered(true)
                    .space_between(true),
            )
        );

        let body = ui!(arena, t =>
            Column(
                w_full,
                items_center,
                gap: t.space.sm,
                children: [
                    AlertBanner(
                        "Addon Alignment",
                        "InputGroupAddon supports inline-start (default), inline-end, block-start, and block-end so addons align cleanly without breaking Tab focus order.",
                    ),
                    labeled_row(arena, t, "inline-start", g_start),
                    labeled_row(arena, t, "inline-end", g_end),
                    labeled_row(arena, t, "block-start", g_block_start),
                    labeled_row(arena, t, "block-end", g_block_end),
                ],
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_IG_ALIGN,
                child: self.example_frame(
                    arena,
                    "Align",
                    "Position InputGroupAddon along inline or block edges relative to the input control.",
                    body,
                ),
            )
        )
    }

    fn ig_ex_icon(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let w = 360.0;

        let body = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.sm,
                children: [
                    InputGroup(
                        InputGroupInput("", placeholder: "Search..."),
                        width: w,
                        addon: InputGroupAddon::single(ui!(arena, t =>
                            Icon(IconKind::Search, size: 14.0, color: c.text_muted)
                        )),
                    ),
                    InputGroup(
                        InputGroupInput("", placeholder: "Enter your email"),
                        width: w,
                        addon: InputGroupAddon::single(ui!(arena, t =>
                            Icon(IconKind::Info, size: 14.0, color: c.text_muted)
                        )),
                    ),
                    InputGroup(
                        InputGroupInput("", placeholder: "Card number"),
                        width: w,
                        addon: InputGroupAddon::single(ui!(arena, t =>
                            Icon(IconKind::Command, size: 14.0, color: c.text_muted)
                        )),
                        addon: InputGroupAddon::single(ui!(arena, t =>
                            Icon(IconKind::Check, size: 14.0, color: c.success)
                        ))
                            .align(InputGroupAlign::InlineEnd),
                    ),
                    InputGroup(
                        InputGroupInput("", placeholder: "Verified token"),
                        width: w,
                        addon: InputGroupAddon::new([ui!(arena, t =>
                            Icon(IconKind::Star, size: 14.0, color: c.warning)
                        ), ui!(arena, t => Icon(IconKind::Info, size: 14.0, color: c.text_muted))])
                            .align(InputGroupAlign::InlineEnd),
                    ),
                ],
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_IG_ICON,
                child: self.example_frame(
                    arena,
                    "Icon",
                    "Place GPU icons in inline-start or inline-end addons for visual context.",
                    body,
                ),
            )
        )
    }

    fn ig_ex_text(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let w = 360.0;

        let body = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.sm,
                children: [
                    InputGroup(
                        InputGroupInput("", placeholder: "0.00"),
                        width: w,
                        addon: InputGroupAddon::single(ui!(arena, t => InputGroupText("$"))),
                        addon: InputGroupAddon::single(ui!(arena, t =>
                            InputGroupText("USD", mono: true)
                        ))
                            .align(InputGroupAlign::InlineEnd),
                    ),
                    InputGroup(
                        InputGroupInput("", placeholder: "example.com"),
                        width: w,
                        addon: InputGroupAddon::single(ui!(arena, t =>
                            InputGroupText("https://", mono: true)
                        )),
                        addon: InputGroupAddon::single(ui!(arena, t =>
                            InputGroupText(".com", mono: true)
                        ))
                            .align(InputGroupAlign::InlineEnd),
                    ),
                    InputGroup(
                        InputGroupInput("", placeholder: "Enter your username"),
                        width: w,
                        addon: InputGroupAddon::single(ui!(arena, t =>
                            InputGroupText("@company.com")
                        ))
                            .align(InputGroupAlign::InlineEnd),
                    ),
                    InputGroup(
                        InputGroupTextarea("", placeholder: "Enter your message", min_height: 64.0),
                        width: w,
                        addon: InputGroupAddon::single(ui!(arena, t =>
                            InputGroupText("120 characters left")
                        )).align(InputGroupAlign::BlockEnd),
                    ),
                ],
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_IG_TEXT,
                child: self.example_frame(
                    arena,
                    "Text",
                    "Display additional text information like currency prefixes, domains, or character counters.",
                    body,
                ),
            )
        )
    }
}

fn labeled_row(arena: &mut UiArena, t: &EayTheme, lbl: &str, node: NodeId) -> NodeId {
    ui!(arena, t =>
        Column(
            items_start,
            gap: 4.0,
            children: [
                Text(
                    lbl,
                    color: t.colors.text_secondary,
                    size: t.type_scale.caption,
                    weight: Medium,
                ),
                node,
            ],
        )
    )
}

#[allow(dead_code)]
fn _keep_semibold(_: fn(&mut UiArena, &str, eayui_core::Rgba, f32) -> NodeId) {}
