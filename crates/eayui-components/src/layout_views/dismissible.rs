use crate::{BORDER_W, BadgeTone, Icon, IconKind};
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text_semibold,
};

/// Permitted horizontal swipe directions for [`Dismissible`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DismissDirection {
    /// Allow swiping both left-to-right and right-to-left (default).
    #[default]
    Horizontal,
    /// Allow swiping left-to-right only (e.g. Archive / Pin).
    StartToEnd,
    /// Allow swiping right-to-left only (e.g. Delete).
    EndToStart,
}

/// Visual specification for the background action rail revealed behind a [`Dismissible`].
#[derive(Debug, Clone)]
pub struct DismissAction {
    /// Short action label (e.g. `"Archive"` or `"Delete"`).
    pub label: String,
    /// Leading geometric icon glyph.
    pub icon: IconKind,
    /// Semantic tone controlling rail background tint and foreground color.
    pub tone: BadgeTone,
}

impl DismissAction {
    /// Creates a [`DismissAction`] rail configuration.
    #[must_use]
    pub fn new(label: impl Into<String>, icon: IconKind, tone: BadgeTone) -> Self {
        Self {
            label: label.into(),
            icon,
            tone,
        }
    }
}

/// Evaluates whether `offset` (`-1.0..=1.0`) crossed `threshold` in an allowed [`DismissDirection`].
#[must_use]
pub fn evaluate_dismiss_swipe(
    offset: f32,
    threshold: f32,
    direction: DismissDirection,
) -> Option<DismissDirection> {
    let t = threshold.clamp(0.15, 0.85);
    match direction {
        DismissDirection::Horizontal => {
            if offset >= t {
                Some(DismissDirection::StartToEnd)
            } else if offset <= -t {
                Some(DismissDirection::EndToStart)
            } else {
                None
            }
        }
        DismissDirection::StartToEnd => (offset >= t).then_some(DismissDirection::StartToEnd),
        DismissDirection::EndToStart => (offset <= -t).then_some(DismissDirection::EndToStart),
    }
}

/// Flutter-inspired swipe-to-dismiss / swipe-to-action row container with smooth GPU spring
/// return physics and semantic start/end reveal rails.
pub struct Dismissible {
    id: u64,
    child: NodeId,
    direction: DismissDirection,
    offset: f32,
    threshold: f32,
    on_drag: Option<ActionId>,
    start_bg: DismissAction,
    end_bg: DismissAction,
    width: f32,
    height: f32,
}

impl Dismissible {
    /// Creates a [`Dismissible`] row keyed by `id` wrapping foreground `child`.
    #[must_use]
    pub fn new(id: u64, child: NodeId) -> Self {
        Self {
            id,
            child,
            direction: DismissDirection::Horizontal,
            offset: 0.0,
            threshold: 0.35,
            on_drag: None,
            start_bg: DismissAction::new("Archive", IconKind::Check, BadgeTone::Success),
            end_bg: DismissAction::new("Delete", IconKind::Close, BadgeTone::Danger),
            width: 400.0,
            height: 58.0,
        }
    }

    /// Sets allowed swipe directions (`Horizontal`, `StartToEnd`, or `EndToStart`).
    #[must_use]
    pub fn direction(mut self, direction: DismissDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Sets current normalized swipe offset in `-1.0..=1.0` (`> 0` right, `< 0` left).
    #[must_use]
    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = match self.direction {
            DismissDirection::Horizontal => offset.clamp(-1.0, 1.0),
            DismissDirection::StartToEnd => offset.clamp(0.0, 1.0),
            DismissDirection::EndToStart => offset.clamp(-1.0, 0.0),
        };
        self
    }

    /// Sets the fraction (`0.15..=0.85`) required to arm the dismiss action.
    #[must_use]
    pub fn threshold(mut self, threshold: f32) -> Self {
        self.threshold = threshold.clamp(0.15, 0.85);
        self
    }

    /// Wires horizontal pointer drag gestures on the foreground surface to `action_id`.
    #[must_use]
    pub fn on_drag(mut self, action_id: impl Into<Action>) -> Self {
        self.on_drag = Some(action_id.into().id());
        self
    }

    /// Customizes the left reveal rail shown when swiping start-to-end (right).
    #[must_use]
    pub fn start_background(mut self, action: DismissAction) -> Self {
        self.start_bg = action;
        self
    }

    /// Customizes the right reveal rail shown when swiping end-to-start (left).
    #[must_use]
    pub fn end_background(mut self, action: DismissAction) -> Self {
        self.end_bg = action;
        self
    }

    /// Sets container width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(160.0);
        self
    }

    /// Sets row height in logical pixels.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(40.0);
        self
    }

    /// Builds the spring-animated [`Dismissible`] into `arena`.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let max_travel = self.width * 0.42;
        let target_px = self.offset * max_travel;
        let tx = arena.animate_spring(0x4449_534D_0000 ^ self.id, target_px);
        let armed = evaluate_dismiss_swipe(self.offset, self.threshold, self.direction);

        let is_start = tx >= 0.0;
        let active_action = if is_start {
            &self.start_bg
        } else {
            &self.end_bg
        };
        let (rail_bg, rail_fg) = resolve_dismiss_tone(theme, active_action.tone, armed.is_some());

        let icon = Icon::new(active_action.icon)
            .size(14.0)
            .color(rail_fg)
            .build(arena, theme);
        let lbl = text_semibold(arena, &active_action.label, rail_fg, theme.type_scale.small);
        let rail_content = if is_start {
            div()
                .row()
                .items_center()
                .gap(6.0)
                .children([icon, lbl])
                .build(arena)
        } else {
            div()
                .row()
                .items_center()
                .gap(6.0)
                .children([lbl, icon])
                .build(arena)
        };

        let bg_layer = div()
            .absolute()
            .inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .row()
            .items_center()
            .px(theme.space.md)
            .bg(rail_bg)
            .z_index(1);
        let bg_layer = if is_start {
            bg_layer.justify_start()
        } else {
            bg_layer.justify_end()
        }
        .child(rail_content)
        .build(arena);

        let mut fg = div()
            .row()
            .w_full()
            .h(self.height)
            .items_center()
            .px(theme.space.md)
            .bg(c.surface)
            .border(BORDER_W, if armed.is_some() { rail_fg } else { c.border })
            .rounded(theme.radius.md)
            .translate(tx, 0.0)
            .z_index(2);
        if let Some(drag_act) = self.on_drag {
            fg = fg
                .on_drag(Action::from_id(drag_act))
                .accessible(Accessible::new(
                    AccessRole::ListItem,
                    format!("Swipe to {} or {}", self.start_bg.label, self.end_bg.label),
                ));
        }
        let fg_node = fg.child(self.child).build(arena);

        div()
            .col()
            .w(self.width)
            .h(self.height)
            .clip()
            .rounded(theme.radius.md)
            .children([bg_layer, fg_node])
            .build(arena)
    }
}

fn resolve_dismiss_tone(theme: &EayTheme, tone: BadgeTone, armed: bool) -> (Rgba, Rgba) {
    let c = &theme.colors;
    let base = match tone {
        BadgeTone::Success => c.success,
        BadgeTone::Warning => c.warning,
        BadgeTone::Danger => c.danger,
        BadgeTone::Info => c.info,
        BadgeTone::Accent => c.accent,
        BadgeTone::Neutral => c.text_secondary,
    };
    let bg = if armed {
        base.with_alpha(0.32)
    } else {
        base.with_alpha(0.16)
    };
    (bg, base)
}
