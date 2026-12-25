//! Keyed scopes for uncontrolled widget state, and idle cleanup of that state.
//!
//! Uncontrolled widgets (toggles, steppers, sliders, text fields) find their
//! state through a key built from a seed plus an occurrence counter. Without a
//! scope that counter follows build order: removing row A from `[A, B, C]`
//! hands B's state to the slot that A used to hold. [`UiArena::scope`] mixes the
//! row's own key into every seed built inside it, so the state follows the row
//! through reorder, insert and delete.
//!
//! The same frame clock also drops state that stops being built. Each key records
//! when a frame last built or wrote it. Keys untouched for
//! [`WIDGET_STATE_IDLE_SECS`] are removed from the uncontrolled stores, text fields,
//! and motion maps (springs, tweens, values, stagger starts), and from measured
//! heights and scroll anchors, so apps that create many short-lived keys stop paying
//! for them. Persisted floats (`auto_f32`) and scroll offsets are not swept: tooltips,
//! pickers and scroll positions keep their bookkeeping for as long as the app runs, unless
//! their scope calls [`UiArena::forget_on_disappear`].

use super::UiArena;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// Animation-clock seconds an uncontrolled widget or motion key may go untouched
/// before it is dropped. The clock advances only while frames run, so a window
/// that is not drawing does not age its state.
pub const WIDGET_STATE_IDLE_SECS: f32 = 300.0;

/// Minimum clock seconds between two idle sweeps.
const SWEEP_EVERY_SECS: f32 = 1.0;

/// Scope path and touch clock behind [`UiArena::scope`] and idle cleanup.
#[derive(Debug, Default)]
pub(crate) struct ScopedState {
    /// Hash of the scope path at the current build position (`0` at the root).
    pub(crate) path: u64,
    /// Clock time each state key was last built, read or written.
    pub(crate) touched: std::collections::HashMap<u64, f32>,
    /// Clock time of the last idle sweep.
    pub(crate) swept_at: f32,
    /// Which parts of the view are there.
    pub(crate) life: super::scope_life::ScopeLife,
    /// What outlives the app.
    pub(crate) kept: super::kept_state::KeptState,
}

/// Combines a parent scope hash with a child key hash.
fn mix(parent: u64, child: u64) -> u64 {
    let mixed = (parent.rotate_left(29) ^ child).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    mixed ^ (mixed >> 31)
}

impl UiArena {
    /// Builds the widgets inside `build` under a keyed scope.
    ///
    /// Uncontrolled state created inside the scope (toggles, steppers, sliders,
    /// text fields, and the keys from [`Self::auto_state_key`] or
    /// [`Self::auto_field_key`]) is identified by `key` as well as by build order.
    /// Give each row of a list its own stable key, for example its id:
    ///
    /// ```ignore
    /// for row in &rows {
    ///     arena.scope(row.id, |a| row_view(a, row));
    /// }
    /// ```
    ///
    /// Scopes nest. Outside any scope, keys match earlier releases exactly.
    pub fn scope<K: Hash, R>(&mut self, key: K, build: impl FnOnce(&mut Self) -> R) -> R {
        let mut hasher = DefaultHasher::new();
        key.hash(&mut hasher);
        let parent = self.scoped.path;
        self.scoped.path = mix(parent, hasher.finish());
        let (forgetful, kept) = (self.scoped.life.forgetful, self.scoped.kept.on);
        let out = build(self);
        self.scoped.life.forgetful = forgetful;
        self.scoped.kept.on = kept;
        self.scoped.path = parent;
        out
    }

    /// Mixes the current scope path into `seed`. Returns `seed` unchanged at the root.
    pub(crate) fn scoped_seed(&self, seed: u64) -> u64 {
        if self.scoped.path == 0 {
            seed
        } else {
            seed ^ self
                .scoped
                .path
                .wrapping_mul(0xD6E8_FEB8_6659_FD93)
                .rotate_left(31)
        }
    }

    /// Records that `key` was used this frame so the idle sweep keeps it.
    pub(crate) fn touch_state(&mut self, key: u64) {
        let now = self.elapsed_secs;
        self.scoped.touched.insert(key, now);
        self.own_state(key);
    }

    /// Whether `key` was used in the newest frame.
    pub(crate) fn touched_this_frame(&self, key: u64) -> bool {
        self.scoped.touched.get(&key) == Some(&self.elapsed_secs)
    }

    /// Drops uncontrolled and motion state untouched for [`WIDGET_STATE_IDLE_SECS`].
    ///
    /// Runs at most once per [`SWEEP_EVERY_SECS`] of clock time, from [`Self::clear`].
    pub(crate) fn sweep_idle_state(&mut self) {
        let now = self.elapsed_secs;
        if now - self.scoped.swept_at < SWEEP_EVERY_SECS {
            return;
        }
        self.scoped.swept_at = now;
        let cutoff = now - WIDGET_STATE_IDLE_SECS;
        let mut touched = std::mem::take(&mut self.scoped.touched);
        touched.retain(|_, &mut at| at >= cutoff);
        // A focused text field keeps its text even if this frame did not build it.
        let focused = self.auto_field_focus;
        self.retain_state(|key| touched.contains_key(key) || focused == Some(*key));
        self.scoped.touched = touched;
    }

    /// Drops uncontrolled and motion state whose key is not `live`.
    pub(crate) fn retain_state(&mut self, live: impl Fn(&u64) -> bool) {
        self.auto_bools.retain(|k, _| live(k));
        self.auto_ints.retain(|k, _| live(k));
        self.auto_ratios.retain(|k, _| live(k));
        self.auto_fields.retain(|k, _| live(k));
        self.animated_values.retain(|k, _| live(k));
        self.spring_values.retain(|k, _| live(k));
        self.spring_configs.retain(|k, _| live(k));
        self.tweens.retain(|k, _| live(k));
        self.stagger_starts.retain(|k, _| live(k));
        self.measured_heights.retain(|k, _| live(k));
        self.pointer.last_sizes.retain(|k, _| live(k));
        self.anchor_positions.retain(|k, _| live(k));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::auto_toggle_action;

    /// Builds one toggle per row inside its own scope and returns `(row, key, on)`.
    fn rows(arena: &mut UiArena, order: &[u64]) -> Vec<(u64, u64, bool)> {
        order
            .iter()
            .map(|&row| {
                arena.scope(row, |a| {
                    let key = a.auto_state_key(0x70_6767);
                    (row, key, a.auto_bool(key, false))
                })
            })
            .collect()
    }

    fn key_of(rows: &[(u64, u64, bool)], row: u64) -> u64 {
        rows.iter().find(|r| r.0 == row).expect("row").1
    }

    fn on(rows: &[(u64, u64, bool)], row: u64) -> bool {
        rows.iter().find(|r| r.0 == row).expect("row").2
    }

    #[test]
    fn toggle_state_should_follow_its_row_through_reorder_and_removal() {
        let mut arena = UiArena::default();
        let first = rows(&mut arena, &[1, 2, 3]);
        arena.auto_state_action(auto_toggle_action(key_of(&first, 2)));
        arena.clear();
        assert!(on(&rows(&mut arena, &[1, 2, 3]), 2));

        arena.clear();
        let reordered = rows(&mut arena, &[3, 2, 1]);
        assert!(on(&reordered, 2), "row 2 keeps its toggle after a reorder");
        assert!(!on(&reordered, 1) && !on(&reordered, 3));

        arena.clear();
        let removed = rows(&mut arena, &[3, 2]);
        assert!(on(&removed, 2), "removing row 1 leaves row 2 on");
        assert!(!on(&removed, 3));

        arena.clear();
        let inserted = rows(&mut arena, &[9, 3, 2]);
        assert!(
            on(&inserted, 2),
            "a row inserted above keeps row 2's toggle"
        );
        assert!(!on(&inserted, 9) && !on(&inserted, 3));
    }

    #[test]
    fn without_a_scope_state_follows_the_slot_not_the_row() {
        // The bug this module fixes: toggles built without a scope belong to a slot.
        let mut arena = UiArena::default();
        let slots = |a: &mut UiArena, count: usize| -> Vec<u64> {
            (0..count).map(|_| a.auto_state_key(0x70_6767)).collect()
        };
        let first = slots(&mut arena, 3);
        for &k in &first {
            arena.auto_bool(k, false);
        }
        arena.auto_state_action(auto_toggle_action(first[1]));
        arena.clear();
        // Rows [A, B, C] with B on; remove A. B's toggle now sits in slot 0 and shows
        // on the wrong row only if the slot is read by position, so check the slots.
        let after = slots(&mut arena, 2);
        let states: Vec<bool> = after.iter().map(|&k| arena.auto_bool(k, false)).collect();
        assert_eq!(
            states,
            vec![false, true],
            "slot 1 now shows the state of row B for row C"
        );
    }

    #[test]
    fn keys_outside_any_scope_use_the_plain_seed() {
        let mut arena = UiArena::default();
        assert_eq!(arena.scoped_seed(9), 9);
        assert_ne!(arena.auto_state_key(9), arena.auto_state_key(9));
    }

    #[test]
    fn repeated_seeds_inside_scopes_stay_distinct_per_row() {
        let mut arena = UiArena::default();
        let a = arena.scope(1, |s| s.auto_field_key(5));
        let b = arena.scope(2, |s| s.auto_field_key(5));
        assert_ne!(a, b, "same seed in two rows gets two keys");
        arena.clear();
        assert_eq!(arena.scope(1, |s| s.auto_field_key(5)), a);
    }

    #[test]
    fn nested_scopes_restore_the_parent_path() {
        let mut arena = UiArena::default();
        let outer = arena.scope("outer", |a| {
            let inner = a.scope("inner", |b| b.scoped.path);
            assert_ne!(inner, a.scoped.path);
            a.scoped.path
        });
        assert_eq!(arena.scoped.path, 0);
        assert_ne!(outer, 0);
    }

    #[test]
    fn untouched_state_is_dropped_after_the_idle_window() {
        let mut arena = UiArena::default();
        for frame in 0..10_000_u64 {
            arena.clear();
            arena.auto_bool(frame.wrapping_mul(0x9E37_79B9) | 1, false);
            arena.animate_spring(frame | (1 << 40), 1.0);
            arena.elapsed_secs += 0.001;
        }
        arena.clear();
        assert!(arena.auto_bools.len() >= 9_000, "recent keys survive");

        arena.elapsed_secs += WIDGET_STATE_IDLE_SECS + 2.0;
        arena.clear();
        assert!(arena.auto_bools.is_empty());
        assert!(arena.spring_values.is_empty());
        assert!(arena.spring_configs.is_empty());
        assert!(arena.scoped.touched.is_empty());
    }

    #[test]
    fn state_survives_a_short_absence_and_keeps_focused_text() {
        let mut arena = UiArena::default();
        let key = arena.auto_field_key(3);
        arena.auto_field(key, "draft", None);
        arena.auto_field_focus = Some(key);
        let bool_key = arena.auto_state_key(4);
        arena.auto_bool(bool_key, true);

        // Switch away for a minute, then come back.
        arena.elapsed_secs += 60.0;
        arena.clear();
        assert!(arena.auto_bools.contains_key(&bool_key));

        // Stay away past the idle window: the unfocused toggle goes, the focused field stays.
        arena.elapsed_secs += WIDGET_STATE_IDLE_SECS + 1.0;
        arena.clear();
        assert!(!arena.auto_bools.contains_key(&bool_key));
        assert!(arena.auto_fields.contains_key(&key));
    }
}
