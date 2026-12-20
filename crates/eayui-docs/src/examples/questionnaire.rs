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
    QuestionnaireTitle,
};
use eayui_core::{EayTheme, NodeId, UiArena, div, text, text_semibold};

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
    div()
        .col()
        .w_full()
        .gap(10.0)
        .p(16.0)
        .bg(c.surface)
        .border(1.0, c.border)
        .rounded(theme.radius.lg)
        .children([
            Badge::new("Completed")
                .tone(BadgeTone::Success)
                .build(arena, theme),
            text_semibold(arena, "Responses recorded", c.text, theme.type_scale.body),
            text(arena, summary, c.text_secondary, theme.type_scale.small),
            div()
                .row()
                .child(
                    Button::new(reset_label)
                        .variant(ButtonVariant::Outline)
                        .size(ControlSize::Sm)
                        .on_click(on_reset)
                        .build(arena, theme),
                )
                .build(arena),
        ])
        .build(arena)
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
        return div()
            .col()
            .w(480.0)
            .child(submitted_banner(
                arena,
                theme,
                &summary,
                crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::HeroReset)),
                "Restart Questionnaire",
            ))
            .build(arena);
    }

    let progress = QuestionnaireProgress::new(st.step, 3)
        .anim_id(ANIM_Q_HERO)
        .width(440.0)
        .build(arena, theme);

    let mut item_kids = Vec::new();
    match st.step {
        0 => {
            item_kids.push(
                QuestionnaireTitle::new("What is your experience with Rust GPU UI?")
                    .build(arena, theme),
            );
            item_kids.push(
                QuestionnaireDescription::new("Choose the option that best matches your team.")
                    .build(arena, theme),
            );
            let choices: Vec<NodeId> = step0_opts
                .iter()
                .enumerate()
                .map(|(i, (title, desc))| {
                    QuestionnaireChoice::new(
                        *title,
                        st.single_answers[0] == Some(i),
                        crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::HeroChoice(i))),
                    )
                    .description(*desc)
                    .shortcut((i + 1).to_string())
                    .build(arena, theme)
                })
                .collect();
            item_kids.push(QuestionnaireChoices::new(choices).build(arena));
        }
        1 => {
            item_kids
                .push(QuestionnaireTitle::new("What are you building next?").build(arena, theme));
            item_kids.push(
                QuestionnaireDescription::new(
                    "Click the input below and type a short description of your project.",
                )
                .build(arena, theme),
            );
            item_kids.push(
                QuestionnaireInput::new(
                    st.freeform_answers[1].as_str(),
                    crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::HeroInputFocus)),
                )
                .placeholder("e.g. Realtime audio workstation, analytics dashboard...")
                .focused(q.focused_slot == Some(8))
                .invalid(st.error.is_some())
                .build(arena, theme),
            );
        }
        _ => {
            item_kids.push(
                QuestionnaireTitle::new("How often do you ship releases? (Optional)")
                    .build(arena, theme),
            );
            item_kids.push(
                QuestionnaireDescription::new("You can select an answer or click Skip to submit.")
                    .build(arena, theme),
            );
            let choices: Vec<NodeId> = step2_opts
                .iter()
                .enumerate()
                .map(|(i, (title, desc))| {
                    QuestionnaireChoice::new(
                        *title,
                        st.single_answers[2] == Some(i),
                        crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::HeroChoice(i))),
                    )
                    .description(*desc)
                    .build(arena, theme)
                })
                .collect();
            item_kids.push(QuestionnaireChoices::new(choices).build(arena));
        }
    }
    if let Some(err) = &st.error {
        item_kids.push(QuestionnaireError::new(err.as_str()).build(arena, theme));
    }

    let item = QuestionnaireItem::new(item_kids)
        .anim_id(ANIM_Q_HERO, st.step, st.direction)
        .build(arena, theme);

    let prev =
        QuestionnairePrevious::new(crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::HeroPrev)))
            .disabled(st.is_first_enabled())
            .build(arena, theme);
    let trailing = if st.step == 2 {
        vec![
            QuestionnaireSkip::new(crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::HeroSkip)))
                .build(arena, theme),
            QuestionnaireSubmit::new(crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::HeroSubmit)))
                .build(arena, theme),
        ]
    } else {
        vec![
            QuestionnaireNext::new(crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::HeroNext)))
                .build(arena, theme),
        ]
    };
    let actions = QuestionnaireActions::new([prev], trailing).build(arena, theme);

    Questionnaire::new([progress, item, actions])
        .bordered(true)
        .width(480.0)
        .build(arena, theme)
}

impl DocsApp {
    /// Complete scrollable shadcn Base-Nova examples for `/docs/components/questionnaire`.
    pub(crate) fn examples_questionnaire(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let q = &self.preview.qpn;
        let mut sections = Vec::with_capacity(15);

        // 1. Composition
        let comp_code = CodeBlock::new(
            "Questionnaire::new([\n    QuestionnaireProgress::new(state.step, 3).anim_id(1).build(arena, theme),\n    QuestionnaireItem::new([\n        QuestionnaireTitle::new(\"Question title\").build(arena, theme),\n        QuestionnaireDescription::new(\"Helper prompt\").build(arena, theme),\n        QuestionnaireChoices::new(choices).build(arena),\n    ])\n    .anim_id(1, state.step, state.direction)\n    .build(arena, theme),\n    QuestionnaireActions::new([prev], [skip, next]).build(arena, theme),\n])\n.bordered(true)\n.build(arena, theme)",
        )
        .filename("questionnaire_composition.rs")
        .language("rust")
        .build(arena, t);
        sections.push(
            div()
                .anchor(ANCHOR_Q_COMPOSITION)
                .col()
                .w_full()
                .child(self.example_frame(
                    arena,
                    "Composition",
                    "Compose Questionnaire from Progress, Item, Title, Description, Choices/Choice or Input, Error, and Actions.",
                    comp_code,
                ))
                .build(arena),
        );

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
                    QuestionnaireChoice::new(
                        *lbl,
                        q.q_multi.multi_answers[q.q_multi.step].contains(&i),
                        crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::MultiChoice(i))),
                    )
                    .multiple(true)
                    .build(arena, t)
                })
                .collect();
            let mut kids = vec![
                QuestionnaireTitle::new(if q.q_multi.step == 0 {
                    "Which platforms are you targeting?"
                } else {
                    "Which component families matter most?"
                })
                .build(arena, t),
                QuestionnaireDescription::new("Select all that apply.").build(arena, t),
                QuestionnaireChoices::new(choices).build(arena),
            ];
            if let Some(err) = &q.q_multi.error {
                kids.push(QuestionnaireError::new(err.as_str()).build(arena, t));
            }
            Questionnaire::new([
                QuestionnaireProgress::new(q.q_multi.step, 2)
                    .anim_id(ANIM_Q_MULTI)
                    .width(400.0)
                    .build(arena, t),
                QuestionnaireItem::new(kids)
                    .anim_id(ANIM_Q_MULTI, q.q_multi.step, q.q_multi.direction)
                    .build(arena, t),
                QuestionnaireActions::new(
                    [
                        QuestionnairePrevious::new(crate::Msg::Demo(crate::DemoMsg::Q(
                            crate::QMsg::MultiPrev,
                        )))
                        .disabled(q.q_multi.is_first_enabled())
                        .build(arena, t),
                    ],
                    [if q.q_multi.is_last_enabled() {
                        QuestionnaireSubmit::new(crate::Msg::Demo(crate::DemoMsg::Q(
                            crate::QMsg::MultiNext,
                        )))
                        .build(arena, t)
                    } else {
                        QuestionnaireNext::new(crate::Msg::Demo(crate::DemoMsg::Q(
                            crate::QMsg::MultiNext,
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
                .anchor(ANCHOR_Q_MULTIPLE)
                .col()
                .w_full()
                .child(self.example_frame(
                    arena,
                    "Multiple Selection",
                    "Set .multiple(true) on QuestionnaireChoice to render checkbox indicators and store multi-value sets.",
                    multi_body,
                ))
                .build(arena),
        );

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
                QuestionnaireTitle::new(if step == 0 {
                    "What is your primary tech stack?"
                } else {
                    "What feature would help your team most?"
                })
                .build(arena, t),
                QuestionnaireDescription::new("Click the text box below and type directly.")
                    .build(arena, t),
                QuestionnaireInput::new(
                    q.q_free.freeform_answers[step].as_str(),
                    crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::FreeFocus)),
                )
                .placeholder(if step == 0 {
                    "e.g. Rust, wgpu, WebAssembly..."
                } else {
                    "Share your top request..."
                })
                .focused(q.focused_slot == Some(focus_slot))
                .invalid(q.q_free.error.is_some())
                .build(arena, t),
            ];
            if let Some(err) = &q.q_free.error {
                kids.push(QuestionnaireError::new(err.as_str()).build(arena, t));
            }
            Questionnaire::new([
                QuestionnaireProgress::new(step, 2)
                    .anim_id(ANIM_Q_FREE)
                    .width(400.0)
                    .build(arena, t),
                QuestionnaireItem::new(kids)
                    .anim_id(ANIM_Q_FREE, step, q.q_free.direction)
                    .build(arena, t),
                QuestionnaireActions::new(
                    [
                        QuestionnairePrevious::new(crate::Msg::Demo(crate::DemoMsg::Q(
                            crate::QMsg::FreePrev,
                        )))
                        .disabled(q.q_free.is_first_enabled())
                        .build(arena, t),
                    ],
                    [if q.q_free.is_last_enabled() {
                        QuestionnaireSubmit::new(crate::Msg::Demo(crate::DemoMsg::Q(
                            crate::QMsg::FreeNext,
                        )))
                        .build(arena, t)
                    } else {
                        QuestionnaireNext::new(crate::Msg::Demo(crate::DemoMsg::Q(
                            crate::QMsg::FreeNext,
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
                .anchor(ANCHOR_Q_FREEFORM)
                .col()
                .w_full()
                .child(self.example_frame(
                    arena,
                    "Freeform Answer",
                    "Use QuestionnaireInput for open-ended text responses with live focus ring and validation.",
                    free_body,
                ))
                .build(arena),
        );

        sections.extend(self.examples_questionnaire_mid(arena));
        sections.extend(self.examples_questionnaire_extra(arena));
        sections
    }
}
