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
    QuestionnaireTitle, ui,
};
use eayui_core::{NodeId, UiArena};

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
                    ui!(arena, t =>
                        QuestionnaireChoice(
                            *lbl,
                            q.q_skip.single_answers[q.q_skip.step] == Some(i),
                            crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::SkipChoice(i))),
                        )
                    )
                })
                .collect();
            let mut kids = vec![
                ui!(arena, t =>
                    QuestionnaireTitle(
                        if q.q_skip.step == 0 {
                            "How did you hear about eayui? (Optional)"
                        } else {
                            "Preferred open-source license? (Required)"
                        },
                    )
                ),
                ui!(arena, t => QuestionnaireChoices(choices)),
            ];
            if let Some(err) = &q.q_skip.error {
                kids.push(ui!(arena, t => QuestionnaireError(err.as_str())));
            }
            let trailing = if q.q_skip.step == 0 {
                vec![
                    ui!(arena, t =>
                        QuestionnaireSkip(crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::SkipDo)))
                    ),
                    ui!(arena, t =>
                        QuestionnaireNext(
                            crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::SkipNext)),
                        )
                    ),
                ]
            } else {
                vec![ui!(arena, t =>
                    QuestionnaireSubmit(crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::SkipNext)))
                )]
            };
            ui!(arena, t =>
                Questionnaire(
                    [
                        QuestionnaireProgress(q.q_skip.step, 2, anim_id: ANIM_Q_SKIP, width: 400.0),
                        QuestionnaireItem(
                            kids,
                            anim_id: (ANIM_Q_SKIP, q.q_skip.step, q.q_skip.direction),
                        ),
                        QuestionnaireActions(
                            [
                                QuestionnairePrevious(
                                    crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::SkipPrev)),
                                    disabled: q.q_skip.is_first_enabled(),
                                ),
                            ],
                            trailing,
                        ),
                    ],
                    bordered: true,
                    width: 440.0,
                )
            )
        };
        sections.push(ui!(arena, t =>
            Column(
                anchor: ANCHOR_Q_SKIP,
                w_full,
                child: self.example_frame(
                    arena,
                    "Explicit Skip",
                    "Optional steps expose QuestionnaireSkip to explicitly clear and skip the question while required steps enforce an answer.",
                    skip_body,
                ),
            )
        ));

        // 5. Shortcuts (Numbers vs Letters + real keyboard dispatch!)
        let sc_mode_bar = ui!(arena, t =>
            Row(
                items_center,
                justify_between,
                w_full,
                children: [
                    Row(
                        items_center,
                        gap: 6.0,
                        children: [
                            Text(
                                "Press keys",
                                color: t.colors.text_muted,
                                size: t.type_scale.caption,
                            ),
                            Kbd(
                                if q.q_shortcut_kind == QuestionnaireShortcutKind::Numbers {
                                    "1 / 2 / 3"
                                } else {
                                    "A / B / C"
                                },
                            ),
                        ],
                    ),
                    Button(
                        if q.q_shortcut_kind == QuestionnaireShortcutKind::Numbers {
                            "Switch to Letters (A/B/C)"
                        } else {
                            "Switch to Numbers (1/2/3)"
                        },
                        variant: ButtonVariant::Outline,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::ShortcutModeToggle)),
                    ),
                ],
            )
        );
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
                    ui!(arena, t =>
                        QuestionnaireChoice(
                            *lbl,
                            q.q_shortcut.single_answers[q.q_shortcut.step] == Some(i),
                            crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::ShortcutChoice(i))),
                            shortcut: q.q_shortcut_kind.label_for(i),
                        )
                    )
                })
                .collect();
            ui!(arena, t =>
                Questionnaire(
                    [
                        sc_mode_bar,
                        QuestionnaireProgress(
                            q.q_shortcut.step,
                            2,
                            anim_id: ANIM_Q_SHORTCUT,
                            width: 400.0,
                        ),
                        QuestionnaireItem(
                            [
                                QuestionnaireTitle("What is your top priority?"),
                                QuestionnaireChoices(choices),
                            ],
                            anim_id: (ANIM_Q_SHORTCUT, q.q_shortcut.step, q.q_shortcut.direction),
                        ),
                        QuestionnaireActions(
                            [
                                QuestionnairePrevious(
                                    crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::ShortcutPrev)),
                                    disabled: q.q_shortcut.is_first_enabled(),
                                ),
                            ],
                            [if q.q_shortcut.is_last_enabled() {
                                ui!(arena, t =>
                                    QuestionnaireSubmit(
                                        crate::Msg::Demo(crate::DemoMsg::Q(
                                            crate::QMsg::ShortcutNext,
                                        )),
                                    )
                                )
                            } else {
                                ui!(arena, t =>
                                    QuestionnaireNext(
                                        crate::Msg::Demo(crate::DemoMsg::Q(
                                            crate::QMsg::ShortcutNext,
                                        )),
                                    )
                                )
                            }],
                        ),
                    ],
                    bordered: true,
                    width: 440.0,
                )
            )
        };
        sections.push(ui!(arena, t =>
            Column(
                anchor: ANCHOR_Q_SHORTCUTS,
                w_full,
                child: self.example_frame(
                    arena,
                    "Shortcuts",
                    "Attach numeric (1/2/3) or alphabetic (A/B/C) keycap badges to choices; press the keys on your keyboard to pick instantly.",
                    sc_body,
                ),
            )
        ));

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
                kids.push(ui!(arena, t =>
                    QuestionnaireTitle("Choose a workspace handle (min 4 chars)")
                ));
                kids.push(ui!(arena, t =>
                    QuestionnaireDescription(
                        "Try clicking Next and Submitting with \"hi\" to see validation jump back to Step 1.",
                    )
                ));
                kids.push(ui!(arena, t =>
                    QuestionnaireInput(
                        q.q_val.freeform_answers[0].as_str(),
                        crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::ValFocus)),
                        placeholder: "at least 4 characters",
                        focused: q.focused_slot == Some(11),
                        invalid: q.q_val.error.is_some(),
                    )
                ));
            } else {
                let regions = ["us-east-1", "eu-west-1", "ap-southeast-1"];
                let choices: Vec<NodeId> = regions
                    .iter()
                    .enumerate()
                    .map(|(i, lbl)| {
                        ui!(arena, t =>
                            QuestionnaireChoice(
                                *lbl,
                                q.q_val.single_answers[1] == Some(i),
                                crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::ValChoice(i))),
                            )
                        )
                    })
                    .collect();
                kids.push(ui!(arena, t => QuestionnaireTitle("Select deployment region")));
                kids.push(ui!(arena, t => QuestionnaireChoices(choices)));
            }
            if let Some(err) = &q.q_val.error {
                kids.push(ui!(arena, t => QuestionnaireError(err.as_str())));
            }
            ui!(arena, t =>
                Questionnaire(
                    [
                        QuestionnaireProgress(q.q_val.step, 2, anim_id: ANIM_Q_VAL, width: 400.0),
                        QuestionnaireItem(
                            kids,
                            anim_id: (ANIM_Q_VAL, q.q_val.step, q.q_val.direction),
                        ),
                        QuestionnaireActions(
                            [
                                QuestionnairePrevious(
                                    crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::ValPrev)),
                                    disabled: q.q_val.is_first_enabled(),
                                ),
                            ],
                            [if q.q_val.is_last_enabled() {
                                ui!(arena, t =>
                                    QuestionnaireSubmit(
                                        crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::ValNext)),
                                    )
                                )
                            } else {
                                ui!(arena, t =>
                                    QuestionnaireNext(
                                        crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::ValNext)),
                                    )
                                )
                            }],
                        ),
                    ],
                    bordered: true,
                    width: 440.0,
                )
            )
        };
        sections.push(ui!(arena, t =>
            Column(
                anchor: ANCHOR_Q_VALIDATION,
                w_full,
                child: self.example_frame(
                    arena,
                    "Custom Validation",
                    "Validate answers across steps on submit; invalid earlier steps automatically jump back and surface QuestionnaireError.",
                    val_body,
                ),
            )
        ));
        let ctrl_toolbar = ui!(arena, t =>
            Row(
                w_full,
                items_center,
                justify_between,
                children: [
                    Text(
                        format!("Active step index: {}", q.q_ctrl.step),
                        color: t.colors.text_muted,
                        size: t.type_scale.caption,
                        weight: Medium,
                    ),
                    Row(
                        gap: 6.0,
                        children: [
                            // 7. Controlled
                            for i in 0..3 {
                                Button(
                                    format!("Step {}", i + 1),
                                    variant: if q.q_ctrl.step == i && !q.q_ctrl.submitted {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Outline
                                    },
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::CtrlStep(
                                        i,
                                    ))),
                                )
                            }
                        ],
                    ),
                ],
            )
        );
        let ctrl_opts = ["Option Alpha", "Option Beta", "Option Gamma"];
        let ctrl_choices: Vec<NodeId> = ctrl_opts
            .iter()
            .enumerate()
            .map(|(i, lbl)| {
                ui!(arena, t =>
                    QuestionnaireChoice(
                        *lbl,
                        q.q_ctrl.single_answers[q.q_ctrl.step] == Some(i),
                        crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::CtrlChoice(i))),
                    )
                )
            })
            .collect();
        let ctrl_q = ui!(arena, t =>
            Questionnaire(
                [
                    ctrl_toolbar,
                    QuestionnaireProgress(q.q_ctrl.step, 3, anim_id: ANIM_Q_CTRL, width: 400.0),
                    QuestionnaireItem(
                        [
                            QuestionnaireTitle(format!("Controlled Step {}", q.q_ctrl.step + 1)),
                            QuestionnaireChoices(ctrl_choices),
                        ],
                        anim_id: (ANIM_Q_CTRL, q.q_ctrl.step, q.q_ctrl.direction),
                    ),
                    QuestionnaireActions(
                        [
                            QuestionnairePrevious(
                                crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::CtrlPrev)),
                                disabled: q.q_ctrl.is_first_enabled(),
                            ),
                        ],
                        [
                            QuestionnaireNext(
                                crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::CtrlNext)),
                                disabled: q.q_ctrl.is_last_enabled(),
                            ),
                        ],
                    ),
                ],
                bordered: true,
                width: 440.0,
            )
        );
        sections.push(ui!(arena, t =>
            Column(
                anchor: ANCHOR_Q_CONTROLLED,
                w_full,
                child: self.example_frame(
                    arena,
                    "Controlled",
                    "Control the active step externally via QuestionnaireState::jump_to() while preserving answers across jumps.",
                    ctrl_q,
                ),
            )
        ));

        sections
    }
}
