//! Interactive state and action IDs (`5750..5950`) for the `Questionnaire`,
//! `Popover`, and `Navigation Menu` documentation pages.

use eayui_components::{QuestionnaireShortcutKind, QuestionnaireState};
use eayui_core::ActionId;

// ---------------------------------------------------------------------------
// Popover action IDs (5750..5779)
// ---------------------------------------------------------------------------

/// Toggles the hero Dimensions popover.
pub const ACT_POP_HERO_TOGGLE: ActionId = 5750;
/// Dismisses the hero Dimensions popover.
pub const ACT_POP_HERO_DISMISS: ActionId = 5751;
/// Focuses one of the 4 Dimensions inputs (`+0..4`: width, max_width, height, max_height).
pub const ACT_POP_DIM_FOCUS_BASE: ActionId = 5752;
/// Toggles the Basic popover example.
pub const ACT_POP_BASIC_TOGGLE: ActionId = 5758;
/// Dismisses the Basic popover example.
pub const ACT_POP_BASIC_DISMISS: ActionId = 5759;
/// Toggles one of the 3 Align popovers (`+0=Start, +1=Center, +2=End`).
pub const ACT_POP_ALIGN_BASE: ActionId = 5760;
/// Dismisses all Align popovers.
pub const ACT_POP_ALIGN_DISMISS: ActionId = 5764;
/// Toggles the With Form popover example.
pub const ACT_POP_FORM_TOGGLE: ActionId = 5766;
/// Dismisses the With Form popover example.
pub const ACT_POP_FORM_DISMISS: ActionId = 5767;
/// Focuses one of the 4 With Form inputs (`+0..4`).
pub const ACT_POP_FORM_FOCUS_BASE: ActionId = 5768;
/// Toggles the RTL popover example.
pub const ACT_POP_RTL_TOGGLE: ActionId = 5774;
/// Dismisses the RTL popover example.
pub const ACT_POP_RTL_DISMISS: ActionId = 5775;

// ---------------------------------------------------------------------------
// Navigation Menu action IDs (5780..5809)
// ---------------------------------------------------------------------------

/// Clicks a top-level item in the hero Navigation Menu (`+0..6`).
pub const ACT_NAVM_HERO_BASE: ActionId = 5780;
/// Clicks a link inside the hero Navigation Menu dropdown (`+0..12`).
pub const ACT_NAVM_LINK_BASE: ActionId = 5788;
/// Clicks the standalone Link Component example item.
pub const ACT_NAVM_STANDALONE_LINK: ActionId = 5801;
/// Clicks a top-level item in the RTL Navigation Menu (`+0..4`).
pub const ACT_NAVM_RTL_BASE: ActionId = 5802;
/// Clicks a link inside the RTL Navigation Menu dropdown (`+0..4`).
pub const ACT_NAVM_RTL_LINK_BASE: ActionId = 5806;

// ---------------------------------------------------------------------------
// Questionnaire action IDs (5810..5949)
// ---------------------------------------------------------------------------

/// Hero questionnaire: choice click (`+0..4`), prev, skip, next, submit, reset, input focus.
pub const ACT_Q_HERO_CHOICE_BASE: ActionId = 5810;
/// Hero questionnaire: previous step.
pub const ACT_Q_HERO_PREV: ActionId = 5815;
/// Hero questionnaire: skip current optional step.
pub const ACT_Q_HERO_SKIP: ActionId = 5816;
/// Hero questionnaire: next step.
pub const ACT_Q_HERO_NEXT: ActionId = 5817;
/// Hero questionnaire: submit questionnaire.
pub const ACT_Q_HERO_SUBMIT: ActionId = 5818;
/// Hero questionnaire: reset back to step 0.
pub const ACT_Q_HERO_RESET: ActionId = 5819;
/// Hero questionnaire: focus freeform input on step 2.
pub const ACT_Q_HERO_INPUT_FOCUS: ActionId = 5820;

/// Multiple-selection demo: toggle choice (`+0..5`), prev, next, submit, reset.
pub const ACT_Q_MULTI_CHOICE_BASE: ActionId = 5822;
/// Multiple-selection demo: previous step.
pub const ACT_Q_MULTI_PREV: ActionId = 5828;
/// Multiple-selection demo: next/submit.
pub const ACT_Q_MULTI_NEXT: ActionId = 5829;
/// Multiple-selection demo: reset.
pub const ACT_Q_MULTI_RESET: ActionId = 5830;

/// Freeform answer demo: focus input, prev, next/submit, reset.
pub const ACT_Q_FREE_FOCUS: ActionId = 5832;
/// Freeform answer demo: previous step.
pub const ACT_Q_FREE_PREV: ActionId = 5833;
/// Freeform answer demo: next/submit.
pub const ACT_Q_FREE_NEXT: ActionId = 5834;
/// Freeform answer demo: reset.
pub const ACT_Q_FREE_RESET: ActionId = 5835;

/// Explicit skip demo: choice (`+0..3`), skip, prev, next/submit, reset.
pub const ACT_Q_SKIP_CHOICE_BASE: ActionId = 5838;
/// Explicit skip demo: skip step.
pub const ACT_Q_SKIP_DO: ActionId = 5842;
/// Explicit skip demo: previous step.
pub const ACT_Q_SKIP_PREV: ActionId = 5843;
/// Explicit skip demo: next/submit.
pub const ACT_Q_SKIP_NEXT: ActionId = 5844;
/// Explicit skip demo: reset.
pub const ACT_Q_SKIP_RESET: ActionId = 5845;

/// Shortcuts demo: toggle Numbers vs Letters mode, choice (`+0..4`), prev, next, reset.
pub const ACT_Q_SHORTCUT_MODE_TOGGLE: ActionId = 5848;
/// Shortcuts demo: select choice (`+0..4`).
pub const ACT_Q_SHORTCUT_CHOICE_BASE: ActionId = 5850;
/// Shortcuts demo: previous step.
pub const ACT_Q_SHORTCUT_PREV: ActionId = 5855;
/// Shortcuts demo: next/submit.
pub const ACT_Q_SHORTCUT_NEXT: ActionId = 5856;
/// Shortcuts demo: reset.
pub const ACT_Q_SHORTCUT_RESET: ActionId = 5857;

/// Custom validation demo: choice (`+0..3`), focus input, prev, next/validate, reset.
pub const ACT_Q_VAL_CHOICE_BASE: ActionId = 5860;
/// Custom validation demo: focus freeform email/code input.
pub const ACT_Q_VAL_FOCUS: ActionId = 5864;
/// Custom validation demo: previous step.
pub const ACT_Q_VAL_PREV: ActionId = 5865;
/// Custom validation demo: next or submit (validates all steps & jumps back on error).
pub const ACT_Q_VAL_NEXT: ActionId = 5866;
/// Custom validation demo: reset.
pub const ACT_Q_VAL_RESET: ActionId = 5867;

/// Controlled step demo: jump directly to step (`+0..3`), choice (`+0..3`), prev, next.
pub const ACT_Q_CTRL_STEP_BASE: ActionId = 5870;
/// Controlled step demo: select choice (`+0..3`).
pub const ACT_Q_CTRL_CHOICE_BASE: ActionId = 5874;
/// Controlled step demo: previous.
pub const ACT_Q_CTRL_PREV: ActionId = 5878;
/// Controlled step demo: next/submit.
pub const ACT_Q_CTRL_NEXT: ActionId = 5879;

/// Resume & reset demo: choice (`+0..3`), prev, next/submit, reset-to-saved-defaults.
pub const ACT_Q_RESUME_CHOICE_BASE: ActionId = 5882;
/// Resume & reset demo: previous.
pub const ACT_Q_RESUME_PREV: ActionId = 5886;
/// Resume & reset demo: next/submit.
pub const ACT_Q_RESUME_NEXT: ActionId = 5887;
/// Resume & reset demo: reset to saved defaults.
pub const ACT_Q_RESUME_RESET: ActionId = 5888;

/// Conditional items demo: choice (`+0..3`), prev, next/submit, reset.
pub const ACT_Q_COND_CHOICE_BASE: ActionId = 5890;
/// Conditional items demo: previous.
pub const ACT_Q_COND_PREV: ActionId = 5894;
/// Conditional items demo: next/submit.
pub const ACT_Q_COND_NEXT: ActionId = 5895;
/// Conditional items demo: reset.
pub const ACT_Q_COND_RESET: ActionId = 5896;

/// Navigation state demo: choice (`+0..3`), prev, next/submit, reset.
pub const ACT_Q_NAVST_CHOICE_BASE: ActionId = 5898;
/// Navigation state demo: previous.
pub const ACT_Q_NAVST_PREV: ActionId = 5902;
/// Navigation state demo: next/submit.
pub const ACT_Q_NAVST_NEXT: ActionId = 5903;
/// Navigation state demo: reset.
pub const ACT_Q_NAVST_RESET: ActionId = 5904;

/// Custom progress demo: choice (`+0..3`), prev, next/submit, reset.
pub const ACT_Q_PROG_CHOICE_BASE: ActionId = 5906;
/// Custom progress demo: previous.
pub const ACT_Q_PROG_PREV: ActionId = 5910;
/// Custom progress demo: next/submit.
pub const ACT_Q_PROG_NEXT: ActionId = 5911;
/// Custom progress demo: reset.
pub const ACT_Q_PROG_RESET: ActionId = 5912;

/// Animated items demo: choice (`+0..3`), prev, next/submit, reset.
pub const ACT_Q_ANIM_CHOICE_BASE: ActionId = 5914;
/// Animated items demo: previous.
pub const ACT_Q_ANIM_PREV: ActionId = 5918;
/// Animated items demo: next/submit.
pub const ACT_Q_ANIM_NEXT: ActionId = 5919;
/// Animated items demo: reset.
pub const ACT_Q_ANIM_RESET: ActionId = 5920;

/// Card composition demo: choice (`+0..3`), prev, next/submit, reset.
pub const ACT_Q_CARD_CHOICE_BASE: ActionId = 5922;
/// Card composition demo: previous.
pub const ACT_Q_CARD_PREV: ActionId = 5926;
/// Card composition demo: next/submit.
pub const ACT_Q_CARD_NEXT: ActionId = 5927;
/// Card composition demo: reset.
pub const ACT_Q_CARD_RESET: ActionId = 5928;

/// Dialog composition demo: open modal, close modal, choice (`+0..3`), prev, next/submit, reset.
pub const ACT_Q_DLG_OPEN: ActionId = 5930;
/// Dialog composition demo: close modal.
pub const ACT_Q_DLG_CLOSE: ActionId = 5931;
/// Dialog composition demo: choice (`+0..3`).
pub const ACT_Q_DLG_CHOICE_BASE: ActionId = 5932;
/// Dialog composition demo: previous.
pub const ACT_Q_DLG_PREV: ActionId = 5936;
/// Dialog composition demo: next/submit.
pub const ACT_Q_DLG_NEXT: ActionId = 5937;
/// Dialog composition demo: reset.
pub const ACT_Q_DLG_RESET: ActionId = 5938;

/// Interactive state container for `Popover`, `Navigation Menu`, and `Questionnaire` doc pages.
pub struct QpnDemoState {
    // --- Popover ---
    /// Hero Dimensions popover open flag.
    pub pop_hero_open: bool,
    /// Hero Dimensions editable fields (`[width, max_width, height, max_height]`).
    pub pop_dim_values: [String; 4],
    /// Basic popover example open flag.
    pub pop_basic_open: bool,
    /// Align example active popover (`Some(0)=Start, Some(1)=Center, Some(2)=End`).
    pub pop_align_open: Option<usize>,
    /// With Form example popover open flag.
    pub pop_form_open: bool,
    /// With Form editable fields (`[width, max_width, height, max_height]`).
    pub pop_form_values: [String; 4],
    /// RTL popover example open flag.
    pub pop_rtl_open: bool,
    /// Active text focus slot (`0..=10`).
    pub focused_slot: Option<u8>,

    // --- Navigation Menu ---
    /// Active open dropdown index in the hero Navigation Menu (`None` = closed).
    pub navm_hero_active: Option<usize>,
    /// Last clicked link readout on the Navigation Menu page.
    pub navm_last_link: String,
    /// Active open dropdown index in the RTL Navigation Menu (`None` = closed).
    pub navm_rtl_active: Option<usize>,
    /// Last clicked link readout in the RTL Navigation Menu.
    pub navm_rtl_last: String,

    // --- Questionnaire ---
    /// Hero 3-step questionnaire (single + freeform + optional skippable).
    pub q_hero: QuestionnaireState,
    /// Multiple selection demo (2 steps).
    pub q_multi: QuestionnaireState,
    /// Freeform answer demo (2 steps).
    pub q_free: QuestionnaireState,
    /// Explicit skip demo (2 steps, step 0 optional).
    pub q_skip: QuestionnaireState,
    /// Keyboard shortcuts demo (2 steps).
    pub q_shortcut: QuestionnaireState,
    /// Active shortcut mode (`Numbers` vs `Letters`).
    pub q_shortcut_kind: QuestionnaireShortcutKind,
    /// Custom validation with jump-back demo (2 steps).
    pub q_val: QuestionnaireState,
    /// Controlled step demo (3 steps).
    pub q_ctrl: QuestionnaireState,
    /// Resume & reset demo (3 steps, starts at step 1 with prefilled defaults).
    pub q_resume: QuestionnaireState,
    /// Conditional disabled step demo (3 steps, step 1 disabled unless "Team" chosen on step 0).
    pub q_cond: QuestionnaireState,
    /// Navigation state awareness demo (3 steps).
    pub q_navst: QuestionnaireState,
    /// Custom progress bar demo (3 steps).
    pub q_prog: QuestionnaireState,
    /// Smooth GPU animated items demo (3 steps).
    pub q_anim: QuestionnaireState,
    /// Card composition demo (3 steps).
    pub q_card: QuestionnaireState,
    /// Dialog modal open flag for Questionnaire in Dialog demo.
    pub q_dialog_open: bool,
    /// Dialog composition questionnaire state (3 steps).
    pub q_dialog: QuestionnaireState,
}

impl Default for QpnDemoState {
    fn default() -> Self {
        let mut q_resume = QuestionnaireState::new(3);
        q_resume.single_answers[0] = Some(1);
        q_resume.step = 1;

        let mut q_cond = QuestionnaireState::new(3);
        q_cond.single_answers[0] = Some(0);
        q_cond.disabled_steps.insert(1);

        let mut q_val = QuestionnaireState::new(2);
        q_val.freeform_answers[0] = "hi".to_string();

        let mut q_free = QuestionnaireState::new(2);
        q_free.freeform_answers[0] = "Rust + wgpu".to_string();

        Self {
            pop_hero_open: true,
            pop_dim_values: [
                "100%".to_string(),
                "300px".to_string(),
                "25px".to_string(),
                "none".to_string(),
            ],
            pop_basic_open: false,
            pop_align_open: None,
            pop_form_open: false,
            pop_form_values: [
                "100%".to_string(),
                "320px".to_string(),
                "32px".to_string(),
                "auto".to_string(),
            ],
            pop_rtl_open: false,
            focused_slot: None,

            navm_hero_active: Some(0),
            navm_last_link: "Getting Started -> Introduction".to_string(),
            navm_rtl_active: Some(0),
            navm_rtl_last: "RTL Home -> Overview".to_string(),

            q_hero: QuestionnaireState::new(3),
            q_multi: QuestionnaireState::new(2),
            q_free,
            q_skip: QuestionnaireState::new(2),
            q_shortcut: QuestionnaireState::new(2),
            q_shortcut_kind: QuestionnaireShortcutKind::Numbers,
            q_val,
            q_ctrl: QuestionnaireState::new(3),
            q_resume,
            q_cond,
            q_navst: QuestionnaireState::new(3),
            q_prog: QuestionnaireState::new(3),
            q_anim: QuestionnaireState::new(3),
            q_card: QuestionnaireState::new(3),
            q_dialog_open: false,
            q_dialog: QuestionnaireState::new(3),
        }
    }
}
