//! Interactive demos and code snippets for `Checkpoint`, `Confirmation`, and `Context`.

use crate::DocsApp;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ChainOfThought, ChainStep, ChainStepStatus,
    ChatBubble, ChatRole, CodeBlock, ControlSize, HoverCard, Icon, IconKind, Item, ItemActions,
    ItemContent, ItemDescription, ItemMedia, ItemTitle, ItemVariant, ProgressBar, Separator,
};
use eayui_core::{Easing, EayTheme, NodeId, UiArena, div, text, text_medium, text_mono};

// ---------------------------------------------------------------------------
// Checkpoint (idx == 2)
// ---------------------------------------------------------------------------

pub(super) fn checkpoint_code(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    CodeBlock::new(
        "// Marker separator with Restore button after a turn\n\
         let checkpoint = div()\n\
             .row().w_full().items_center().gap(theme.space.sm)\n\
             .children([\n\
                 div().grow(1.0).h(1.0).bg(c.border).build(arena),\n\
                 text(arena, \"Button renamed\", c.text_muted, 11.0),\n\
                 Button::new(\"Restore\")\n\
                     .variant(ButtonVariant::Outline)\n\
                     .size(ControlSize::Sm)\n\
                     .on_click(ACT_RESTORE)\n\
                     .build(arena, theme),\n\
                 div().grow(1.0).h(1.0).bg(c.border).build(arena),\n\
             ])\n\
             .build(arena);",
    )
    .filename("checkpoint.rs")
    .language("rust")
    .build(arena, t)
}

pub(super) fn render_checkpoint(app: &DocsApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let user_1 = div()
        .row()
        .w_full()
        .justify_end()
        .child(
            ChatBubble::new("Rename the button component to action.", ChatRole::User)
                .build(arena, t),
        )
        .build(arena);
    let reply_1 = text(
        arena,
        "Renamed Button to Action in crates/eayui-components/src/button/mod.rs.",
        c.text,
        t.type_scale.small,
    );

    let line_l = div().grow(1.0).h(1.0).bg(c.border).build(arena);
    let line_r = div().grow(1.0).h(1.0).bg(c.border).build(arena);
    let cp_icon = Icon::new(IconKind::Clock)
        .size(12.0)
        .color(c.text_muted)
        .build(arena, t);
    let restore_btn = Button::new(if app.ai_checkpoint_restored {
        "Restored"
    } else {
        "Restore"
    })
    .variant(ButtonVariant::Outline)
    .size(ControlSize::Sm)
    .disabled(app.ai_checkpoint_restored)
    .on_click(crate::Msg::from(
        crate::page_msg::AiPageMsg::AiCheckpointRestore,
    ))
    .build(arena, t);

    let marker = div()
        .row()
        .w_full()
        .items_center()
        .gap(t.space.sm)
        .py(t.space.xs)
        .children([
            line_l,
            cp_icon,
            text_medium(arena, "Button renamed", c.text_muted, t.type_scale.caption),
            restore_btn,
            line_r,
        ])
        .build(arena);

    let mut kids = vec![user_1, reply_1, marker];

    if app.ai_checkpoint_restored {
        let notice = div()
            .row()
            .w_full()
            .justify_between()
            .items_center()
            .p(t.space.sm)
            .bg(c.elevated)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children([
                text(
                    arena,
                    "Restored to checkpoint — later turns dropped.",
                    c.text_secondary,
                    t.type_scale.small,
                ),
                Button::new("Reset Demo")
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiReplay))
                    .build(arena, t),
            ])
            .build(arena);
        kids.push(notice);
    } else {
        let user_2 = div()
            .row()
            .w_full()
            .justify_end()
            .child(ChatBubble::new("Update the docs to match.", ChatRole::User).build(arena, t))
            .build(arena);
        let reply_2 = text(
            arena,
            "Updated the Button docs page to reference Action.",
            c.text,
            t.type_scale.small,
        );
        kids.push(user_2);
        kids.push(reply_2);
    }

    div()
        .col()
        .w_full()
        .max_w(560.0)
        .gap(t.space.md)
        .children(kids)
        .build(arena)
}

// ---------------------------------------------------------------------------
// Confirmation (idx == 3)
// ---------------------------------------------------------------------------

pub(super) fn confirmation_code(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    CodeBlock::new(
        "Item::new()\n\
             .variant(ItemVariant::Outline)\n\
             .media(ItemMedia::icon(IconKind::Command))\n\
             .content(\n\
                 ItemContent::new()\n\
                     .title(ItemTitle::new(\"Run rm -rf dist?\"))\n\
                     .description(ItemDescription::new(\"The command runs in this project.\")),\n\
             )\n\
             .actions(\n\
                 ItemActions::new()\n\
                     .child(Button::new(\"Deny\").variant(ButtonVariant::Outline).on_click(ACT_NO))\n\
                     .child(Button::new(\"Approve\").on_click(ACT_YES)),\n\
             )\n\
             .build(arena, theme)",
    )
    .filename("confirmation.rs")
    .language("rust")
    .build(arena, t)
}

pub(super) fn render_confirmation(app: &DocsApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let question = div()
        .row()
        .w_full()
        .justify_end()
        .child(ChatBubble::new("Clean up the build folder.", ChatRole::User).build(arena, t))
        .build(arena);

    let mut kids = vec![question];

    match app.ai_choice {
        None => {
            let deny = Button::new("Deny")
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Sm)
                .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiNo))
                .build(arena, t);
            let approve = Button::new("Approve")
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Sm)
                .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiYes))
                .build(arena, t);
            let media = ItemMedia::icon(IconKind::Command).build(arena, t);
            let title_n = ItemTitle::new("Run rm -rf dist?").build(arena, t);
            let desc_n = ItemDescription::new("The command runs in this project.").build(arena, t);
            let content = ItemContent::new([title_n, desc_n]).build(arena);
            let actions = ItemActions::new([deny, approve]).build(arena);
            let card = Item::new()
                .variant(ItemVariant::Outline)
                .media(media)
                .content(content)
                .actions(actions)
                .build(arena, t);
            kids.push(card);
        }
        Some(true) => {
            let key = 0xC04F_0000_0000 ^ app.ai_replay_gen;
            let prog = arena.animate_tween_from(key, 0.0, 1.0, 1.2, Easing::Linear);
            let running = prog < 0.75;
            let tool = ChainOfThought::new(if running {
                "Running rm -rf dist..."
            } else {
                "Ran rm -rf dist"
            })
            .id(key)
            .open(false)
            .status(if running {
                ChainStepStatus::Running
            } else {
                ChainStepStatus::Done
            })
            .step(ChainStep::new("exit 0 · removed dist/").status(ChainStepStatus::Done))
            .build(arena, t);
            kids.push(tool);
            if !running {
                let alpha = ((prog - 0.75) / 0.25).clamp(0.0, 1.0);
                kids.push(
                    div()
                        .w_full()
                        .opacity(alpha)
                        .child(text(
                            arena,
                            "Removed the dist folder.",
                            c.text,
                            t.type_scale.small,
                        ))
                        .build(arena),
                );
            }
            kids.push(
                div()
                    .row()
                    .child(
                        Button::new("Reset")
                            .variant(ButtonVariant::Ghost)
                            .size(ControlSize::Sm)
                            .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiReplay))
                            .build(arena, t),
                    )
                    .build(arena),
            );
        }
        Some(false) => {
            let tool = ChainOfThought::new("Denied rm -rf dist")
                .open(false)
                .status(ChainStepStatus::Error)
                .step(ChainStep::new("output-denied").status(ChainStepStatus::Error))
                .build(arena, t);
            kids.push(tool);
            kids.push(text(
                arena,
                "Okay, I left the dist folder in place.",
                c.text,
                t.type_scale.small,
            ));
            kids.push(
                div()
                    .row()
                    .child(
                        Button::new("Reset")
                            .variant(ButtonVariant::Ghost)
                            .size(ControlSize::Sm)
                            .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiReplay))
                            .build(arena, t),
                    )
                    .build(arena),
            );
        }
    }

    div()
        .col()
        .w_full()
        .max_w(560.0)
        .gap(t.space.md)
        .children(kids)
        .build(arena)
}

// ---------------------------------------------------------------------------
// Context (idx == 4)
// ---------------------------------------------------------------------------

pub(super) fn context_code(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    CodeBlock::new(
        "let trigger = Button::new(format!(\"{percent}% context\"))\n\
             .variant(ButtonVariant::Outline)\n\
             .size(ControlSize::Sm)\n\
             .on_click(ACT_TOGGLE)\n\
             .build(arena, theme);\n\
         \n\
         let content = div().col().w(240.0).gap(theme.space.sm)\n\
             .children([\n\
                 header_row,\n\
                 ProgressBar::new(220.0, used as f32 / limit as f32).build(arena, theme),\n\
             ])\n\
             .build(arena);\n\
         \n\
         HoverCard::new(trigger, content)\n\
             .open(is_open)\n\
             .build(arena, theme)",
    )
    .filename("context_usage.rs")
    .language("rust")
    .build(arena, t)
}

pub(super) fn render_context(app: &DocsApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let presets: [(u32, u32, u32); 3] = [
        (46_200, 12_800, 25_000),  // 42% of 200k
        (82_400, 21_600, 32_000),  // 68% of 200k
        (118_000, 29_500, 34_500), // 91% of 200k
    ];
    let (input_t, output_t, cached_t) = presets[(app.ai_context_step as usize) % presets.len()];
    let limit: u32 = 200_000;
    let used = input_t + output_t + cached_t;
    let ratio = (used as f32 / limit as f32).clamp(0.0, 1.0);
    let pct = (ratio * 100.0).round() as u32;

    let trigger = Button::new(format!("{pct}% context"))
        .variant(ButtonVariant::Outline)
        .size(ControlSize::Sm)
        .on_click(crate::Msg::from(
            crate::page_msg::AiPageMsg::AiContextToggle,
        ))
        .build(arena, t);

    let kv = |arena: &mut UiArena, k: &str, v: String| {
        div()
            .row()
            .w_full()
            .justify_between()
            .children([
                text(arena, k, c.text_muted, t.type_scale.caption),
                text_mono(arena, v, c.text_secondary, t.type_scale.caption),
            ])
            .build(arena)
    };

    let card_body = div()
        .col()
        .w(248.0)
        .gap(t.space.sm)
        .children([
            div()
                .row()
                .w_full()
                .justify_between()
                .items_center()
                .children([
                    text_medium(arena, "Context Window", c.text, t.type_scale.small),
                    text_mono(
                        arena,
                        format!("{}k / {}k", used / 1000, limit / 1000),
                        c.text_muted,
                        t.type_scale.caption,
                    ),
                ])
                .build(arena),
            ProgressBar::new(224.0, ratio).build(arena, t),
            Separator::horizontal().build(arena, t),
            kv(arena, "Input tokens", format!("{input_t}")),
            kv(arena, "Output tokens", format!("{output_t}")),
            kv(arena, "Cached prompt", format!("{cached_t}")),
        ])
        .build(arena);

    let hover_card = HoverCard::new(trigger, card_body)
        .visible(app.ai_context_open)
        .build(arena, t);

    let controls = div()
        .row()
        .items_center()
        .gap(t.space.sm)
        .children([
            hover_card,
            Button::new("Simulate +Tokens")
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Sm)
                .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiContextStep))
                .build(arena, t),
            Badge::new(if pct >= 85 { "Near Limit" } else { "Healthy" })
                .tone(if pct >= 85 {
                    BadgeTone::Warning
                } else {
                    BadgeTone::Success
                })
                .build(arena, t),
        ])
        .build(arena);

    div()
        .col()
        .w_full()
        .min_h(210.0)
        .gap(t.space.md)
        .children([
            controls,
            text(
                arena,
                "Click the context button to toggle the HoverCard, or simulate token growth across turns.",
                c.text_muted,
                t.type_scale.caption,
            ),
        ])
        .build(arena)
}
