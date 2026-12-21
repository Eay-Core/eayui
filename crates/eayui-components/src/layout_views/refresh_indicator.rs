use crate::{BORDER_W, Button, ButtonSize, ButtonVariant, Icon, IconKind, Spinner};
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, ScrollId, UiArena, div, text,
    text_medium,
};

/// Current lifecycle phase of a [`RefreshIndicator`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RefreshState {
    /// Resting state; top refresh tray is collapsed.
    Idle,
    /// User is actively pulling down (`0.0..=1.0` normalized pull progress).
    Pulling(f32),
    /// Asynchronous refresh is in flight (shows animated GPU [`Spinner`]).
    Refreshing,
    /// Refresh just completed (shows green confirmation check before settling).
    Done,
}

/// Maps a vertical pull drag ratio (`0.0..=1.0`) to normalized pull progress (`0.0..=1.0`).
#[must_use]
pub fn compute_pull_progress(drag_ratio_y: f32, trigger_ratio: f32) -> f32 {
    let trig = trigger_ratio.clamp(0.15, 0.9);
    (drag_ratio_y.max(0.0) / trig).clamp(0.0, 1.0)
}

/// Flutter-inspired pull-to-refresh container with GPU spring tray reveal,
/// live pull progress meter, animated [`Spinner`], and direct drag or button trigger.
pub struct RefreshIndicator {
    id: u64,
    state: RefreshState,
    child: NodeId,
    on_refresh: Option<ActionId>,
    on_pull_drag: Option<ActionId>,
    pull_distance: f32,
    label: Option<String>,
    width: Option<f32>,
    height: Option<f32>,
    scroll_id: Option<ScrollId>,
    bordered: bool,
}

impl RefreshIndicator {
    /// Creates a [`RefreshIndicator`] keyed by `id` wrapping scrollable `child`.
    #[must_use]
    pub fn new(id: u64, state: RefreshState, child: NodeId) -> Self {
        Self {
            id,
            state,
            child,
            on_refresh: None,
            on_pull_drag: None,
            pull_distance: 52.0,
            label: None,
            width: None,
            height: None,
            scroll_id: None,
            bordered: true,
        }
    }

    /// Sets click action triggered by the built-in refresh pill / retry button.
    #[must_use]
    pub fn on_refresh(mut self, action_id: impl Into<Action>) -> Self {
        self.on_refresh = Some(action_id.into().id());
        self
    }

    /// Wires vertical pull-down drag gestures on the pull zone to `action_id`.
    #[must_use]
    pub fn on_pull_drag(mut self, action_id: impl Into<Action>) -> Self {
        self.on_pull_drag = Some(action_id.into().id());
        self
    }

    /// Sets the expanded tray height in logical pixels when refreshing.
    #[must_use]
    pub fn pull_distance(mut self, px: f32) -> Self {
        self.pull_distance = px.clamp(36.0, 96.0);
        self
    }

    /// Overrides the indicator status caption.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets an explicit container width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(160.0));
        self
    }

    /// Sets an explicit container height in logical pixels.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(100.0));
        self
    }

    /// Enables vertical scrolling inside the content pane keyed by `scroll_id`.
    #[must_use]
    pub fn scroll_id(mut self, scroll_id: ScrollId) -> Self {
        self.scroll_id = Some(scroll_id);
        self
    }

    /// Enables or disables outer surface border and rounding.
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Builds the spring-animated [`RefreshIndicator`] into `arena`.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let target_h = match self.state {
            RefreshState::Idle => 0.0,
            RefreshState::Pulling(p) => self.pull_distance * p.clamp(0.0, 1.0),
            RefreshState::Refreshing | RefreshState::Done => self.pull_distance,
        };
        let tray_h = arena
            .animate_spring(0x5246_5348_0000 ^ self.id, target_h)
            .max(0.0);

        let mut layers = Vec::with_capacity(3);

        // Optional interactive pull strip at top edge
        if let Some(pull_act) = self.on_pull_drag {
            let mut strip_items = vec![
                Icon::new(IconKind::ChevronDown)
                    .size(11.0)
                    .color(c.text_muted)
                    .build(arena, theme),
                text(
                    arena,
                    "Pull down to refresh",
                    c.text_muted,
                    theme.type_scale.caption,
                ),
            ];
            if let Some(ref_act) = self.on_refresh {
                strip_items.push(
                    Button::new("Refresh")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Xs)
                        .on_click(Action::from_id(ref_act))
                        .build(arena, theme),
                );
            }
            let pull_strip = div()
                .row()
                .w_full()
                .h(30.0)
                .shrink_0()
                .items_center()
                .justify_between()
                .px(theme.space.md)
                .bg(c.surface)
                .border(BORDER_W, c.border)
                .accessible(Accessible::new(AccessRole::Region, "Pull down to refresh"))
                .on_drag(Action::from_id(pull_act))
                .children(strip_items)
                .build(arena);
            layers.push(pull_strip);
        }

        // Animated GPU spring refresh tray
        if tray_h > 2.0 {
            let tray_content = match self.state {
                RefreshState::Refreshing => {
                    let spin = Spinner::new().size(16.0).build(arena, theme);
                    let lbl = text_medium(
                        arena,
                        self.label.as_deref().unwrap_or("Refreshing feed..."),
                        c.text,
                        theme.type_scale.small,
                    );
                    div()
                        .row()
                        .items_center()
                        .gap(8.0)
                        .children([spin, lbl])
                        .build(arena)
                }
                RefreshState::Done => {
                    let chk = Icon::new(IconKind::Check)
                        .size(14.0)
                        .color(c.success)
                        .build(arena, theme);
                    let lbl = text_medium(
                        arena,
                        self.label.as_deref().unwrap_or("Updated just now"),
                        c.success,
                        theme.type_scale.small,
                    );
                    div()
                        .row()
                        .items_center()
                        .gap(6.0)
                        .children([chk, lbl])
                        .build(arena)
                }
                RefreshState::Pulling(p) => {
                    let pct = (p.clamp(0.0, 1.0) * 100.0).round() as u32;
                    let armed = p >= 0.99;
                    let fill_w = (96.0 * p.clamp(0.0, 1.0)).max(6.0);
                    let bar = div()
                        .row()
                        .w(96.0)
                        .h(5.0)
                        .rounded(3.0)
                        .bg(c.border)
                        .child(
                            div()
                                .w(fill_w)
                                .h(5.0)
                                .rounded(3.0)
                                .bg(if armed { c.success } else { c.accent })
                                .build(arena),
                        )
                        .build(arena);
                    let lbl = text(
                        arena,
                        if armed {
                            "Release to refresh".to_string()
                        } else {
                            format!("Pulling... {pct}%")
                        },
                        if armed { c.success } else { c.text_muted },
                        theme.type_scale.caption,
                    );
                    div()
                        .row()
                        .items_center()
                        .gap(10.0)
                        .children([bar, lbl])
                        .build(arena)
                }
                RefreshState::Idle => div().build(arena),
            };

            let tray = div()
                .row()
                .w_full()
                .h(tray_h)
                .shrink_0()
                .items_center()
                .justify_center()
                .clip()
                .bg(c.elevated)
                .children([tray_content])
                .build(arena);
            layers.push(tray);
        }

        let mut content_pane = div().col().w_full().grow(1.0).min_h(0.0).p(theme.space.sm);
        if let Some(sid) = self.scroll_id {
            content_pane = content_pane.scroll_y(sid);
        }
        layers.push(content_pane.child(self.child).build(arena));

        let mut root = div().col().clip();
        if let Some(w) = self.width {
            root = root.w(w);
        } else {
            root = root.w_full();
        }
        if let Some(h) = self.height {
            root = root.h(h);
        }
        if self.bordered {
            root = root
                .bg(c.canvas)
                .border(BORDER_W, c.border)
                .rounded(theme.radius.lg);
        }
        root.children(layers).build(arena)
    }
}
