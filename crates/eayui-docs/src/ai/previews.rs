//! Live compositions and router for all 21 AI Component pages.

use crate::DocsApp;
use eayui_components::{
    Button, ButtonVariant, ChainOfThought, ChainStep, ChainStepStatus, ChatBubble, ChatRole,
    CodeBlock, ControlSize,
};
use eayui_core::{Easing, EayTheme, NodeId, UiArena, div, text};

/// Builder snippet shown under the Chain of Thought page.
pub(super) fn chain_code(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    CodeBlock::new(
        "ChainOfThought::new(\"Researched in 3 steps\")\n    .open(true)\n    .on_toggle(ACT_TOGGLE)\n    .step(\n        ChainStep::new(\"Read the build log for dpl_8Kx2\")\n            .open(true)\n            .on_toggle(ACT_STEP_0)\n            .content(log),\n    )\n    .step(ChainStep::new(\"Searched the web for next.js image cache key\").badge(\"nextjs.org\"))\n    .step(ChainStep::new(\"Searched the code for cacheKey\"))\n    .build(arena, theme)",
    )
    .language("rust")
    .build(arena, t)
}

/// Dispatches each AI component index (`0..=20`) to its live interactive demo.
pub(super) fn render_pattern(app: &DocsApp, arena: &mut UiArena, idx: usize) -> NodeId {
    let t = &app.theme;
    match idx {
        0 => chain(app, arena, t),
        1 => super::chat_demo::render(app, arena, t),
        2 => super::elements_demo::render_checkpoint(app, arena, t),
        3 => super::elements_demo::render_confirmation(app, arena, t),
        4 => super::elements_demo::render_context(app, arena, t),
        5 => super::demo_file_tree::render_file_tree(app, arena, t),
        6 => super::demos_citation::render_inline_citation(app, arena, t),
        7 => super::demos_message::render_message(app, arena, t),
        8 => super::demo_model_prompt::render_model_selector(app, arena, t),
        9 => super::demo_plan_queue::render_plan(app, arena, t),
        10 => super::demo_model_prompt::render_prompt_input(app, arena, t),
        11 => super::demo_plan_queue::render_queue(app, arena, t),
        12 => super::demo_reasoning_sources::render_reasoning(app, arena, t),
        13 => super::demo_reasoning_sources::render_sources(app, arena, t),
        14 => super::demos_stack::render_stack_trace(app, arena, t),
        15 => super::demo_subagent_suggestion::render_subagent(app, arena, t),
        16 => super::demo_subagent_suggestion::render_suggestion(app, arena, t),
        17 => super::demos_task::render_task(app, arena, t),
        18 => super::demo_terminal_tool::render_terminal(app, arena, t),
        19 => super::demos_tests::render_test_results(app, arena, t),
        _ => super::demo_terminal_tool::render_tool(app, arena, t),
    }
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
        .on_toggle(crate::Msg::from(crate::page_msg::AiPageMsg::AiToggle));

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
                .on_toggle(crate::Msg::from(crate::page_msg::AiPageMsg::AiStepBase(0)))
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
                .on_toggle(crate::Msg::from(crate::page_msg::AiPageMsg::AiStepBase(
                    1_usize,
                )))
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
                .on_toggle(crate::Msg::from(crate::page_msg::AiPageMsg::AiStepBase(
                    2_usize,
                ))),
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
        .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiReplay))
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
