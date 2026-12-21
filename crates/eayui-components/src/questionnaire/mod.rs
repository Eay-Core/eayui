//! Multi-step [`Questionnaire`] component suite with single-choice, multiple-choice,
//! freeform text answers, optional skippable steps, conditional disabled items,
//! keyboard shortcut support, validation jump-back, and smooth 120 FPS GPU spring
//! step transitions.

pub mod controls;
pub mod parts;

pub use controls::{
    QuestionnaireActions, QuestionnaireError, QuestionnaireInput, QuestionnaireNext,
    QuestionnairePrevious, QuestionnaireSkip, QuestionnaireSubmit,
};
pub use parts::{
    QuestionnaireChoice, QuestionnaireChoices, QuestionnaireDescription, QuestionnaireProgress,
    QuestionnaireShortcutKind, QuestionnaireTitle,
};

use std::collections::BTreeSet;

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div};

use crate::BORDER_W;

/// Input model for a single [`QuestionnaireStep`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QuestionnaireStepKind {
    /// Single-choice radio selection.
    #[default]
    Single,
    /// Multi-choice checkbox selection.
    Multiple,
    /// Freeform text answer.
    Freeform,
}

/// Pure data descriptor for a selectable option inside a [`QuestionnaireStep`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionnaireChoiceSpec {
    /// Machine value stored when this choice is picked.
    pub value: String,
    /// Human-readable option title.
    pub title: String,
    /// Optional muted supporting description.
    pub description: Option<String>,
    /// Whether this choice is disabled.
    pub disabled: bool,
}

impl QuestionnaireChoiceSpec {
    /// Creates a new [`QuestionnaireChoiceSpec`].
    #[must_use]
    pub fn new(value: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            title: title.into(),
            description: None,
            disabled: false,
        }
    }

    /// Attaches a muted supporting description.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Marks this choice as disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Pure data descriptor for one step in a [`Questionnaire`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionnaireStep {
    /// Stable field name / key (e.g. `"experience"`).
    pub name: String,
    /// Question heading.
    pub title: String,
    /// Optional supporting description.
    pub description: Option<String>,
    /// Input model (`Single`, `Multiple`, or `Freeform`).
    pub kind: QuestionnaireStepKind,
    /// Whether the user may advance/skip without providing an answer.
    pub optional: bool,
    /// Choices list (used for `Single` and `Multiple` steps).
    pub choices: Vec<QuestionnaireChoiceSpec>,
}

impl QuestionnaireStep {
    /// Creates a required single-choice step.
    #[must_use]
    pub fn single(
        name: impl Into<String>,
        title: impl Into<String>,
        choices: impl IntoIterator<Item = QuestionnaireChoiceSpec>,
    ) -> Self {
        Self {
            name: name.into(),
            title: title.into(),
            description: None,
            kind: QuestionnaireStepKind::Single,
            optional: false,
            choices: choices.into_iter().collect(),
        }
    }

    /// Creates a multiple-choice step.
    #[must_use]
    pub fn multiple(
        name: impl Into<String>,
        title: impl Into<String>,
        choices: impl IntoIterator<Item = QuestionnaireChoiceSpec>,
    ) -> Self {
        Self {
            name: name.into(),
            title: title.into(),
            description: None,
            kind: QuestionnaireStepKind::Multiple,
            optional: false,
            choices: choices.into_iter().collect(),
        }
    }

    /// Creates a freeform text step.
    #[must_use]
    pub fn freeform(name: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            title: title.into(),
            description: None,
            kind: QuestionnaireStepKind::Freeform,
            optional: false,
            choices: Vec::new(),
        }
    }

    /// Attaches a supporting description.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Marks this step as optional (can be skipped).
    #[must_use]
    pub fn optional(mut self, optional: bool) -> Self {
        self.optional = optional;
        self
    }
}

/// Reusable multi-step state machine for [`Questionnaire`].
///
/// Tracks the active step, single/multi/freeform answers, skipped flags,
/// conditionally disabled steps, validation error message, submission state,
/// and directional step transitions (`+1` forward, `-1` backward).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionnaireState {
    /// Total number of steps.
    pub total_steps: usize,
    /// Current 0-based active step index.
    pub step: usize,
    /// Single-choice selected option index per step.
    pub single_answers: Vec<Option<usize>>,
    /// Multiple-choice selected option indices per step.
    pub multi_answers: Vec<BTreeSet<usize>>,
    /// Freeform text answer per step.
    pub freeform_answers: Vec<String>,
    /// Whether each step was explicitly skipped.
    pub skipped: Vec<bool>,
    /// Conditionally disabled step indices (automatically skipped during navigation).
    pub disabled_steps: BTreeSet<usize>,
    /// Current validation error banner message, if any.
    pub error: Option<String>,
    /// Whether the questionnaire has been submitted.
    pub submitted: bool,
    /// Last navigation direction (`1` forward, `-1` backward) for smooth GPU slide motion.
    pub direction: i8,
    /// Monotonic transition counter incremented on step changes.
    pub transition_seq: u32,
}

impl QuestionnaireState {
    /// Creates an empty state for `total_steps` steps (minimum 1).
    #[must_use]
    pub fn new(total_steps: usize) -> Self {
        let n = total_steps.max(1);
        Self {
            total_steps: n,
            step: 0,
            single_answers: vec![None; n],
            multi_answers: vec![BTreeSet::new(); n],
            freeform_answers: vec![String::new(); n],
            skipped: vec![false; n],
            disabled_steps: BTreeSet::new(),
            error: None,
            submitted: false,
            direction: 1,
            transition_seq: 0,
        }
    }

    /// Returns the next enabled step strictly after `from`, or `None` if at the end.
    #[must_use]
    pub fn next_enabled_step(&self, from: usize) -> Option<usize> {
        ((from + 1)..self.total_steps).find(|i| !self.disabled_steps.contains(i))
    }

    /// Returns the previous enabled step strictly before `from`, or `None` if at the start.
    #[must_use]
    pub fn prev_enabled_step(&self, from: usize) -> Option<usize> {
        (0..from).rev().find(|i| !self.disabled_steps.contains(i))
    }

    /// Returns `true` when there is no earlier enabled step.
    #[must_use]
    pub fn is_first_enabled(&self) -> bool {
        self.prev_enabled_step(self.step).is_none()
    }

    /// Returns `true` when there is no later enabled step.
    #[must_use]
    pub fn is_last_enabled(&self) -> bool {
        self.next_enabled_step(self.step).is_none()
    }

    /// Returns `(current_enabled_position_0_based, total_enabled_steps)` for progress bars.
    #[must_use]
    pub fn enabled_progress(&self) -> (usize, usize) {
        let enabled: Vec<usize> = (0..self.total_steps)
            .filter(|i| !self.disabled_steps.contains(i))
            .collect();
        let total = enabled.len().max(1);
        let pos = enabled.iter().position(|&i| i == self.step).unwrap_or(0);
        (pos, total)
    }

    /// Returns a normalized progress ratio in `[0.0, 1.0]`.
    #[must_use]
    pub fn progress_ratio(&self) -> f32 {
        let (pos, total) = self.enabled_progress();
        ((pos + 1) as f32 / total as f32).clamp(0.0, 1.0)
    }

    /// Selects a single-choice option `choice_idx` on `step_idx`, clearing error/skip flags.
    pub fn select_single(&mut self, step_idx: usize, choice_idx: usize) {
        if step_idx < self.total_steps {
            self.single_answers[step_idx] = Some(choice_idx);
            self.skipped[step_idx] = false;
            self.error = None;
        }
    }

    /// Toggles a multiple-choice option `choice_idx` on `step_idx`.
    pub fn toggle_multi(&mut self, step_idx: usize, choice_idx: usize) {
        if step_idx < self.total_steps {
            if !self.multi_answers[step_idx].insert(choice_idx) {
                self.multi_answers[step_idx].remove(&choice_idx);
            }
            self.skipped[step_idx] = false;
            self.error = None;
        }
    }

    /// Returns `true` when `step_idx` has a non-empty answer for `kind`.
    #[must_use]
    pub fn has_answer(&self, step_idx: usize, kind: QuestionnaireStepKind) -> bool {
        if step_idx >= self.total_steps {
            return false;
        }
        match kind {
            QuestionnaireStepKind::Single => self.single_answers[step_idx].is_some(),
            QuestionnaireStepKind::Multiple => !self.multi_answers[step_idx].is_empty(),
            QuestionnaireStepKind::Freeform => !self.freeform_answers[step_idx].trim().is_empty(),
        }
    }

    /// Marks the current step as skipped and moves to the next enabled step (or submits).
    pub fn skip_current(&mut self) {
        if self.step < self.total_steps {
            self.skipped[self.step] = true;
            self.single_answers[self.step] = None;
            self.multi_answers[self.step].clear();
            self.freeform_answers[self.step].clear();
            self.error = None;
            if let Some(next) = self.next_enabled_step(self.step) {
                self.step = next;
                self.direction = 1;
                self.transition_seq = self.transition_seq.wrapping_add(1);
            } else {
                self.submitted = true;
            }
        }
    }

    /// Moves forward to the next enabled step. Returns `true` if advanced.
    pub fn go_next(&mut self) -> bool {
        if let Some(next) = self.next_enabled_step(self.step) {
            self.step = next;
            self.direction = 1;
            self.error = None;
            self.transition_seq = self.transition_seq.wrapping_add(1);
            true
        } else {
            false
        }
    }

    /// Moves backward to the previous enabled step. Returns `true` if moved.
    pub fn go_prev(&mut self) -> bool {
        if let Some(prev) = self.prev_enabled_step(self.step) {
            self.step = prev;
            self.direction = -1;
            self.error = None;
            self.transition_seq = self.transition_seq.wrapping_add(1);
            true
        } else {
            false
        }
    }

    /// Jumps directly to `target_step` if it is in bounds and not disabled.
    pub fn jump_to(&mut self, target_step: usize) {
        if target_step < self.total_steps && !self.disabled_steps.contains(&target_step) {
            self.direction = if target_step >= self.step { 1 } else { -1 };
            self.step = target_step;
            self.submitted = false;
            self.transition_seq = self.transition_seq.wrapping_add(1);
        }
    }

    /// Resets all answers, errors, and submission state back to step 0.
    pub fn reset(&mut self) {
        self.step = (0..self.total_steps)
            .find(|i| !self.disabled_steps.contains(i))
            .unwrap_or(0);
        self.single_answers.fill(None);
        for set in &mut self.multi_answers {
            set.clear();
        }
        for s in &mut self.freeform_answers {
            s.clear();
        }
        self.skipped.fill(false);
        self.error = None;
        self.submitted = false;
        self.direction = -1;
        self.transition_seq = self.transition_seq.wrapping_add(1);
    }
}

/// Active step container inside a [`Questionnaire`] with optional smooth 120 FPS
/// GPU spring slide & fade transition whenever the active step changes.
#[derive(Debug, Clone)]
pub struct QuestionnaireItem {
    children: Vec<NodeId>,
    anim_id: Option<u64>,
    step_index: usize,
    direction: i8,
}

impl QuestionnaireItem {
    /// Creates a [`QuestionnaireItem`] wrapping step title, description, choices/input, and error.
    #[must_use]
    pub fn new(children: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            children: children.into_iter().collect(),
            anim_id: None,
            step_index: 0,
            direction: 1,
        }
    }

    /// Enables smooth 120 FPS GPU spring step slide animation keyed by `anim_id`.
    #[must_use]
    pub fn anim_id(mut self, anim_id: u64, step_index: usize, direction: i8) -> Self {
        self.anim_id = Some(anim_id);
        self.step_index = step_index;
        self.direction = if direction < 0 { -1 } else { 1 };
        self
    }

    /// Emits the step item column into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let mut col = div()
            .col()
            .w_full()
            .gap(theme.space.md)
            .children(self.children);

        if let Some(key) = self.anim_id {
            let target = self.step_index as f32;
            let smooth_step = arena.animate_spring(0x5153_5450_0000_0000 ^ key, target);
            let delta = (target - smooth_step).clamp(-1.0, 1.0);
            let offset_x = delta * 26.0 * f32::from(self.direction.abs().max(1));
            let fade = (1.0 - delta.abs() * 0.65).clamp(0.35, 1.0);
            col = col.translate(offset_x, 0.0).opacity(fade);
        }

        col.build(arena)
    }
}

/// Per-instance style overrides for [`Questionnaire`].
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct QuestionnaireStyle {
    /// Override surface background colour (when bordered).
    pub bg: Option<Rgba>,
    /// Override border colour (when bordered).
    pub border: Option<Rgba>,
    /// Override max/preferred width in logical pixels.
    pub width: Option<f32>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Fully resolved visual properties for [`Questionnaire`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedQuestionnaireStyle {
    /// Surface background colour.
    pub bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Preferred width in logical pixels.
    pub width: Option<f32>,
    /// Corner radius in logical pixels.
    pub radius: f32,
}

/// Pure style-resolution function for [`Questionnaire`].
#[must_use]
pub fn resolve_questionnaire_style(
    theme: &EayTheme,
    overrides: QuestionnaireStyle,
) -> ResolvedQuestionnaireStyle {
    ResolvedQuestionnaireStyle {
        bg: overrides.bg.unwrap_or(theme.colors.surface),
        border: overrides.border.unwrap_or(theme.colors.border),
        width: overrides.width,
        radius: overrides.radius.unwrap_or(theme.radius.xl()),
    }
}

/// Root container for composing a shadcn Base-Nova multi-step [`Questionnaire`].
#[derive(Debug, Clone)]
pub struct Questionnaire {
    children: Vec<NodeId>,
    bordered: bool,
    style: QuestionnaireStyle,
}

impl Questionnaire {
    /// Creates a [`Questionnaire`] from its child sections (e.g. progress, item, actions).
    #[must_use]
    pub fn new(children: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            children: children.into_iter().collect(),
            bordered: false,
            style: QuestionnaireStyle::default(),
        }
    }

    /// Wraps the questionnaire in a card-like bordered surface container.
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Sets an explicit width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.style.width = Some(width.max(240.0));
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: QuestionnaireStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the questionnaire container into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_questionnaire_style(theme, self.style);
        let mut col = div().col().gap(theme.space.lg).children(self.children);
        col = if let Some(w) = s.width {
            col.w(w)
        } else {
            col.w_full()
        };
        if self.bordered {
            col = col
                .p(theme.space.lg)
                .bg(s.bg)
                .border(BORDER_W, s.border)
                .rounded(s.radius);
        }
        col.accessible(eayui_core::Accessible::new(
            eayui_core::AccessRole::Group,
            "Questionnaire",
        ))
        .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn questionnaire_state_skips_disabled_steps() {
        let mut st = QuestionnaireState::new(4);
        st.disabled_steps.insert(1);
        assert_eq!(st.next_enabled_step(0), Some(2));
        assert!(st.go_next());
        assert_eq!(st.step, 2);
        assert_eq!(st.prev_enabled_step(2), Some(0));
        assert_eq!(st.enabled_progress(), (1, 3));
    }

    #[test]
    fn questionnaire_state_tracks_single_multi_and_skip() {
        let mut st = QuestionnaireState::new(3);
        st.select_single(0, 2);
        assert!(st.has_answer(0, QuestionnaireStepKind::Single));
        st.toggle_multi(1, 0);
        st.toggle_multi(1, 2);
        assert!(st.has_answer(1, QuestionnaireStepKind::Multiple));
        st.step = 2;
        st.skip_current();
        assert!(st.skipped[2]);
        assert!(st.submitted);
    }

    #[test]
    fn shortcut_labels_format_numbers_and_letters() {
        assert_eq!(QuestionnaireShortcutKind::Numbers.label_for(0), "1");
        assert_eq!(QuestionnaireShortcutKind::Letters.label_for(0), "A");
        assert_eq!(QuestionnaireShortcutKind::Letters.label_for(2), "C");
    }
}
