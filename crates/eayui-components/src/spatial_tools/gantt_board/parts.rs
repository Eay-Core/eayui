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

/// Offset added to `GanttBoard::on_drag` for the right-edge resize handles.
pub const GANTT_RESIZE_OFFSET: ActionId = 512;

impl GanttZoom {
    /// Width of one day column in logical pixels.
    #[must_use]
    pub fn day_width(self) -> f32 {
        match self {
            Self::Sprint => 22.0,
            Self::Days => 34.0,
            Self::Detailed => 48.0,
        }
    }
}

/// What a Gantt drag changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GanttDragKind {
    /// Shifts the task's start day.
    Move,
    /// Changes the task's duration from its right edge.
    Resize,
}

/// Day-snapped edit decoded from a Gantt drag (see [`gantt_edit`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GanttEdit {
    /// Task row index.
    pub index: usize,
    /// Move or resize.
    pub kind: GanttDragKind,
    /// Whole days moved (`0.0` for a plain click).
    pub delta_days: f32,
}

impl GanttEdit {
    /// `(start_day, duration_days)` after applying this edit to `task`.
    #[must_use]
    pub fn preview(&self, task: &GanttTask<'_>) -> (f32, f32) {
        match self.kind {
            GanttDragKind::Move => (
                (task.start_day + self.delta_days).max(0.0),
                task.duration_days,
            ),
            GanttDragKind::Resize => (
                task.start_day,
                (task.duration_days + self.delta_days).max(1.0),
            ),
        }
    }

    /// Writes this edit into `task`.
    pub fn apply(&self, task: &mut GanttTask<'_>) {
        (task.start_day, task.duration_days) = self.preview(task);
    }
}

/// Decodes a drag from `GanttBoard::on_drag` into a day-snapped [`GanttEdit`].
///
/// Use it with the live [`eayui_core::UiArena::drag`] or in
/// [`eayui_core::EayApp::on_drop`]; returns `None` for other drag sources.
#[must_use]
pub fn gantt_edit(
    drag: &eayui_core::DragSession,
    base: ActionId,
    zoom: GanttZoom,
    task_count: usize,
) -> Option<GanttEdit> {
    let off = drag.source.checked_sub(base)?;
    let (kind, index) = if off >= GANTT_RESIZE_OFFSET {
        (GanttDragKind::Resize, off - GANTT_RESIZE_OFFSET)
    } else {
        (GanttDragKind::Move, off)
    };
    let index = usize::try_from(index).ok().filter(|i| *i < task_count)?;
    let delta_days = if drag.is_dragging() {
        (drag.delta().0 / zoom.day_width()).round()
    } else {
        0.0
    };
    Some(GanttEdit {
        index,
        kind,
        delta_days,
    })
}

/// Dashed outline at the task's original slot plus a range badge, shown while dragging.
pub(super) fn drag_ghost(
    arena: &mut UiArena,
    theme: &EayTheme,
    task: &GanttTask<'_>,
    edit: &GanttEdit,
    (y, day_w): (f32, f32),
    tone: Rgba,
) -> [NodeId; 2] {
    let (ns, nd) = edit.preview(task);
    let label = format!("D{:.0}–D{:.0}", ns + 1.0, ns + nd);
    let x = task.start_day * day_w + 2.0;
    let w = if task.milestone {
        60.0
    } else {
        (task.duration_days * day_w - 4.0).max(24.0)
    };
    let ghost = div()
        .absolute()
        .inset(Some(y + 7.0), None, None, Some(x))
        .w(w)
        .h(24.0)
        .rounded(theme.radius.sm)
        .border_dashed(1.0, tone.with_alpha(0.6), 5.0, 3.0)
        .build(arena);
    let badge = div()
        .absolute()
        .inset(Some((y - 14.0).max(0.0)), None, None, Some(x))
        .px(6.0)
        .py(2.0)
        .z_index(5)
        .rounded(theme.radius.sm)
        .bg(theme.colors.text)
        .child(text_mono(arena, label, theme.colors.canvas, 9.5))
        .build(arena);
    [ghost, badge]
}

/// Zoom preset and progress-advance buttons for the [`GanttBoard`] header.
pub(super) fn build_zoom_buttons(
    arena: &mut UiArena,
    theme: &EayTheme,
    zoom: GanttZoom,
    on_zoom_base: Option<ActionId>,
    on_advance_progress: Option<ActionId>,
) -> Vec<NodeId> {
    let c = &theme.colors;
    let zoom_labels = ["Sprint", "Days", "Detail"];
    let active_z = match zoom {
        GanttZoom::Sprint => 0,
        GanttZoom::Days => 1,
        GanttZoom::Detailed => 2,
    };
    let mut zoom_btns = Vec::new();
    for (idx, lbl) in zoom_labels.iter().enumerate() {
        let sel = idx == active_z;
        let mut b = div()
            .px(8.0)
            .py(4.0)
            .rounded(theme.radius.sm)
            .bg(if sel { c.accent } else { c.canvas })
            .hover_bg(if sel { c.accent } else { c.hover })
            .child(eayui_core::text_medium(
                arena,
                *lbl,
                if sel { c.on_accent } else { c.text_muted },
                10.5,
            ));
        if let Some(base) = on_zoom_base {
            let info =
                eayui_core::Accessible::new(eayui_core::AccessRole::Button, format!("Zoom: {lbl}"))
                    .selected(sel);
            b = b
                .on_click(Action::from_id(base + idx as ActionId))
                .accessible(info);
        }
        zoom_btns.push(b.build(arena));
    }
    if let Some(adv) = on_advance_progress {
        zoom_btns.push(
            div()
                .px(8.0)
                .py(4.0)
                .rounded(theme.radius.sm)
                .bg(c.accent.with_alpha(0.14))
                .hover_bg(c.accent.with_alpha(0.22))
                .border(crate::BORDER_W, c.accent.with_alpha(0.35))
                .on_click(Action::from_id(adv))
                .accessible(eayui_core::Accessible::new(
                    eayui_core::AccessRole::Button,
                    "+10% Progress",
                ))
                .child(eayui_core::text_medium(
                    arena,
                    "+10% Progress",
                    c.accent,
                    10.5,
                ))
                .build(arena),
        );
    }
    zoom_btns
}

/// Right-edge handle that resizes a bar.
pub(super) fn resize_grip(arena: &mut UiArena, theme: &EayTheme, action: ActionId) -> NodeId {
    div()
        .absolute()
        .inset(Some(0.0), Some(0.0), Some(0.0), None)
        .w(8.0)
        .cursor(eayui_core::CursorStyle::ColResize)
        .hover_bg(theme.colors.on_accent.with_alpha(0.25))
        .on_drag(Action::from_id(action))
        .accessible(eayui_core::Accessible::new(
            eayui_core::AccessRole::Slider,
            "Resize task duration",
        ))
        .build(arena)
}

#[cfg(test)]
mod tests {
    use super::*;
    use eayui_core::{DragSession, Rect};

    fn drag(source: ActionId, dx: f32) -> DragSession {
        DragSession {
            source,
            source_bounds: Rect::default(),
            start: (100.0, 0.0),
            pos: (100.0 + dx, 0.0),
            target: None,
            target_bounds: None,
        }
    }

    #[test]
    fn gantt_edit_should_snap_move_and_resize_to_days() {
        let zoom = GanttZoom::Days; // 34px/day
        let mv = gantt_edit(&drag(1002, 70.0), 1000, zoom, 4).unwrap();
        assert_eq!(
            (mv.index, mv.kind, mv.delta_days),
            (2, GanttDragKind::Move, 2.0)
        );
        let rs = gantt_edit(&drag(1000 + GANTT_RESIZE_OFFSET + 1, -40.0), 1000, zoom, 4).unwrap();
        assert_eq!(
            (rs.index, rs.kind, rs.delta_days),
            (1, GanttDragKind::Resize, -1.0)
        );
        assert_eq!(
            gantt_edit(&drag(1002, 2.0), 1000, zoom, 4)
                .unwrap()
                .delta_days,
            0.0
        );
        assert!(gantt_edit(&drag(1009, 70.0), 1000, zoom, 4).is_none());
        assert!(gantt_edit(&drag(5, 70.0), 1000, zoom, 4).is_none());
    }

    #[test]
    fn gantt_edit_apply_should_clamp() {
        let mut t = GanttTask::new("A", "a", "x", 1.0, 2.0);
        GanttEdit {
            index: 0,
            kind: GanttDragKind::Move,
            delta_days: -5.0,
        }
        .apply(&mut t);
        assert_eq!(t.start_day, 0.0);
        GanttEdit {
            index: 0,
            kind: GanttDragKind::Resize,
            delta_days: -5.0,
        }
        .apply(&mut t);
        assert_eq!(t.duration_days, 1.0);
    }
}
