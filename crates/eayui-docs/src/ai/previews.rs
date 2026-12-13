//! Live compositions for each AI pattern card.

use super::{ACT_AI_BASE, ACT_AI_REPLAY, ACT_AI_STEP_BASE, ACT_AI_TOGGLE};
use crate::DocsApp;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ChainOfThought, ChainStep, ChainStepStatus,
    ChatBubble, ChatMessage, ChatRole, CodeBlock, Collapsible, ControlSize, InputPrompt, LogLevel,
    LogLine, LogViewer, StepItem, StepStatus, Steps, TreeNode, TreeView,
};
use eayui_core::{Easing, EayTheme, NodeId, UiArena, div, text, text_medium, text_mono};

/// Builder snippet shown under the Chain of Thought page.
pub(super) fn chain_code(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    CodeBlock::new(
        "ChainOfThought::new(\"Researched in 3 steps\")\n    .open(true)\n    .on_toggle(ACT_TOGGLE)\n    .step(\n        ChainStep::new(\"Read the build log for dpl_8Kx2\")\n            .open(true)\n            .on_toggle(ACT_STEP_0)\n            .content(log),\n    )\n    .step(ChainStep::new(\"Searched the web for next.js image cache key\").badge(\"nextjs.org\"))\n    .step(ChainStep::new(\"Searched the code for cacheKey\"))\n    .build(arena, theme)",
    )
    .language("rust")
    .build(arena, t)
}

pub(super) fn render_pattern(app: &DocsApp, arena: &mut UiArena, idx: usize) -> NodeId {
    let t = &app.theme;
    let body = match idx {
        0 => chain(app, arena, t),
        1 => super::chat_demo::render(app, arena, t),
        2 => super::elements_demo::render_checkpoint(app, arena, t),
        3 => super::elements_demo::render_confirmation(app, arena, t),
        4 => super::elements_demo::render_context(app, arena, t),
        5 => files(arena, t),
        6 => citation(arena, t),
        7 => message(arena, t),
        8 => models(arena, t),
        9 => plan(arena, t),
        10 => prompt(arena, t),
        11 => queue(arena, t),
        12 => reasoning(app, arena, t),
        13 => sources(arena, t),
        14 => stack(arena, t),
        15 => subagent(arena, t),
        16 => suggestion(arena, t),
        17 => task(arena, t),
        18 => terminal(arena, t),
        19 => tests(arena, t),
        _ => tool(arena, t),
    };
    if idx <= 4 {
        return body;
    }
    div().col().w_full().max_w(520.0).child(body).build(arena)
}

fn chain(app: &DocsApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let bubble =
        ChatBubble::new("Why is the checkout deploy so slow?", ChatRole::User).build(arena, t);
    let question = div()
        .row()
        .w_full()
        .justify_end()
        .child(bubble)
        .build(arena);

    // Real-time 3.6s streaming timeline replayed whenever `ai_replay_gen` increments.
    let timeline_key = 0xA1C0_7000_0000 ^ app.ai_replay_gen;
    let prog = arena.animate_tween_from(timeline_key, 0.0, 1.0, 3.6, Easing::Linear);
    let streaming = prog < 0.86;

    let log = CodeBlock::new("install    41s\ncompile    38s\nimages   3m 52s")
        .language("text")
        .build(arena, t);
    let step0_open = app.ai_step_open & 1 != 0;
    let step1_open = app.ai_step_open & 2 != 0;
    let step2_open = app.ai_step_open & 4 != 0;

    let summary_text = if streaming {
        "Researching..."
    } else {
        "Researched in 3 steps"
    };
    let mut trace_b = ChainOfThought::new(summary_text)
        .id(timeline_key)
        .open(app.ai_open)
        .on_toggle(ACT_AI_TOGGLE);

    // Step 1 streams in immediately (0.00 -> 0.30 running, >= 0.30 done)
    if prog < 0.30 {
        trace_b = trace_b.step(
            ChainStep::new("Reading the build log for dpl_8Kx2...")
                .status(ChainStepStatus::Running),
        );
    } else {
        trace_b = trace_b.step(
            ChainStep::new("Read the build log for dpl_8Kx2")
                .status(ChainStepStatus::Done)
                .open(step0_open)
                .on_toggle(ACT_AI_STEP_BASE)
                .content(log),
        );
    }

    // Step 2 streams in at 0.30 (0.30 -> 0.60 running, >= 0.60 done with hostname badges)
    if (0.30..0.60).contains(&prog) {
        trace_b = trace_b.step(
            ChainStep::new("Searching the web for next.js image cache key...")
                .status(ChainStepStatus::Running),
        );
    } else if prog >= 0.60 {
        trace_b = trace_b.step(
            ChainStep::new("Searched the web for next.js image cache key")
                .status(ChainStepStatus::Done)
                .open(step1_open || prog < 0.86)
                .on_toggle(ACT_AI_STEP_BASE + 1)
                .badge("nextjs.org")
                .badge("vercel.com"),
        );
    }

    // Step 3 streams in at 0.60 (0.60 -> 0.86 running, >= 0.86 done)
    if (0.60..0.86).contains(&prog) {
        trace_b = trace_b.step(
            ChainStep::new("Searching the code for cacheKey...").status(ChainStepStatus::Running),
        );
    } else if prog >= 0.86 {
        trace_b = trace_b.step(
            ChainStep::new("Searched the code for cacheKey")
                .status(ChainStepStatus::Done)
                .open(step2_open)
                .on_toggle(ACT_AI_STEP_BASE + 2),
        );
    }

    let trace = trace_b.build(arena, t);

    let mut kids = vec![question, trace];
    if !streaming {
        let ans_alpha = ((prog - 0.86) / 0.14).clamp(0.0, 1.0);
        let answer = div()
            .w_full()
            .opacity(ans_alpha)
            .translate(0.0, (1.0 - ans_alpha) * 6.0)
            .child(text(
                arena,
                "Image optimization takes almost four minutes because its cache key includes the commit hash. Key it on the image directory instead.",
                c.text,
                t.type_scale.body,
            ))
            .build(arena);
        kids.push(answer);
    }

    let replay = Button::new(if streaming { "Running..." } else { "Replay" })
        .variant(ButtonVariant::Outline)
        .size(ControlSize::Sm)
        .on_click(ACT_AI_REPLAY)
        .build(arena, t);
    kids.push(div().row().child(replay).build(arena));

    div()
        .col()
        .w_full()
        .max_w(560.0)
        .gap(t.space.lg)
        .children(kids)
        .build(arena)
}

fn files(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let act = ACT_AI_BASE + 5;
    TreeView::new([TreeNode::branch(
        "src",
        true,
        act,
        [
            TreeNode::leaf("lib.rs", act),
            TreeNode::leaf("chat.rs", act),
        ],
    )])
    .build(arena, t)
}

fn citation(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let sentence = text(
        arena,
        "Layout is solved with taffy.",
        c.text,
        t.type_scale.small,
    );
    let mark = Badge::new("1").tone(BadgeTone::Accent).build(arena, t);
    div()
        .row()
        .items_center()
        .gap(t.space.xs)
        .children([sentence, mark])
        .build(arena)
}

fn message(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let user = ChatMessage::new("You", "Where does drag hit?", ChatRole::User).build(arena, t);
    let agent = ChatMessage::new(
        "eayui",
        "On the rail, so the ratio walks the track.",
        ChatRole::Assistant,
    )
    .build(arena, t);
    div()
        .col()
        .w_full()
        .gap(t.space.sm)
        .children([user, agent])
        .build(arena)
}

fn models(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let model = Button::new("Grok 4")
        .variant(ButtonVariant::Outline)
        .size(ControlSize::Sm)
        .on_click(ACT_AI_BASE + 8)
        .build(arena, t);
    let effort = Button::new("High")
        .variant(ButtonVariant::Outline)
        .size(ControlSize::Sm)
        .on_click(ACT_AI_BASE + 8)
        .build(arena, t);
    div()
        .row()
        .gap(t.space.sm)
        .children([model, effort])
        .build(arena)
}

fn plan(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    Steps::new([
        StepItem::new("Read the page", StepStatus::Completed),
        StepItem::new("Compose the patterns", StepStatus::Current),
        StepItem::new("Rebuild the preview", StepStatus::Upcoming),
    ])
    .build(arena, t)
}

fn prompt(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    InputPrompt::new("Sketch the chat thread", ACT_AI_BASE + 10)
        .model_badge("Grok 4")
        .on_attach(ACT_AI_BASE + 10)
        .build(arena, t)
}

fn queue(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let row = |arena: &mut UiArena, label: &str, tone: BadgeTone| {
        let name = text(arena, label, c.text, t.type_scale.small);
        let badge = Badge::new(if tone == BadgeTone::Success {
            "Done"
        } else {
            "Left"
        })
        .tone(tone)
        .build(arena, t);
        div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([name, badge])
            .build(arena)
    };
    div()
        .col()
        .w_full()
        .gap(t.space.sm)
        .children([
            row(arena, "Wire the nav item", BadgeTone::Neutral),
            row(arena, "Draw the pattern cards", BadgeTone::Neutral),
            row(arena, "Reuse ChatMessage", BadgeTone::Success),
        ])
        .build(arena)
}

fn reasoning(app: &DocsApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let body = text(
        arena,
        "The thumb was the hit target, so the ratio never left a 16px box. The rail is the drag surface.",
        c.text_secondary,
        t.type_scale.small,
    );
    Collapsible::new("Thinking", app.ai_open, ACT_AI_TOGGLE)
        .body(body)
        .build(arena, t)
}

fn sources(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let row = |arena: &mut UiArena, title: &str, url: &str| {
        div()
            .col()
            .gap(2.0)
            .children([
                text_medium(arena, title, c.text, t.type_scale.small),
                text_mono(arena, url, c.text_muted, 11.0),
            ])
            .build(arena)
    };
    div()
        .col()
        .w_full()
        .gap(t.space.sm)
        .children([
            row(arena, "Flexbox layout", "docs/ARCHITECTURE.md"),
            row(
                arena,
                "Component catalog",
                "skills/eayui/references/components.md",
            ),
        ])
        .build(arena)
}

fn stack(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    CodeBlock::new("thread 'main' panicked at range_slider.rs:170\n  drag target was the thumb")
        .language("text")
        .build(arena, t)
}

fn subagent(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let title = text_medium(arena, "Explore", c.text, t.type_scale.small);
    let badge = Badge::new("3 tool calls")
        .tone(BadgeTone::Accent)
        .build(arena, t);
    let head = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .children([title, badge])
        .build(arena);
    let body = text(
        arena,
        "Read tree_view.rs and steps.rs, then returned the pattern list.",
        c.text_secondary,
        t.type_scale.small,
    );
    div()
        .col()
        .w_full()
        .gap(t.space.xs)
        .p(t.space.sm)
        .bg(c.elevated)
        .rounded(t.radius.md)
        .children([head, body])
        .build(arena)
}

fn suggestion(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let chip = |arena: &mut UiArena, label: &str| {
        Button::new(label)
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(ACT_AI_BASE + 16)
            .build(arena, t)
    };
    div()
        .row()
        .wrap()
        .gap(t.space.sm)
        .children([
            chip(arena, "Explain this diff"),
            chip(arena, "Add a test"),
            chip(arena, "Show the shader"),
        ])
        .build(arena)
}

fn task(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    Steps::new([
        StepItem::new("Open the catalog", StepStatus::Completed),
        StepItem::new("Select a pattern", StepStatus::Current),
        StepItem::new("Copy the composition", StepStatus::Upcoming),
    ])
    .build(arena, t)
}

fn terminal(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    LogViewer::new([
        LogLine::new(LogLevel::Info, "$ cargo test -p eayui-docs"),
        LogLine::new(LogLevel::Info, "running 9 tests"),
        LogLine::new(LogLevel::Info, "test result: ok"),
    ])
    .height(96.0)
    .build(arena, t)
}

fn tests(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let row = |arena: &mut UiArena, name: &str, ok: bool| {
        let label = text_mono(arena, name, c.text, 12.0);
        let badge = Badge::new(if ok { "pass" } else { "fail" })
            .tone(if ok {
                BadgeTone::Success
            } else {
                BadgeTone::Danger
            })
            .build(arena, t);
        div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([label, badge])
            .build(arena)
    };
    div()
        .col()
        .w_full()
        .gap(t.space.xs)
        .children([
            row(arena, "slide_hit", true),
            row(arena, "catalog_slugs", true),
            row(arena, "parse_hash", false),
        ])
        .build(arena)
}

fn tool(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let title = text_medium(arena, "read_file", c.text, t.type_scale.small);
    let code = CodeBlock::new("crates/eayui-docs/src/ai/mod.rs").build(arena, t);
    let out = text(
        arena,
        "21 pattern cards, one live preview.",
        c.text_secondary,
        t.type_scale.small,
    );
    div()
        .col()
        .w_full()
        .gap(t.space.xs)
        .children([title, code, out])
        .build(arena)
}
