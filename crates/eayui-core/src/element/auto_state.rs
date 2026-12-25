//! Uncontrolled ("auto") widget state: when a component is built without app
//! actions it keeps its bool / integer / ratio state here and gets reserved
//! actions that the runner applies directly, so toggles, steppers, pagers and
//! sliders work out of the box. Apps that pass their own actions are unaffected.
//!
//! Action layout: `[16-bit tag][32-bit key][16-bit payload]`.

use super::{ActionId, UiArena};

const TAG_SHIFT: u32 = 48;
const TAG_TOGGLE: u64 = 0xA0F1;
const TAG_SET: u64 = 0xA0F2;
const TAG_STEP: u64 = 0xA0F3;
const TAG_DRAG: u64 = 0xA0F4;
const KEY_MASK: u64 = 0xFFFF_FFFF;

/// Placeholder action meaning "no app handler": components given this (or no
/// action) keep their own state in the arena instead. Apps never receive it
/// from those components.
pub const AUTO_ACTION: ActionId = u64::MAX;

const fn pack(tag: u64, key: u64, payload: u16) -> ActionId {
    (tag << TAG_SHIFT) | ((key & KEY_MASK) << 16) | payload as u64
}

const fn unpack(action: ActionId) -> (u64, u64, u16) {
    (
        action >> TAG_SHIFT,
        (action >> 16) & KEY_MASK,
        action as u16,
    )
}

/// Click action that flips auto bool `key` (see [`UiArena::auto_bool`]).
#[must_use]
pub const fn auto_toggle_action(key: u64) -> ActionId {
    pack(TAG_TOGGLE, key, 0)
}

/// Click action that sets auto integer `key` to `value` (see [`UiArena::auto_int`]).
#[must_use]
pub const fn auto_set_action(key: u64, value: u16) -> ActionId {
    pack(TAG_SET, key, value)
}

/// Click action that adds `delta` to auto integer `key`, clamped to its range.
#[must_use]
pub const fn auto_step_action(key: u64, delta: i16) -> ActionId {
    pack(TAG_STEP, key, delta as u16)
}

/// Drag action that writes the pointer ratio `0..=1` into auto float `key`.
#[must_use]
pub const fn auto_drag_action(key: u64) -> ActionId {
    pack(TAG_DRAG, key, 0)
}

/// Sets auto integer `key` to `value` where a component wants a message: `.on_select(…)` and the
/// other setters that take `Fn(usize) -> impl Message`. The arena applies it, like
/// [`auto_set_action`], and the app never sees it.
///
/// ```
/// use eayui_core::{AutoSet, auto_set_action, indexed};
///
/// let base = indexed(|i| AutoSet { key: 7, value: i });
/// assert_eq!(base + 2, auto_set_action(7, 2));
/// ```
///
/// A component adds the index to the first action, so `value` must grow by one with the index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AutoSet {
    /// The key given to [`UiArena::auto_int`].
    pub key: u64,
    /// The new value.
    pub value: usize,
}

impl super::Message for AutoSet {}

impl UiArena {
    /// Stable 32-bit key for the next uncontrolled widget built from `seed` this
    /// frame; repeated seeds get distinct keys by occurrence order.
    pub fn auto_state_key(&mut self, seed: u64) -> u64 {
        let seed = self.scoped_seed(seed);
        let n = self.auto_field_seen.entry(seed ^ 0x5157).or_insert(0);
        *n += 1;
        let mixed = seed ^ u64::from(*n).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        (mixed ^ (mixed >> 32)) & KEY_MASK
    }

    /// Bool state for `key`, seeded with `initial` on first sight.
    pub fn auto_bool(&mut self, key: u64, initial: bool) -> bool {
        self.touch_state(key & KEY_MASK);
        *self.auto_bools.entry(key & KEY_MASK).or_insert(initial)
    }

    /// Integer state for `key` (seeded with `initial`), kept within `min..=max`.
    pub fn auto_int(&mut self, key: u64, initial: i64, min: i64, max: i64) -> i64 {
        self.touch_state(key & KEY_MASK);
        let (min, max) = (min.min(max), max.max(min));
        let slot = self
            .auto_ints
            .entry(key & KEY_MASK)
            .or_insert((initial, min, max));
        slot.1 = min;
        slot.2 = max;
        slot.0 = slot.0.clamp(min, max);
        slot.0
    }

    /// Overwrites integer `key` (clamped to the range of its last [`Self::auto_int`] read).
    pub fn set_auto_int(&mut self, key: u64, value: i64) {
        self.touch_state(key & KEY_MASK);
        let slot = self
            .auto_ints
            .entry(key & KEY_MASK)
            .or_insert((value, i64::MIN, i64::MAX));
        slot.0 = value.clamp(slot.1, slot.2);
    }

    /// Ratio state `0..=1` for `key`, seeded with `initial`.
    pub fn auto_ratio(&mut self, key: u64, initial: f32) -> f32 {
        self.touch_state(key & KEY_MASK);
        *self
            .auto_ratios
            .entry(key & KEY_MASK)
            .or_insert(initial.clamp(0.0, 1.0))
    }

    /// Last ratio written to `key` by a drag (or [`Self::set_auto_ratio`]), if any.
    #[must_use]
    pub fn auto_ratio_value(&self, key: u64) -> Option<f32> {
        self.auto_ratios.get(&(key & KEY_MASK)).copied()
    }

    /// Overwrites ratio state `key`.
    pub fn set_auto_ratio(&mut self, key: u64, ratio: f32) {
        self.touch_state(key & KEY_MASK);
        self.auto_ratios
            .insert(key & KEY_MASK, ratio.clamp(0.0, 1.0));
    }

    /// Forgets the bools, integers, ratios and text fields with these keys, so the next read
    /// starts from its initial value: a "Reset" button for uncontrolled widgets.
    pub fn forget_auto_state(&mut self, keys: std::ops::Range<u64>) {
        for key in keys {
            self.auto_bools.remove(&(key & KEY_MASK));
            self.auto_ints.remove(&(key & KEY_MASK));
            self.auto_ratios.remove(&(key & KEY_MASK));
            self.auto_fields.remove(&key);
        }
    }

    /// Persisted float for `key` (pane sizes, scroll bookkeeping), seeded with
    /// `initial`. Survives frames like the other auto state.
    pub fn auto_f32(&mut self, key: u64, initial: f32) -> f32 {
        self.own_state(key);
        *self.auto_floats.entry(key).or_insert(initial)
    }

    /// Overwrites persisted float `key`.
    pub fn set_auto_f32(&mut self, key: u64, value: f32) {
        self.own_state(key);
        self.auto_floats.insert(key, value);
    }

    /// Removes and returns persisted float `key`.
    pub fn take_auto_f32(&mut self, key: u64) -> Option<f32> {
        self.auto_floats.remove(&key)
    }

    /// Reads persisted float `key` without inserting a default.
    #[must_use]
    pub fn peek_auto_f32(&self, key: u64) -> Option<f32> {
        self.auto_floats.get(&key).copied()
    }

    /// Dismisses any currently open tooltip without changing keyboard focus (#209).
    pub fn dismiss_tooltips(&mut self) {
        self.tooltip_escape_gen = self.tooltip_escape_gen.wrapping_add(1);
    }

    /// Returns the tooltip Escape dismissal generation counter.
    #[must_use]
    pub fn tooltip_escape_generation(&self) -> u64 {
        self.tooltip_escape_gen
    }

    /// Generates a deterministic per-frame unique scope identifier mixed with `salt`.
    pub fn next_auto_id(&mut self, salt: u64) -> u64 {
        self.auto_id_seq = self.auto_id_seq.wrapping_add(1);
        salt.wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ self.auto_id_seq.wrapping_mul(0xBF58_476D_1CE4_E5B9)
    }

    /// Returns the topmost right-clickable (`on_context_menu`) [`ActionId`] under `(x, y)`.
    pub fn hit_test_context_menu(&self, x: f32, y: f32) -> Option<ActionId> {
        let iter: Box<dyn Iterator<Item = super::NodeId>> = if self.paint_order.is_empty() {
            Box::new((0..self.nodes.len()).rev())
        } else {
            Box::new(self.paint_order.iter().copied().rev())
        };
        for id in iter {
            let Some(node) = self.nodes.get(id) else {
                continue;
            };
            if !node.contains_point(x, y) || !node.clip_rect.is_none_or(|clip| clip.contains(x, y))
            {
                continue;
            }
            if let Some(action) = node.on_context_menu {
                return Some(action);
            }
            if node.style.blocks_pointer {
                return None;
            }
        }
        None
    }

    /// Turns auto bool `key` off when `action` runs, in this frame's view. For a menu that keeps
    /// its own open state, with entries that run the app's actions.
    pub fn close_on_action(&mut self, key: u64, action: ActionId) {
        self.auto_closers.push((action, key & KEY_MASK));
    }

    /// Copies `text` to the clipboard when `action` runs, in this frame's view. For a "Copy"
    /// button that needs no app code; the action itself still runs.
    pub fn copy_on_action(&mut self, action: ActionId, text: impl Into<String>) {
        self.auto_copies.push((action, text.into()));
    }

    /// The text `action` copies, see [`Self::copy_on_action`].
    pub(crate) fn copied_by(&self, action: ActionId) -> Option<&str> {
        let copy = self.auto_copies.iter().find(|(a, _)| *a == action);
        copy.map(|(_, text)| text.as_str())
    }

    /// Applies a toggle / set / step auto action; `false` for any other action.
    pub fn auto_state_action(&mut self, action: ActionId) -> bool {
        for (_, key) in self.auto_closers.iter().filter(|(a, _)| *a == action) {
            self.auto_bools.insert(*key, false);
        }
        let (tag, key, payload) = unpack(action);
        if !matches!(tag, TAG_TOGGLE | TAG_SET | TAG_STEP) {
            return false;
        }
        self.touch_state(key);
        match tag {
            TAG_TOGGLE => {
                let v = self.auto_bools.entry(key).or_insert(false);
                *v = !*v;
            }
            TAG_SET | TAG_STEP => {
                let slot = self.auto_ints.entry(key).or_insert((0, 0, i64::MAX));
                let next = if tag == TAG_SET {
                    i64::from(payload)
                } else {
                    slot.0 + i64::from(payload as i16)
                };
                slot.0 = next.clamp(slot.1, slot.2);
            }
            _ => return false,
        }
        true
    }

    /// Applies an auto drag action with pointer ratio `rx`; `false` otherwise.
    pub fn auto_state_drag(&mut self, action: ActionId, rx: f32) -> bool {
        let (tag, key, _) = unpack(action);
        if tag != TAG_DRAG {
            return false;
        }
        self.touch_state(key);
        self.auto_ratios.insert(key, rx.clamp(0.0, 1.0));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_action_can_close_a_menu_and_still_reaches_the_app() {
        let mut arena = UiArena::default();
        let k = arena.auto_state_key(9);
        arena.auto_state_action(auto_toggle_action(k));
        arena.close_on_action(k, 42);
        assert!(!arena.auto_state_action(41));
        assert!(arena.auto_bool(k, false));
        assert!(!arena.auto_state_action(42));
        assert!(!arena.auto_bool(k, false));
    }

    #[test]
    fn toggle_set_step_and_drag_round_trip() {
        let mut arena = UiArena::default();
        let k = arena.auto_state_key(9);
        assert_ne!(k, arena.auto_state_key(9));
        assert!(!arena.auto_bool(k, false));
        assert!(arena.auto_state_action(auto_toggle_action(k)));
        assert!(arena.auto_bool(k, false));

        assert_eq!(arena.auto_int(k, 3, 1, 5), 3);
        arena.auto_state_action(auto_set_action(k, 9));
        assert_eq!(arena.auto_int(k, 3, 1, 5), 5, "clamped to max");
        arena.auto_state_action(auto_step_action(k, -10));
        assert_eq!(arena.auto_int(k, 3, 1, 5), 1, "clamped to min");

        assert!(arena.auto_state_drag(auto_drag_action(k), 0.25));
        assert_eq!(arena.auto_ratio(k, 0.9), 0.25);
        assert!(!arena.auto_state_action(42));
        assert!(!arena.auto_state_drag(42, 0.5));
    }

    #[test]
    fn forgotten_state_starts_over() {
        let mut arena = UiArena::default();
        assert!(!arena.auto_bool(5, false));
        arena.auto_state_action(auto_toggle_action(5));
        arena.auto_int(6, 1, 0, 9);
        arena.set_auto_int(6, 4);
        arena.auto_int(7, 1, 0, 9);
        arena.set_auto_int(7, 4);
        arena.forget_auto_state(5..7);
        assert!(!arena.auto_bool(5, false));
        assert_eq!(arena.auto_int(6, 1, 0, 9), 1);
        assert_eq!(arena.auto_int(7, 1, 0, 9), 4);
    }
}
