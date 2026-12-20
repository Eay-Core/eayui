//! Mid-page interactive examples for `/docs/components/questionnaire`:
//! Explicit Skip, Shortcuts, Custom Validation (with jump-back), and Controlled.

use super::questionnaire::submitted_banner;
use crate::DocsApp;
use crate::anchors::*;
use eayui_components::{
    Button, ButtonVariant, ControlSize, Kbd, Questionnaire, QuestionnaireActions,
    QuestionnaireChoice, QuestionnaireChoices, QuestionnaireDescription, QuestionnaireError,
    QuestionnaireInput, QuestionnaireItem, QuestionnaireNext, QuestionnairePrevious,
    QuestionnaireProgress, QuestionnaireShortcutKind, QuestionnaireSkip, QuestionnaireSubmit,
    QuestionnaireTitle,
};
use eayui_core::{NodeId, UiArena, div, text, text_medium};

const ANIM_Q_SKIP: u64 = 0x5100_0004;
const ANIM_Q_SHORTCUT: u64 = 0x5100_0005;
const ANIM_Q_VAL: u64 = 0x5100_0006;
const ANIM_Q_CTRL: u64 = 0x5100_0007;

impl DocsApp {
    pub(super) fn examples_questionnaire_mid(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let q = &self.preview.qpn;
        let mut sections = Vec::with_capacity(4);

        // 4. Explicit Skip
        let skip_body = if q.q_skip.submitted {
            let s0 = if q.q_skip.skipped[0] {
                "Skipped"
            } else {
                "Answered"
            };
            submitted_banner(
                arena,
                t,
                &format!("Optional step 1: {s0}  |  Required step 2: Completed"),
                crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::SkipReset)),
                "Reset",
            )
        } else {
            let opts: &[&str] = if q.q_skip.step == 0 {
                &["GitHub", "Blog / Docs", "Friend / Colleague"]
            } else {
                &["MIT", "Apache-2.0", "Dual MIT/Apache-2.0"]
            };
            let choices: Vec<NodeId> = opts
                .iter()
                .enumerate()
                .map(|(i, lbl)| {
                    QuestionnaireChoice::new(
                        *lbl,
                        q.q_skip.single_answers[q.q_skip.step] == Some(i),
                        crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::SkipChoice(i))),
                    )
                    .build(arena, t)
                })
                .collect();
            let mut kids = vec![
                QuestionnaireTitle::new(if q.q_skip.step == 0 {
                    "How did you hear about eayui? (Optional)"
                } else {
                    "Preferred open-source license? (Required)"
                })
                .build(arena, t),
                QuestionnaireChoices::new(choices).build(arena),
            ];
            if let Some(err) = &q.q_skip.error {
                kids.push(QuestionnaireError::new(err.as_str()).build(arena, t));
            }
            let trailing = if q.q_skip.step == 0 {
                vec![
                    QuestionnaireSkip::new(crate::Msg::Demo(crate::DemoMsg::Q(
                        crate::QMsg::SkipDo,
                    )))
                    .build(arena, t),
                    QuestionnaireNext::new(crate::Msg::Demo(crate::DemoMsg::Q(
                        crate::QMsg::SkipNext,
                    )))
                    .build(arena, t),
                ]
            } else {
                vec![
                    QuestionnaireSubmit::new(crate::Msg::Demo(crate::DemoMsg::Q(
                        crate::QMsg::SkipNext,
                    )))
                    .build(arena, t),
                ]
            };
            Questionnaire::new([
                QuestionnaireProgress::new(q.q_skip.step, 2)
                    .anim_id(ANIM_Q_SKIP)
                    .width(400.0)
                    .build(arena, t),
                QuestionnaireItem::new(kids)
                    .anim_id(ANIM_Q_SKIP, q.q_skip.step, q.q_skip.direction)
                    .build(arena, t),
                QuestionnaireActions::new(
                    [
                        QuestionnairePrevious::new(crate::Msg::Demo(crate::DemoMsg::Q(
                            crate::QMsg::SkipPrev,
                        )))
                        .disabled(q.q_skip.is_first_enabled())
                        .build(arena, t),
                    ],
                    trailing,
                )
                .build(arena, t),
            ])
            .bordered(true)
            .width(440.0)
            .build(arena, t)
        };
        sections.push(
            div()
                .anchor(ANCHOR_Q_SKIP)
                .col()
                .w_full()
                .child(self.example_frame(
                    arena,
                    "Explicit Skip",
                    "Optional steps expose QuestionnaireSkip to explicitly clear and skip the question while required steps enforce an answer.",
                    skip_body,
                ))
                .build(arena),
        );

        // 5. Shortcuts (Numbers vs Letters + real keyboard dispatch!)
        let sc_mode_bar = div()
            .row()
            .items_center()
            .justify_between()
            .w_full()
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .children([
                        text(
                            arena,
                            "Press keys",
                            t.colors.text_muted,
                            t.type_scale.caption,
                        ),
                        Kbd::new(if q.q_shortcut_kind == QuestionnaireShortcutKind::Numbers {
                            "1 / 2 / 3"
                        } else {
                            "A / B / C"
                        })
                        .build(arena, t),
                    ])
                    .build(arena),
                Button::new(if q.q_shortcut_kind == QuestionnaireShortcutKind::Numbers {
                    "Switch to Letters (A/B/C)"
                } else {
                    "Switch to Numbers (1/2/3)"
                })
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Sm)
                .on_click(crate::Msg::Demo(crate::DemoMsg::Q(
                    crate::QMsg::ShortcutModeToggle,
                )))
                .build(arena, t),
            ])
            .build(arena);
        let sc_body = if q.q_shortcut.submitted {
            submitted_banner(
                arena,
                t,
                "Completed using keyboard shortcuts!",
                crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::ShortcutReset)),
                "Reset",
            )
        } else {
            let opts = [
                "Fastest build speed",
                "Smallest binary size",
                "Maximum GPU FPS",
            ];
            let choices: Vec<NodeId> = opts
                .iter()
                .enumerate()
                .map(|(i, lbl)| {
                    QuestionnaireChoice::new(
                        *lbl,
                        q.q_shortcut.single_answers[q.q_shortcut.step] == Some(i),
                        crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::ShortcutChoice(i))),
                    )
                    .shortcut(q.q_shortcut_kind.label_for(i))
                    .build(arena, t)
                })
                .collect();
            Questionnaire::new([
                sc_mode_bar,
                QuestionnaireProgress::new(q.q_shortcut.step, 2)
                    .anim_id(ANIM_Q_SHORTCUT)
                    .width(400.0)
                    .build(arena, t),
                QuestionnaireItem::new([
                    QuestionnaireTitle::new("What is your top priority?").build(arena, t),
                    QuestionnaireChoices::new(choices).build(arena),
                ])
                .anim_id(ANIM_Q_SHORTCUT, q.q_shortcut.step, q.q_shortcut.direction)
                .build(arena, t),
                QuestionnaireActions::new(
                    [
                        QuestionnairePrevious::new(crate::Msg::Demo(crate::DemoMsg::Q(
                            crate::QMsg::ShortcutPrev,
                        )))
                        .disabled(q.q_shortcut.is_first_enabled())
                        .build(arena, t),
                    ],
                    [if q.q_shortcut.is_last_enabled() {
                        QuestionnaireSubmit::new(crate::Msg::Demo(crate::DemoMsg::Q(
                            crate::QMsg::ShortcutNext,
                        )))
                        .build(arena, t)
                    } else {
                        QuestionnaireNext::new(crate::Msg::Demo(crate::DemoMsg::Q(
                            crate::QMsg::ShortcutNext,
                        )))
                        .build(arena, t)
                    }],
                )
                .build(arena, t),
            ])
            .bordered(true)
            .width(440.0)
            .build(arena, t)
        };
        sections.push(
            div()
                .anchor(ANCHOR_Q_SHORTCUTS)
                .col()
                .w_full()
                .child(self.example_frame(
                    arena,
                    "Shortcuts",
                    "Attach numeric (1/2/3) or alphabetic (A/B/C) keycap badges to choices; press the keys on your keyboard to pick instantly.",
                    sc_body,
                ))
                .build(arena),
        );

        // 6. Custom Validation (cross-step jump-back!)
        let val_body = if q.q_val.submitted {
            submitted_banner(
                arena,
                t,
                &format!(
                    "Validated handle \"{}\" cleanly!",
                    q.q_val.freeform_answers[0]
                ),
                crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::ValReset)),
                "Reset (with invalid \"hi\")",
            )
        } else {
            let mut kids = Vec::new();
            if q.q_val.step == 0 {
                kids.push(
                    QuestionnaireTitle::new("Choose a workspace handle (min 4 chars)")
                        .build(arena, t),
                );
                kids.push(
                    QuestionnaireDescription::new(
                        "Try clicking Next and Submitting with \"hi\" to see validation jump back to Step 1.",
                    )
                    .build(arena, t),
                );
                kids.push(
                    QuestionnaireInput::new(
                        q.q_val.freeform_answers[0].as_str(),
                        crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::ValFocus)),
                    )
                    .placeholder("at least 4 characters")
                    .focused(q.focused_slot == Some(11))
                    .invalid(q.q_val.error.is_some())
                    .build(arena, t),
                );
            } else {
                let regions = ["us-east-1", "eu-west-1", "ap-southeast-1"];
                let choices: Vec<NodeId> = regions
                    .iter()
                    .enumerate()
                    .map(|(i, lbl)| {
                        QuestionnaireChoice::new(
                            *lbl,
                            q.q_val.single_answers[1] == Some(i),
                            crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::ValChoice(i))),
                        )
                        .build(arena, t)
                    })
                    .collect();
                kids.push(QuestionnaireTitle::new("Select deployment region").build(arena, t));
                kids.push(QuestionnaireChoices::new(choices).build(arena));
            }
            if let Some(err) = &q.q_val.error {
                kids.push(QuestionnaireError::new(err.as_str()).build(arena, t));
            }
            Questionnaire::new([
                QuestionnaireProgress::new(q.q_val.step, 2)
                    .anim_id(ANIM_Q_VAL)
                    .width(400.0)
                    .build(arena, t),
                QuestionnaireItem::new(kids)
                    .anim_id(ANIM_Q_VAL, q.q_val.step, q.q_val.direction)
                    .build(arena, t),
                QuestionnaireActions::new(
                    [
                        QuestionnairePrevious::new(crate::Msg::Demo(crate::DemoMsg::Q(
                            crate::QMsg::ValPrev,
                        )))
                        .disabled(q.q_val.is_first_enabled())
                        .build(arena, t),
                    ],
                    [if q.q_val.is_last_enabled() {
                        QuestionnaireSubmit::new(crate::Msg::Demo(crate::DemoMsg::Q(
                            crate::QMsg::ValNext,
                        )))
                        .build(arena, t)
                    } else {
                        QuestionnaireNext::new(crate::Msg::Demo(crate::DemoMsg::Q(
                            crate::QMsg::ValNext,
                        )))
                        .build(arena, t)
                    }],
                )
                .build(arena, t),
            ])
            .bordered(true)
            .width(440.0)
            .build(arena, t)
        };
        sections.push(
            div()
                .anchor(ANCHOR_Q_VALIDATION)
                .col()
                .w_full()
                .child(self.example_frame(
                    arena,
                    "Custom Validation",
                    "Validate answers across steps on submit; invalid earlier steps automatically jump back and surface QuestionnaireError.",
                    val_body,
                ))
                .build(arena),
        );

        // 7. Controlled
        let step_btns: Vec<NodeId> = (0..3)
            .map(|i| {
                Button::new(format!("Step {}", i + 1))
                    .variant(if q.q_ctrl.step == i && !q.q_ctrl.submitted {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::CtrlStep(
                        i,
                    ))))
                    .build(arena, t)
            })
            .collect();
        let ctrl_toolbar = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                text_medium(
                    arena,
                    format!("Active step index: {}", q.q_ctrl.step),
                    t.colors.text_muted,
                    t.type_scale.caption,
                ),
                div().row().gap(6.0).children(step_btns).build(arena),
            ])
            .build(arena);
        let ctrl_opts = ["Option Alpha", "Option Beta", "Option Gamma"];
        let ctrl_choices: Vec<NodeId> = ctrl_opts
            .iter()
            .enumerate()
            .map(|(i, lbl)| {
                QuestionnaireChoice::new(
                    *lbl,
                    q.q_ctrl.single_answers[q.q_ctrl.step] == Some(i),
                    crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::CtrlChoice(i))),
                )
                .build(arena, t)
            })
            .collect();
        let ctrl_q = Questionnaire::new([
            ctrl_toolbar,
            QuestionnaireProgress::new(q.q_ctrl.step, 3)
                .anim_id(ANIM_Q_CTRL)
                .width(400.0)
                .build(arena, t),
            QuestionnaireItem::new([
                QuestionnaireTitle::new(format!("Controlled Step {}", q.q_ctrl.step + 1))
                    .build(arena, t),
                QuestionnaireChoices::new(ctrl_choices).build(arena),
            ])
            .anim_id(ANIM_Q_CTRL, q.q_ctrl.step, q.q_ctrl.direction)
            .build(arena, t),
            QuestionnaireActions::new(
                [
                    QuestionnairePrevious::new(crate::Msg::Demo(crate::DemoMsg::Q(
                        crate::QMsg::CtrlPrev,
                    )))
                    .disabled(q.q_ctrl.is_first_enabled())
                    .build(arena, t),
                ],
                [QuestionnaireNext::new(crate::Msg::Demo(crate::DemoMsg::Q(
                    crate::QMsg::CtrlNext,
                )))
                .disabled(q.q_ctrl.is_last_enabled())
                .build(arena, t)],
            )
            .build(arena, t),
        ])
        .bordered(true)
        .width(440.0)
        .build(arena, t);
        sections.push(
            div()
                .anchor(ANCHOR_Q_CONTROLLED)
                .col()
                .w_full()
                .child(self.example_frame(
                    arena,
                    "Controlled",
                    "Control the active step externally via QuestionnaireState::jump_to() while preserving answers across jumps.",
                    ctrl_q,
                ))
                .build(arena),
        );

        sections
    }
}
