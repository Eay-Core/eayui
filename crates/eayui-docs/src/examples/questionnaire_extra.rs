//! Additional shadcn Base-Nova showcase examples for `/docs/components/questionnaire`:
//! Resume, Conditional Items, Navigation State, Custom Progress, Animated Items,
//! Card, Dialog, and Accessibility.

use super::questionnaire::submitted_banner;
use crate::DocsApp;
use crate::anchors::*;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, IconKind, Questionnaire,
    QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoices, QuestionnaireDescription,
    QuestionnaireItem, QuestionnaireNext, QuestionnairePrevious, QuestionnaireProgress,
    QuestionnaireSubmit, QuestionnaireTitle, ui,
};
use eayui_core::{NodeId, UiArena};

const ANIM_Q_RESUME: u64 = 0x5100_0008;
const ANIM_Q_COND: u64 = 0x5100_0009;
const ANIM_Q_NAVST: u64 = 0x5100_000A;
const ANIM_Q_ANIM: u64 = 0x5100_000B;

impl DocsApp {
    pub(super) fn examples_questionnaire_extra(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let q = &self.preview.qpn;
        let mut sections = Vec::with_capacity(8);

        // 8. Resume & Reset
        let resume_hdr = ui!(arena, t =>
            Row(
                w_full,
                items_center,
                justify_between,
                children: [
                    Badge("Resumed at Step 2 (Step 1 prefilled)", tone: BadgeTone::Accent),
                    Button(
                        "Reset to Saved",
                        variant: ButtonVariant::Ghost,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::ResumeReset)),
                    ),
                ],
            )
        );
        let resume_body = if q.q_resume.submitted {
            submitted_banner(
                arena,
                t,
                "Resumed session completed cleanly.",
                crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::ResumeReset)),
                "Reset to Saved Defaults",
            )
        } else {
            let opts = ["Dark monochrome", "Light clean", "High-contrast cobalt"];
            let choices: Vec<NodeId> = opts
                .iter()
                .enumerate()
                .map(|(i, lbl)| {
                    ui!(arena, t =>
                        QuestionnaireChoice(
                            *lbl,
                            q.q_resume.single_answers[q.q_resume.step] == Some(i),
                            crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::ResumeChoice(i))),
                        )
                    )
                })
                .collect();
            ui!(arena, t =>
                Questionnaire(
                    [
                        resume_hdr,
                        QuestionnaireProgress(
                            q.q_resume.step,
                            3,
                            anim_id: ANIM_Q_RESUME,
                            width: 400.0,
                        ),
                        QuestionnaireItem(
                            [
                                QuestionnaireTitle(
                                    format!("Saved Draft — Step {}", q.q_resume.step + 1),
                                ),
                                QuestionnaireChoices(choices),
                            ],
                            anim_id: (ANIM_Q_RESUME, q.q_resume.step, q.q_resume.direction),
                        ),
                        QuestionnaireActions(
                            [
                                QuestionnairePrevious(
                                    crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::ResumePrev)),
                                    disabled: q.q_resume.is_first_enabled(),
                                ),
                            ],
                            [if q.q_resume.is_last_enabled() {
                                ui!(arena, t =>
                                    QuestionnaireSubmit(
                                        crate::Msg::Demo(crate::DemoMsg::Q(
                                            crate::QMsg::ResumeNext,
                                        )),
                                    )
                                )
                            } else {
                                ui!(arena, t =>
                                    QuestionnaireNext(
                                        crate::Msg::Demo(crate::DemoMsg::Q(
                                            crate::QMsg::ResumeNext,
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
                anchor: ANCHOR_Q_RESUME,
                w_full,
                child: self.example_frame(
                    arena,
                    "Resume",
                    "Seed initial step and prefilled answers to resume an in-progress questionnaire, and reset back to saved defaults anytime.",
                    resume_body,
                ),
            )
        ));

        // 9. Conditional Items (disabled step automatically skipped)
        let (cond_pos, cond_total) = q.q_cond.enabled_progress();
        let cond_body = if q.q_cond.submitted {
            let team_step = if q.q_cond.disabled_steps.contains(&1) {
                "Step 2 (Team Size) was skipped because Solo was selected."
            } else {
                "Included conditional Step 2 (Team Size)!"
            };
            submitted_banner(
                arena,
                t,
                team_step,
                crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::CondReset)),
                "Reset",
            )
        } else {
            let (title, desc, opts): (&str, &str, &[&str]) = match q.q_cond.step {
                0 => (
                    "Account type",
                    "Pick \"Team / Organization\" to unlock the conditional Step 2 (Team Size).",
                    &[
                        "Solo developer (skips Step 2)",
                        "Team / Organization (unlocks Step 2)",
                    ],
                ),
                1 => (
                    "Team size (Conditional Step)",
                    "Only shown when Team / Organization is selected on Step 1.",
                    &["2-10 people", "11-50 people", "50+ enterprise"],
                ),
                _ => (
                    "Final confirmation",
                    "Notice how progress adapts dynamically to enabled steps.",
                    &["Confirm setup", "Review later"],
                ),
            };
            let choices: Vec<NodeId> = opts
                .iter()
                .enumerate()
                .map(|(i, lbl)| {
                    ui!(arena, t =>
                        QuestionnaireChoice(
                            *lbl,
                            q.q_cond.single_answers[q.q_cond.step] == Some(i),
                            crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::CondChoice(i))),
                        )
                    )
                })
                .collect();
            ui!(arena, t =>
                Questionnaire(
                    [
                        QuestionnaireProgress(
                            cond_pos,
                            cond_total,
                            anim_id: ANIM_Q_COND,
                            width: 400.0,
                        ),
                        QuestionnaireItem(
                            [
                                QuestionnaireTitle(title),
                                QuestionnaireDescription(desc),
                                QuestionnaireChoices(choices),
                            ],
                            anim_id: (ANIM_Q_COND, q.q_cond.step, q.q_cond.direction),
                        ),
                        QuestionnaireActions(
                            [
                                QuestionnairePrevious(
                                    crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::CondPrev)),
                                    disabled: q.q_cond.is_first_enabled(),
                                ),
                            ],
                            [if q.q_cond.is_last_enabled() {
                                ui!(arena, t =>
                                    QuestionnaireSubmit(
                                        crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::CondNext)),
                                    )
                                )
                            } else {
                                ui!(arena, t =>
                                    QuestionnaireNext(
                                        crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::CondNext)),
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
                anchor: ANCHOR_Q_CONDITIONAL,
                w_full,
                child: self.example_frame(
                    arena,
                    "Conditional Items",
                    "Mark steps in QuestionnaireState::disabled_steps to dynamically skip irrelevant branches and adapt the progress count.",
                    cond_body,
                ),
            )
        ));

        // 10. Navigation State
        let nav_pills = ui!(arena, t =>
            Row(
                wrap,
                gap: 6.0,
                children: [
                    Badge(format!("step: {}", q.q_navst.step + 1), tone: BadgeTone::Accent),
                    Badge(
                        format!("is_first: {}", q.q_navst.is_first_enabled()),
                        tone: BadgeTone::Neutral,
                    ),
                    Badge(
                        format!("is_last: {}", q.q_navst.is_last_enabled()),
                        tone: BadgeTone::Neutral,
                    ),
                    Badge(
                        format!(
                            "dir: {}",
                            if q.q_navst.direction >= 0 {
                                "forward"
                            } else {
                                "backward"
                            }
                        ),
                        tone: BadgeTone::Neutral,
                    ),
                ],
            )
        );
        let navst_choices: Vec<NodeId> = ["Starter", "Pro", "Enterprise"]
            .iter()
            .enumerate()
            .map(|(i, lbl)| {
                ui!(arena, t =>
                    QuestionnaireChoice(
                        *lbl,
                        q.q_navst.single_answers[q.q_navst.step] == Some(i),
                        crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::NavstChoice(i))),
                    )
                )
            })
            .collect();
        let navst_q = ui!(arena, t =>
            Questionnaire(
                [
                    nav_pills,
                    QuestionnaireItem(
                        [
                            QuestionnaireTitle(format!("Navigation Step {}", q.q_navst.step + 1)),
                            QuestionnaireChoices(navst_choices),
                        ],
                        anim_id: (ANIM_Q_NAVST, q.q_navst.step, q.q_navst.direction),
                    ),
                    QuestionnaireActions(
                        [
                            QuestionnairePrevious(
                                crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::NavstPrev)),
                                disabled: q.q_navst.is_first_enabled(),
                            ),
                        ],
                        [if q.q_navst.is_last_enabled() {
                            ui!(arena, t =>
                                QuestionnaireSubmit(
                                    crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::NavstReset)),
                                    label: "Finish & Restart",
                                )
                            )
                        } else {
                            ui!(arena, t =>
                                QuestionnaireNext(
                                    crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::NavstNext)),
                                )
                            )
                        }],
                    ),
                ],
                bordered: true,
                width: 440.0,
            )
        );
        sections.push(ui!(arena, t =>
            Column(
                anchor: ANCHOR_Q_NAV_STATE,
                w_full,
                child: self.example_frame(
                    arena,
                    "Navigation State",
                    "Inspect is_first_enabled(), is_last_enabled(), step, and direction live to drive custom controls or status badges.",
                    navst_q,
                ),
            )
        ));
        let custom_prog = ui!(arena, t =>
            Column(
                w_full,
                gap: 6.0,
                children: [
                    Row(
                        w_full,
                        justify_between,
                        children: [
                            Text(
                                format!("Question {} / 3", q.q_prog.step + 1),
                                color: c.text,
                                size: t.type_scale.caption,
                                weight: Medium,
                            ),
                            Text(
                                format!("{}% complete", ((q.q_prog.step + 1) * 100) / 3),
                                color: c.text_muted,
                                size: t.type_scale.caption,
                            ),
                        ],
                    ),
                    Row(
                        w_full,
                        gap: 6.0,
                        children: [
                            // 11. Custom Progress (segmented step pills instead of linear track)
                            for i in 0..3 {
                                let done = i <= q.q_prog.step;
                                Container(
                                    grow: 1.0,
                                    h: 8.0,
                                    bg: if done { c.accent } else { c.elevated },
                                    rounded: t.radius.full,
                                )
                            }
                        ],
                    ),
                ],
            )
        );
        let prog_choices: Vec<NodeId> = ["Compact", "Balanced", "Spacious"]
            .iter()
            .enumerate()
            .map(|(i, lbl)| {
                ui!(arena, t =>
                    QuestionnaireChoice(
                        *lbl,
                        q.q_prog.single_answers[q.q_prog.step] == Some(i),
                        crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::ProgChoice(i))),
                    )
                )
            })
            .collect();
        let prog_q = ui!(arena, t =>
            Questionnaire(
                [
                    custom_prog,
                    QuestionnaireItem(
                        [
                            QuestionnaireTitle(
                                format!("Density Preference (Step {})", q.q_prog.step + 1),
                            ),
                            QuestionnaireChoices(prog_choices),
                        ],
                    ),
                    QuestionnaireActions(
                        [
                            QuestionnairePrevious(
                                crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::ProgPrev)),
                                disabled: q.q_prog.is_first_enabled(),
                            ),
                        ],
                        [if q.q_prog.is_last_enabled() {
                            ui!(arena, t =>
                                QuestionnaireSubmit(
                                    crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::ProgReset)),
                                    label: "Restart",
                                )
                            )
                        } else {
                            ui!(arena, t =>
                                QuestionnaireNext(
                                    crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::ProgNext)),
                                )
                            )
                        }],
                    ),
                ],
                bordered: true,
                width: 440.0,
            )
        );
        sections.push(ui!(arena, t =>
            Column(
                anchor: ANCHOR_Q_CUSTOM_PROGRESS,
                w_full,
                child: self.example_frame(
                arena,
                "Custom Progress",
                "Swap QuestionnaireProgress with any custom segmented pill bar or step readout powered by QuestionnaireState.",
                prog_q,
                ),
            )
        ));

        // 12. Animated Items (120 FPS GPU directional spring slide)
        let anim_choices: Vec<NodeId> = ["Spring physics", "Cubic ease-out", "Instant snap"]
            .iter()
            .enumerate()
            .map(|(i, lbl)| {
                ui!(arena, t =>
                    QuestionnaireChoice(
                        *lbl,
                        q.q_anim.single_answers[q.q_anim.step] == Some(i),
                        crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::AnimChoice(i))),
                    )
                )
            })
            .collect();
        let anim_q = ui!(arena, t =>
            Questionnaire(
                [
                    QuestionnaireProgress(q.q_anim.step, 3, anim_id: ANIM_Q_ANIM, width: 400.0),
                    QuestionnaireItem(
                        [
                            QuestionnaireTitle(
                                format!("GPU Spring Slide — Step {}", q.q_anim.step + 1),
                            ),
                            QuestionnaireDescription(
                                "Click Next / Previous to watch QuestionnaireItem glide smoothly at 120 FPS.",
                            ),
                            QuestionnaireChoices(anim_choices),
                        ],
                        anim_id: (ANIM_Q_ANIM, q.q_anim.step, q.q_anim.direction),
                    ),
                    QuestionnaireActions(
                        [
                            QuestionnairePrevious(
                                crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::AnimPrev)),
                                disabled: q.q_anim.is_first_enabled(),
                            ),
                        ],
                        [if q.q_anim.is_last_enabled() {
                            ui!(arena, t =>
                                QuestionnaireSubmit(
                                    crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::AnimReset)),
                                    label: "Replay",
                                )
                            )
                        } else {
                            ui!(arena, t =>
                                QuestionnaireNext(
                                    crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::AnimNext)),
                                )
                            )
                        }],
                    ),
                ],
                bordered: true,
                width: 440.0,
            )
        );
        sections.push(ui!(arena, t =>
            Column(
                anchor: ANCHOR_Q_ANIMATED,
                w_full,
                child: self.example_frame(
                    arena,
                    "Animated Items",
                    "Attach .anim_id(key, step, direction) to QuestionnaireItem and QuestionnaireProgress for smooth 120 FPS spring transitions.",
                    anim_q,
                ),
            )
        ));

        sections.push(self.questionnaire_card_section(arena));

        // 14. Dialog Composition
        let dlg_stage = ui!(arena, t =>
            Column(
                items_center,
                gap: 10.0,
                children: [
                    Button(
                        "Start Survey in Dialog",
                        variant: ButtonVariant::Primary,
                        size: ControlSize::Sm,
                        leading_icon: IconKind::Sparkles,
                        on_click: crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::DlgOpen)),
                    ),
                    Text(
                        "Opens a smooth spring-animated ModalDialog containing a 3-step Questionnaire.",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                    ),
                ],
            )
        );
        sections.push(ui!(arena, t =>
            Column(
                anchor: ANCHOR_Q_DIALOG,
                w_full,
                child: self.example_frame(
                    arena,
                    "Dialog",
                    "Embed Questionnaire inside ModalDialog for focused onboarding surveys and feedback flows.",
                    dlg_stage,
                ),
            )
        ));

        sections.push(self.questionnaire_accessibility_section(arena));

        sections
    }
}
