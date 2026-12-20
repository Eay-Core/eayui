//! `/ai` agent-interface patterns using the same docs chrome & layout as Components.

mod chat_demo;
mod demo_file_tree;
mod demo_model_prompt;
mod demo_plan_queue;
mod demo_reasoning_sources;
mod demo_subagent_suggestion;
mod demo_terminal_tool;
mod demos_citation;
mod demos_message;
mod demos_stack;
mod demos_task;
mod demos_tests;
mod elements_demo;
mod previews;
pub(crate) mod state;

pub(crate) use state::AiDemoState;

use crate::{ANCHOR_COMP_PREVIEW, ANCHOR_COMP_USAGE, DocsApp, FocusedField};
use eayui_components::{
    Badge, BadgeTone, Breadcrumb, BreadcrumbItem, Button, ButtonVariant, ControlSize, DataTable,
    Separator, TableColumn, TableRow,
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

/// AI component catalog.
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
            "Collapsible + Button + Icon",
            "Displays the workspace files an agent changed as expandable folders and selectable file buttons, keeping per-file actions beside the button rather than nested inside it.",
        ),
        6 => (
            "HoverCard + Button",
            "Anchors a focusable source chip inline within generated prose so hovering or clicking reveals the title, hostname, quoted excerpt, and multi-source navigation.",
        ),
        7 => (
            "ChatBubble + CodeBlock + Button",
            "Renders one conversational turn: a right-aligned user bubble with Edit action, paired with the agent's reply, fenced code blocks, and Copy / Good / Bad / Retry actions.",
        ),
        8 => (
            "InputGroup + Popover",
            "Two dropdown menus inside an InputGroup footer: one picks the model grouped by provider, and the other picks reasoning effort (Low, Medium, High).",
        ),
        9 => (
            "ChainOfThought + Badge",
            "Shows the steps an agent decides on before starting, tracking done, running, and pending states with a live progress count in the collapsible header.",
        ),
        10 => (
            "InputGroup + Attachment + Popover",
            "A message composer combining removable attachment chips in the block-start addon, a live textarea (Enter sends, Shift+Enter adds a line), attach button, model/effort menus, and submit.",
        ),
        11 => (
            "ChainOfThought + Collapsible",
            "Splits the agent's todo list into collapsible To do and Completed sections, shimmering the active in-progress item and expanding optional descriptions inline.",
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

impl DocsApp {
    pub(crate) fn handle_ai_action(&mut self, action_id: ActionId) -> bool {
        let n = PATTERNS.len() as ActionId;
        if (ACT_AI_BASE..ACT_AI_BASE + n).contains(&action_id) {
            self.ai_pattern = (action_id - ACT_AI_BASE) as u8;
            self.ai_open = true;
            self.ai_code = false;
            self.ai_replay_gen = self.ai_replay_gen.wrapping_add(1);
            self.ai_demo.reason_gen = self.ai_demo.reason_gen.wrapping_add(1);
            self.ai_demo.subagent_gen = self.ai_demo.subagent_gen.wrapping_add(1);
            self.ai_demo.term_gen = self.ai_demo.term_gen.wrapping_add(1);
            self.ai_demo.test_gen = self.ai_demo.test_gen.wrapping_add(1);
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
                self.ai_demo.reset();
                self.ai_replay_gen = self.ai_replay_gen.wrapping_add(1);
                self.ai_demo.reason_gen = self.ai_replay_gen;
                self.ai_demo.subagent_gen = self.ai_replay_gen;
                self.ai_demo.term_gen = self.ai_replay_gen;
                self.ai_demo.test_gen = self.ai_replay_gen;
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
            _ => {
                let (handled, toggle_focus) = self.ai_demo.handle_action(action_id);
                if toggle_focus {
                    self.focused_field = if self.focused_field == Some(FocusedField::AiPromptInput)
                    {
                        None
                    } else {
                        Some(FocusedField::AiPromptInput)
                    };
                }
                return handled;
            }
        }
        true
    }

    /// Left-sidebar links for the collapsible AI Components section.
    pub(crate) fn render_ai_sidebar_links(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let idx = (self.ai_pattern as usize).min(PATTERNS.len() - 1);
        let links: Vec<NodeId> = PATTERNS
            .iter()
            .enumerate()
            .map(|(i, &(name, _))| {
                let active = i == idx && matches!(self.route, crate::Route::Ai);
                crate::chrome_sidebar::sidebar_link(
                    arena,
                    t,
                    name,
                    crate::sidebar_icons::ai_pattern_icon(i),
                    active,
                    crate::Msg::Page(crate::PageMsg::Ai(crate::page_msg::AiPageMsg::AiBase(
                        (i as ActionId) as usize,
                    ))),
                )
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
            BreadcrumbItem::link("Docs", crate::Msg::Nav(crate::Nav::Docs)),
            BreadcrumbItem::link("AI Components", crate::Msg::Nav(crate::Nav::Ai)),
            BreadcrumbItem::current(name),
        ])
        .separator(">")
        .build(arena, t);

        let title = text_bold(arena, name, c.text, 26.0);
        let summary = text(arena, blurb, c.text_muted, t.type_scale.small);
        let page_head = div()
            .col()
            .w_full()
            .gap(4.0)
            .children([crumb, title, summary])
            .build(arena);

        let underline_tab = |arena: &mut UiArena, label: &str, active: bool, action: crate::Msg| {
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

        let tab_preview = underline_tab(
            arena,
            "Preview",
            !self.ai_code,
            crate::Msg::Page(crate::PageMsg::Ai(crate::page_msg::AiPageMsg::AiPreview)),
        );
        let tab_code = underline_tab(
            arena,
            "Code",
            self.ai_code,
            crate::Msg::Page(crate::PageMsg::Ai(crate::page_msg::AiPageMsg::AiCode)),
        );
        let reset_btn = Button::new("Reset")
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiReplay))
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
                5 => demo_file_tree::file_tree_code(arena, t),
                6 => demos_citation::inline_citation_code(arena, t),
                7 => demos_message::message_code(arena, t),
                8 => demo_model_prompt::model_selector_code(arena, t),
                9 => demo_plan_queue::plan_code(arena, t),
                10 => demo_model_prompt::prompt_input_code(arena, t),
                11 => demo_plan_queue::queue_code(arena, t),
                12 => demo_reasoning_sources::reasoning_code(arena, t),
                13 => demo_reasoning_sources::sources_code(arena, t),
                14 => demos_stack::stack_trace_code(arena, t),
                15 => demo_subagent_suggestion::subagent_code(arena, t),
                16 => demo_subagent_suggestion::suggestion_code(arena, t),
                17 => demos_task::task_code(arena, t),
                18 => demo_terminal_tool::terminal_code(arena, t),
                19 => demos_tests::test_results_code(arena, t),
                _ => demo_terminal_tool::tool_code(arena, t),
            }
        } else {
            div()
                .col()
                .w_full()
                .items_center()
                .px(24.0)
                .py(28.0)
                .bg(c.canvas)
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
        } else if idx == 11 {
            let queue_table = DataTable::new(
                [
                    TableColumn::new("Todo status").mono(true),
                    TableColumn::new("Section"),
                    TableColumn::new("Trace status"),
                ],
                [
                    TableRow::new(["pending", "To do", "ChainStepStatus::Pending"]),
                    TableRow::new(["in_progress", "To do", "ChainStepStatus::Running (pulsing)"]),
                    TableRow::new(["completed", "Completed", "ChainStepStatus::Done"]),
                ],
            )
            .compact(true)
            .build(arena, t);
            usage_kids.push(text_semibold(
                arena,
                "Status Mapping",
                c.text,
                t.type_scale.label,
            ));
            usage_kids.push(queue_table);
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
                    .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiBase(
                        idx - 1,
                    )))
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
                    .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiBase(
                        idx + 1,
                    )))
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
            .gap(t.space.md)
            .children([
                page_head,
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
