//! Hero preview and primary interactive examples for `/docs/components/questionnaire`:
//! Composition, Multiple Selection, and Freeform Answer (delegating sections 4..15
//! to `questionnaire_mid.rs` and `questionnaire_extra.rs`).

use crate::DocsApp;
use crate::anchors::*;
use crate::previews::*;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, CodeBlock, ControlSize, Questionnaire,
    QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoices, QuestionnaireDescription,
    QuestionnaireError, QuestionnaireInput, QuestionnaireItem, QuestionnaireNext,
    QuestionnairePrevious, QuestionnaireProgress, QuestionnaireSkip, QuestionnaireSubmit,
    QuestionnaireTitle, ui,
};
use eayui_core::{EayTheme, NodeId, UiArena};

const ANIM_Q_HERO: u64 = 0x5100_0001;
const ANIM_Q_MULTI: u64 = 0x5100_0002;
const ANIM_Q_FREE: u64 = 0x5100_0003;

pub(super) fn submitted_banner(
    arena: &mut UiArena,
    theme: &EayTheme,
    summary: &str,
    on_reset: impl Into<eayui_core::Action>,
    reset_label: &str,
) -> NodeId {
    let c = &theme.colors;
    ui!(arena, theme =>
        Column(
            w_full,
            gap: 10.0,
            p: 16.0,
            bg: c.surface,
            border: (1.0, c.border),
            rounded: theme.radius.lg,
            children: [
                Badge("Completed", tone: BadgeTone::Success),
                Text(
                    "Responses recorded",
                    color: c.text,
                    size: theme.type_scale.body,
                    weight: SemiBold,
                ),
                Text(summary, color: c.text_secondary, size: theme.type_scale.small),
                Row(
                    child: Button(
                        reset_label,
                        variant: ButtonVariant::Outline,
                        size: ControlSize::Sm,
                        on_click: on_reset,
                    ),
                ),
            ],
        )
    )
}

/// Hero preview for `/docs/components/questionnaire` (3-step single + freeform + optional skip).
pub(crate) fn build_questionnaire_hero_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &PreviewState,
) -> NodeId {
    let q = &state.qpn;
    let st = &q.q_hero;
    let step0_opts = [
        (
            "New to Rust UI",
            "Exploring native GPU components for the first time",
        ),
        (
            "Shipping a prototype",
            "Building an interactive app or internal tool",
        ),
        (
            "Production engineering",
            "Scaling a design system across desktop and WASM",
        ),
    ];
    let step2_opts = [
        ("Daily", "Active daily workflow"),
        ("Weekly", "A few sessions each week"),
        ("Occasional", "Checking in when needed"),
    ];

    if st.submitted {
        let role = st.single_answers[0]
            .and_then(|i| step0_opts.get(i))
            .map(|(t, _)| *t)
            .unwrap_or("None");
        let goal = if st.freeform_answers[1].trim().is_empty() {
            "(empty)"
        } else {
            st.freeform_answers[1].trim()
        };
        let cadence = if st.skipped[2] {
            "Skipped"
        } else {
            st.single_answers[2]
                .and_then(|i| step2_opts.get(i))
                .map(|(t, _)| *t)
                .unwrap_or("Skipped")
        };
        let summary = format!("Experience: {role}  |  Goal: {goal}  |  Cadence: {cadence}");
        return ui!(arena, theme =>
            Column(
                w: 480.0,
                child: submitted_banner(
                    arena,
                    theme,
                    &summary,
                    crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::HeroReset)),
                    "Restart Questionnaire",
                ),
            )
        );
    }

    let progress = ui!(arena, theme =>
        QuestionnaireProgress(st.step, 3, anim_id: ANIM_Q_HERO, width: 440.0)
    );

    let mut item_kids = Vec::new();
    match st.step {
        0 => {
            item_kids.push(ui!(arena, theme =>
                QuestionnaireTitle("What is your experience with Rust GPU UI?")
            ));
            item_kids.push(ui!(arena, theme =>
                QuestionnaireDescription("Choose the option that best matches your team.")
            ));
            let choices: Vec<NodeId> = step0_opts
                .iter()
                .enumerate()
                .map(|(i, (title, desc))| {
                    ui!(arena, theme =>
                        QuestionnaireChoice(
                            *title,
                            st.single_answers[0] == Some(i),
                            crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::HeroChoice(i))),
                            description: *desc,
                            shortcut: (i + 1).to_string(),
                        )
                    )
                })
                .collect();
            item_kids.push(ui!(arena, theme => QuestionnaireChoices(choices)));
        }
        1 => {
            item_kids.push(ui!(arena, theme => QuestionnaireTitle("What are you building next?")));
            item_kids.push(ui!(arena, theme =>
                QuestionnaireDescription(
                    "Click the input below and type a short description of your project.",
                )
            ));
            item_kids.push(ui!(arena, theme =>
                QuestionnaireInput(
                    st.freeform_answers[1].as_str(),
                    crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::HeroInputFocus)),
                    placeholder: "e.g. Realtime audio workstation, analytics dashboard...",
                    focused: q.focused_slot == Some(8),
                    invalid: st.error.is_some(),
                )
            ));
        }
        _ => {
            item_kids.push(ui!(arena, theme =>
                QuestionnaireTitle("How often do you ship releases? (Optional)")
            ));
            item_kids.push(ui!(arena, theme =>
                QuestionnaireDescription("You can select an answer or click Skip to submit.")
            ));
            let choices: Vec<NodeId> = step2_opts
                .iter()
                .enumerate()
                .map(|(i, (title, desc))| {
                    ui!(arena, theme =>
                        QuestionnaireChoice(
                            *title,
                            st.single_answers[2] == Some(i),
                            crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::HeroChoice(i))),
                            description: *desc,
                        )
                    )
                })
                .collect();
            item_kids.push(ui!(arena, theme => QuestionnaireChoices(choices)));
        }
    }
    if let Some(err) = &st.error {
        item_kids.push(ui!(arena, theme => QuestionnaireError(err.as_str())));
    }

    let item = ui!(arena, theme =>
        QuestionnaireItem(item_kids, anim_id: (ANIM_Q_HERO, st.step, st.direction))
    );

    let prev = ui!(arena, theme =>
        QuestionnairePrevious(
            crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::HeroPrev)),
            disabled: st.is_first_enabled(),
        )
    );
    let trailing = if st.step == 2 {
        vec![
            ui!(arena, theme =>
                QuestionnaireSkip(crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::HeroSkip)))
            ),
            ui!(arena, theme =>
                QuestionnaireSubmit(crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::HeroSubmit)))
            ),
        ]
    } else {
        vec![ui!(arena, theme =>
            QuestionnaireNext(crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::HeroNext)))
        )]
    };
    let actions = ui!(arena, theme => QuestionnaireActions([prev], trailing));

    ui!(arena, theme => Questionnaire([progress, item, actions], bordered: true, width: 480.0))
}

impl DocsApp {
    /// Complete scrollable shadcn Base-Nova examples for `/docs/components/questionnaire`.
    pub(crate) fn examples_questionnaire(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let q = &self.preview.qpn;
        let mut sections = Vec::with_capacity(15);

        // 1. Composition
        let comp_code = ui!(arena, t =>
            CodeBlock(
                "Questionnaire::new([\n    QuestionnaireProgress::new(state.step, 3).anim_id(1).build(arena, theme),\n    QuestionnaireItem::new([\n        QuestionnaireTitle::new(\"Question title\").build(arena, theme),\n        QuestionnaireDescription::new(\"Helper prompt\").build(arena, theme),\n        QuestionnaireChoices::new(choices).build(arena),\n    ])\n    .anim_id(1, state.step, state.direction)\n    .build(arena, theme),\n    QuestionnaireActions::new([prev], [skip, next]).build(arena, theme),\n])\n.bordered(true)\n.build(arena, theme)",
                filename: "questionnaire_composition.rs",
                language: "rust",
            )
        );
        sections.push(ui!(arena, t =>
            Column(
                anchor: ANCHOR_Q_COMPOSITION,
                w_full,
                child: self.example_frame(
                    arena,
                    "Composition",
                    "Compose Questionnaire from Progress, Item, Title, Description, Choices/Choice or Input, Error, and Actions.",
                    comp_code,
                ),
            )
        ));

        // 2. Multiple Selection
        let multi_body = if q.q_multi.submitted {
            let count = q.q_multi.multi_answers[0].len() + q.q_multi.multi_answers[1].len();
            submitted_banner(
                arena,
                t,
                &format!("Selected {count} total checkboxes across 2 steps."),
                crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::MultiReset)),
                "Reset",
            )
        } else {
            let opts: &[&str] = if q.q_multi.step == 0 {
                &[
                    "WebAssembly (WebGPU/WebGL)",
                    "macOS Metal",
                    "Linux Vulkan",
                    "Windows DX12",
                ]
            } else {
                &["Forms & Inputs", "Data Visualization", "Overlays & Menus"]
            };
            let choices: Vec<NodeId> = opts
                .iter()
                .enumerate()
                .map(|(i, lbl)| {
                    ui!(arena, t =>
                        QuestionnaireChoice(
                            *lbl,
                            q.q_multi.multi_answers[q.q_multi.step].contains(&i),
                            crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::MultiChoice(i))),
                            multiple: true,
                        )
                    )
                })
                .collect();
            let mut kids = vec![
                ui!(arena, t =>
                    QuestionnaireTitle(
                        if q.q_multi.step == 0 {
                            "Which platforms are you targeting?"
                        } else {
                            "Which component families matter most?"
                        },
                    )
                ),
                ui!(arena, t => QuestionnaireDescription("Select all that apply.")),
                ui!(arena, t => QuestionnaireChoices(choices)),
            ];
            if let Some(err) = &q.q_multi.error {
                kids.push(ui!(arena, t => QuestionnaireError(err.as_str())));
            }
            ui!(arena, t =>
                Questionnaire(
                    [
                        QuestionnaireProgress(
                            q.q_multi.step,
                            2,
                            anim_id: ANIM_Q_MULTI,
                            width: 400.0,
                        ),
                        QuestionnaireItem(
                            kids,
                            anim_id: (ANIM_Q_MULTI, q.q_multi.step, q.q_multi.direction),
                        ),
                        QuestionnaireActions(
                            [
                                QuestionnairePrevious(
                                    crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::MultiPrev)),
                                    disabled: q.q_multi.is_first_enabled(),
                                ),
                            ],
                            [if q.q_multi.is_last_enabled() {
                                ui!(arena, t =>
                                    QuestionnaireSubmit(
                                        crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::MultiNext)),
                                    )
                                )
                            } else {
                                ui!(arena, t =>
                                    QuestionnaireNext(
                                        crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::MultiNext)),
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
                anchor: ANCHOR_Q_MULTIPLE,
                w_full,
                child: self.example_frame(
                    arena,
                    "Multiple Selection",
                    "Set .multiple(true) on QuestionnaireChoice to render checkbox indicators and store multi-value sets.",
                    multi_body,
                ),
            )
        ));

        // 3. Freeform Answer
        let free_body = if q.q_free.submitted {
            submitted_banner(
                arena,
                t,
                &format!(
                    "Stack: {}  |  Feedback: {}",
                    q.q_free.freeform_answers[0], q.q_free.freeform_answers[1]
                ),
                crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::FreeReset)),
                "Reset",
            )
        } else {
            let step = q.q_free.step;
            let focus_slot = if step == 0 { 9 } else { 10 };
            let mut kids = vec![
                ui!(arena, t =>
                    QuestionnaireTitle(
                        if step == 0 {
                            "What is your primary tech stack?"
                        } else {
                            "What feature would help your team most?"
                        },
                    )
                ),
                ui!(arena, t =>
                    QuestionnaireDescription("Click the text box below and type directly.")
                ),
                ui!(arena, t =>
                    QuestionnaireInput(
                        q.q_free.freeform_answers[step].as_str(),
                        crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::FreeFocus)),
                        placeholder: if step == 0 {
                            "e.g. Rust, wgpu, WebAssembly..."
                        } else {
                            "Share your top request..."
                        },
                        focused: q.focused_slot == Some(focus_slot),
                        invalid: q.q_free.error.is_some(),
                    )
                ),
            ];
            if let Some(err) = &q.q_free.error {
                kids.push(ui!(arena, t => QuestionnaireError(err.as_str())));
            }
            ui!(arena, t =>
                Questionnaire(
                    [
                        QuestionnaireProgress(step, 2, anim_id: ANIM_Q_FREE, width: 400.0),
                        QuestionnaireItem(kids, anim_id: (ANIM_Q_FREE, step, q.q_free.direction)),
                        QuestionnaireActions(
                            [
                                QuestionnairePrevious(
                                    crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::FreePrev)),
                                    disabled: q.q_free.is_first_enabled(),
                                ),
                            ],
                            [if q.q_free.is_last_enabled() {
                                ui!(arena, t =>
                                    QuestionnaireSubmit(
                                        crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::FreeNext)),
                                    )
                                )
                            } else {
                                ui!(arena, t =>
                                    QuestionnaireNext(
                                        crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::FreeNext)),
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
                anchor: ANCHOR_Q_FREEFORM,
                w_full,
                child: self.example_frame(
                    arena,
                    "Freeform Answer",
                    "Use QuestionnaireInput for open-ended text responses with live focus ring and validation.",
                    free_body,
                ),
            )
        ));

        sections.extend(self.examples_questionnaire_mid(arena));
        sections.extend(self.examples_questionnaire_extra(arena));
        sections
    }
}
