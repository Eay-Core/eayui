//! Keyboard focus traversal, focus-trap restoration, scroll-into-view, and
//! arrow-key roving [`FocusNav`] groups (`Tab` / `Shift+Tab` / Arrows / `Home` / `End`).

use std::collections::HashSet;
use winit::keyboard::NamedKey;

use super::{ActionId, NodeId, Outline, UiArena, auto_field_action, auto_field_of};
use crate::theme::Rgba;

/// Default focus-ring stroke width in logical pixels.
const FOCUS_OUTLINE_W: f32 = 1.5;
/// Gap between node edge and focus ring.
const FOCUS_OUTLINE_OFFSET: f32 = 1.0;
/// Opacity multiplier applied to the global keyboard focus ring so it stays crisp without glaring.
const FOCUS_OUTLINE_ALPHA: f32 = 0.65;
/// Breathing margin (logical px) kept around a control scrolled into view by keyboard focus.
const REVEAL_MARGIN: f32 = 12.0;

#[path = "arena_focus_grid.rs"]
mod grid;
pub use grid::FocusGridSpec;
pub use grid::KeyBinding;
pub(crate) use grid::KeyBindings;

/// Arrow-key roving focus behavior for a composite container widget.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FocusNav {
    /// `ArrowLeft` / `ArrowRight` (+ `Home` / `End`) cycle focus among clickable descendants.
    Horizontal,
    /// `ArrowUp` / `ArrowDown` (+ `Home` / `End`) cycle focus among clickable descendants.
    Vertical,
    /// All four arrow keys (+ `Home` / `End`) cycle focus among clickable descendants.
    Both,
    /// 2D grid with `cols` columns: `Left`/`Right` step by 1, `Up`/`Down` step by `cols`,
    /// `Home`/`End` jump to row start/end, and `PageUp`/`PageDown` (+ `Shift`) fire grid page actions.
    Grid(usize),
}

impl FocusNav {
    fn accepts(self, key: NamedKey) -> bool {
        matches!(
            (self, key),
            (_, NamedKey::Home | NamedKey::End)
                | (
                    Self::Horizontal | Self::Both | Self::Grid(_),
                    NamedKey::ArrowLeft | NamedKey::ArrowRight
                )
                | (
                    Self::Vertical | Self::Both | Self::Grid(_),
                    NamedKey::ArrowUp | NamedKey::ArrowDown
                )
                | (Self::Grid(_), NamedKey::PageUp | NamedKey::PageDown)
        )
    }
}

/// Outcome of routing an arrow / `Home` / `End` key through a [`FocusNav`] container.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusGroupStep {
    /// No [`FocusNav`] container matched the current focus and pressed key.
    Unhandled,
    /// Focus moved to a sibling inside the group (activate with `Enter` / `Space`).
    Moved(ActionId),
    /// Focus moved and the group uses automatic activation (`Tabs`, `RadioGroup`).
    MovedAndActivate(ActionId),
}

/// Action that puts `node` in the Tab order: its click action, or its drag action
/// for adjustable controls such as sliders and knobs (#191).
fn focus_action(node: &super::UiNode) -> Option<ActionId> {
    node.on_click.or(node.on_drag)
}

impl UiArena {
    /// Rebuilds [`Self::focus_order`] from clickable nodes with `tab_stop == true`.
    ///
    /// Traverses in document tree DFS pre-order from [`Self::focus_trap_root`] (when set)
    /// or [`Self::root_node`], falling back to allocation order when no root is recorded.
    pub fn rebuild_focus_order(&mut self) {
        self.focus_order.clear();
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        if let Some(root) = self.focus_trap_root.or(self.root_node) {
            self.collect_focusable(root, true, &mut seen, &mut out);
        } else {
            for (id, n) in self.nodes.iter().enumerate() {
                if let Some(act) = focus_action(n)
                    && n.style.tab_stop
                    && n.effective_opacity > 0.01
                    && seen.insert(act)
                {
                    out.push(id);
                }
            }
        }
        self.focus_order = out;
        // Drop stale focus when the action disappeared this frame.
        if let Some(act) = self.keyboard_focus_action
            && !self
                .focus_order
                .iter()
                .any(|&id| focus_action(&self.nodes[id]) == Some(act))
            && !self.is_action_in_scope(act)
        {
            self.keyboard_focus_action = None;
            self.keyboard_focus_visible = false;
        }
    }

    /// Pins `Tab` cycling to clickable descendants of `root` (e.g. a modal, drawer, or menu).
    ///
    /// Multiple nested traps may be registered in the same frame; the arena reconciles them
    /// orders them outermost-to-innermost so the innermost layer owns Tab and Esc and restores
    /// focus to the enclosing trap when it closes (#201).
    pub fn set_focus_trap(&mut self, root: NodeId) {
        if !self.frame_focus_traps.iter().any(|&(r, _)| r == root) {
            self.frame_focus_traps.push((root, None));
        }
        self.focus_trap_root = Some(root);
    }

    /// Registers the `Escape` dismiss action while an overlay owns the keyboard.
    pub fn set_modal_dismiss(&mut self, action: impl Into<super::Action>) {
        let id = action.into().id();
        if let Some((_, dismiss)) = self.frame_focus_traps.last_mut()
            && dismiss.is_none()
        {
            *dismiss = Some(id);
        }
        self.modal_dismiss_action = Some(id);
    }

    /// Marks that a focused text field owns `Space` / character input this frame.
    pub fn set_text_capture(&mut self, capture: bool) {
        self.text_capture = capture;
    }

    /// Moves keyboard focus to the next focusable control (wraps), syncs auto text fields,
    /// scrolls the target into view, and shows the keyboard focus ring.
    pub fn focus_next(&mut self) {
        self.rebuild_focus_order();
        if self.focus_order.is_empty() {
            self.keyboard_focus_action = None;
            self.keyboard_focus_visible = false;
            self.auto_field_focus = None;
            return;
        }
        let idx = self.focus_index().map(|i| (i + 1) % self.focus_order.len());
        let next = idx.unwrap_or(0);
        self.set_focus_to_node(self.focus_order[next], true);
    }

    /// Moves keyboard focus to the previous focusable control (wraps), syncs auto text fields,
    /// scrolls the target into view, and shows the keyboard focus ring.
    pub fn focus_prev(&mut self) {
        self.rebuild_focus_order();
        if self.focus_order.is_empty() {
            self.keyboard_focus_action = None;
            self.keyboard_focus_visible = false;
            self.auto_field_focus = None;
            return;
        }
        let len = self.focus_order.len();
        let idx = self
            .focus_index()
            .map(|i| if i == 0 { len - 1 } else { i - 1 });
        let prev = idx.unwrap_or(len - 1);
        self.set_focus_to_node(self.focus_order[prev], true);
    }

    /// Routes an arrow / `Home` / `End` key when the focused node (or active focus trap)
    /// belongs to a matching [`FocusNav`] container.
    pub fn focus_group_key(&mut self, key: NamedKey) -> FocusGroupStep {
        self.focus_group_key_inner(key, false)
    }

    pub(super) fn focus_group_key_inner(&mut self, key: NamedKey, shift: bool) -> FocusGroupStep {
        if !matches!(
            key,
            NamedKey::ArrowUp
                | NamedKey::ArrowDown
                | NamedKey::ArrowLeft
                | NamedKey::ArrowRight
                | NamedKey::Home
                | NamedKey::End
                | NamedKey::PageUp
                | NamedKey::PageDown
        ) {
            return FocusGroupStep::Unhandled;
        }
        let search_root = self.focus_trap_root.or(self.root_node);
        let focused_node = self.focused_node_in_scope();

        // 1. Walk ancestors of the currently focused node (innermost first) for a matching group.
        let group = focused_node
            .and_then(|target| {
                let root = search_root?;
                let mut path = Vec::new();
                if self.find_node_path(root, target, &mut path) {
                    let mut parents = path.iter().rev().skip(1).copied();
                    parents.find(|&id| {
                        let nav = self.nodes[id].style.focus_nav;
                        nav.is_some_and(|n| n.accepts(key))
                    })
                } else {
                    None
                }
            })
            // 2. Fallback: when a focus trap (e.g. DropdownMenu / ContextMenu) just opened via
            // pointer click and has no focused item yet, enter its first matching FocusNav group.
            .or_else(|| {
                let trap = self.focus_trap_root?;
                self.find_first_focus_group(trap, key)
            });

        let Some(group_id) = group else {
            return FocusGroupStep::Unhandled;
        };

        let mut seen = HashSet::new();
        let mut items = Vec::new();
        self.collect_focusable(group_id, false, &mut seen, &mut items);
        if items.is_empty() {
            return FocusGroupStep::Unhandled;
        }

        let current_idx = self.keyboard_focus_action.and_then(|act| {
            items
                .iter()
                .position(|&id| focus_action(&self.nodes[id]) == Some(act))
        });

        let len = items.len();
        let next_idx = if let Some(FocusNav::Grid(cols)) = self.nodes[group_id].style.focus_nav {
            let spec = self.focus_grids.get(&group_id).copied().unwrap_or_default();
            match grid::grid_step(key, shift, cols, len, current_idx, spec) {
                grid::GridStep::Index(idx) => idx,
                grid::GridStep::Page(act) => return FocusGroupStep::MovedAndActivate(act),
                grid::GridStep::Unhandled => return FocusGroupStep::Unhandled,
            }
        } else {
            match key {
                NamedKey::Home => 0,
                NamedKey::End => len - 1,
                NamedKey::ArrowRight | NamedKey::ArrowDown => {
                    current_idx.map_or(0, |i| (i + 1) % len)
                }
                NamedKey::ArrowLeft | NamedKey::ArrowUp => {
                    current_idx.map_or(len - 1, |i| if i == 0 { len - 1 } else { i - 1 })
                }
                _ => return FocusGroupStep::Unhandled,
            }
        };

        let target_node = items[next_idx];
        let Some(act) = focus_action(&self.nodes[target_node]) else {
            return FocusGroupStep::Unhandled;
        };
        let activate = self.nodes[group_id].style.focus_nav_activate;
        self.set_focus_to_node(target_node, true);
        if activate {
            FocusGroupStep::MovedAndActivate(act)
        } else {
            FocusGroupStep::Moved(act)
        }
    }

    /// Scrolls any ancestor scroll containers so the currently focused node is visible.
    pub fn reveal_focused_node(&mut self) {
        let (Some(root), Some(target)) = (self.root_node, self.focused_node_in_scope()) else {
            return;
        };
        let mut path = Vec::new();
        if !self.find_node_path(root, target, &mut path) {
            return;
        }
        let tb = self.nodes[target].computed_bounds;
        if tb.width <= 0.0 && tb.height <= 0.0 {
            return;
        }
        let mut scroll_updates_y: Vec<(u64, f32)> = Vec::new();
        let mut scroll_updates_x: Vec<(u64, f32)> = Vec::new();

        for &anc_id in path.iter().take(path.len().saturating_sub(1)) {
            let anc = &self.nodes[anc_id];
            let b = anc.computed_bounds;
            let pad = anc.style.padding;
            if let Some(sid) = anc.style.scroll_id
                && anc.max_scroll_y > 0.5
            {
                let top = b.y + pad.top + REVEAL_MARGIN;
                let bot = b.y + b.height - pad.bottom - REVEAL_MARGIN;
                let delta = if tb.y < top {
                    tb.y - top
                } else if tb.y + tb.height > bot {
                    (tb.y + tb.height) - bot
                } else {
                    0.0
                };
                if delta.abs() > 0.5 {
                    let next = (anc.scroll_offset_y + delta).clamp(0.0, anc.max_scroll_y);
                    scroll_updates_y.push((sid, next));
                }
            }
            if let Some(sid) = anc.style.scroll_x_id
                && anc.max_scroll_x > 0.5
            {
                let left = b.x + pad.left + REVEAL_MARGIN;
                let right = b.x + b.width - pad.right - REVEAL_MARGIN;
                let delta = if tb.x < left {
                    tb.x - left
                } else if tb.x + tb.width > right {
                    (tb.x + tb.width) - right
                } else {
                    0.0
                };
                if delta.abs() > 0.5 {
                    let next = (anc.scroll_offset_x + delta).clamp(0.0, anc.max_scroll_x);
                    scroll_updates_x.push((sid, next));
                }
            }
        }
        for (sid, next) in scroll_updates_y {
            self.set_scroll_offset(sid, next);
        }
        for (sid, next) in scroll_updates_x {
            self.set_scroll_offset_x(sid, next);
        }
    }

    /// Returns the `on_click` action of the focused control, if any.
    #[must_use]
    pub fn focused_action(&self) -> Option<ActionId> {
        self.keyboard_focus_action
    }

    /// Returns `true` when focus was entered via keyboard navigation (`:focus-visible`).
    #[must_use]
    pub fn is_keyboard_focus_visible(&self) -> bool {
        self.keyboard_focus_visible && self.keyboard_focus_action.is_some()
    }

    /// Explicitly toggles whether the global focus ring should be drawn.
    pub fn set_keyboard_focus_visible(&mut self, visible: bool) {
        self.keyboard_focus_visible = visible && self.keyboard_focus_action.is_some();
    }

    /// Pins keyboard focus to a clickable [`ActionId`] (e.g. programmatic focus).
    pub fn set_keyboard_focus_action(&mut self, action: Option<ActionId>) {
        self.keyboard_focus_action = action;
        if action.is_none() {
            self.keyboard_focus_visible = false;
        }
    }

    /// Updates focus position after a pointer click without drawing the keyboard focus ring
    /// (matching CSS `:focus-visible` ergonomics).
    pub fn set_pointer_focus_action(&mut self, action: Option<ActionId>) {
        self.keyboard_focus_action = action;
        self.keyboard_focus_visible = false;
    }

    /// Applies a subtle theme-coloured outline on the keyboard-focused node (`:focus-visible`)
    /// and reconciles focus-trap open/close restoration.
    ///
    /// Skips drawing when focus came from a pointer click or when the node already defines
    /// an explicit [`Outline`].
    pub fn apply_keyboard_focus_ring(&mut self, color: Rgba) {
        let soft = color.with_alpha((color.a * FOCUS_OUTLINE_ALPHA).clamp(0.0, 1.0));
        self.apply_keyboard_focus_ring_styled(FOCUS_OUTLINE_W, FOCUS_OUTLINE_OFFSET, soft);
    }

    /// Applies a custom-width/offset outline on the keyboard-focused node (`:focus-visible`).
    pub fn apply_keyboard_focus_ring_styled(&mut self, width: f32, offset: f32, color: Rgba) {
        self.reconcile_focus_trap();
        self.rebuild_focus_order();
        if !self.keyboard_focus_visible || width <= 0.0 {
            return;
        }
        let Some(node_id) = self.focused_node_in_scope() else {
            return;
        };
        if self.nodes[node_id].style.outline.is_none() {
            self.nodes[node_id].style.outline = Some(Outline::new(width, offset, color));
        }
    }

    fn reconcile_focus_trap(&mut self) {
        // Order traps outermost → innermost: an ancestor always precedes its
        // descendant; unrelated overlays order by `effective_z`.
        if self.frame_focus_traps.len() > 1 {
            let mut traps = std::mem::take(&mut self.frame_focus_traps);
            traps.sort_by(|&(a, _), &(b, _)| {
                let mut path = Vec::new();
                if self.find_node_path(a, b, &mut path) {
                    return std::cmp::Ordering::Less;
                }
                path.clear();
                if self.find_node_path(b, a, &mut path) {
                    return std::cmp::Ordering::Greater;
                }
                let za = self.nodes.get(a).map_or(0, |n| n.effective_z);
                let zb = self.nodes.get(b).map_or(0, |n| n.effective_z);
                za.cmp(&zb)
            });
            self.frame_focus_traps = traps;
        }
        if let Some(&(innermost, _)) = self.frame_focus_traps.last() {
            self.focus_trap_root = Some(innermost);
            if let Some(dismiss) = self.frame_focus_traps.iter().rev().find_map(|&(_, d)| d) {
                self.modal_dismiss_action = Some(dismiss);
            }
        }

        let depth = self.frame_focus_traps.len();
        if depth > self.focus_trap_stack.len() {
            let prev = self
                .keyboard_focus_action
                .map(|a| (a, self.keyboard_focus_visible));
            self.focus_trap_stack.push(prev);
            while self.focus_trap_stack.len() < depth {
                self.focus_trap_stack.push(None);
            }
            if let Some(trap_root) = self.focus_trap_root {
                let mut seen = HashSet::new();
                let mut trapped = Vec::new();
                self.collect_focusable(trap_root, true, &mut seen, &mut trapped);

                let already_inside = self.keyboard_focus_action.is_some_and(|act| {
                    trapped
                        .iter()
                        .any(|&id| focus_action(&self.nodes[id]) == Some(act))
                });
                if !already_inside {
                    if let Some(key) = self.auto_field_focus
                        && trapped.iter().any(|&id| {
                            focus_action(&self.nodes[id]) == Some(auto_field_action(key))
                        })
                    {
                        self.keyboard_focus_action = Some(auto_field_action(key));
                    } else if self.keyboard_focus_visible
                        && let Some(&first) = trapped.first()
                    {
                        self.set_focus_to_node(first, true);
                    } else {
                        self.keyboard_focus_action = None;
                        self.keyboard_focus_visible = false;
                        self.auto_field_focus = None;
                    }
                }
            }
        } else if depth < self.focus_trap_stack.len() {
            if depth == 0 {
                self.context_menu_anchor = None;
            }
            let mut restored = None;
            while self.focus_trap_stack.len() > depth {
                restored = self.focus_trap_stack.pop().flatten();
            }
            self.rebuild_focus_order();
            if let Some((prev_act, prev_vis)) = restored {
                if self
                    .focus_order
                    .iter()
                    .any(|&id| focus_action(&self.nodes[id]) == Some(prev_act))
                {
                    self.keyboard_focus_action = Some(prev_act);
                    self.keyboard_focus_visible = prev_vis;
                    self.auto_field_focus =
                        auto_field_of(prev_act).filter(|k| self.auto_fields.contains_key(k));
                } else if depth > 0
                    && let Some(&first) = self.focus_order.first()
                {
                    self.set_focus_to_node(first, prev_vis);
                }
            }
        }
    }

    fn set_focus_to_node(&mut self, node_id: NodeId, visible: bool) {
        let act = self.nodes.get(node_id).and_then(focus_action);
        self.keyboard_focus_action = act;
        self.keyboard_focus_visible = visible && act.is_some();
        if let Some(key) = act.and_then(auto_field_of)
            && self.auto_fields.contains_key(&key)
        {
            self.auto_field_focus = Some(key);
        } else {
            self.auto_field_focus = None;
        }
        self.reveal_focused_node();
    }

    fn collect_focusable(
        &self,
        node_id: NodeId,
        respect_tab_stop: bool,
        seen: &mut HashSet<ActionId>,
        out: &mut Vec<NodeId>,
    ) {
        let Some(node) = self.nodes.get(node_id) else {
            return;
        };
        if node.effective_opacity <= 0.01 {
            return;
        }
        if let Some(act) = focus_action(node)
            && (!respect_tab_stop || node.style.tab_stop)
            && seen.insert(act)
        {
            out.push(node_id);
        }
        for &child in &node.children {
            self.collect_focusable(child, respect_tab_stop, seen, out);
        }
    }

    fn find_node_path(&self, cur: NodeId, target: NodeId, path: &mut Vec<NodeId>) -> bool {
        path.push(cur);
        if cur == target {
            return true;
        }
        if let Some(node) = self.nodes.get(cur) {
            for &child in &node.children {
                if self.find_node_path(child, target, path) {
                    return true;
                }
            }
        }
        path.pop();
        false
    }

    fn find_first_focus_group(&self, cur: NodeId, key: NamedKey) -> Option<NodeId> {
        let node = self.nodes.get(cur)?;
        if node.effective_opacity <= 0.01 {
            return None;
        }
        if node.style.focus_nav.is_some_and(|n| n.accepts(key)) {
            return Some(cur);
        }
        for &child in &node.children {
            if let Some(found) = self.find_first_focus_group(child, key) {
                return Some(found);
            }
        }
        None
    }

    pub(super) fn focused_node_in_scope(&self) -> Option<NodeId> {
        let act = self.keyboard_focus_action?;
        if let Some(&id) = self
            .focus_order
            .iter()
            .find(|&&id| self.nodes.get(id).and_then(focus_action) == Some(act))
        {
            return Some(id);
        }
        // Fallback for clickable nodes with `tab_stop == false` inside the active scope.
        let scope = self.focus_trap_root.or(self.root_node);
        if let Some(root) = scope {
            let mut seen = HashSet::new();
            let mut all = Vec::new();
            self.collect_focusable(root, false, &mut seen, &mut all);
            return all
                .into_iter()
                .find(|&id| focus_action(&self.nodes[id]) == Some(act));
        }
        (0..self.nodes.len()).find(|&id| focus_action(&self.nodes[id]) == Some(act))
    }

    fn is_action_in_scope(&self, act: ActionId) -> bool {
        let Some(root) = self.focus_trap_root.or(self.root_node) else {
            return self.nodes.iter().any(|n| focus_action(n) == Some(act));
        };
        let mut seen = HashSet::new();
        let mut all = Vec::new();
        self.collect_focusable(root, false, &mut seen, &mut all);
        all.iter()
            .any(|&id| focus_action(&self.nodes[id]) == Some(act))
    }

    fn focus_index(&self) -> Option<usize> {
        let act = self.keyboard_focus_action?;
        self.focus_order
            .iter()
            .position(|&id| self.nodes.get(id).and_then(focus_action) == Some(act))
    }
}

#[cfg(test)]
#[path = "arena_focus_tests.rs"]
mod tests;
