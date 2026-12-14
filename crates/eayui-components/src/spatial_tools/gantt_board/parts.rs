//! Continuation of `gantt_board.rs` (split to stay under 600 lines).

use super::*;

impl<'a> GanttTask<'a> {
    /// Creates a new [`GanttTask`].
    pub fn new(
        id: impl Into<Cow<'a, str>>,
        title: impl Into<Cow<'a, str>>,
        owner: impl Into<Cow<'a, str>>,
        start_day: f32,
        duration_days: f32,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            owner: owner.into(),
            start_day: start_day.max(0.0),
            duration_days: duration_days.max(0.5),
            progress: 0.5,
            tone: GanttTaskTone::Accent,
            milestone: false,
            depends_on: None,
        }
    }

    /// Sets task completion (`0.0..=1.0`).
    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = progress.clamp(0.0, 1.0);
        self
    }

    /// Sets semantic bar tone.
    pub fn tone(mut self, tone: GanttTaskTone) -> Self {
        self.tone = tone;
        self
    }

    /// Marks this row as a point-in-time milestone.
    pub fn milestone(mut self, is_milestone: bool) -> Self {
        self.milestone = is_milestone;
        self
    }

    /// Sets an upstream dependency ID label.
    pub fn depends_on(mut self, dep: impl Into<Cow<'a, str>>) -> Self {
        self.depends_on = Some(dep.into());
        self
    }
}
