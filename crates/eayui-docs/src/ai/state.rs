//! Interactive state and action IDs for the AI Components showcase demos.

use eayui_core::ActionId;

/// Toggles folders in the File Tree demo (`11050..11058`).
pub(crate) const ACT_AI_FT_FOLDER_BASE: ActionId = 11_050;
/// Selects a file in the File Tree demo (`11060..11068`).
pub(crate) const ACT_AI_FT_FILE_BASE: ActionId = 11_060;
/// Copies/marks a file action in the File Tree demo.
pub(crate) const ACT_AI_FT_COPY: ActionId = 11_069;

/// Toggles an Inline Citation hover card (`11070..11074`).
pub(crate) const ACT_AI_CITE_BASE: ActionId = 11_070;
/// Previous source in a multi-source citation card.
pub(crate) const ACT_AI_CITE_PREV: ActionId = 11_075;
/// Next source in a multi-source citation card.
pub(crate) const ACT_AI_CITE_NEXT: ActionId = 11_076;

/// Copies the assistant reply in the Message demo.
pub(crate) const ACT_AI_MSG_COPY: ActionId = 11_080;
/// Marks the reply as helpful in the Message demo.
pub(crate) const ACT_AI_MSG_GOOD: ActionId = 11_081;
/// Marks the reply as unhelpful in the Message demo.
pub(crate) const ACT_AI_MSG_BAD: ActionId = 11_082;
/// Retries / regenerates the assistant reply in the Message demo.
pub(crate) const ACT_AI_MSG_RETRY: ActionId = 11_083;
/// Toggles editing the user prompt in the Message demo.
pub(crate) const ACT_AI_MSG_EDIT: ActionId = 11_084;

/// Toggles the model dropdown in the Model Selector demo.
pub(crate) const ACT_AI_MODEL_MENU: ActionId = 11_090;
/// Toggles the reasoning effort dropdown in the Model Selector demo.
pub(crate) const ACT_AI_EFFORT_MENU: ActionId = 11_091;
/// Selects a model (`11092..11097`).
pub(crate) const ACT_AI_MODEL_PICK_BASE: ActionId = 11_092;
/// Selects a reasoning effort tier (`11098..11101`).
pub(crate) const ACT_AI_EFFORT_PICK_BASE: ActionId = 11_098;
/// Dismisses open Model Selector / Prompt Input dropdown menus.
pub(crate) const ACT_AI_MENU_DISMISS: ActionId = 11_102;

/// Toggles the collapsible Plan header.
pub(crate) const ACT_AI_PLAN_TOGGLE: ActionId = 11_105;
/// Toggles the Plan description block inside the collapsible body.
pub(crate) const ACT_AI_PLAN_DESC: ActionId = 11_106;
/// Advances the active Plan step by one.
pub(crate) const ACT_AI_PLAN_ADVANCE: ActionId = 11_107;

/// Focuses the Prompt Input textarea for live keyboard typing.
pub(crate) const ACT_AI_PROMPT_FOCUS: ActionId = 11_110;
/// Attaches the next sample file chip in the Prompt Input demo.
pub(crate) const ACT_AI_PROMPT_ATTACH: ActionId = 11_111;
/// Removes an attachment chip (`11112..11115`).
pub(crate) const ACT_AI_PROMPT_REMOVE_BASE: ActionId = 11_112;
/// Submits the Prompt Input composer.
pub(crate) const ACT_AI_PROMPT_SEND: ActionId = 11_116;
/// Toggles the Prompt Input model menu.
pub(crate) const ACT_AI_PROMPT_MODEL_MENU: ActionId = 11_117;
/// Toggles the Prompt Input effort menu.
pub(crate) const ACT_AI_PROMPT_EFFORT_MENU: ActionId = 11_118;

/// Toggles the Queue "To do" section.
pub(crate) const ACT_AI_QUEUE_TODO_TOGGLE: ActionId = 11_120;
/// Toggles the Queue "Completed" section.
pub(crate) const ACT_AI_QUEUE_DONE_TOGGLE: ActionId = 11_121;
/// Toggles a Queue item between To do and Completed (`11122..11128`).
pub(crate) const ACT_AI_QUEUE_ITEM_BASE: ActionId = 11_122;
/// Toggles a Queue item's collapsible description (`11130..11136`).
pub(crate) const ACT_AI_QUEUE_DESC_BASE: ActionId = 11_130;
/// Advances the next pending Queue item to Completed.
pub(crate) const ACT_AI_QUEUE_ADVANCE: ActionId = 11_138;

/// Toggles the collapsible Reasoning trace.
pub(crate) const ACT_AI_REASON_TOGGLE: ActionId = 11_140;
/// Replays the Reasoning streaming animation.
pub(crate) const ACT_AI_REASON_REPLAY: ActionId = 11_141;

/// Toggles the collapsible Sources panel.
pub(crate) const ACT_AI_SOURCES_TOGGLE: ActionId = 11_144;
/// Selects a source row to inspect its excerpt (`11145..11150`).
pub(crate) const ACT_AI_SOURCES_PICK_BASE: ActionId = 11_145;

/// Toggles the collapsible Stack Trace frames body.
pub(crate) const ACT_AI_STACK_TOGGLE: ActionId = 11_152;
/// Toggles showing internal runtime/framework frames in Stack Trace.
pub(crate) const ACT_AI_STACK_INTERNAL: ActionId = 11_153;
/// Copies the formatted stack trace.
pub(crate) const ACT_AI_STACK_COPY: ActionId = 11_154;
/// Selects a stack frame to preview its code line (`11155..11161`).
pub(crate) const ACT_AI_STACK_FRAME_BASE: ActionId = 11_155;

/// Toggles the Subagent run container.
pub(crate) const ACT_AI_SUBAGENT_TOGGLE: ActionId = 11_162;
/// Replays the Subagent execution timeline.
pub(crate) const ACT_AI_SUBAGENT_REPLAY: ActionId = 11_163;
/// Toggles a nested Subagent tool call (`11164..11168`).
pub(crate) const ACT_AI_SUBAGENT_CALL_BASE: ActionId = 11_164;

/// Switches the Suggestion category filter (`11170..11174`).
pub(crate) const ACT_AI_SUGGEST_CAT_BASE: ActionId = 11_170;
/// Dispatches a Suggestion prompt chip (`11175..11181`).
pub(crate) const ACT_AI_SUGGEST_PICK_BASE: ActionId = 11_175;
/// Clears the dispatched suggestion preview.
pub(crate) const ACT_AI_SUGGEST_CLEAR: ActionId = 11_182;

/// Toggles the collapsible Task group.
pub(crate) const ACT_AI_TASK_TOGGLE: ActionId = 11_184;
/// Advances the active Task step.
pub(crate) const ACT_AI_TASK_ADVANCE: ActionId = 11_185;
/// Toggles detail preview for a Task step (`11186..11191`).
pub(crate) const ACT_AI_TASK_STEP_BASE: ActionId = 11_186;

/// Re-runs the streaming Terminal command.
pub(crate) const ACT_AI_TERM_RERUN: ActionId = 11_192;
/// Copies Terminal output.
pub(crate) const ACT_AI_TERM_COPY: ActionId = 11_193;
/// Clears Terminal output.
pub(crate) const ACT_AI_TERM_CLEAR: ActionId = 11_194;
/// Toggles between passing and failing command output in Terminal.
pub(crate) const ACT_AI_TERM_MODE: ActionId = 11_195;

/// Switches Test Results filter (`11196..11199`: All / Failed / Passed).
pub(crate) const ACT_AI_TEST_FILTER_BASE: ActionId = 11_196;
/// Toggles a Test Results suite (`11200..11203`).
pub(crate) const ACT_AI_TEST_SUITE_BASE: ActionId = 11_200;
/// Toggles the expanded failure assertion trace.
pub(crate) const ACT_AI_TEST_FAIL_DETAIL: ActionId = 11_203;
/// Re-runs the Test Results suite.
pub(crate) const ACT_AI_TEST_RERUN: ActionId = 11_204;

/// Toggles the collapsible Tool call card.
pub(crate) const ACT_AI_TOOL_TOGGLE: ActionId = 11_206;
/// Switches simulated Tool state (`11207..11210`: Done / Running / Error).
pub(crate) const ACT_AI_TOOL_STATE_BASE: ActionId = 11_207;
/// Switches Tool payload tab (`11210`: Output, `11211`: Input).
pub(crate) const ACT_AI_TOOL_TAB_BASE: ActionId = 11_210;
/// Copies the active Tool payload.
pub(crate) const ACT_AI_TOOL_COPY: ActionId = 11_212;

/// Available model choices shared by Model Selector and Prompt Input.
pub(crate) const MODELS: [(&str, &str, &str); 5] = [
    ("OpenAI", "gpt-5", "GPT-5"),
    ("OpenAI", "gpt-5-mini", "GPT-5 mini"),
    ("Anthropic", "claude-sonnet-4-5", "Claude Sonnet 4.5"),
    ("Anthropic", "claude-haiku-4-5", "Claude Haiku 4.5"),
    ("Google", "gemini-2.5-pro", "Gemini 2.5 Pro"),
];

/// Available reasoning effort choices shared by Model Selector and Prompt Input.
pub(crate) const EFFORTS: [(&str, &str, &str); 3] = [
    ("low", "Low", "Fastest, light reasoning"),
    ("medium", "Medium", "Balanced depth & latency"),
    ("high", "High", "Deep multi-step planning"),
];

/// Sample attachment files for the Prompt Input demo.
pub(crate) const ATTACHMENTS: [(&str, &str); 3] = [
    ("calendar.rs", "14 KB"),
    ("theme_tokens.json", "4 KB"),
    ("viewport_fix.png", "86 KB"),
];

/// Per-demo interactive state for the extended AI component pages.
#[derive(Debug, Clone)]
pub(crate) struct AiDemoState {
    // File Tree
    pub(crate) ft_folders_open: u8,
    pub(crate) ft_selected: u8,
    pub(crate) ft_copied: bool,
    // Inline Citation
    pub(crate) cite_open: Option<u8>,
    pub(crate) cite_slide: u8,
    // Message
    pub(crate) msg_copied: bool,
    pub(crate) msg_vote: i8,
    pub(crate) msg_editing: bool,
    pub(crate) msg_retry_gen: u64,
    // Model Selector
    pub(crate) model_menu_open: bool,
    pub(crate) effort_menu_open: bool,
    pub(crate) model_idx: u8,
    pub(crate) effort_idx: u8,
    // Plan
    pub(crate) plan_open: bool,
    pub(crate) plan_show_desc: bool,
    pub(crate) plan_done: u8,
    // Prompt Input
    pub(crate) prompt_text: String,
    pub(crate) prompt_attachments: u8,
    pub(crate) prompt_model_open: bool,
    pub(crate) prompt_effort_open: bool,
    pub(crate) prompt_sent_count: u8,
    pub(crate) prompt_last_sent: String,
    // Queue
    pub(crate) queue_todo_open: bool,
    pub(crate) queue_done_open: bool,
    pub(crate) queue_done_mask: u8,
    pub(crate) queue_desc_open: u8,
    // Reasoning
    pub(crate) reason_open: bool,
    pub(crate) reason_gen: u64,
    // Sources
    pub(crate) sources_open: bool,
    pub(crate) sources_selected: u8,
    // Stack Trace
    pub(crate) stack_open: bool,
    pub(crate) stack_show_internal: bool,
    pub(crate) stack_copied: bool,
    pub(crate) stack_selected: u8,
    // Subagent
    pub(crate) subagent_open: bool,
    pub(crate) subagent_call_open: u8,
    pub(crate) subagent_gen: u64,
    // Suggestion
    pub(crate) suggest_cat: u8,
    pub(crate) suggest_selected: Option<u8>,
    pub(crate) suggest_gen: u64,
    // Task
    pub(crate) task_open: bool,
    pub(crate) task_done: u8,
    pub(crate) task_step_open: u8,
    // Terminal
    pub(crate) term_gen: u64,
    pub(crate) term_copied: bool,
    pub(crate) term_cleared: bool,
    pub(crate) term_fail_mode: bool,
    // Test Results
    pub(crate) test_filter: u8,
    pub(crate) test_suites_open: u8,
    pub(crate) test_fail_detail: bool,
    pub(crate) test_gen: u64,
    // Tool
    pub(crate) tool_open: bool,
    pub(crate) tool_state: u8,
    pub(crate) tool_tab: u8,
    pub(crate) tool_copied: bool,
}

impl Default for AiDemoState {
    fn default() -> Self {
        Self {
            ft_folders_open: 0b0000_1111,
            ft_selected: 1,
            ft_copied: false,
            cite_open: Some(0),
            cite_slide: 0,
            msg_copied: false,
            msg_vote: 0,
            msg_editing: false,
            msg_retry_gen: 1,
            model_menu_open: false,
            effort_menu_open: false,
            model_idx: 0,
            effort_idx: 1,
            plan_open: true,
            plan_show_desc: true,
            plan_done: 2,
            prompt_text: String::from("Refactor CalendarHeatmap to clip horizontal panning."),
            prompt_attachments: 0b011,
            prompt_model_open: false,
            prompt_effort_open: false,
            prompt_sent_count: 0,
            prompt_last_sent: String::new(),
            queue_todo_open: true,
            queue_done_open: true,
            queue_done_mask: 0b0001_0000,
            queue_desc_open: 0b0000_0010,
            reason_open: true,
            reason_gen: 1,
            sources_open: true,
            sources_selected: 0,
            stack_open: true,
            stack_show_internal: false,
            stack_copied: false,
            stack_selected: 0,
            subagent_open: true,
            subagent_call_open: 0b001,
            subagent_gen: 1,
            suggest_cat: 0,
            suggest_selected: None,
            suggest_gen: 1,
            task_open: true,
            task_done: 2,
            task_step_open: 0b0100,
            term_gen: 1,
            term_copied: false,
            term_cleared: false,
            term_fail_mode: false,
            test_filter: 0,
            test_suites_open: 0b11,
            test_fail_detail: true,
            test_gen: 1,
            tool_open: true,
            tool_state: 0,
            tool_tab: 0,
            tool_copied: false,
        }
    }
}

impl AiDemoState {
    /// Resets all interactive AI demos back to their defaults.
    pub(crate) fn reset(&mut self) {
        *self = Self::default();
    }

    /// Submits the current prompt draft if non-empty or carrying attachments.
    pub(crate) fn submit_prompt(&mut self) {
        let trimmed = self.prompt_text.trim();
        if trimmed.is_empty() && self.prompt_attachments == 0 {
            return;
        }
        let att_count = self.prompt_attachments.count_ones();
        self.prompt_last_sent = if trimmed.is_empty() {
            format!("Sent {att_count} attachment(s)")
        } else if att_count > 0 {
            format!("{trimmed} (+{att_count} files)")
        } else {
            trimmed.to_string()
        };
        self.prompt_sent_count = self.prompt_sent_count.saturating_add(1);
        self.prompt_text.clear();
        self.prompt_attachments = 0;
        self.prompt_model_open = false;
        self.prompt_effort_open = false;
    }

    /// Handles actions for File Tree, Inline Citation, Message, Model Selector, Plan, Prompt Input, and Queue.
    /// Returns `(handled, toggle_prompt_focus)`.
    pub(crate) fn handle_action(&mut self, action_id: ActionId) -> (bool, bool) {
        if (ACT_AI_FT_FOLDER_BASE..ACT_AI_FT_FOLDER_BASE + 8).contains(&action_id) {
            let bit = 1u8 << (action_id - ACT_AI_FT_FOLDER_BASE);
            self.ft_folders_open ^= bit;
            return (true, false);
        }
        if (ACT_AI_FT_FILE_BASE..ACT_AI_FT_FILE_BASE + 8).contains(&action_id) {
            self.ft_selected = (action_id - ACT_AI_FT_FILE_BASE) as u8;
            self.ft_copied = false;
            return (true, false);
        }
        if (ACT_AI_CITE_BASE..ACT_AI_CITE_BASE + 4).contains(&action_id) {
            let idx = (action_id - ACT_AI_CITE_BASE) as u8;
            self.cite_open = if self.cite_open == Some(idx) {
                None
            } else {
                Some(idx)
            };
            self.cite_slide = 0;
            return (true, false);
        }
        if (ACT_AI_MODEL_PICK_BASE..ACT_AI_MODEL_PICK_BASE + MODELS.len() as ActionId)
            .contains(&action_id)
        {
            self.model_idx = (action_id - ACT_AI_MODEL_PICK_BASE) as u8;
            self.model_menu_open = false;
            self.prompt_model_open = false;
            return (true, false);
        }
        if (ACT_AI_EFFORT_PICK_BASE..ACT_AI_EFFORT_PICK_BASE + EFFORTS.len() as ActionId)
            .contains(&action_id)
        {
            self.effort_idx = (action_id - ACT_AI_EFFORT_PICK_BASE) as u8;
            self.effort_menu_open = false;
            self.prompt_effort_open = false;
            return (true, false);
        }
        if (ACT_AI_PROMPT_REMOVE_BASE..ACT_AI_PROMPT_REMOVE_BASE + ATTACHMENTS.len() as ActionId)
            .contains(&action_id)
        {
            let bit = 1u8 << (action_id - ACT_AI_PROMPT_REMOVE_BASE);
            self.prompt_attachments &= !bit;
            return (true, false);
        }
        if (ACT_AI_QUEUE_ITEM_BASE..ACT_AI_QUEUE_ITEM_BASE + 6).contains(&action_id) {
            let bit = 1u8 << (action_id - ACT_AI_QUEUE_ITEM_BASE);
            self.queue_done_mask ^= bit;
            return (true, false);
        }
        if (ACT_AI_QUEUE_DESC_BASE..ACT_AI_QUEUE_DESC_BASE + 6).contains(&action_id) {
            let bit = 1u8 << (action_id - ACT_AI_QUEUE_DESC_BASE);
            self.queue_desc_open ^= bit;
            return (true, false);
        }
        if (ACT_AI_SOURCES_PICK_BASE..ACT_AI_SOURCES_PICK_BASE + 5).contains(&action_id) {
            self.sources_selected = (action_id - ACT_AI_SOURCES_PICK_BASE) as u8;
            return (true, false);
        }
        if (ACT_AI_STACK_FRAME_BASE..ACT_AI_STACK_FRAME_BASE + 6).contains(&action_id) {
            self.stack_selected = (action_id - ACT_AI_STACK_FRAME_BASE) as u8;
            return (true, false);
        }
        if (ACT_AI_SUBAGENT_CALL_BASE..ACT_AI_SUBAGENT_CALL_BASE + 4).contains(&action_id) {
            let bit = 1u8 << (action_id - ACT_AI_SUBAGENT_CALL_BASE);
            self.subagent_call_open ^= bit;
            return (true, false);
        }
        if (ACT_AI_SUGGEST_CAT_BASE..ACT_AI_SUGGEST_CAT_BASE + 4).contains(&action_id) {
            self.suggest_cat = (action_id - ACT_AI_SUGGEST_CAT_BASE) as u8;
            return (true, false);
        }
        if (ACT_AI_SUGGEST_PICK_BASE..ACT_AI_SUGGEST_PICK_BASE + 6).contains(&action_id) {
            self.suggest_selected = Some((action_id - ACT_AI_SUGGEST_PICK_BASE) as u8);
            self.suggest_gen = self.suggest_gen.wrapping_add(1);
            return (true, false);
        }
        if (ACT_AI_TASK_STEP_BASE..ACT_AI_TASK_STEP_BASE + 5).contains(&action_id) {
            let bit = 1u8 << (action_id - ACT_AI_TASK_STEP_BASE);
            self.task_step_open ^= bit;
            return (true, false);
        }
        if (ACT_AI_TEST_FILTER_BASE..ACT_AI_TEST_FILTER_BASE + 3).contains(&action_id) {
            self.test_filter = (action_id - ACT_AI_TEST_FILTER_BASE) as u8;
            return (true, false);
        }
        if (ACT_AI_TEST_SUITE_BASE..ACT_AI_TEST_SUITE_BASE + 3).contains(&action_id) {
            let bit = 1u8 << (action_id - ACT_AI_TEST_SUITE_BASE);
            self.test_suites_open ^= bit;
            return (true, false);
        }
        if (ACT_AI_TOOL_STATE_BASE..ACT_AI_TOOL_STATE_BASE + 3).contains(&action_id) {
            self.tool_state = (action_id - ACT_AI_TOOL_STATE_BASE) as u8;
            self.tool_open = true;
            self.tool_copied = false;
            return (true, false);
        }
        if (ACT_AI_TOOL_TAB_BASE..ACT_AI_TOOL_TAB_BASE + 2).contains(&action_id) {
            self.tool_tab = (action_id - ACT_AI_TOOL_TAB_BASE) as u8;
            self.tool_copied = false;
            return (true, false);
        }
        match action_id {
            ACT_AI_FT_COPY => self.ft_copied = !self.ft_copied,
            ACT_AI_CITE_PREV => self.cite_slide = self.cite_slide.wrapping_add(1) % 2,
            ACT_AI_CITE_NEXT => self.cite_slide = (self.cite_slide + 1) % 2,
            ACT_AI_MSG_COPY => self.msg_copied = !self.msg_copied,
            ACT_AI_MSG_GOOD => self.msg_vote = if self.msg_vote == 1 { 0 } else { 1 },
            ACT_AI_MSG_BAD => self.msg_vote = if self.msg_vote == -1 { 0 } else { -1 },
            ACT_AI_MSG_RETRY => {
                self.msg_retry_gen = self.msg_retry_gen.wrapping_add(1);
                self.msg_copied = false;
            }
            ACT_AI_MSG_EDIT => self.msg_editing = !self.msg_editing,
            ACT_AI_MODEL_MENU => {
                self.model_menu_open = !self.model_menu_open;
                self.effort_menu_open = false;
            }
            ACT_AI_EFFORT_MENU => {
                self.effort_menu_open = !self.effort_menu_open;
                self.model_menu_open = false;
            }
            ACT_AI_PROMPT_MODEL_MENU => {
                self.prompt_model_open = !self.prompt_model_open;
                self.prompt_effort_open = false;
            }
            ACT_AI_PROMPT_EFFORT_MENU => {
                self.prompt_effort_open = !self.prompt_effort_open;
                self.prompt_model_open = false;
            }
            ACT_AI_MENU_DISMISS => {
                self.model_menu_open = false;
                self.effort_menu_open = false;
                self.prompt_model_open = false;
                self.prompt_effort_open = false;
            }
            ACT_AI_PLAN_TOGGLE => self.plan_open = !self.plan_open,
            ACT_AI_PLAN_DESC => self.plan_show_desc = !self.plan_show_desc,
            ACT_AI_PLAN_ADVANCE => {
                self.plan_open = true;
                self.plan_done = if self.plan_done >= 5 {
                    0
                } else {
                    self.plan_done + 1
                };
            }
            ACT_AI_PROMPT_FOCUS => return (true, true),
            ACT_AI_PROMPT_ATTACH => {
                for i in 0..ATTACHMENTS.len() {
                    let bit = 1u8 << i;
                    if (self.prompt_attachments & bit) == 0 {
                        self.prompt_attachments |= bit;
                        break;
                    }
                }
            }
            ACT_AI_PROMPT_SEND => self.submit_prompt(),
            ACT_AI_QUEUE_TODO_TOGGLE => self.queue_todo_open = !self.queue_todo_open,
            ACT_AI_QUEUE_DONE_TOGGLE => self.queue_done_open = !self.queue_done_open,
            ACT_AI_QUEUE_ADVANCE => {
                for i in 0..5 {
                    let bit = 1u8 << i;
                    if (self.queue_done_mask & bit) == 0 {
                        self.queue_done_mask |= bit;
                        break;
                    }
                }
            }
            ACT_AI_REASON_TOGGLE => self.reason_open = !self.reason_open,
            ACT_AI_REASON_REPLAY => {
                self.reason_open = true;
                self.reason_gen = self.reason_gen.wrapping_add(1);
            }
            ACT_AI_SOURCES_TOGGLE => self.sources_open = !self.sources_open,
            ACT_AI_STACK_TOGGLE => self.stack_open = !self.stack_open,
            ACT_AI_STACK_INTERNAL => self.stack_show_internal = !self.stack_show_internal,
            ACT_AI_STACK_COPY => self.stack_copied = !self.stack_copied,
            ACT_AI_SUBAGENT_TOGGLE => self.subagent_open = !self.subagent_open,
            ACT_AI_SUBAGENT_REPLAY => {
                self.subagent_open = true;
                self.subagent_gen = self.subagent_gen.wrapping_add(1);
            }
            ACT_AI_SUGGEST_CLEAR => self.suggest_selected = None,
            ACT_AI_TASK_TOGGLE => self.task_open = !self.task_open,
            ACT_AI_TASK_ADVANCE => {
                self.task_open = true;
                self.task_done = if self.task_done >= 4 {
                    0
                } else {
                    self.task_done + 1
                };
            }
            ACT_AI_TERM_RERUN => {
                self.term_cleared = false;
                self.term_copied = false;
                self.term_gen = self.term_gen.wrapping_add(1);
            }
            ACT_AI_TERM_COPY => self.term_copied = !self.term_copied,
            ACT_AI_TERM_CLEAR => {
                self.term_cleared = true;
                self.term_copied = false;
            }
            ACT_AI_TERM_MODE => {
                self.term_fail_mode = !self.term_fail_mode;
                self.term_cleared = false;
                self.term_gen = self.term_gen.wrapping_add(1);
            }
            ACT_AI_TEST_FAIL_DETAIL => self.test_fail_detail = !self.test_fail_detail,
            ACT_AI_TEST_RERUN => {
                self.test_suites_open = 0b11;
                self.test_gen = self.test_gen.wrapping_add(1);
            }
            ACT_AI_TOOL_TOGGLE => self.tool_open = !self.tool_open,
            ACT_AI_TOOL_COPY => self.tool_copied = !self.tool_copied,
            _ => return (false, false),
        }
        (true, false)
    }
}
