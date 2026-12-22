//! 2D grid roving focus (`FocusNav::Grid(cols)`) with row-scoped `Home`/`End`,
//! boundary paging (`Arrow*` past start/end), and `PageUp`/`PageDown` (+ `Shift`) (#211).

use winit::keyboard::NamedKey;

use super::{ActionId, FocusGroupStep, NodeId, UiArena};

/// What a focused action's key binding does (#217).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyBinding {
    /// Dispatches an action (submenu open, Backspace chip removal, TreeView rename).
    Dispatch(ActionId),
    /// Moves keyboard focus to another action (TreeView parent / first child).
    Focus(ActionId),
}

/// Per-focused-action key bindings and Shift-click alternates held by [`UiArena`].
#[derive(Debug, Default)]
pub(crate) struct KeyBindings {
    /// `(focused action, key)` → binding.
    pub(crate) keys: std::collections::HashMap<(ActionId, NamedKey), KeyBinding>,
    /// Plain action → action fired while Shift is held.
    pub(crate) shift: std::collections::HashMap<ActionId, ActionId>,
}

impl KeyBindings {
    /// Removes every binding (start of a frame).
    pub(crate) fn clear(&mut self) {
        self.keys.clear();
        self.shift.clear();
    }
}

/// Optional grid-boundary and paging actions for a [`super::FocusNav::Grid`] container (#211).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FocusGridSpec {
    /// Number of leading empty slots before the first focusable cell
    /// (e.g. `start_wd` in a month [`Calendar`](https://docs.rs/eayui-components)).
    pub leading_offset: usize,
    /// Action fired on `PageUp` or when `ArrowLeft`/`ArrowUp` moves before the first cell.
    pub on_prev_page: Option<ActionId>,
    /// Action fired on `PageDown` or when `ArrowRight`/`ArrowDown` moves past the last cell.
    pub on_next_page: Option<ActionId>,
    /// Action fired on `Shift+PageUp` (e.g. previous year in a calendar).
    pub on_prev_major: Option<ActionId>,
    /// Action fired on `Shift+PageDown` (e.g. next year in a calendar).
    pub on_next_major: Option<ActionId>,
    /// `true` when horizontal arrows run right-to-left (`ArrowLeft` advances, `ArrowRight` retreats).
    pub rtl: bool,
}

/// Outcome of computing a 2D grid navigation step.
pub(super) enum GridStep {
    /// Move focus to `items[idx]`.
    Index(usize),
    /// Fire a boundary or paging action (e.g. switch month/year).
    Page(ActionId),
    /// Key was not handled by this grid.
    Unhandled,
}

pub(super) fn grid_step(
    key: NamedKey,
    shift: bool,
    cols: usize,
    len: usize,
    current_idx: Option<usize>,
    spec: FocusGridSpec,
) -> GridStep {
    let cols = cols.max(1);
    if len == 0 {
        return GridStep::Unhandled;
    }

    match key {
        NamedKey::PageUp => {
            let act = if shift {
                spec.on_prev_major.or(spec.on_prev_page)
            } else {
                spec.on_prev_page
            };
            return act.map_or(GridStep::Unhandled, GridStep::Page);
        }
        NamedKey::PageDown => {
            let act = if shift {
                spec.on_next_major.or(spec.on_next_page)
            } else {
                spec.on_next_page
            };
            return act.map_or(GridStep::Unhandled, GridStep::Page);
        }
        _ => {}
    }

    let Some(i) = current_idx else {
        return match key {
            NamedKey::Home | NamedKey::ArrowRight | NamedKey::ArrowDown => GridStep::Index(0),
            NamedKey::End | NamedKey::ArrowLeft | NamedKey::ArrowUp => GridStep::Index(len - 1),
            _ => GridStep::Unhandled,
        };
    };

    let forward = if spec.rtl {
        NamedKey::ArrowLeft
    } else {
        NamedKey::ArrowRight
    };
    let backward = if spec.rtl {
        NamedKey::ArrowRight
    } else {
        NamedKey::ArrowLeft
    };

    if key == forward {
        if i + 1 < len {
            GridStep::Index(i + 1)
        } else if let Some(act) = spec.on_next_page {
            GridStep::Page(act)
        } else {
            GridStep::Index(0)
        }
    } else if key == backward {
        if i > 0 {
            GridStep::Index(i - 1)
        } else if let Some(act) = spec.on_prev_page {
            GridStep::Page(act)
        } else {
            GridStep::Index(len - 1)
        }
    } else if key == NamedKey::ArrowDown {
        if i + cols < len {
            GridStep::Index(i + cols)
        } else if let Some(act) = spec.on_next_page {
            GridStep::Page(act)
        } else {
            GridStep::Index(len - 1)
        }
    } else if key == NamedKey::ArrowUp {
        if i >= cols {
            GridStep::Index(i - cols)
        } else if let Some(act) = spec.on_prev_page {
            GridStep::Page(act)
        } else {
            GridStep::Index(0)
        }
    } else if key == NamedKey::Home {
        let slot = spec.leading_offset + i;
        let row_start = (slot / cols) * cols;
        GridStep::Index(row_start.saturating_sub(spec.leading_offset).min(len - 1))
    } else if key == NamedKey::End {
        let slot = spec.leading_offset + i;
        let row_end = (slot / cols) * cols + (cols - 1);
        GridStep::Index(row_end.saturating_sub(spec.leading_offset).min(len - 1))
    } else {
        GridStep::Unhandled
    }
}

impl UiArena {
    /// Registers [`FocusGridSpec`] metadata for a [`super::FocusNav::Grid`] container node.
    pub fn bind_focus_grid(&mut self, node: NodeId, spec: FocusGridSpec) {
        self.focus_grids.insert(node, spec);
    }

    /// Routes an arrow / `Home` / `End` / `PageUp` / `PageDown` key with `shift` modifier
    /// through any matching [`super::FocusNav`] container.
    pub fn focus_group_key_mod(&mut self, key: NamedKey, shift: bool) -> FocusGroupStep {
        self.focus_group_key_inner(key, shift)
    }

    /// Binds `key` to dispatch `fire_action` while `focused_action` has keyboard focus
    /// (used for submenu Right/Left and MultiSelect Backspace).
    pub fn bind_focus_key(
        &mut self,
        focused_action: ActionId,
        key: NamedKey,
        fire_action: ActionId,
    ) {
        self.focus_key_bindings
            .keys
            .insert((focused_action, key), KeyBinding::Dispatch(fire_action));
    }

    /// Binds `key` to move keyboard focus to `target` while `focused_action` has focus
    /// (TreeView Right into children and Left to the parent row, #217).
    pub fn bind_focus_key_focus(
        &mut self,
        focused_action: ActionId,
        key: NamedKey,
        target: ActionId,
    ) {
        self.focus_key_bindings
            .keys
            .insert((focused_action, key), KeyBinding::Focus(target));
    }

    /// Returns the binding for `key` on the currently focused node, if any.
    #[must_use]
    pub fn focus_key_binding(&self, key: NamedKey) -> Option<KeyBinding> {
        let act = self.keyboard_focus_action?;
        self.focus_key_bindings.keys.get(&(act, key)).copied()
    }

    /// Makes `shifted` fire instead of `plain` while Shift is held when `plain` is activated
    /// (Shift-click range selection, #213). The app receives the shifted message.
    pub fn bind_shift_alternate(&mut self, plain: ActionId, shifted: ActionId) {
        self.focus_key_bindings.shift.insert(plain, shifted);
    }

    /// Returns the Shift alternate of `action` when `shift` is held, otherwise `action`.
    #[must_use]
    pub fn shift_alternate(&self, action: ActionId, shift: bool) -> ActionId {
        if shift {
            self.focus_key_bindings
                .shift
                .get(&action)
                .copied()
                .unwrap_or(action)
        } else {
            action
        }
    }

    /// Nearest [`super::FocusNav`] container that holds the focused node, else the focus trap,
    /// else the root. Typeahead searches this scope (#217).
    fn typeahead_scope(&self) -> Option<NodeId> {
        if let (Some(root), Some(focused)) = (self.root_node, self.focused_node_in_scope()) {
            let mut path = Vec::new();
            if self.path_to(root, focused, &mut path)
                && let Some(&nav) = path
                    .iter()
                    .rev()
                    .find(|&&n| self.nodes[n].style.focus_nav.is_some())
            {
                return Some(nav);
            }
        }
        self.focus_trap_root.or(self.root_node)
    }

    /// Fills `path` with the ids from `cur` down to `target`; `false` when `target` is not below `cur`.
    fn path_to(&self, cur: NodeId, target: NodeId, path: &mut Vec<NodeId>) -> bool {
        path.push(cur);
        if cur == target {
            return true;
        }
        if let Some(node) = self.nodes.get(cur) {
            for &child in &node.children {
                if self.path_to(child, target, path) {
                    return true;
                }
            }
        }
        path.pop();
        false
    }

    /// Jumps keyboard focus inside an active focus trap (e.g. an open menu) to the next
    /// focusable item whose accessible label starts with `ch` (case-insensitive).
    pub fn focus_group_typeahead(&mut self, ch: char) -> Option<ActionId> {
        if !ch.is_alphanumeric() {
            return None;
        }
        let scope = self.typeahead_scope()?;
        let mut seen = std::collections::HashSet::new();
        let mut items = Vec::new();
        self.collect_focusable(scope, false, &mut seen, &mut items);
        if items.is_empty() {
            return None;
        }
        let cur = self.keyboard_focus_action.and_then(|act| {
            items
                .iter()
                .position(|&id| self.nodes[id].on_click == Some(act))
        });
        let start = cur.map_or(0, |i| (i + 1) % items.len());
        let needle = ch.to_lowercase().next()?;
        for offset in 0..items.len() {
            let id = items[(start + offset) % items.len()];
            let label = self.nodes[id]
                .accessible
                .as_ref()
                .map(|a| a.label.as_str())
                .unwrap_or("");
            if label.chars().next().and_then(|c| c.to_lowercase().next()) == Some(needle)
                && let Some(act) = self.nodes[id].on_click
            {
                self.keyboard_focus_action = Some(act);
                self.keyboard_focus_visible = true;
                return Some(act);
            }
        }
        None
    }
}
