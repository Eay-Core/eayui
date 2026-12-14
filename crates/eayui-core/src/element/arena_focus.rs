//! Keyboard focus order for clickable nodes (Tab / Shift+Tab / Enter / Space).

use super::{ActionId, NodeId, Outline, UiArena};
use crate::theme::Rgba;

/// Default focus-ring stroke width in logical pixels.
const FOCUS_OUTLINE_W: f32 = 1.5;
/// Gap between node edge and focus ring.
const FOCUS_OUTLINE_OFFSET: f32 = 1.0;
/// Opacity multiplier applied to the global keyboard focus ring so it stays crisp without glaring.
const FOCUS_OUTLINE_ALPHA: f32 = 0.65;

impl UiArena {
    /// Rebuilds [`Self::focus_order`] from nodes that currently have `on_click`.
    ///
    /// Uses allocation order (document order for this immediate-mode frame).
    /// When [`Self::focus_trap_root`] is set, only descendants of that root are included.
    pub fn rebuild_focus_order(&mut self) {
        self.focus_order.clear();
        let trap = self.focus_trap_root;
        for id in 0..self.nodes.len() {
            if self.nodes[id].on_click.is_none() {
                continue;
            }
            if let Some(root) = trap
                && !self.is_descendant(root, id)
            {
                continue;
            }
            self.focus_order.push(id);
        }
        // Drop stale focus when the action disappeared this frame.
        if let Some(act) = self.keyboard_focus_action
            && !self
                .focus_order
                .iter()
                .any(|&id| self.nodes[id].on_click == Some(act))
        {
            self.keyboard_focus_action = None;
            self.keyboard_focus_visible = false;
        }
    }

    /// Pins Tab cycling to clickable descendants of `root` (e.g. a modal panel).
    pub fn set_focus_trap(&mut self, root: NodeId) {
        self.focus_trap_root = Some(root);
    }

    /// Registers the Escape dismiss action while an overlay owns the keyboard.
    pub fn set_modal_dismiss(&mut self, action: ActionId) {
        self.modal_dismiss_action = Some(action);
    }

    /// Marks that a focused text field owns Space / character input this frame.
    pub fn set_text_capture(&mut self, capture: bool) {
        self.text_capture = capture;
    }

    /// Moves keyboard focus to the next clickable control (wraps) and shows the focus ring.
    pub fn focus_next(&mut self) {
        self.rebuild_focus_order();
        if self.focus_order.is_empty() {
            self.keyboard_focus_action = None;
            self.keyboard_focus_visible = false;
            return;
        }
        let idx = self.focus_index().map(|i| (i + 1) % self.focus_order.len());
        let next = idx.unwrap_or(0);
        self.keyboard_focus_action = self.nodes[self.focus_order[next]].on_click;
        self.keyboard_focus_visible = self.keyboard_focus_action.is_some();
    }

    /// Moves keyboard focus to the previous clickable control (wraps) and shows the focus ring.
    pub fn focus_prev(&mut self) {
        self.rebuild_focus_order();
        if self.focus_order.is_empty() {
            self.keyboard_focus_action = None;
            self.keyboard_focus_visible = false;
            return;
        }
        let len = self.focus_order.len();
        let idx = self
            .focus_index()
            .map(|i| if i == 0 { len - 1 } else { i - 1 });
        let prev = idx.unwrap_or(len - 1);
        self.keyboard_focus_action = self.nodes[self.focus_order[prev]].on_click;
        self.keyboard_focus_visible = self.keyboard_focus_action.is_some();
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

    /// Applies a subtle theme-coloured outline on the keyboard-focused node (`:focus-visible`).
    ///
    /// Skips drawing when focus came from a pointer click or when the node already defines
    /// an explicit [`Outline`].
    pub fn apply_keyboard_focus_ring(&mut self, color: Rgba) {
        let soft = color.with_alpha((color.a * FOCUS_OUTLINE_ALPHA).clamp(0.0, 1.0));
        self.apply_keyboard_focus_ring_styled(FOCUS_OUTLINE_W, FOCUS_OUTLINE_OFFSET, soft);
    }

    /// Applies a custom-width/offset outline on the keyboard-focused node (`:focus-visible`).
    pub fn apply_keyboard_focus_ring_styled(&mut self, width: f32, offset: f32, color: Rgba) {
        self.rebuild_focus_order();
        if !self.keyboard_focus_visible || width <= 0.0 {
            return;
        }
        let Some(act) = self.keyboard_focus_action else {
            return;
        };
        for &id in &self.focus_order {
            if self.nodes[id].on_click == Some(act) {
                if self.nodes[id].style.outline.is_none() {
                    self.nodes[id].style.outline = Some(Outline::new(width, offset, color));
                }
                break;
            }
        }
    }

    fn focus_index(&self) -> Option<usize> {
        let act = self.keyboard_focus_action?;
        self.focus_order
            .iter()
            .position(|&id| self.nodes.get(id).and_then(|n| n.on_click) == Some(act))
    }

    fn is_descendant(&self, ancestor: NodeId, node: NodeId) -> bool {
        if node == ancestor {
            return true;
        }
        let Some(n) = self.nodes.get(ancestor) else {
            return false;
        };
        n.children
            .iter()
            .any(|&child| self.is_descendant(child, node))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::div;

    #[test]
    fn tab_should_cycle_clickable_actions_and_enter_returns_focus() {
        let mut arena = UiArena::default();
        let _a = div().on_click(10).build(&mut arena);
        let _b = div().on_click(20).build(&mut arena);
        let _c = div().on_click(30).build(&mut arena);
        let _skip = div().build(&mut arena);

        arena.focus_next();
        assert_eq!(arena.focused_action(), Some(10));
        assert!(arena.is_keyboard_focus_visible());
        arena.focus_next();
        assert_eq!(arena.focused_action(), Some(20));
        arena.focus_next();
        assert_eq!(arena.focused_action(), Some(30));
        arena.focus_next();
        assert_eq!(arena.focused_action(), Some(10));

        arena.focus_prev();
        assert_eq!(arena.focused_action(), Some(30));

        arena.apply_keyboard_focus_ring(Rgba::hex(0xFFFFFF));
        let focused = arena
            .focus_order
            .iter()
            .copied()
            .find(|&id| arena.nodes[id].on_click == Some(30))
            .expect("focused node");
        assert!(arena.nodes[focused].style.outline.is_some());
    }

    #[test]
    fn pointer_focus_should_suppress_keyboard_focus_ring() {
        let mut arena = UiArena::default();
        let btn = div().on_click(10).build(&mut arena);

        arena.set_pointer_focus_action(Some(10));
        assert_eq!(arena.focused_action(), Some(10));
        assert!(!arena.is_keyboard_focus_visible());

        arena.apply_keyboard_focus_ring(Rgba::hex(0xFFFFFF));
        assert!(arena.nodes[btn].style.outline.is_none());
    }

    #[test]
    fn focus_trap_should_limit_tab_cycle_to_descendants() {
        let mut arena = UiArena::default();
        let outside = div().on_click(1).build(&mut arena);
        let inner_a = div().on_click(10).build(&mut arena);
        let inner_b = div().on_click(20).build(&mut arena);
        let trap = div().children([inner_a, inner_b]).build(&mut arena);
        let _ = outside;

        arena.set_focus_trap(trap);
        arena.focus_next();
        assert_eq!(arena.focused_action(), Some(10));
        arena.focus_next();
        assert_eq!(arena.focused_action(), Some(20));
        arena.focus_next();
        assert_eq!(arena.focused_action(), Some(10));
    }
}
