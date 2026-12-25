//! Retained-tree animation bindings and animation-only frame helpers (#119).
//!
//! When a frame is triggered only by animation progress (scroll damping, FLIP layout
//! animations, micro-press, or node-bound springs), the runner skips `EayApp::view`
//! and calls [`crate::layout::reemit_retained_layout`] on the retained arena.

use super::{NodeId, UiArena};
use crate::motion::Spring;

/// Node style property that can be updated in place on animation-only frames
/// without invalidating Taffy's layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RetainedAnimProp {
    TranslateX,
    TranslateY,
    Opacity,
}

/// Binding between a retained node property and a spring key on [`UiArena`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct RetainedAnimBinding {
    pub(crate) node: NodeId,
    pub(crate) prop: RetainedAnimProp,
    pub(crate) key: u64,
}

/// Per-frame state tracking whether animation-only frames can skip `EayApp::view`.
#[derive(Debug, Default)]
pub(crate) struct RetainedAnimState {
    pub(crate) bindings: Vec<RetainedAnimBinding>,
    pub(crate) read_imperative: bool,
}

impl RetainedAnimState {
    pub(crate) fn clear(&mut self) {
        self.bindings.clear();
        self.read_imperative = false;
    }
}

impl UiArena {
    /// Binds `node`'s horizontal translation (`translate_x`) to a spring keyed by `key`.
    ///
    /// Unlike [`Self::animate_spring`], this binding can be stepped and re-emitted on
    /// animation-only frames without calling `EayApp::view`.
    pub fn bind_spring_translate_x(&mut self, node: NodeId, key: u64, target: f32) {
        self.bind_spring_prop(node, RetainedAnimProp::TranslateX, key, target, None);
    }

    /// Binds `node`'s horizontal translation (`translate_x`) to a spring with custom physics.
    pub fn bind_spring_translate_x_with(
        &mut self,
        node: NodeId,
        key: u64,
        target: f32,
        spring: Spring,
    ) {
        self.bind_spring_prop(
            node,
            RetainedAnimProp::TranslateX,
            key,
            target,
            Some(spring),
        );
    }

    /// Binds `node`'s vertical translation (`translate_y`) to a spring keyed by `key`.
    pub fn bind_spring_translate_y(&mut self, node: NodeId, key: u64, target: f32) {
        self.bind_spring_prop(node, RetainedAnimProp::TranslateY, key, target, None);
    }

    /// Binds `node`'s opacity to a spring keyed by `key` (clamped to `0.0..=1.0`).
    pub fn bind_spring_opacity(&mut self, node: NodeId, key: u64, target: f32) {
        self.bind_spring_prop(node, RetainedAnimProp::Opacity, key, target, None);
    }

    fn bind_spring_prop(
        &mut self,
        node: NodeId,
        prop: RetainedAnimProp,
        key: u64,
        target: f32,
        spring: Option<Spring>,
    ) {
        if let Some(cfg) = spring {
            self.spring_configs.insert(key, cfg);
        }
        let reduced = self.reduced_motion;
        let entry = self
            .spring_values
            .entry(key)
            .or_insert((target, 0.0, target));
        entry.2 = target;
        if reduced {
            entry.0 = target;
            entry.1 = 0.0;
        }
        let current = entry.0;
        if let Some(n) = self.nodes.get_mut(node) {
            apply_prop(&mut n.style, prop, current);
        }
        self.retained_anim
            .bindings
            .push(RetainedAnimBinding { node, prop, key });
    }

    /// Copies the latest stepped spring values onto every bound node in place.
    pub(crate) fn apply_retained_animations(&mut self) {
        for i in 0..self.retained_anim.bindings.len() {
            let b = self.retained_anim.bindings[i];
            if let Some(&(val, _, _)) = self.spring_values.get(&b.key)
                && let Some(node) = self.nodes.get_mut(b.node)
            {
                apply_prop(&mut node.style, b.prop, val);
            }
        }
    }

    /// Returns `true` when this frame can skip `EayApp::view` and re-emit from the
    /// retained arena and Taffy tree.
    #[must_use]
    pub fn can_skip_view(&self, app_allows: bool, atlas_overflowed: bool) -> bool {
        app_allows
            && !atlas_overflowed
            && !self.retained_anim.read_imperative
            && !self.backdrop_sides.flipped()
            && !self.wants_continuous_frame
            && self.root_node.is_some()
            && !self.nodes.is_empty()
    }
}

fn apply_prop(style: &mut super::BoxStyle, prop: RetainedAnimProp, val: f32) {
    match prop {
        RetainedAnimProp::TranslateX => style.translate_x = val,
        RetainedAnimProp::TranslateY => style.translate_y = val,
        RetainedAnimProp::Opacity => style.opacity = val.clamp(0.0, 1.0),
    }
}

#[cfg(test)]
#[path = "retained_anim_tests.rs"]
mod tests;
