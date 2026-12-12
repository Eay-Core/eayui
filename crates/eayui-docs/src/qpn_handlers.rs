//! Interactive action, text-input, backspace, and keyboard-shortcut handlers for
//! the `Popover`, `Navigation Menu`, and `Questionnaire` documentation pages.

use crate::catalog::ComponentId;
use crate::previews::*;
use crate::{DocsApp, FocusedField, Route};
use eayui_components::{QuestionnaireShortcutKind, QuestionnaireStepKind};
use eayui_core::ActionId;

const HERO_NAV_LINKS: &[&str] = &[
    "Home -> shadcn/ui Overview",
    "Home -> Introduction",
    "Home -> Installation",
    "Home -> Typography",
    "Components -> Alert Dialog",
    "Components -> Hover Card",
    "Components -> Progress",
    "Components -> Scroll-area",
    "Components -> Tabs",
    "Components -> Tooltip",
    "List -> Components",
    "List -> Documentation",
];

const RTL_NAV_LINKS: &[&str] = &[
    "RTL Home -> Overview",
    "RTL Home -> Installation",
    "RTL Components -> Popover",
    "RTL Components -> Questionnaire",
];

impl DocsApp {
    pub(crate) fn close_qpn_overlays(&mut self) {
        let q = &mut self.preview.qpn;
        q.pop_hero_open = false;
        q.pop_basic_open = false;
        q.pop_align_open = None;
        q.pop_form_open = false;
        q.pop_rtl_open = false;
        q.navm_hero_active = None;
        q.navm_rtl_active = None;
        q.q_dialog_open = false;
        q.focused_slot = None;
    }

    pub(crate) fn handle_qpn_actions(&mut self, action_id: ActionId) -> bool {
        let q = &mut self.preview.qpn;
        match action_id {
            // --- Popover ---
            ACT_POP_HERO_TOGGLE => q.pop_hero_open = !q.pop_hero_open,
            ACT_POP_HERO_DISMISS => {
                q.pop_hero_open = false;
                q.focused_slot = None;
            }
            id if (ACT_POP_DIM_FOCUS_BASE..ACT_POP_DIM_FOCUS_BASE + 4).contains(&id) => {
                let slot = (id - ACT_POP_DIM_FOCUS_BASE) as u8;
                q.focused_slot = Some(slot);
                self.focused_field = Some(FocusedField::QpnField(slot));
            }
            ACT_POP_BASIC_TOGGLE => q.pop_basic_open = !q.pop_basic_open,
            ACT_POP_BASIC_DISMISS => q.pop_basic_open = false,
            id if (ACT_POP_ALIGN_BASE..ACT_POP_ALIGN_BASE + 3).contains(&id) => {
                let idx = (id - ACT_POP_ALIGN_BASE) as usize;
                q.pop_align_open = if q.pop_align_open == Some(idx) {
                    None
                } else {
                    Some(idx)
                };
            }
            ACT_POP_ALIGN_DISMISS => q.pop_align_open = None,
            ACT_POP_FORM_TOGGLE => q.pop_form_open = !q.pop_form_open,
            ACT_POP_FORM_DISMISS => {
                q.pop_form_open = false;
                q.focused_slot = None;
            }
            id if (ACT_POP_FORM_FOCUS_BASE..ACT_POP_FORM_FOCUS_BASE + 4).contains(&id) => {
                let slot = 4 + (id - ACT_POP_FORM_FOCUS_BASE) as u8;
                q.focused_slot = Some(slot);
                self.focused_field = Some(FocusedField::QpnField(slot));
            }
            ACT_POP_RTL_TOGGLE => q.pop_rtl_open = !q.pop_rtl_open,
            ACT_POP_RTL_DISMISS => q.pop_rtl_open = false,

            // --- Navigation Menu ---
            id if (ACT_NAVM_HERO_BASE..ACT_NAVM_HERO_BASE + 6).contains(&id) => {
                let idx = (id - ACT_NAVM_HERO_BASE) as usize;
                if idx == 2 {
                    q.navm_hero_active = None;
                    q.navm_last_link = "Direct Link -> Docs (/docs)".to_string();
                } else {
                    q.navm_hero_active = if q.navm_hero_active == Some(idx) {
                        None
                    } else {
                        Some(idx)
                    };
                }
            }
            id if (ACT_NAVM_LINK_BASE..ACT_NAVM_LINK_BASE + 12).contains(&id) => {
                let idx = (id - ACT_NAVM_LINK_BASE) as usize;
                if let Some(&label) = HERO_NAV_LINKS.get(idx) {
                    q.navm_last_link = label.to_string();
                }
            }
            ACT_NAVM_STANDALONE_LINK => {
                q.navm_last_link = "Link Component -> Documentation (/docs)".to_string();
            }
            id if (ACT_NAVM_RTL_BASE..ACT_NAVM_RTL_BASE + 4).contains(&id) => {
                let idx = (id - ACT_NAVM_RTL_BASE) as usize;
                if idx == 2 {
                    q.navm_rtl_active = None;
                    q.navm_rtl_last = "RTL Direct Link -> Docs".to_string();
                } else {
                    q.navm_rtl_active = if q.navm_rtl_active == Some(idx) {
                        None
                    } else {
                        Some(idx)
                    };
                }
            }
            id if (ACT_NAVM_RTL_LINK_BASE..ACT_NAVM_RTL_LINK_BASE + 4).contains(&id) => {
                let idx = (id - ACT_NAVM_RTL_LINK_BASE) as usize;
                if let Some(&label) = RTL_NAV_LINKS.get(idx) {
                    q.navm_rtl_last = label.to_string();
                }
            }

            // --- Questionnaire: Hero (3 steps: single, freeform, optional single) ---
            id if (ACT_Q_HERO_CHOICE_BASE..ACT_Q_HERO_CHOICE_BASE + 4).contains(&id) => {
                let step = q.q_hero.step;
                q.q_hero
                    .select_single(step, (id - ACT_Q_HERO_CHOICE_BASE) as usize);
            }
            ACT_Q_HERO_INPUT_FOCUS => {
                q.focused_slot = Some(8);
                self.focused_field = Some(FocusedField::QpnField(8));
            }
            ACT_Q_HERO_PREV => {
                q.q_hero.go_prev();
            }
            ACT_Q_HERO_SKIP => {
                q.q_hero.skip_current();
            }
            ACT_Q_HERO_NEXT => {
                let st = &mut q.q_hero;
                let ok = match st.step {
                    0 => st.has_answer(0, QuestionnaireStepKind::Single),
                    1 => st.has_answer(1, QuestionnaireStepKind::Freeform),
                    _ => true,
                };
                if ok {
                    st.go_next();
                } else {
                    st.error = Some("Please provide an answer before continuing.".to_string());
                }
            }
            ACT_Q_HERO_SUBMIT => {
                q.q_hero.submitted = true;
                q.q_hero.error = None;
            }
            ACT_Q_HERO_RESET => {
                q.q_hero.reset();
            }

            // --- Questionnaire: Multiple Selection ---
            id if (ACT_Q_MULTI_CHOICE_BASE..ACT_Q_MULTI_CHOICE_BASE + 5).contains(&id) => {
                let step = q.q_multi.step;
                q.q_multi
                    .toggle_multi(step, (id - ACT_Q_MULTI_CHOICE_BASE) as usize);
            }
            ACT_Q_MULTI_PREV => {
                q.q_multi.go_prev();
            }
            ACT_Q_MULTI_NEXT => {
                let st = &mut q.q_multi;
                if !st.has_answer(st.step, QuestionnaireStepKind::Multiple) {
                    st.error = Some("Select at least one option to continue.".to_string());
                } else if !st.go_next() {
                    st.submitted = true;
                }
            }
            ACT_Q_MULTI_RESET => q.q_multi.reset(),

            // --- Questionnaire: Freeform Answer ---
            ACT_Q_FREE_FOCUS => {
                let slot = if q.q_free.step == 0 { 9 } else { 10 };
                q.focused_slot = Some(slot);
                self.focused_field = Some(FocusedField::QpnField(slot));
            }
            ACT_Q_FREE_PREV => {
                q.q_free.go_prev();
            }
            ACT_Q_FREE_NEXT => {
                let st = &mut q.q_free;
                if !st.has_answer(st.step, QuestionnaireStepKind::Freeform) {
                    st.error = Some("Please enter a short response.".to_string());
                } else if !st.go_next() {
                    st.submitted = true;
                }
            }
            ACT_Q_FREE_RESET => q.q_free.reset(),

            // --- Questionnaire: Explicit Skip ---
            id if (ACT_Q_SKIP_CHOICE_BASE..ACT_Q_SKIP_CHOICE_BASE + 3).contains(&id) => {
                let step = q.q_skip.step;
                q.q_skip
                    .select_single(step, (id - ACT_Q_SKIP_CHOICE_BASE) as usize);
            }
            ACT_Q_SKIP_DO => q.q_skip.skip_current(),
            ACT_Q_SKIP_PREV => {
                q.q_skip.go_prev();
            }
            ACT_Q_SKIP_NEXT => {
                let st = &mut q.q_skip;
                if st.step == 1 && !st.has_answer(1, QuestionnaireStepKind::Single) {
                    st.error = Some("Please select an option on this required step.".to_string());
                } else if !st.go_next() {
                    st.submitted = true;
                }
            }
            ACT_Q_SKIP_RESET => q.q_skip.reset(),

            // --- Questionnaire: Shortcuts ---
            ACT_Q_SHORTCUT_MODE_TOGGLE => {
                q.q_shortcut_kind = match q.q_shortcut_kind {
                    QuestionnaireShortcutKind::Numbers => QuestionnaireShortcutKind::Letters,
                    QuestionnaireShortcutKind::Letters => QuestionnaireShortcutKind::Numbers,
                };
            }
            id if (ACT_Q_SHORTCUT_CHOICE_BASE..ACT_Q_SHORTCUT_CHOICE_BASE + 4).contains(&id) => {
                let step = q.q_shortcut.step;
                q.q_shortcut
                    .select_single(step, (id - ACT_Q_SHORTCUT_CHOICE_BASE) as usize);
            }
            ACT_Q_SHORTCUT_PREV => {
                q.q_shortcut.go_prev();
            }
            ACT_Q_SHORTCUT_NEXT => {
                let st = &mut q.q_shortcut;
                if !st.has_answer(st.step, QuestionnaireStepKind::Single) {
                    st.error = Some("Pick an option or press its shortcut key.".to_string());
                } else if !st.go_next() {
                    st.submitted = true;
                }
            }
            ACT_Q_SHORTCUT_RESET => q.q_shortcut.reset(),

            // --- Questionnaire: Custom Validation (jumps back to invalid step on submit!) ---
            id if (ACT_Q_VAL_CHOICE_BASE..ACT_Q_VAL_CHOICE_BASE + 3).contains(&id) => {
                let step = q.q_val.step;
                q.q_val
                    .select_single(step, (id - ACT_Q_VAL_CHOICE_BASE) as usize);
            }
            ACT_Q_VAL_FOCUS => {
                q.focused_slot = Some(11);
                self.focused_field = Some(FocusedField::QpnField(11));
            }
            ACT_Q_VAL_PREV => {
                q.q_val.go_prev();
            }
            ACT_Q_VAL_NEXT => {
                let st = &mut q.q_val;
                if st.step == 0 {
                    st.go_next();
                } else {
                    // Full cross-step validation on submit: jump back to step 0 if handle < 4 chars!
                    let handle = st.freeform_answers[0].trim();
                    if handle.len() < 4 {
                        st.jump_to(0);
                        st.error = Some(
                            "Workspace handle must be at least 4 characters (jumped back to Step 1)."
                                .to_string(),
                        );
                    } else if !st.has_answer(1, QuestionnaireStepKind::Single) {
                        st.error = Some("Select a deployment region to finish.".to_string());
                    } else {
                        st.error = None;
                        st.submitted = true;
                    }
                }
            }
            ACT_Q_VAL_RESET => {
                q.q_val.reset();
                q.q_val.freeform_answers[0] = "hi".to_string();
            }

            // --- Questionnaire: Controlled ---
            id if (ACT_Q_CTRL_STEP_BASE..ACT_Q_CTRL_STEP_BASE + 3).contains(&id) => {
                q.q_ctrl.jump_to((id - ACT_Q_CTRL_STEP_BASE) as usize);
            }
            id if (ACT_Q_CTRL_CHOICE_BASE..ACT_Q_CTRL_CHOICE_BASE + 3).contains(&id) => {
                let step = q.q_ctrl.step;
                q.q_ctrl
                    .select_single(step, (id - ACT_Q_CTRL_CHOICE_BASE) as usize);
            }
            ACT_Q_CTRL_PREV => {
                q.q_ctrl.go_prev();
            }
            ACT_Q_CTRL_NEXT => {
                if !q.q_ctrl.go_next() {
                    q.q_ctrl.submitted = true;
                }
            }

            // --- Questionnaire: Resume & Reset ---
            id if (ACT_Q_RESUME_CHOICE_BASE..ACT_Q_RESUME_CHOICE_BASE + 3).contains(&id) => {
                let step = q.q_resume.step;
                q.q_resume
                    .select_single(step, (id - ACT_Q_RESUME_CHOICE_BASE) as usize);
            }
            ACT_Q_RESUME_PREV => {
                q.q_resume.go_prev();
            }
            ACT_Q_RESUME_NEXT => {
                if !q.q_resume.go_next() {
                    q.q_resume.submitted = true;
                }
            }
            ACT_Q_RESUME_RESET => {
                q.q_resume.reset();
                q.q_resume.single_answers[0] = Some(1);
                q.q_resume.step = 1;
            }

            // --- Questionnaire: Conditional Items ---
            id if (ACT_Q_COND_CHOICE_BASE..ACT_Q_COND_CHOICE_BASE + 3).contains(&id) => {
                let step = q.q_cond.step;
                let choice = (id - ACT_Q_COND_CHOICE_BASE) as usize;
                q.q_cond.select_single(step, choice);
                if step == 0 {
                    // Only option 1 ("Team / Organization") enables step 1 ("Team Size")
                    if choice == 1 {
                        q.q_cond.disabled_steps.remove(&1);
                    } else {
                        q.q_cond.disabled_steps.insert(1);
                    }
                }
            }
            ACT_Q_COND_PREV => {
                q.q_cond.go_prev();
            }
            ACT_Q_COND_NEXT => {
                if !q.q_cond.go_next() {
                    q.q_cond.submitted = true;
                }
            }
            ACT_Q_COND_RESET => {
                q.q_cond.reset();
                q.q_cond.single_answers[0] = Some(0);
                q.q_cond.disabled_steps.insert(1);
            }

            // --- Questionnaire: Navigation State ---
            id if (ACT_Q_NAVST_CHOICE_BASE..ACT_Q_NAVST_CHOICE_BASE + 3).contains(&id) => {
                let step = q.q_navst.step;
                q.q_navst
                    .select_single(step, (id - ACT_Q_NAVST_CHOICE_BASE) as usize);
            }
            ACT_Q_NAVST_PREV => {
                q.q_navst.go_prev();
            }
            ACT_Q_NAVST_NEXT => {
                if !q.q_navst.go_next() {
                    q.q_navst.submitted = true;
                }
            }
            ACT_Q_NAVST_RESET => q.q_navst.reset(),

            // --- Questionnaire: Custom Progress ---
            id if (ACT_Q_PROG_CHOICE_BASE..ACT_Q_PROG_CHOICE_BASE + 3).contains(&id) => {
                let step = q.q_prog.step;
                q.q_prog
                    .select_single(step, (id - ACT_Q_PROG_CHOICE_BASE) as usize);
            }
            ACT_Q_PROG_PREV => {
                q.q_prog.go_prev();
            }
            ACT_Q_PROG_NEXT => {
                if !q.q_prog.go_next() {
                    q.q_prog.submitted = true;
                }
            }
            ACT_Q_PROG_RESET => q.q_prog.reset(),

            // --- Questionnaire: Animated Items ---
            id if (ACT_Q_ANIM_CHOICE_BASE..ACT_Q_ANIM_CHOICE_BASE + 3).contains(&id) => {
                let step = q.q_anim.step;
                q.q_anim
                    .select_single(step, (id - ACT_Q_ANIM_CHOICE_BASE) as usize);
            }
            ACT_Q_ANIM_PREV => {
                q.q_anim.go_prev();
            }
            ACT_Q_ANIM_NEXT => {
                if !q.q_anim.go_next() {
                    q.q_anim.submitted = true;
                }
            }
            ACT_Q_ANIM_RESET => q.q_anim.reset(),

            // --- Questionnaire: Card ---
            id if (ACT_Q_CARD_CHOICE_BASE..ACT_Q_CARD_CHOICE_BASE + 3).contains(&id) => {
                let step = q.q_card.step;
                q.q_card
                    .select_single(step, (id - ACT_Q_CARD_CHOICE_BASE) as usize);
            }
            ACT_Q_CARD_PREV => {
                q.q_card.go_prev();
            }
            ACT_Q_CARD_NEXT => {
                if !q.q_card.go_next() {
                    q.q_card.submitted = true;
                }
            }
            ACT_Q_CARD_RESET => q.q_card.reset(),

            // --- Questionnaire: Dialog ---
            ACT_Q_DLG_OPEN => q.q_dialog_open = true,
            ACT_Q_DLG_CLOSE => q.q_dialog_open = false,
            id if (ACT_Q_DLG_CHOICE_BASE..ACT_Q_DLG_CHOICE_BASE + 3).contains(&id) => {
                let step = q.q_dialog.step;
                q.q_dialog
                    .select_single(step, (id - ACT_Q_DLG_CHOICE_BASE) as usize);
            }
            ACT_Q_DLG_PREV => {
                q.q_dialog.go_prev();
            }
            ACT_Q_DLG_NEXT => {
                if !q.q_dialog.go_next() {
                    q.q_dialog.submitted = true;
                }
            }
            ACT_Q_DLG_RESET => q.q_dialog.reset(),

            _ => return false,
        }
        true
    }

    pub(crate) fn handle_qpn_text_input(&mut self, slot: u8, text_str: &str) {
        let q = &mut self.preview.qpn;
        match slot {
            0..=3 => q.pop_dim_values[slot as usize].push_str(text_str),
            4..=7 => q.pop_form_values[(slot - 4) as usize].push_str(text_str),
            8 => {
                q.q_hero.freeform_answers[1].push_str(text_str);
                q.q_hero.error = None;
            }
            9 => {
                q.q_free.freeform_answers[0].push_str(text_str);
                q.q_free.error = None;
            }
            10 => {
                q.q_free.freeform_answers[1].push_str(text_str);
                q.q_free.error = None;
            }
            11 => {
                q.q_val.freeform_answers[0].push_str(text_str);
                q.q_val.error = None;
            }
            _ => {}
        }
    }

    pub(crate) fn handle_qpn_backspace(&mut self, slot: u8) {
        let q = &mut self.preview.qpn;
        match slot {
            0..=3 => {
                q.pop_dim_values[slot as usize].pop();
            }
            4..=7 => {
                q.pop_form_values[(slot - 4) as usize].pop();
            }
            8 => {
                q.q_hero.freeform_answers[1].pop();
            }
            9 => {
                q.q_free.freeform_answers[0].pop();
            }
            10 => {
                q.q_free.freeform_answers[1].pop();
            }
            11 => {
                q.q_val.freeform_answers[0].pop();
            }
            _ => {}
        }
    }

    /// Handles single-key keyboard shortcuts (`1/2/3/4` or `A/B/C/D`) when viewing
    /// `/docs/components/questionnaire` with no text input focused.
    pub(crate) fn handle_qpn_shortcut_key(&mut self, text_str: &str) {
        if self.route != Route::ComponentDetail(ComponentId::Questionnaire) {
            return;
        }
        let ch = match text_str.chars().next() {
            Some(c) if text_str.chars().count() == 1 => c.to_ascii_uppercase(),
            _ => return,
        };
        let q = &mut self.preview.qpn;
        let idx = match q.q_shortcut_kind {
            QuestionnaireShortcutKind::Numbers => match ch {
                '1' => Some(0),
                '2' => Some(1),
                '3' => Some(2),
                '4' => Some(3),
                _ => None,
            },
            QuestionnaireShortcutKind::Letters => match ch {
                'A' => Some(0),
                'B' => Some(1),
                'C' => Some(2),
                'D' => Some(3),
                _ => None,
            },
        };
        if let Some(choice) = idx {
            let step = q.q_shortcut.step;
            q.q_shortcut.select_single(step, choice);
        }
    }
}
