use super::{
    DRAG_FEEDBACK_Z_INDEX, DragAxis, DragDropStyle, DragFeedback, DragPlaceholder,
    resolve_drag_drop_style,
};
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, CursorStyle, EayTheme, NodeId, UiArena, div,
    drag_layout_key,
};

type BuildFn<'a> = Box<dyn Fn(&mut UiArena, &EayTheme) -> NodeId + 'a>;

/// Drag source: renders `child`, a placeholder while dragged, and a floating
/// feedback copy that follows the pointer (Flutter's `Draggable`).
///
/// The press starts the drag, so clickable children inside it do not receive
/// clicks; put buttons outside the draggable area.
///
/// The slot is layout-animated (see [`eayui_core::DivBuilder::layout_key`]): on
/// release it glides from the feedback position into its new slot, or back to
/// its old one when the drop is rejected, and it slides when siblings reorder.
/// [`DragPlaceholder::Keep`] (copy-style drags) skips the release glide.
pub struct Draggable<'a> {
    action: ActionId,
    child: BuildFn<'a>,
    feedback: Option<BuildFn<'a>>,
    feedback_variant: DragFeedback,
    placeholder: DragPlaceholder,
    axis: DragAxis,
    style: DragDropStyle,
}

impl<'a> Draggable<'a> {
    /// Creates a drag source with drag [`ActionId`] `action`; `child` may be called twice
    /// (slot + feedback) unless [`Self::feedback`] is set.
    pub fn new(
        action: impl Into<Action>,
        child: impl Fn(&mut UiArena, &EayTheme) -> NodeId + 'a,
    ) -> Self {
        Self {
            action: action.into().id(),
            child: Box::new(child),
            feedback: None,
            feedback_variant: DragFeedback::default(),
            placeholder: DragPlaceholder::default(),
            axis: DragAxis::default(),
            style: DragDropStyle::default(),
        }
    }

    /// Builds a different widget for the floating feedback (the item can "become" something else).
    pub fn feedback(mut self, build: impl Fn(&mut UiArena, &EayTheme) -> NodeId + 'a) -> Self {
        self.feedback = Some(Box::new(build));
        self
    }

    /// Sets the feedback look.
    pub fn feedback_variant(mut self, variant: DragFeedback) -> Self {
        self.feedback_variant = variant;
        self
    }

    /// Sets what stays in the original slot.
    pub fn placeholder(mut self, placeholder: DragPlaceholder) -> Self {
        self.placeholder = placeholder;
        self
    }

    /// Locks feedback movement to one axis.
    pub fn axis(mut self, axis: DragAxis) -> Self {
        self.axis = axis;
        self
    }

    /// Applies style overrides.
    pub fn style(mut self, style: DragDropStyle) -> Self {
        self.style = style;
        self
    }

    fn locked(&self, (dx, dy): (f32, f32)) -> (f32, f32) {
        match self.axis {
            DragAxis::Horizontal => (dx, 0.0),
            DragAxis::Vertical => (0.0, dy),
            DragAxis::Free => (dx, dy),
        }
    }

    /// Builds the drag source into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let key = drag_layout_key(self.action);
        let Some(drag) = arena.dragging(Action::from_id(self.action)) else {
            // Just released: glide from where the feedback was into the (new or old) slot.
            // `Keep` means copy semantics: the source never left, so it has nothing to settle.
            let settle = self.placeholder != DragPlaceholder::Keep;
            if let Some(drop) = arena
                .released_drag(self.action)
                .filter(|d| settle && d.is_dragging())
            {
                let (dx, dy) = self.locked(drop.delta());
                let b = drop.source_bounds;
                arena.seed_layout_from(key, (b.x + dx, b.y + dy));
            }
            let child = (self.child)(arena, theme);
            return div()
                .on_drag(Action::from_id(self.action))
                .drag_after_hold()
                .cursor(CursorStyle::Grab)
                .layout_key(key)
                .accessible(Accessible::new(AccessRole::ListItem, "Draggable item"))
                .child(child)
                .build(arena);
        };
        let s = resolve_drag_drop_style(theme, self.style);
        let child = (self.child)(arena, theme);
        let slot = match self.placeholder {
            DragPlaceholder::Keep => child,
            DragPlaceholder::Ghost => div().opacity(0.35).child(child).build(arena),
            DragPlaceholder::Hidden => div().opacity(0.0).child(child).build(arena),
            DragPlaceholder::Outline => {
                let hidden = div().opacity(0.0).child(child).build(arena);
                let outline = div()
                    .absolute()
                    .inset_all(0.0)
                    .rounded(s.radius)
                    .bg(s.accent.with_alpha(0.06))
                    .border_dashed(1.5, s.accent.with_alpha(0.7), 6.0, 4.0)
                    .build(arena);
                div().child(hidden).child(outline).build(arena)
            }
        };
        let content = match &self.feedback {
            Some(build) => build(arena, theme),
            None => (self.child)(arena, theme),
        };
        let (dx, dy) = self.locked(drag.delta());
        let lifted = div()
            .absolute()
            .inset(Some(0.0), None, None, Some(0.0))
            .translate(dx, dy)
            .z_index(DRAG_FEEDBACK_Z_INDEX)
            .escape_clip()
            .rounded(s.radius)
            .child(content);
        // The same widget keeps the width of its slot.
        let lifted = if self.feedback.is_none() {
            lifted.w_full()
        } else {
            lifted
        };
        let lifted = match self.feedback_variant {
            DragFeedback::Lift => lifted.box_shadow(theme.shadow.lg).scale(1.03),
            DragFeedback::Tilt => lifted.box_shadow(theme.shadow.lg).scale(1.04).rotate(3.0),
            DragFeedback::Ghost => lifted.opacity(0.7),
            DragFeedback::Plain => lifted,
        }
        .build(arena);
        div()
            .on_drag(Action::from_id(self.action))
            .drag_after_hold()
            .cursor(CursorStyle::Grabbing)
            .layout_key(key)
            .accessible(Accessible::new(AccessRole::ListItem, "Draggable item"))
            .child(slot)
            .child(lifted)
            .build(arena)
    }
}
