//! Interactive streaming `Chat` demo
//! (Message Scroller + scripted multi-turn Reasoning -> Tool -> Streaming Reply).

use crate::DocsApp;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ChainOfThought, ChainStep, ChainStepStatus,
    ChatBubble, ChatMarker, ChatRole, CodeBlock, ControlSize, InputPrompt,
};
use eayui_core::{Easing, EayTheme, NodeId, ScrollId, UiArena, div, text};

const SCROLL_AI_CHAT: ScrollId = 91_201;

struct ScriptTurn {
    user: &'static str,
    reasoning_ing: &'static str,
    reasoning_done: &'static str,
    tool_ing: &'static str,
    tool_done: &'static str,
    tool_out: &'static str,
    reply: &'static str,
}

const SCRIPT: [ScriptTurn; 3] = [
    ScriptTurn {
        user: "Add a dark mode toggle to the settings page.",
        reasoning_ing: "Checking how themes are configured...",
        reasoning_done: "Checked theme configuration",
        tool_ing: "Running rg -l EayTheme crates...",
        tool_done: "Ran rg -l EayTheme crates",
        tool_out: "crates/eayui-docs/src/themes.rs",
        reply: "EayTheme::dark() and EayTheme::light() are already set up, so I added a ModeToggle button in the settings navbar.",
    },
    ScriptTurn {
        user: "Make it persist the user's choice across reloads.",
        reasoning_ing: "Inspecting browser_interop for storage helpers...",
        reasoning_done: "Inspected browser_interop storage helpers",
        tool_ing: "Reading crates/eayui-docs/src/browser_interop.rs...",
        tool_done: "Read crates/eayui-docs/src/browser_interop.rs",
        tool_out: "save_theme_prefs() / load_theme_prefs()",
        reply: "Wired save_theme_prefs() on toggle so dark and light mode restore automatically on every reload.",
    },
    ScriptTurn {
        user: "Run cargo xtask check to verify everything passes.",
        reasoning_ing: "Running fmt, clippy, and workspace tests...",
        reasoning_done: "Verified workspace checks",
        tool_ing: "Running cargo xtask check...",
        tool_done: "Ran cargo xtask check",
        tool_out: "xtask check passed (0 warnings)",
        reply: "All workspace tests, strict clippy lints, and 600 LOC guardrails passed cleanly.",
    },
];

pub(super) const MAX_CHAT_TURNS: u8 = SCRIPT.len() as u8;

/// Code snippet displayed under the `Code` tab for the Chat pattern.
pub(super) fn chat_code(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    CodeBlock::new(
        "// Scrollable thread viewport (Message Scroller)\n\
         let thread = div()\n\
             .col()\n\
             .w_full()\n\
             .h(320.0)\n\
             .clip()\n\
             .scroll_y(SCROLL_CHAT)\n\
             .gap(theme.space.md)\n\
             .children(turns)\n\
             .build(arena);\n\
         \n\
         // Prompt composer prefilled with next scripted turn\n\
         let prompt = InputPrompt::new(draft, ACT_SEND)\n\
             .placeholder(\"Ask anything...\")\n\
             .model_badge(\"eayui-agent\")\n\
             .build(arena, theme);",
    )
    .filename("chat_thread.rs")
    .language("rust")
    .build(arena, t)
}

/// Renders the live interactive multi-turn streaming Chat demo.
pub(super) fn render(app: &DocsApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let visible = (app.ai_chat_turns as usize).clamp(1, SCRIPT.len());
    let latest_idx = visible - 1;

    // 3.0s streaming timeline for the latest turn (replays on send or reset)
    let turn_key = 0xC4A7_0000_0000 ^ (app.ai_replay_gen << 8) ^ (visible as u64);
    let prog = arena.animate_tween_from(turn_key, 0.0, 1.0, 3.0, Easing::Linear);
    let is_streaming = prog < 0.99;

    let mut items = vec![ChatMarker::new("Message Scroller · Auto-scroll").build(arena, t)];

    for (i, turn) in SCRIPT.iter().take(visible).enumerate() {
        let p = if i == latest_idx { prog } else { 1.0 };
        items.push(render_turn(arena, t, turn, p, turn_key ^ (i as u64 + 1)));
    }

    let viewport = div()
        .col()
        .w_full()
        .h(340.0)
        .p(t.space.md)
        .gap(t.space.lg)
        .bg(c.canvas)
        .border(1.0, c.border)
        .rounded(t.radius.lg)
        .clip()
        .scroll_y(SCROLL_AI_CHAT)
        .children(items)
        .build(arena);

    let next_prompt = SCRIPT.get(visible).map(|s| s.user).unwrap_or("");
    let placeholder = if visible >= SCRIPT.len() {
        "Script finished — click Reset to start over."
    } else {
        "Send the next scripted message..."
    };

    let composer = InputPrompt::new(
        next_prompt,
        crate::Msg::Page(crate::PageMsg::Ai(crate::page_msg::AiPageMsg::AiChatSend)),
    )
    .placeholder(placeholder)
    .model_badge(if is_streaming {
        "Streaming..."
    } else {
        "eayui-agent"
    })
    .build(arena, t);

    let status_bar = div()
        .row()
        .w_full()
        .justify_between()
        .items_center()
        .children([
            Badge::new(format!("Turn {visible} / {}", SCRIPT.len()))
                .tone(if is_streaming {
                    BadgeTone::Accent
                } else {
                    BadgeTone::Neutral
                })
                .build(arena, t),
            Button::new("Reset Thread")
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Sm)
                .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiReplay))
                .build(arena, t),
        ])
        .build(arena);

    div()
        .col()
        .w_full()
        .max_w(580.0)
        .gap(t.space.sm)
        .children([status_bar, viewport, composer])
        .build(arena)
}

fn render_turn(
    arena: &mut UiArena,
    t: &EayTheme,
    turn: &ScriptTurn,
    prog: f32,
    key: u64,
) -> NodeId {
    let c = &t.colors;
    let user_bubble = ChatBubble::new(turn.user, ChatRole::User).build(arena, t);
    let user_row = div()
        .row()
        .w_full()
        .justify_end()
        .child(user_bubble)
        .build(arena);

    let thinking = prog < 0.62;
    let summary = if thinking {
        "Thinking..."
    } else {
        "Thought for 2 steps"
    };
    let mut trace = ChainOfThought::new(summary).id(key).open(thinking);

    if prog < 0.30 {
        trace = trace.step(ChainStep::new(turn.reasoning_ing).status(ChainStepStatus::Running));
    } else {
        trace = trace.step(ChainStep::new(turn.reasoning_done).status(ChainStepStatus::Done));
    }

    if (0.30..0.62).contains(&prog) {
        trace = trace.step(ChainStep::new(turn.tool_ing).status(ChainStepStatus::Running));
    } else if prog >= 0.62 {
        trace = trace.step(
            ChainStep::new(turn.tool_done)
                .status(ChainStepStatus::Done)
                .open(false)
                .badge(turn.tool_out),
        );
    }

    let mut kids = vec![user_row, trace.build(arena, t)];

    if prog >= 0.62 {
        let frac = ((prog - 0.62) / 0.36).clamp(0.0, 1.0);
        let total_chars = turn.reply.chars().count();
        let take_n = ((total_chars as f32) * frac).ceil() as usize;
        let streamed: String = turn.reply.chars().take(take_n.max(1)).collect();
        let alpha = (frac * 3.0).clamp(0.0, 1.0);
        let reply_node = div()
            .w_full()
            .opacity(alpha)
            .child(text(arena, streamed, c.text, t.type_scale.small))
            .build(arena);
        kids.push(reply_node);
    }

    div()
        .col()
        .w_full()
        .gap(t.space.sm)
        .children(kids)
        .build(arena)
}
