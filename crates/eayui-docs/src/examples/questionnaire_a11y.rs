use crate::DocsApp;
use crate::anchors::{ANCHOR_Q_ACCESSIBILITY, ANCHOR_Q_CARD};
use eayui_components::{
    Card, Kbd, Questionnaire, QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoices,
    QuestionnaireItem, QuestionnaireNext, QuestionnairePrevious, QuestionnaireProgress,
    QuestionnaireSubmit, QuestionnaireTitle, ui,
};
use eayui_core::{NodeId, UiArena};

const ANIM_Q_CARD: u64 = 0x5100_000C;

impl DocsApp {
    pub(super) fn questionnaire_accessibility_section(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let a11y_box = ui!(arena, t =>
            Column(
                w_full,
                gap: 8.0,
                p: 14.0,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.md,
                children: [
                    Row(
                        wrap,
                        items_center,
                        gap: 8.0,
                        children: [
                            Kbd("1-4"),
                            Kbd("A-D"),
                            Kbd("Esc"),
                            Text(
                                "Single-key choice selection, Escape overlay dismissal, clear focus rings, and validation jump-back.",
                                color: c.text_secondary,
                                size: t.type_scale.small,
                            ),
                        ],
                    ),
                ],
            )
        );
        ui!(arena, t =>
            Column(
                anchor: ANCHOR_Q_ACCESSIBILITY,
                w_full,
                child: self.example_frame(
                arena,
                "Accessibility",
                "Radio/checkbox visual semantics, keyboard shortcut keycaps, high-contrast focus borders, and error messaging.",
                a11y_box,
                ),
            )
        )
    }

    pub(super) fn questionnaire_card_section(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let q = &self.preview.qpn;
        let card_choices: Vec<NodeId> =
            ["Design Systems", "Developer Tools", "Realtime Dashboards"]
                .iter()
                .enumerate()
                .map(|(i, lbl)| {
                    ui!(arena, t =>
                        QuestionnaireChoice(
                            *lbl,
                            q.q_card.single_answers[q.q_card.step] == Some(i),
                            crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::CardChoice(i))),
                        )
                    )
                })
                .collect();
        let card_comp = ui!(arena, t =>
            Column(
                w: 440.0,
                child: Card(
                    "Workspace Onboarding",
                    description: format!("Step {} of 3", q.q_card.step + 1),
                    child: Questionnaire(
                        [
                            QuestionnaireProgress(
                                q.q_card.step,
                                3,
                                show_label: false,
                                anim_id: ANIM_Q_CARD,
                                width: 380.0,
                            ),
                            QuestionnaireItem(
                                [
                                    QuestionnaireTitle("Primary focus area"),
                                    QuestionnaireChoices(card_choices),
                                ],
                                anim_id: (ANIM_Q_CARD, q.q_card.step, q.q_card.direction),
                            ),
                        ],
                    ),
                    footer: QuestionnaireActions(
                        [
                            QuestionnairePrevious(
                                crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::CardPrev)),
                                disabled: q.q_card.is_first_enabled(),
                            ),
                        ],
                        [if q.q_card.is_last_enabled() {
                            ui!(arena, t =>
                                QuestionnaireSubmit(
                                    crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::CardReset)),
                                    label: "Done",
                                )
                            )
                        } else {
                            ui!(arena, t =>
                                QuestionnaireNext(
                                    crate::Msg::Demo(crate::DemoMsg::Q(crate::QMsg::CardNext)),
                                )
                            )
                        }],
                    ),
                ),
            )
        );
        ui!(arena, t =>
            Column(
                anchor: ANCHOR_Q_CARD,
                w_full,
                child: self.example_frame(
                    arena,
                    "Card",
                    "Place Questionnaire directly inside Card with description and footer actions for a polished wizard card.",
                    card_comp,
                ),
            )
        )
    }
}
