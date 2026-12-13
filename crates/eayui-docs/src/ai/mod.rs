//! `/ai` agent-interface patterns using the same docs chrome & layout as Components.

mod chat_demo;
mod elements_demo;
mod previews;

use crate::{ACT_NAV_AI, ACT_NAV_DOCS, ANCHOR_COMP_PREVIEW, ANCHOR_COMP_USAGE, DocsApp};
use eayui_components::{
    Badge, BadgeTone, Breadcrumb, BreadcrumbItem, Button, ButtonVariant, CodeBlock, ControlSize,
    DataTable, Separator, TableColumn, TableRow,
};
use eayui_core::{ActionId, NodeId, UiArena, div, text, text_bold, text_medium, text_semibold};

/// Selects a pattern card (`11000..11021`).
pub(crate) const ACT_AI_BASE: ActionId = 11_000;
/// Opens or closes Chain of Thought and Reasoning.
pub(crate) const ACT_AI_TOGGLE: ActionId = 11_030;
/// Approves the Confirmation preview.
pub(crate) const ACT_AI_YES: ActionId = 11_031;
/// Denies the Confirmation preview.
pub(crate) const ACT_AI_NO: ActionId = 11_032;
/// Replays / reopens the Chain of Thought summary.
pub(crate) const ACT_AI_REPLAY: ActionId = 11_033;
/// Switches the AI detail view to the Code tab.
pub(crate) const ACT_AI_CODE: ActionId = 11_034;
/// Switches the AI detail view back to the Preview tab.
pub(crate) const ACT_AI_PREVIEW: ActionId = 11_035;
/// Sends the next scripted turn in the Chat demo.
pub(crate) const ACT_AI_CHAT_SEND: ActionId = 11_036;
/// Restores the Checkpoint demo back to the marked turn.
pub(crate) const ACT_AI_CHECKPOINT_RESTORE: ActionId = 11_037;
/// Toggles the Context HoverCard preview.
pub(crate) const ACT_AI_CONTEXT_TOGGLE: ActionId = 11_038;
/// Steps simulated token usage in the Context preview.
pub(crate) const ACT_AI_CONTEXT_STEP: ActionId = 11_039;
/// Toggles nested Chain of Thought steps (`11040..`).
pub(crate) const ACT_AI_STEP_BASE: ActionId = 11_040;

/// AI pattern catalog (mirrors shadcn AI Elements).
pub(crate) const PATTERNS: [(&str, &str); 21] = [
    (
        "Chain of Thought",
        "A summary that expands into the steps an agent took.",
    ),
    (
        "Chat",
        "The thread. Messages stay put while the reply streams.",
    ),
    (
        "Checkpoint",
        "A point in the conversation you can return to.",
    ),
    ("Confirmation", "Approve or deny a tool before it runs."),
    (
        "Context",
        "How much of the context window the conversation has used.",
    ),
    (
        "File Tree",
        "The files the agent changed, as a folder tree.",
    ),
    (
        "Inline Citation",
        "A source marker sitting in the sentence.",
    ),
    ("Message", "One turn: the person, then the agent's reply."),
    (
        "Model Selector",
        "One control picks the model. The other picks how hard it thinks.",
    ),
    (
        "Plan",
        "The steps the agent plans to take, and how far it has got.",
    ),
    (
        "Prompt Input",
        "A message field with a model badge and a send button.",
    ),
    (
        "Queue",
        "The agent's list, split into what is left and what is done.",
    ),
    ("Reasoning", "The agent's thinking as it streams."),
    ("Sources", "The links the agent used for a reply."),
    ("Stack Trace", "A failed tool call and its stack frames."),
    (
        "Subagent",
        "A subagent run, with its tool calls and result.",
    ),
    ("Suggestion", "A short prompt you can send in one click."),
    ("Task", "The steps the agent takes, as it takes them."),
    (
        "Terminal",
        "A command the agent runs, with output as it streams.",
    ),
    ("Test Results", "A test run, with its suites and failures."),
    ("Tool", "A tool call, from input to output."),
];

fn pattern_composition(idx: usize) -> (&'static str, &'static str) {
    match idx {
        0 => (
            "Collapsible + Steps + Badge",
            "Chain of Thought summarizes multi-step agent reasoning behind a collapsible header so users can scan outcomes first and expand individual tool steps on demand.",
        ),
        1 => (
            "ChatMessage + ChatMarker + ScrollArea",
            "A scrollable conversation thread combining user and assistant bubbles with date markers and stable layout while streaming.",
        ),
        2 => (
            "Separator + Badge + Button",
            "Marks a restorable state snapshot inside a thread so users can rewind edits or branch a conversation cleanly.",
        ),
        3 => (
            "Card + AlertBanner + Button",
            "Human-in-the-loop approval gate rendered inline before an agent executes a destructive or privileged tool call.",
        ),
        4 => (
            "Meter + ProgressBar + Badge",
            "Visualizes token budget consumption across system prompt, conversation history, and tool outputs.",
        ),
        5 => (
            "TreeView + Badge + Icon",
            "Displays workspace files touched by an agent run in a collapsible folder hierarchy with diff status pills.",
        ),
        6 => (
            "Badge + HoverCard / Tooltip",
            "Compact numeric reference pills anchored inline within generated prose to link claims back to primary sources.",
        ),
        7 => (
            "ChatMessage + Avatar + ChatBubble",
            "Single conversational turn pairing role avatar, author metadata, message bubble, and optional attachments.",
        ),
        8 => (
            "Select + SegmentedControl + Badge",
            "Compact dual-control selector for picking the backing model and reasoning effort tier inside a prompt bar.",
        ),
        9 => (
            "Steps + ProgressBar + Badge",
            "Tracks multi-stage execution plans with live pending, active, and completed stage indicators.",
        ),
        10 => (
            "InputPrompt + Attachment + Badge",
            "Composable AI prompt box supporting file attachment chips, active model indicator, and primary submit action.",
        ),
        11 => (
            "Card + Checkbox + Badge",
            "Separates queued follow-up prompts from completed items so users can steer long-running agent sessions.",
        ),
        12 => (
            "Collapsible + Spinner + Text",
            "Streams live model thinking tokens inside a muted disclosure container that stays out of the way of the final answer.",
        ),
        13 => (
            "Card + Badge + Icon",
            "Grouped bibliography card listing verified links and documents cited during an agent response.",
        ),
        14 => (
            "CodeBlock + AlertBanner + Badge",
            "Surfaces failed tool invocations with monospace stack frames and copyable diagnostic context.",
        ),
        15 => (
            "Card + Collapsible + Status",
            "Encapsulates delegated subagent execution with live status indicator, nested tool calls, and returned summary.",
        ),
        16 => (
            "Chips / Button (Outline)",
            "One-click starter prompts displayed in empty states or beneath assistant replies to keep momentum.",
        ),
        17 => (
            "Timeline + Status + Badge",
            "Live chronological feed of individual agent actions as each step starts, streams, and finishes.",
        ),
        18 => (
            "CodeBlock + Status + Badge",
            "Monospace command runner output card showing invoked command, exit status, and streaming stdout/stderr.",
        ),
        19 => (
            "Card + ProgressBar + Badge",
            "Summarizes automated test suites with pass/fail counts and highlighted failure diagnostics.",
        ),
        _ => (
            "Card + CodeBlock + Badge",
            "Structured tool invocation card presenting tool name, JSON arguments, execution state, and formatted output.",
        ),
    }
}

fn pattern_code_snippet(name: &str, primitives: &str) -> String {
    format!(
        "use eayui_components::{{Badge, BadgeTone, Card, ui}};\n\
         \n\
         // {name} — composed from: {primitives}\n\
         ui!(arena, theme =>\n\
             Card(\n\
                 \"{name}\",\n\
                 action: Badge(\"AI Component\", tone: BadgeTone::Accent),\n\
                 children: [\n\
                     // Compose {primitives} inside ui! with your ActionId handlers\n\
                 ],\n\
             )\n\
         )"
    )
}

impl DocsApp {
    pub(crate) fn handle_ai_action(&mut self, action_id: ActionId) -> bool {
        let n = PATTERNS.len() as ActionId;
        if (ACT_AI_BASE..ACT_AI_BASE + n).contains(&action_id) {
            self.ai_pattern = (action_id - ACT_AI_BASE) as u8;
            self.ai_open = true;
            self.ai_code = false;
            self.ai_replay_gen = self.ai_replay_gen.wrapping_add(1);
            self.navigate_to(crate::Route::Ai);
            return true;
        }
        if (ACT_AI_STEP_BASE..ACT_AI_STEP_BASE + 8).contains(&action_id) {
            let bit = 1u8 << (action_id - ACT_AI_STEP_BASE);
            self.ai_step_open ^= bit;
            return true;
        }
        match action_id {
            ACT_AI_TOGGLE => self.ai_open = !self.ai_open,
            ACT_AI_YES => {
                self.ai_choice = Some(true);
                self.ai_replay_gen = self.ai_replay_gen.wrapping_add(1);
            }
            ACT_AI_NO => self.ai_choice = Some(false),
            ACT_AI_REPLAY => {
                self.ai_open = true;
                self.ai_step_open = 1;
                self.ai_choice = None;
                self.ai_chat_turns = 1;
                self.ai_checkpoint_restored = false;
                self.ai_context_step = 0;
                self.ai_replay_gen = self.ai_replay_gen.wrapping_add(1);
            }
            ACT_AI_CHAT_SEND => {
                if self.ai_chat_turns < chat_demo::MAX_CHAT_TURNS {
                    self.ai_chat_turns += 1;
                } else {
                    self.ai_chat_turns = 1;
                    self.ai_replay_gen = self.ai_replay_gen.wrapping_add(1);
                }
            }
            ACT_AI_CHECKPOINT_RESTORE => self.ai_checkpoint_restored = true,
            ACT_AI_CONTEXT_TOGGLE => self.ai_context_open = !self.ai_context_open,
            ACT_AI_CONTEXT_STEP => {
                self.ai_context_step = (self.ai_context_step + 1) % 3;
                self.ai_context_open = true;
            }
            ACT_AI_PREVIEW => self.ai_code = false,
            ACT_AI_CODE => self.ai_code = true,
            _ => return false,
        }
        true
    }

    /// Left-sidebar links for the collapsible AI Components section.
    pub(crate) fn render_ai_sidebar_links(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let idx = (self.ai_pattern as usize).min(PATTERNS.len() - 1);
        let links: Vec<NodeId> = PATTERNS
            .iter()
            .enumerate()
            .map(|(i, &(name, _))| {
                let active = i == idx && matches!(self.route, crate::Route::Ai);
                let lbl = if active {
                    text_medium(arena, name, c.text, t.type_scale.small)
                } else {
                    text(arena, name, c.text_muted, t.type_scale.small)
                };
                let mut row = div()
                    .row()
                    .w_full()
                    .items_center()
                    .px(t.space.sm)
                    .py(5.0)
                    .rounded(t.radius.sm)
                    .hover_bg(c.elevated)
                    .on_click(ACT_AI_BASE + i as ActionId)
                    .child(lbl);
                if active {
                    row = row.bg(c.elevated);
                }
                row.build(arena)
            })
            .collect();
        div().col().w_full().gap(2.0).children(links).build(arena)
    }

    /// Renders the selected AI component detail matching regular Components layout.
    pub(crate) fn render_ai_page(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let idx = (self.ai_pattern as usize).min(PATTERNS.len() - 1);
        let (name, blurb) = PATTERNS[idx];
        let (primitives, usage_desc) = pattern_composition(idx);

        let crumb = Breadcrumb::new([
            BreadcrumbItem::link("Docs", ACT_NAV_DOCS),
            BreadcrumbItem::link("AI Components", ACT_NAV_AI),
            BreadcrumbItem::current(name),
        ])
        .separator(">")
        .build(arena, t);

        let title = text_bold(arena, name, c.text, 28.0);
        let summary = text(arena, blurb, c.text_muted, t.type_scale.body);

        let badge_row = div()
            .row()
            .wrap()
            .items_center()
            .gap(t.space.xs)
            .children([
                Badge::new("AI Components")
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
                Badge::new("ui! Macro + Builder")
                    .tone(BadgeTone::Accent)
                    .build(arena, t),
                Badge::new(format!("{} / {}", idx + 1, PATTERNS.len()))
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
            ])
            .build(arena);

        let underline_tab = |arena: &mut UiArena, label: &str, active: bool, action: ActionId| {
            let lbl = if active {
                text_semibold(arena, label, c.text, t.type_scale.small)
            } else {
                text_medium(arena, label, c.text_muted, t.type_scale.small)
            };
            let bar = div()
                .w_full()
                .h(2.0)
                .bg(if active { c.accent } else { c.canvas })
                .build(arena);
            div()
                .col()
                .gap(t.space.xs)
                .px(t.space.sm)
                .py(t.space.xs)
                .hover_bg(c.elevated)
                .rounded(t.radius.sm)
                .on_click(action)
                .children([lbl, bar])
                .build(arena)
        };

        let tab_preview = underline_tab(arena, "Preview", !self.ai_code, ACT_AI_PREVIEW);
        let tab_code = underline_tab(arena, "Code", self.ai_code, ACT_AI_CODE);
        let reset_btn = Button::new("Reset")
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .on_click(ACT_AI_REPLAY)
            .build(arena, t);

        let tabs_bar = div()
            .col()
            .w_full()
            .anchor(ANCHOR_COMP_PREVIEW)
            .children([
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(t.space.sm)
                    .children([
                        div()
                            .row()
                            .items_center()
                            .gap(t.space.sm)
                            .children([tab_preview, tab_code])
                            .build(arena),
                        reset_btn,
                    ])
                    .build(arena),
                Separator::horizontal().build(arena, t),
            ])
            .build(arena);

        let stage_content = if self.ai_code {
            match idx {
                0 => previews::chain_code(arena, t),
                1 => chat_demo::chat_code(arena, t),
                2 => elements_demo::checkpoint_code(arena, t),
                3 => elements_demo::confirmation_code(arena, t),
                4 => elements_demo::context_code(arena, t),
                _ => CodeBlock::new(pattern_code_snippet(name, primitives))
                    .filename("ai_pattern.rs")
                    .language("rust")
                    .build(arena, t),
            }
        } else {
            div()
                .col()
                .w_full()
                .p(t.space.xl)
                .bg(c.surface)
                .border(1.0, c.border)
                .rounded(t.radius.lg)
                .child(previews::render_pattern(self, arena, idx))
                .build(arena)
        };

        let mut usage_kids = vec![
            text_semibold(arena, "Usage & Composition", c.text, t.type_scale.heading),
            text(arena, usage_desc, c.text_secondary, t.type_scale.body),
            div()
                .row()
                .wrap()
                .items_center()
                .gap(t.space.xs)
                .children([
                    text_medium(arena, "Built with:", c.text_muted, t.type_scale.small),
                    Badge::new(primitives)
                        .tone(BadgeTone::Neutral)
                        .build(arena, t),
                ])
                .build(arena),
        ];
        if idx == 0 {
            let steps_table = DataTable::new(
                [
                    TableColumn::new("Step"),
                    TableColumn::new("Status").mono(true),
                    TableColumn::new("Title Tense"),
                ],
                [
                    TableRow::new(["Running", "ChainStepStatus::Running", "Searching for ..."]),
                    TableRow::new([
                        "Done, with detail",
                        "ChainStepStatus::Done",
                        "Searched for ...",
                    ]),
                    TableRow::new([
                        "Done, links out",
                        "ChainStepStatus::Done",
                        "Read the Image component docs",
                    ]),
                    TableRow::new([
                        "Failed",
                        "ChainStepStatus::Error",
                        "Failed to search for ...",
                    ]),
                ],
            )
            .compact(true)
            .build(arena, t);
            usage_kids.push(text_semibold(
                arena,
                "Steps & Status Tense",
                c.text,
                t.type_scale.label,
            ));
            usage_kids.push(steps_table);
        }
        let usage_section = div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .anchor(ANCHOR_COMP_USAGE)
            .children(usage_kids)
            .build(arena);

        let mut nav_btns = Vec::new();
        if idx > 0 {
            let prev_name = PATTERNS[idx - 1].0;
            nav_btns.push(
                Button::new(format!("← {prev_name}"))
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(ACT_AI_BASE + (idx - 1) as ActionId)
                    .build(arena, t),
            );
        } else {
            nav_btns.push(div().build(arena));
        }
        if idx + 1 < PATTERNS.len() {
            let next_name = PATTERNS[idx + 1].0;
            nav_btns.push(
                Button::new(format!("{next_name} →"))
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(ACT_AI_BASE + (idx + 1) as ActionId)
                    .build(arena, t),
            );
        }
        let footer_nav = div()
            .row()
            .w_full()
            .justify_between()
            .items_center()
            .pt(t.space.md)
            .children(nav_btns)
            .build(arena);

        div()
            .col()
            .w_full()
            .max_w(780.0)
            .gap(t.space.lg)
            .children([
                crumb,
                title,
                summary,
                badge_row,
                tabs_bar,
                stage_content,
                Separator::horizontal().build(arena, t),
                usage_section,
                Separator::horizontal().build(arena, t),
                footer_nav,
            ])
            .build(arena)
    }
}
