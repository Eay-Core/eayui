use super::{Category, ComponentDoc, ComponentId};

pub(super) const DOCS: &[ComponentDoc] = &[ComponentDoc {
    id: ComponentId::Questionnaire,
    slug: "questionnaire",
    name: "Questionnaire",
    category: Category::FormControls,
    summary: "A multi-step questionnaire with single-choice, multiple-choice, freeform answers, skippable steps, keyboard shortcuts, validation, and smooth GPU step transitions.",
    supports_control_matrix: false,
    import_path: "use eayui_components::{Questionnaire, QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoices, QuestionnaireDescription, QuestionnaireError, QuestionnaireInput, QuestionnaireItem, QuestionnaireNext, QuestionnairePrevious, QuestionnaireProgress, QuestionnaireSkip, QuestionnaireState, QuestionnaireSubmit, QuestionnaireTitle};",
    code_example: "Questionnaire::new([\n    QuestionnaireProgress::new(state.step, 3).anim_id(1).build(arena, theme),\n    QuestionnaireItem::new([title, desc, choices])\n        .anim_id(1, state.step, state.direction)\n        .build(arena, theme),\n    QuestionnaireActions::new([prev], [skip, next]).build(arena, theme),\n])\n.bordered(true)\n.build(arena, theme)",
    props: &[
        (
            "QuestionnaireState",
            "step, answers, disabled_steps",
            "Multi-step state machine with validation, skip, resume, and reset",
        ),
        (
            "QuestionnaireChoice",
            "multiple, shortcut, disabled",
            "Radio or checkbox card with optional 1/2/3 or A/B/C Kbd badge",
        ),
        (
            "QuestionnaireInput",
            "value, focused, invalid",
            "Freeform answer text input with live focus caret and error ring",
        ),
        (
            "QuestionnaireItem / Progress",
            "anim_id",
            "Smooth 120 FPS GPU spring step slide & animated progress fill",
        ),
        (
            "QuestionnaireActions",
            "Previous, Skip, Next, Submit",
            "Semantic step navigation bar supporting Card & Dialog shells",
        ),
    ],
}];
