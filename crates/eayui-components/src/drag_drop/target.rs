use super::{DragDropStyle, DropState, DropZoneVariant, resolve_drag_drop_style};
use eayui_core::{Action, ActionId, EayTheme, NodeId, UiArena, div};

type TargetFn<'a> = Box<dyn FnOnce(&mut UiArena, &EayTheme, DropState) -> NodeId + 'a>;

/// Drop area that reacts while a drag is in progress (Flutter's `DragTarget`).
///
/// The builder receives the current [`DropState`], so the area can change its
/// content when an item hovers it. Drops arrive in [`eayui_core::EayApp::on_drop`]
/// with `drop.target == Some(action)`; check acceptance there as well.
pub struct DragTarget<'a> {
    action: ActionId,
    builder: TargetFn<'a>,
    accepts: Box<dyn Fn(ActionId) -> bool + 'a>,
    variant: DropZoneVariant,
    grow: bool,
    style: DragDropStyle,
}

impl<'a> DragTarget<'a> {
    /// Creates a drop area reported as `action`.
    pub fn new(
        action: impl Into<Action>,
        builder: impl FnOnce(&mut UiArena, &EayTheme, DropState) -> NodeId + 'a,
    ) -> Self {
        Self {
            action: action.into().id(),
            builder: Box::new(builder),
            accepts: Box::new(|_| true),
            variant: DropZoneVariant::default(),
            grow: false,
            style: DragDropStyle::default(),
        }
    }

    /// Accepts only drags whose source [`ActionId`] passes `accepts` (default: all).
    pub fn accepts(mut self, accepts: impl Fn(ActionId) -> bool + 'a) -> Self {
        self.accepts = Box::new(accepts);
        self
    }

    /// Sets the zone decoration.
    pub fn variant(mut self, variant: DropZoneVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Lets the zone grow to fill its parent's main axis.
    pub fn grow(mut self) -> Self {
        self.grow = true;
        self
    }

    /// Applies style overrides.
    pub fn style(mut self, style: DragDropStyle) -> Self {
        self.style = style;
        self
    }

    /// Current [`DropState`] of `action` for the live drag in `arena`.
    #[must_use]
    pub fn state(
        arena: &UiArena,
        action: impl Into<Action>,
        accepts: impl Fn(ActionId) -> bool,
    ) -> DropState {
        let action = action.into().id();
        let Some(drag) = arena.active_drag() else {
            return DropState::Idle;
        };
        let ok = accepts(drag.source);
        match (drag.target == Some(action), ok) {
            (true, true) => DropState::Hover,
            (true, false) => DropState::Reject,
            (false, true) => DropState::Armed,
            (false, false) => DropState::Idle,
        }
    }

    /// Builds the drop area into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let state = Self::state(arena, Action::from_id(self.action), &self.accepts);
        let s = resolve_drag_drop_style(theme, self.style);
        let child = (self.builder)(arena, theme, state);
        let mut zone = div()
            .drop_target(Action::from_id(self.action))
            .rounded(s.radius)
            .child(child);
        if self.grow {
            zone = zone.grow(1.0);
        }
        let a = s.accent;
        zone = match (self.variant, state) {
            (DropZoneVariant::Bare, _) => zone,
            (_, DropState::Reject) => zone.bg(s.danger.with_alpha(0.06)).border_dashed(
                1.5,
                s.danger.with_alpha(0.8),
                6.0,
                4.0,
            ),
            (DropZoneVariant::Outline, DropState::Idle) => {
                zone.border_dashed(1.0, s.border, 6.0, 4.0)
            }
            (DropZoneVariant::Outline, DropState::Armed) => {
                zone.border_dashed(1.5, a.with_alpha(0.55), 6.0, 4.0)
            }
            (DropZoneVariant::Outline, DropState::Hover) => {
                zone.bg(a.with_alpha(0.08)).border(1.5, a)
            }
            (DropZoneVariant::Fill, DropState::Idle) => zone.bg(theme.colors.hover),
            (DropZoneVariant::Fill, DropState::Armed) => zone.bg(a.with_alpha(0.07)),
            (DropZoneVariant::Fill, DropState::Hover) => zone.bg(a.with_alpha(0.16)),
            (DropZoneVariant::Glow, DropState::Hover) => {
                zone.ring_offset(2.0, 2.0, a).box_shadow(theme.shadow.md)
            }
            (DropZoneVariant::Glow, _) => zone,
        };
        zone.build(arena)
    }
}
