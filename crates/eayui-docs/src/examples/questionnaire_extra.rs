//! Additional shadcn Base-Nova showcase examples for `/docs/components/questionnaire`:
//! Resume, Conditional Items, Navigation State, Custom Progress, Animated Items,
//! Card, Dialog, and Accessibility.

use super::questionnaire::submitted_banner;
use crate::DocsApp;
use crate::anchors::*;
use crate::previews::*;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, Card, ControlSize, IconKind, Kbd, Questionnaire,
    QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoices, QuestionnaireDescription,
    QuestionnaireItem, QuestionnaireNext, QuestionnairePrevious, QuestionnaireProgress,
    QuestionnaireSubmit, QuestionnaireTitle,
};
use eayui_core::{NodeId, UiArena, div, text, text_medium};

const ANIM_Q_RESUME: u64 = 0x5100_0008;
const ANIM_Q_COND: u64 = 0x5100_0009;
const ANIM_Q_NAVST: u64 = 0x5100_000A;
const ANIM_Q_ANIM: u64 = 0x5100_000B;
const ANIM_Q_CARD: u64 = 0x5100_000C;

impl DocsApp {
    pub(super) fn examples_questionnaire_extra(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let q = &self.preview.qpn;
        let mut sections = Vec::with_capacity(8);

        // 8. Resume & Reset
        let resume_hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                Badge::new("Resumed at Step 2 (Step 1 prefilled)")
                    .tone(BadgeTone::Accent)
                    .build(arena, t),
                Button::new("Reset to Saved")
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click(ACT_Q_RESUME_RESET)
                    .build(arena, t),
            ])
            .build(arena);
        let resume_body = if q.q_resume.submitted {
            submitted_banner(
                arena,
                t,
                "Resumed session completed cleanly.",
                ACT_Q_RESUME_RESET,
                "Reset to Saved Defaults",
            )
        } else {
            let opts = ["Dark monochrome", "Light clean", "High-contrast cobalt"];
            let choices: Vec<NodeId> = opts
                .iter()
                .enumerate()
                .map(|(i, lbl)| {
                    QuestionnaireChoice::new(
                        *lbl,
                        q.q_resume.single_answers[q.q_resume.step] == Some(i),
                        ACT_Q_RESUME_CHOICE_BASE + i as u64,
                    )
                    .build(arena, t)
                })
                .collect();
            Questionnaire::new([
                resume_hdr,
                QuestionnaireProgress::new(q.q_resume.step, 3)
                    .anim_id(ANIM_Q_RESUME)
                    .width(400.0)
                    .build(arena, t),
                QuestionnaireItem::new([
                    QuestionnaireTitle::new(format!("Saved Draft — Step {}", q.q_resume.step + 1))
                        .build(arena, t),
                    QuestionnaireChoices::new(choices).build(arena),
                ])
                .anim_id(ANIM_Q_RESUME, q.q_resume.step, q.q_resume.direction)
                .build(arena, t),
                QuestionnaireActions::new(
                    [QuestionnairePrevious::new(ACT_Q_RESUME_PREV)
                        .disabled(q.q_resume.is_first_enabled())
                        .build(arena, t)],
                    [if q.q_resume.is_last_enabled() {
                        QuestionnaireSubmit::new(ACT_Q_RESUME_NEXT).build(arena, t)
                    } else {
                        QuestionnaireNext::new(ACT_Q_RESUME_NEXT).build(arena, t)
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
                .anchor(ANCHOR_Q_RESUME)
                .col()
                .w_full()
                .child(self.example_frame(
                    arena,
                    "Resume",
                    "Seed initial step and prefilled answers to resume an in-progress questionnaire, and reset back to saved defaults anytime.",
                    resume_body,
                ))
                .build(arena),
        );

        // 9. Conditional Items (disabled step automatically skipped)
        let (cond_pos, cond_total) = q.q_cond.enabled_progress();
        let cond_body = if q.q_cond.submitted {
            let team_step = if q.q_cond.disabled_steps.contains(&1) {
                "Step 2 (Team Size) was skipped because Solo was selected."
            } else {
                "Included conditional Step 2 (Team Size)!"
            };
            submitted_banner(arena, t, team_step, ACT_Q_COND_RESET, "Reset")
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
                    QuestionnaireChoice::new(
                        *lbl,
                        q.q_cond.single_answers[q.q_cond.step] == Some(i),
                        ACT_Q_COND_CHOICE_BASE + i as u64,
                    )
                    .build(arena, t)
                })
                .collect();
            Questionnaire::new([
                QuestionnaireProgress::new(cond_pos, cond_total)
                    .anim_id(ANIM_Q_COND)
                    .width(400.0)
                    .build(arena, t),
                QuestionnaireItem::new([
                    QuestionnaireTitle::new(title).build(arena, t),
                    QuestionnaireDescription::new(desc).build(arena, t),
                    QuestionnaireChoices::new(choices).build(arena),
                ])
                .anim_id(ANIM_Q_COND, q.q_cond.step, q.q_cond.direction)
                .build(arena, t),
                QuestionnaireActions::new(
                    [QuestionnairePrevious::new(ACT_Q_COND_PREV)
                        .disabled(q.q_cond.is_first_enabled())
                        .build(arena, t)],
                    [if q.q_cond.is_last_enabled() {
                        QuestionnaireSubmit::new(ACT_Q_COND_NEXT).build(arena, t)
                    } else {
                        QuestionnaireNext::new(ACT_Q_COND_NEXT).build(arena, t)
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
                .anchor(ANCHOR_Q_CONDITIONAL)
                .col()
                .w_full()
                .child(self.example_frame(
                    arena,
                    "Conditional Items",
                    "Mark steps in QuestionnaireState::disabled_steps to dynamically skip irrelevant branches and adapt the progress count.",
                    cond_body,
                ))
                .build(arena),
        );

        // 10. Navigation State
        let nav_pills = div()
            .row()
            .wrap()
            .gap(6.0)
            .children([
                Badge::new(format!("step: {}", q.q_navst.step + 1))
                    .tone(BadgeTone::Accent)
                    .build(arena, t),
                Badge::new(format!("is_first: {}", q.q_navst.is_first_enabled()))
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
                Badge::new(format!("is_last: {}", q.q_navst.is_last_enabled()))
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
                Badge::new(format!(
                    "dir: {}",
                    if q.q_navst.direction >= 0 {
                        "forward"
                    } else {
                        "backward"
                    }
                ))
                .tone(BadgeTone::Neutral)
                .build(arena, t),
            ])
            .build(arena);
        let navst_choices: Vec<NodeId> = ["Starter", "Pro", "Enterprise"]
            .iter()
            .enumerate()
            .map(|(i, lbl)| {
                QuestionnaireChoice::new(
                    *lbl,
                    q.q_navst.single_answers[q.q_navst.step] == Some(i),
                    ACT_Q_NAVST_CHOICE_BASE + i as u64,
                )
                .build(arena, t)
            })
            .collect();
        let navst_q = Questionnaire::new([
            nav_pills,
            QuestionnaireItem::new([
                QuestionnaireTitle::new(format!("Navigation Step {}", q.q_navst.step + 1))
                    .build(arena, t),
                QuestionnaireChoices::new(navst_choices).build(arena),
            ])
            .anim_id(ANIM_Q_NAVST, q.q_navst.step, q.q_navst.direction)
            .build(arena, t),
            QuestionnaireActions::new(
                [QuestionnairePrevious::new(ACT_Q_NAVST_PREV)
                    .disabled(q.q_navst.is_first_enabled())
                    .build(arena, t)],
                [if q.q_navst.is_last_enabled() {
                    QuestionnaireSubmit::new(ACT_Q_NAVST_RESET)
                        .label("Finish & Restart")
                        .build(arena, t)
                } else {
                    QuestionnaireNext::new(ACT_Q_NAVST_NEXT).build(arena, t)
                }],
            )
            .build(arena, t),
        ])
        .bordered(true)
        .width(440.0)
        .build(arena, t);
        sections.push(
            div()
                .anchor(ANCHOR_Q_NAV_STATE)
                .col()
                .w_full()
                .child(self.example_frame(
                    arena,
                    "Navigation State",
                    "Inspect is_first_enabled(), is_last_enabled(), step, and direction live to drive custom controls or status badges.",
                    navst_q,
                ))
                .build(arena),
        );

        // 11. Custom Progress (segmented step pills instead of linear track)
        let segs: Vec<NodeId> = (0..3)
            .map(|i| {
                let done = i <= q.q_prog.step;
                div()
                    .grow(1.0)
                    .h(8.0)
                    .bg(if done { c.accent } else { c.elevated })
                    .rounded(t.radius.full)
                    .build(arena)
            })
            .collect();
        let custom_prog = div()
            .col()
            .w_full()
            .gap(6.0)
            .children([
                div()
                    .row()
                    .w_full()
                    .justify_between()
                    .children([
                        text_medium(
                            arena,
                            format!("Question {} / 3", q.q_prog.step + 1),
                            c.text,
                            t.type_scale.caption,
                        ),
                        text(
                            arena,
                            format!("{}% complete", ((q.q_prog.step + 1) * 100) / 3),
                            c.text_muted,
                            t.type_scale.caption,
                        ),
                    ])
                    .build(arena),
                div().row().w_full().gap(6.0).children(segs).build(arena),
            ])
            .build(arena);
        let prog_choices: Vec<NodeId> = ["Compact", "Balanced", "Spacious"]
            .iter()
            .enumerate()
            .map(|(i, lbl)| {
                QuestionnaireChoice::new(
                    *lbl,
                    q.q_prog.single_answers[q.q_prog.step] == Some(i),
                    ACT_Q_PROG_CHOICE_BASE + i as u64,
                )
                .build(arena, t)
            })
            .collect();
        let prog_q = Questionnaire::new([
            custom_prog,
            QuestionnaireItem::new([
                QuestionnaireTitle::new(format!("Density Preference (Step {})", q.q_prog.step + 1))
                    .build(arena, t),
                QuestionnaireChoices::new(prog_choices).build(arena),
            ])
            .build(arena, t),
            QuestionnaireActions::new(
                [QuestionnairePrevious::new(ACT_Q_PROG_PREV)
                    .disabled(q.q_prog.is_first_enabled())
                    .build(arena, t)],
                [if q.q_prog.is_last_enabled() {
                    QuestionnaireSubmit::new(ACT_Q_PROG_RESET)
                        .label("Restart")
                        .build(arena, t)
                } else {
                    QuestionnaireNext::new(ACT_Q_PROG_NEXT).build(arena, t)
                }],
            )
            .build(arena, t),
        ])
        .bordered(true)
        .width(440.0)
        .build(arena, t);
        sections.push(
            div()
                .anchor(ANCHOR_Q_CUSTOM_PROGRESS)
                .col()
                .w_full()
                .child(self.example_frame(
                    arena,
                    "Custom Progress",
                    "Swap QuestionnaireProgress with any custom segmented pill bar or step readout powered by QuestionnaireState.",
                    prog_q,
                ))
                .build(arena),
        );

        // 12. Animated Items (120 FPS GPU directional spring slide)
        let anim_choices: Vec<NodeId> = ["Spring physics", "Cubic ease-out", "Instant snap"]
            .iter()
            .enumerate()
            .map(|(i, lbl)| {
                QuestionnaireChoice::new(
                    *lbl,
                    q.q_anim.single_answers[q.q_anim.step] == Some(i),
                    ACT_Q_ANIM_CHOICE_BASE + i as u64,
                )
                .build(arena, t)
            })
            .collect();
        let anim_q = Questionnaire::new([
            QuestionnaireProgress::new(q.q_anim.step, 3)
                .anim_id(ANIM_Q_ANIM)
                .width(400.0)
                .build(arena, t),
            QuestionnaireItem::new([
                QuestionnaireTitle::new(format!("GPU Spring Slide — Step {}", q.q_anim.step + 1))
                    .build(arena, t),
                QuestionnaireDescription::new(
                    "Click Next / Previous to watch QuestionnaireItem glide smoothly at 120 FPS.",
                )
                .build(arena, t),
                QuestionnaireChoices::new(anim_choices).build(arena),
            ])
            .anim_id(ANIM_Q_ANIM, q.q_anim.step, q.q_anim.direction)
            .build(arena, t),
            QuestionnaireActions::new(
                [QuestionnairePrevious::new(ACT_Q_ANIM_PREV)
                    .disabled(q.q_anim.is_first_enabled())
                    .build(arena, t)],
                [if q.q_anim.is_last_enabled() {
                    QuestionnaireSubmit::new(ACT_Q_ANIM_RESET)
                        .label("Replay")
                        .build(arena, t)
                } else {
                    QuestionnaireNext::new(ACT_Q_ANIM_NEXT).build(arena, t)
                }],
            )
            .build(arena, t),
        ])
        .bordered(true)
        .width(440.0)
        .build(arena, t);
        sections.push(
            div()
                .anchor(ANCHOR_Q_ANIMATED)
                .col()
                .w_full()
                .child(self.example_frame(
                    arena,
                    "Animated Items",
                    "Attach .anim_id(key, step, direction) to QuestionnaireItem and QuestionnaireProgress for smooth 120 FPS spring transitions.",
                    anim_q,
                ))
                .build(arena),
        );

        // 13. Card Composition
        let card_choices: Vec<NodeId> =
            ["Design Systems", "Developer Tools", "Realtime Dashboards"]
                .iter()
                .enumerate()
                .map(|(i, lbl)| {
                    QuestionnaireChoice::new(
                        *lbl,
                        q.q_card.single_answers[q.q_card.step] == Some(i),
                        ACT_Q_CARD_CHOICE_BASE + i as u64,
                    )
                    .build(arena, t)
                })
                .collect();
        let card_q_body = Questionnaire::new([
            QuestionnaireProgress::new(q.q_card.step, 3)
                .show_label(false)
                .anim_id(ANIM_Q_CARD)
                .width(380.0)
                .build(arena, t),
            QuestionnaireItem::new([
                QuestionnaireTitle::new("Primary focus area").build(arena, t),
                QuestionnaireChoices::new(card_choices).build(arena),
            ])
            .anim_id(ANIM_Q_CARD, q.q_card.step, q.q_card.direction)
            .build(arena, t),
        ])
        .build(arena, t);
        let card_footer = QuestionnaireActions::new(
            [QuestionnairePrevious::new(ACT_Q_CARD_PREV)
                .disabled(q.q_card.is_first_enabled())
                .build(arena, t)],
            [if q.q_card.is_last_enabled() {
                QuestionnaireSubmit::new(ACT_Q_CARD_RESET)
                    .label("Done")
                    .build(arena, t)
            } else {
                QuestionnaireNext::new(ACT_Q_CARD_NEXT).build(arena, t)
            }],
        )
        .build(arena, t);
        let card_comp = div()
            .col()
            .w(440.0)
            .child(
                Card::new("Workspace Onboarding")
                    .description(format!("Step {} of 3", q.q_card.step + 1))
                    .child(card_q_body)
                    .footer(card_footer)
                    .build(arena, t),
            )
            .build(arena);
        sections.push(
            div()
                .anchor(ANCHOR_Q_CARD)
                .col()
                .w_full()
                .child(self.example_frame(
                    arena,
                    "Card",
                    "Place Questionnaire directly inside Card with description and footer actions for a polished wizard card.",
                    card_comp,
                ))
                .build(arena),
        );

        // 14. Dialog Composition
        let dlg_stage = div()
            .col()
            .items_center()
            .gap(10.0)
            .children([
                Button::new("Start Survey in Dialog")
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Sm)
                    .leading_icon(IconKind::Sparkles)
                    .on_click(ACT_Q_DLG_OPEN)
                    .build(arena, t),
                text(
                    arena,
                    "Opens a smooth spring-animated ModalDialog containing a 3-step Questionnaire.",
                    c.text_muted,
                    t.type_scale.caption,
                ),
            ])
            .build(arena);
        sections.push(
            div()
                .anchor(ANCHOR_Q_DIALOG)
                .col()
                .w_full()
                .child(self.example_frame(
                    arena,
                    "Dialog",
                    "Embed Questionnaire inside ModalDialog for focused onboarding surveys and feedback flows.",
                    dlg_stage,
                ))
                .build(arena),
        );

        // 15. Accessibility
        let a11y_box = div()
            .col()
            .w_full()
            .gap(8.0)
            .p(14.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children([
                div()
                    .row()
                    .wrap()
                    .items_center()
                    .gap(8.0)
                    .children([
                        Kbd::new("1-4").build(arena, t),
                        Kbd::new("A-D").build(arena, t),
                        Kbd::new("Esc").build(arena, t),
                        text(
                            arena,
                            "Single-key choice selection, Escape overlay dismissal, clear focus rings, and validation jump-back.",
                            c.text_secondary,
                            t.type_scale.small,
                        ),
                    ])
                    .build(arena),
            ])
            .build(arena);
        sections.push(
            div()
                .anchor(ANCHOR_Q_ACCESSIBILITY)
                .col()
                .w_full()
                .child(self.example_frame(
                    arena,
                    "Accessibility",
                    "Radio/checkbox visual semantics, keyboard shortcut keycaps, high-contrast focus borders, and error messaging.",
                    a11y_box,
                ))
                .build(arena),
        );

        sections
    }
}
