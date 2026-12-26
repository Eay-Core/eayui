use crate::{BORDER_W, Button, ButtonSize, ButtonVariant, IconKind};
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, ScrollId, UiArena, div,
};

/// Reorders `items` by removing the element at `from` and inserting it at `to`.
pub fn reorder_slice<T>(items: &mut [T], from: usize, to: usize) {
    if items.len() <= 1 || from >= items.len() || to >= items.len() || from == to {
        return;
    }
    if from < to {
        items[from..=to].rotate_left(1);
    } else {
        items[to..=from].rotate_right(1);
    }
}

/// Maps a vertical drag ratio (`0.0..=1.0`) to a target item index in `0..len`.
#[must_use]
pub fn target_index_from_ratio(ratio_y: f32, len: usize) -> usize {
    if len <= 1 {
        return 0;
    }
    ((ratio_y.clamp(0.0, 0.9999)) * len as f32)
        .floor()
        .clamp(0.0, (len - 1) as f32) as usize
}

/// Single draggable row specification inside a [`ReorderableListView`].
#[derive(Debug, Clone, Copy)]
pub struct ReorderableItem {
    /// Stable logical identifier for this item (used to key smooth lift springs).
    pub id: u64,
    /// Rendered row body node.
    pub node: NodeId,
    /// Optional click action to step this row one position upward.
    pub move_up: Option<ActionId>,
    /// Optional click action to step this row one position downward.
    pub move_down: Option<ActionId>,
}

impl ReorderableItem {
    /// Creates a new [`ReorderableItem`] with stable key `id` and content `node`.
    #[must_use]
    pub const fn new(id: u64, node: NodeId) -> Self {
        Self {
            id,
            node,
            move_up: None,
            move_down: None,
        }
    }

    /// Attaches optional move-up and move-down actions for keyboard/click reordering.
    #[must_use]
    pub fn with_step_actions(mut self, up: impl Into<Action>, down: impl Into<Action>) -> Self {
        self.move_up = Some(up.into().id());
        self.move_down = Some(down.into().id());
        self
    }
}

/// Flutter-inspired drag-to-reorder list view with tactile 6-dot drag handles,
/// GPU spring lift highlight while dragging, and accessible up/down step controls.
pub struct ReorderableListView {
    items: Vec<ReorderableItem>,
    on_drag: Option<ActionId>,
    dragging_index: Option<usize>,
    show_handles: bool,
    show_step_buttons: bool,
    gap: f32,
    padding: Option<f32>,
    width: Option<f32>,
    height: Option<f32>,
    scroll_id: Option<ScrollId>,
    bordered: bool,
}

impl ReorderableListView {
    /// Creates a [`ReorderableListView`] over an ordered list of [`ReorderableItem`]s.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = ReorderableItem>) -> Self {
        Self {
            items: items.into_iter().collect(),
            on_drag: None,
            dragging_index: None,
            show_handles: true,
            show_step_buttons: true,
            gap: 8.0,
            padding: None,
            width: None,
            height: None,
            scroll_id: None,
            bordered: true,
        }
    }

    /// Wires vertical pointer drag gestures to `action_id` (`on_drag` / `on_drag_end`).
    #[must_use]
    pub fn on_drag(mut self, action_id: impl Into<Action>) -> Self {
        self.on_drag = Some(action_id.into().id());
        self
    }

    /// Marks the currently dragged visual row index for elevated GPU spring styling.
    #[must_use]
    pub fn dragging_index(mut self, index: Option<usize>) -> Self {
        self.dragging_index = index;
        self
    }

    /// Shows or hides the 6-dot tactile grip handle on the leading edge of each row.
    #[must_use]
    pub fn show_handles(mut self, show: bool) -> Self {
        self.show_handles = show;
        self
    }

    /// Shows or hides trailing up/down chevron buttons when step actions are provided.
    #[must_use]
    pub fn show_step_buttons(mut self, show: bool) -> Self {
        self.show_step_buttons = show;
        self
    }

    /// Sets vertical spacing between rows in logical pixels.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    /// Sets inner container padding in logical pixels.
    #[must_use]
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = Some(padding.max(0.0));
        self
    }

    /// Sets an explicit container width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(120.0));
        self
    }

    /// Sets an explicit viewport height in logical pixels.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(80.0));
        self
    }

    /// Enables vertical scrolling keyed by `scroll_id`.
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

    /// Builds the [`ReorderableListView`] into `arena`.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let total = self.items.len();
        let mut row_nodes = Vec::with_capacity(total);

        for (idx, item) in self.items.into_iter().enumerate() {
            let is_dragging = self.dragging_index == Some(idx);
            let lift = arena.animate_spring(
                0x5245_4F52_0000 ^ item.id,
                if is_dragging { -2.5 } else { 0.0 },
            );

            let mut row_children = Vec::with_capacity(3);
            if self.show_handles {
                row_children.push(build_grip_handle(
                    arena,
                    if is_dragging { c.accent } else { c.text_muted },
                ));
            }

            let content_wrap = div()
                .col()
                .grow(1.0)
                .basis_0()
                .min_w(0.0)
                .child(item.node)
                .build(arena);
            row_children.push(content_wrap);

            if self.show_step_buttons
                && let (Some(up_act), Some(down_act)) = (item.move_up, item.move_down)
            {
                let up_btn = Button::new("")
                    .a11y_label("Move item up")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconXs)
                    .leading_icon(IconKind::ChevronUp)
                    .disabled(idx == 0)
                    .on_click(Action::from_id(up_act))
                    .build(arena, theme);
                let down_btn = Button::new("")
                    .a11y_label("Move item down")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconXs)
                    .leading_icon(IconKind::ChevronDown)
                    .disabled(idx + 1 >= total)
                    .on_click(Action::from_id(down_act))
                    .build(arena, theme);
                row_children.push(
                    div()
                        .row()
                        .shrink_0()
                        .items_center()
                        .gap(2.0)
                        .children([up_btn, down_btn])
                        .build(arena),
                );
            }

            let row = div()
                .row()
                .w_full()
                .items_center()
                .gap(theme.space.sm)
                .px(theme.space.sm)
                .py(8.0)
                .bg(if is_dragging { c.elevated } else { c.surface })
                .border(
                    if is_dragging { 1.5 } else { BORDER_W },
                    if is_dragging { c.accent } else { c.border },
                )
                .rounded(theme.radius.md)
                .translate(0.0, lift)
                .z_index(if is_dragging { 4 } else { 1 })
                .children(row_children)
                .build(arena);
            row_nodes.push(row);
        }

        let mut list_inner = div()
            .col()
            .w_full()
            .gap(self.gap)
            .p(self.padding.unwrap_or(theme.space.sm));
        if let Some(drag_act) = self.on_drag {
            list_inner = list_inner
                .accessible(Accessible::new(AccessRole::List, "Reorderable list"))
                .on_drag(Action::from_id(drag_act))
                .drag_after_hold();
        }
        let inner_node = list_inner.children(row_nodes).build(arena);

        let mut outer = div().col();
        if let Some(w) = self.width {
            outer = outer.w(w);
        } else {
            outer = outer.w_full();
        }
        if let Some(h) = self.height {
            outer = outer.h(h);
        }
        if self.bordered {
            outer = outer
                .bg(c.canvas)
                .border(BORDER_W, c.border)
                .rounded(theme.radius.md);
        }
        if let Some(sid) = self.scroll_id {
            outer = outer.scroll_y(sid);
        }
        outer.child(inner_node).build(arena)
    }
}

/// Renders a crisp 2x3 dot grip handle using SDF rounded dots.
fn build_grip_handle(arena: &mut UiArena, color: eayui_core::Rgba) -> NodeId {
    let mut rows = Vec::with_capacity(3);
    for _ in 0..3 {
        let d1 = div().w(3.0).h(3.0).rounded(2.0).bg(color).build(arena);
        let d2 = div().w(3.0).h(3.0).rounded(2.0).bg(color).build(arena);
        rows.push(div().row().gap(3.0).children([d1, d2]).build(arena));
    }
    div()
        .col()
        .shrink_0()
        .items_center()
        .justify_center()
        .px(4.0)
        .py(2.0)
        .gap(3.0)
        .children(rows)
        .build(arena)
}
