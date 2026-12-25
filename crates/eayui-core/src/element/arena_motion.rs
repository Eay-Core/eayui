use super::{NodeId, UiArena, div};
use crate::motion::{Easing, Spring, Tween};
use std::time::Duration;

pub(crate) const SPRING_REST_DELTA: f32 = 0.001;
pub(crate) const SPRING_REST_SPEED: f32 = 0.01;

pub(crate) fn spring_at_rest(value: f32, velocity: f32, target: f32) -> bool {
    (target - value).abs() <= SPRING_REST_DELTA && velocity.abs() <= SPRING_REST_SPEED
}

/// Advances a damped spring `(value, velocity)` toward `target` over `dt` seconds.
#[must_use]
pub fn step_spring(
    value: f32,
    velocity: f32,
    target: f32,
    stiffness: f32,
    damping: f32,
    dt: f32,
) -> (f32, f32) {
    let (next_val, next_vel) = Spring::new(stiffness, damping).step(value, velocity, target, dt);
    if spring_at_rest(next_val, next_vel, target) {
        (target, 0.0)
    } else {
        (next_val, next_vel)
    }
}

/// Distance below which an [`UiArena::animate_value`] has arrived.
const VALUE_REST_DELTA: f32 = 0.001;
/// Distance (logical px) below which a smoothed scroll offset has arrived.
const SCROLL_REST_DELTA: f32 = 0.35;

impl UiArena {
    /// Registers or updates a smoothly animated scalar value keyed by `key`.
    ///
    /// Returns the current interpolated value; on the first call for `key` it
    /// initializes immediately to `target` without a startup jump.
    pub fn animate_value(&mut self, key: u64, target: f32) -> f32 {
        self.touch_state(key);
        self.retained_anim.read_imperative = true;
        let reduced = self.reduced_motion;
        let entry = self.animated_values.entry(key).or_insert((target, target));
        entry.1 = target;
        if reduced {
            entry.0 = target;
        }
        entry.0
    }

    /// Registers or updates a spawn-animated scalar value keyed by `key`.
    ///
    /// Unlike [`Self::animate_value`], the first call for `key` starts at
    /// `initial` and smoothly animates toward `target` (ideal for chart/card
    /// spawn entrance transitions).
    pub fn animate_from(&mut self, key: u64, initial: f32, target: f32) -> f32 {
        self.touch_state(key);
        self.retained_anim.read_imperative = true;
        let reduced = self.reduced_motion;
        let entry = self.animated_values.entry(key).or_insert((initial, target));
        entry.1 = target;
        if reduced {
            entry.0 = target;
        }
        entry.0
    }

    /// Registers or updates a critically-damped spring scalar value keyed by `key`.
    ///
    /// Returns the current spring position; on the first call for `key` it
    /// initializes immediately to `target` with zero velocity to avoid a startup jump.
    pub fn animate_spring(&mut self, key: u64, target: f32) -> f32 {
        self.touch_state(key);
        self.retained_anim.read_imperative = true;
        let entry = self
            .spring_values
            .entry(key)
            .or_insert((target, 0.0, target));
        entry.2 = target;
        if self.reduced_motion {
            (entry.0, entry.1) = (target, 0.0);
        }
        entry.0
    }

    /// Like [`Self::animate_spring`] but driven by custom [`Spring`] physics
    /// (e.g. [`Spring::BOUNCY`]). Velocity is preserved when the target changes mid-flight.
    pub fn animate_spring_with(&mut self, key: u64, target: f32, spring: Spring) -> f32 {
        self.spring_configs.insert(key, spring);
        self.animate_spring(key, target)
    }

    /// Like [`Self::animate_spring`], but on the first call for `key` starts at
    /// `initial` and springs toward `target` (ideal for mount entrance animations).
    pub fn animate_spring_from(&mut self, key: u64, initial: f32, target: f32) -> f32 {
        self.touch_state(key);
        self.retained_anim.read_imperative = true;
        let entry = self
            .spring_values
            .entry(key)
            .or_insert((initial, 0.0, target));
        entry.2 = target;
        if self.reduced_motion {
            (entry.0, entry.1) = (target, 0.0);
        }
        entry.0
    }

    /// CSS-style `transition`: eases toward `target` over `duration_secs` with `easing`.
    ///
    /// The first call for `key` snaps to `target`. Whenever `target` changes, a new
    /// tween starts from the *current* visual value, so interruptions never jump.
    pub fn animate_tween(
        &mut self,
        key: u64,
        target: f32,
        duration_secs: f32,
        easing: Easing,
    ) -> f32 {
        self.retained_anim.read_imperative = true;
        self.animate_tween_from(key, target, target, duration_secs, easing)
    }

    /// Like [`Self::animate_tween`], but the first call for `key` starts at `initial`
    /// (an entrance transition) instead of snapping to `target`.
    pub fn animate_tween_from(
        &mut self,
        key: u64,
        initial: f32,
        target: f32,
        duration_secs: f32,
        easing: Easing,
    ) -> f32 {
        self.touch_state(key);
        self.retained_anim.read_imperative = true;
        if self.reduced_motion {
            self.tweens.remove(&key);
            return target;
        }
        let now = self.elapsed_secs;
        let tween = Tween {
            from: initial,
            to: target,
            start_secs: now,
            duration_secs,
            easing,
        };
        let tw = self.tweens.entry(key).or_insert(tween);
        if (tw.to - target).abs() > f32::EPSILON {
            *tw = Tween {
                from: tw.value_at(now),
                ..tween
            };
        }
        tw.value_at(now)
    }

    /// Returns `true` while any [`Self::animate_tween`] transition is still running.
    #[must_use]
    pub fn has_active_tweens(&self) -> bool {
        self.tweens
            .values()
            .any(|tw| tw.is_active(self.elapsed_secs))
    }

    /// Takes over the system's reduced motion setting; `true` when it changed. An app that set
    /// [`Self::reduced_motion`] differently keeps its own value.
    #[cfg(any(test, not(target_arch = "wasm32")))]
    pub(crate) fn follow_reduced_motion(&mut self, system: bool) -> bool {
        let before = std::mem::replace(&mut self.prefers_reduced_motion, system);
        if self.reduced_motion == before {
            self.reduced_motion = system;
        }
        before != system
    }

    /// The same for [`Self::reduced_transparency`].
    #[cfg(any(test, not(target_arch = "wasm32")))]
    pub(crate) fn follow_reduced_transparency(&mut self, system: bool) -> bool {
        let before = std::mem::replace(&mut self.prefers_reduced_transparency, system);
        if self.reduced_transparency == before {
            self.reduced_transparency = system;
        }
        before != system
    }

    /// Repeating phase `0..1` with the given period, for ambient loops (spin, pulse, float).
    ///
    /// Requests continuous frames for as long as it is called each frame.
    pub fn loop_phase(&mut self, period_secs: f32) -> f32 {
        self.wants_continuous_frame = true;
        (self.elapsed_secs / period_secs.max(0.01)).fract()
    }

    /// Wraps `build_content` inside a smoothly spring-animated collapsible container.
    ///
    /// Returns `None` when fully collapsed (`!open` and settled near `0.0`) so no
    /// hidden nodes are allocated. While expanding or collapsing, animates
    /// container height (measured automatically by layout), opacity, and a gentle
    /// vertical reveal slide.
    pub fn collapsible_box(
        &mut self,
        key: u64,
        open: bool,
        build_content: impl FnOnce(&mut UiArena) -> NodeId,
    ) -> Option<NodeId> {
        let progress = self.animate_spring(key, if open { 1.0 } else { 0.0 });
        if !open && progress <= 0.005 {
            return None;
        }
        let content = build_content(self);
        let unshrunk = div().col().w_full().shrink_0().child(content).build(self);
        if open && progress >= 0.995 {
            return Some(
                div()
                    .col()
                    .w_full()
                    .measure_height(key)
                    .child(unshrunk)
                    .build(self),
            );
        }
        let measured = self.measured_heights.get(&key).copied();
        let max_h = measured.map(|h| (h * progress).max(0.0)).unwrap_or(0.0);
        let alpha = if measured.is_some() {
            progress.clamp(0.0, 1.0).powf(0.75)
        } else {
            0.0
        };
        let slide_y = (1.0 - progress.clamp(0.0, 1.0)) * -6.0;
        Some(
            div()
                .col()
                .w_full()
                .clip()
                .max_h(max_h)
                .measure_height(key)
                .opacity(alpha)
                .translate(0.0, slide_y)
                .child(unshrunk)
                .build(self),
        )
    }

    /// Linear `0..=1` progress of a timed entrance keyed by `key`.
    ///
    /// On the first call for `key`, records the current `elapsed_secs` as the start
    /// timestamp, waits `delay_secs`, then advances over `duration_secs` while
    /// requesting continuous frames. Map it through an [`Easing`] for the final curve.
    pub fn stagger_progress(&mut self, key: u64, delay_secs: f32, duration_secs: f32) -> f32 {
        self.touch_state(key);
        self.retained_anim.read_imperative = true;
        if self.reduced_motion {
            return 1.0;
        }
        let start = *self.stagger_starts.entry(key).or_insert(self.elapsed_secs);
        let since = self.elapsed_secs - start - delay_secs.max(0.0);
        let linear = (since.max(0.0) / duration_secs.max(0.01)).clamp(0.0, 1.0);
        if linear < 1.0 {
            self.wants_continuous_frame = true;
            // Waiting out the delay only needs a wake-up; the move itself needs every frame.
            self.wants_smooth_frame |= since >= 0.0;
        }
        linear
    }

    /// [`Self::stagger_progress`] mapped through [`Easing::EaseOut`] (cubic ease-out).
    pub fn animate_stagger(&mut self, key: u64, delay_secs: f32, duration_secs: f32) -> f32 {
        Easing::EaseOut.apply(self.stagger_progress(key, delay_secs, duration_secs))
    }

    /// Resets any timed stagger animation whose key matches `predicate` so it replays.
    pub fn reset_stagger_animations(&mut self, mut predicate: impl FnMut(u64) -> bool) {
        self.stagger_starts.retain(|&k, _| !predicate(k));
    }

    /// Asks for a new frame in `delay`, counted from [`Self::now`]. The app sleeps until then if
    /// nothing else happens. Call it in every view that still waits; the shortest delay counts.
    ///
    /// ```
    /// # use std::time::Duration;
    /// # let mut arena = eayui_core::UiArena::default();
    /// // A clock with seconds draws one frame per second.
    /// let into_second = Duration::from_nanos(arena.now.subsec_nanos().into());
    /// arena.redraw_after(Duration::from_secs(1) - into_second);
    /// ```
    pub fn redraw_after(&mut self, delay: Duration) {
        let at = self
            .now
            .saturating_add(delay.max(crate::app::timer::MIN_WAIT));
        self.redraw_at = Some(self.redraw_at.map_or(at, |other| other.min(at)));
    }

    /// Advances smooth hover, spring scalar, and inertial scroll transitions over `dt` seconds.
    ///
    /// Returns `true` while any transition is still animating so the
    /// window loop can schedule another frame.
    pub fn step_animations(&mut self, dt_secs: f32) -> bool {
        let raw_dt = dt_secs.clamp(0.001, 0.05);
        let scale = self.motion_time_scale.clamp(0.05, 4.0);
        let dt = raw_dt * scale;
        let hover_step = (dt * 9.5).clamp(0.02, 1.0);
        let smooth_alpha = 1.0 - (-18.0 * dt).exp();
        let scroll_alpha = 1.0 - (-18.0 * raw_dt).exp();
        self.elapsed_secs += dt;
        if let Some(hovered) = self.hovered_action {
            self.hover_progress.entry(hovered).or_insert(0.0);
        }
        if let Some(hovered_n) = self.hovered_node {
            self.node_hover_progress.entry(hovered_n).or_insert(0.0);
        }
        let mut animating =
            self.has_active_tweens() | self.step_layout_anims(dt) | self.step_press(dt);
        self.hover_progress.retain(|&action, progress| {
            let target = if self.hovered_action == Some(action) {
                1.0
            } else {
                0.0
            };
            let diff = target - *progress;
            if diff.abs() <= hover_step {
                *progress = target;
            } else {
                *progress += diff.signum() * hover_step;
                animating = true;
            }
            *progress > 0.0 || self.hovered_action == Some(action)
        });
        self.node_hover_progress.retain(|&nid, progress| {
            let target = if self.hovered_node == Some(nid) {
                1.0
            } else {
                0.0
            };
            let diff = target - *progress;
            if diff.abs() <= hover_step {
                *progress = target;
            } else {
                *progress += diff.signum() * hover_step;
                animating = true;
            }
            *progress > 0.0 || self.hovered_node == Some(nid)
        });
        for (current, target) in self.animated_values.values_mut() {
            let diff = *target - *current;
            if diff.abs() <= VALUE_REST_DELTA {
                *current = *target;
            } else {
                *current += diff * smooth_alpha;
                animating = true;
            }
        }
        for (key, (current, velocity, target)) in self.spring_values.iter_mut() {
            if spring_at_rest(*current, *velocity, *target) {
                (*current, *velocity) = (*target, 0.0);
                continue;
            }
            let spring = self.spring_configs.get(key).copied().unwrap_or_default();
            (*current, *velocity) = step_spring(
                *current,
                *velocity,
                *target,
                spring.stiffness,
                spring.damping,
                dt,
            );
            animating |= (*current, *velocity) != (*target, 0.0);
        }
        for (&scroll_id, &target) in &self.scroll_offsets {
            let current = self
                .visual_scroll_offsets
                .entry(scroll_id)
                .or_insert(target);
            let diff = target - *current;
            if diff.abs() <= SCROLL_REST_DELTA {
                *current = target;
            } else {
                *current += diff * scroll_alpha;
                animating = true;
            }
        }
        for (&scroll_id, &target) in &self.scroll_offsets_x {
            let current = self
                .visual_scroll_offsets_x
                .entry(scroll_id)
                .or_insert(target);
            let diff = target - *current;
            if diff.abs() <= SCROLL_REST_DELTA {
                *current = target;
            } else {
                *current += diff * scroll_alpha;
                animating = true;
            }
        }
        animating
    }

    /// Returns `true` while any animated value, spring, tween or smoothed scroll
    /// offset still has distance to cover.
    ///
    /// Call it after `view`: targets set during the frame count, which the flag
    /// returned by [`Self::step_animations`] cannot know about yet.
    #[must_use]
    pub fn has_pending_motion(&self) -> bool {
        let scrolling = |targets: &std::collections::HashMap<u64, f32>,
                         visual: &std::collections::HashMap<u64, f32>| {
            targets.iter().any(|(id, target)| {
                (target - visual.get(id).unwrap_or(target)).abs() > SCROLL_REST_DELTA
            })
        };
        self.has_active_tweens()
            || self.backdrop_sides.flipped()
            || self
                .animated_values
                .values()
                .any(|(current, target)| (target - current).abs() > VALUE_REST_DELTA)
            || self
                .spring_values
                .values()
                .any(|&(current, velocity, target)| !spring_at_rest(current, velocity, target))
            || scrolling(&self.scroll_offsets, &self.visual_scroll_offsets)
            || scrolling(&self.scroll_offsets_x, &self.visual_scroll_offsets_x)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn animate_tween_should_snap_first_then_retarget_from_current_value() {
        let mut arena = UiArena::default();
        assert_eq!(arena.animate_tween(1, 0.0, 1.0, Easing::Linear), 0.0);
        assert!(!arena.has_active_tweens());
        arena.animate_tween(1, 100.0, 1.0, Easing::Linear);
        arena.step_animations(0.05);
        arena.elapsed_secs += 0.45;
        let mid = arena.animate_tween(1, 100.0, 1.0, Easing::Linear);
        assert!((mid - 50.0).abs() < 0.5, "mid = {mid}");
        let back = arena.animate_tween(1, 0.0, 1.0, Easing::Linear);
        assert!((back - mid).abs() < 1e-3, "retarget must not jump");
        arena.elapsed_secs += 2.0;
        assert_eq!(arena.animate_tween(1, 0.0, 1.0, Easing::Linear), 0.0);
        assert!(!arena.has_active_tweens());
    }

    #[test]
    fn animate_spring_with_should_overshoot_for_bouncy_but_not_default() {
        let peak = |spring: Spring| {
            let mut arena = UiArena::default();
            arena.animate_spring_with(7, 0.0, spring);
            arena.animate_spring_with(7, 1.0, spring);
            (0..120).fold(0.0_f32, |max, _| {
                arena.step_animations(1.0 / 60.0);
                max.max(arena.animate_spring_with(7, 1.0, spring))
            })
        };
        assert!(peak(Spring::BOUNCY) > 1.05);
        assert!(peak(Spring::DEFAULT) <= 1.01);
    }

    #[test]
    fn spring_should_follow_the_same_path_at_any_frame_rate() {
        // Value of a wobbly 0 -> 1 spring after 0.2 s, stepped at `fps`.
        let at = |fps: u32| {
            let mut arena = UiArena::default();
            arena.animate_spring_with(9, 0.0, Spring::WOBBLY);
            arena.animate_spring_with(9, 1.0, Spring::WOBBLY);
            for _ in 0..fps / 5 {
                arena.step_animations(1.0 / fps as f32);
            }
            arena.animate_spring_with(9, 1.0, Spring::WOBBLY)
        };
        let (slow, normal, fast) = (at(30), at(60), at(120));
        assert!(
            (slow - fast).abs() < 0.01,
            "30 fps {slow} vs 120 fps {fast}"
        );
        assert!(
            (normal - fast).abs() < 0.01,
            "60 fps {normal} vs 120 fps {fast}"
        );
    }

    #[test]
    fn stagger_should_ask_for_full_rate_frames_only_while_moving() {
        let mut arena = UiArena::default();
        // Still inside its delay: a wake-up is enough.
        arena.stagger_progress(1, 0.5, 0.3);
        assert!(arena.wants_continuous_frame && !arena.wants_smooth_frame);
        arena.elapsed_secs = 0.6;
        assert!(arena.stagger_progress(1, 0.5, 0.3) > 0.0);
        assert!(arena.wants_smooth_frame);
        arena.clear();
        arena.elapsed_secs = 2.0;
        assert_eq!(arena.stagger_progress(1, 0.5, 0.3), 1.0);
        assert!(!arena.wants_smooth_frame && !arena.wants_continuous_frame);
    }

    #[test]
    fn pending_motion_should_see_targets_set_after_the_step() {
        let mut arena = UiArena::default();
        arena.animate_spring(1, 0.0);
        arena.animate_value(2, 0.0);
        assert!(!arena.step_animations(1.0 / 60.0) && !arena.has_pending_motion());
        arena.animate_spring(1, 1.0);
        assert!(arena.has_pending_motion());
        for _ in 0..240 {
            arena.step_animations(1.0 / 60.0);
        }
        assert!(!arena.has_pending_motion());
        assert_eq!(arena.animate_spring(1, 1.0), 1.0);
        arena.animate_value(2, 5.0);
        assert!(arena.has_pending_motion());
    }

    #[test]
    fn system_reduced_motion_should_not_replace_the_apps_choice() {
        let mut arena = UiArena::default();
        assert!(arena.follow_reduced_motion(true));
        assert!(arena.reduced_motion);
        assert!(!arena.follow_reduced_motion(true));
        arena.reduced_motion = false;
        assert!(arena.follow_reduced_motion(false));
        arena.reduced_motion = true;
        assert!(arena.follow_reduced_motion(true));
        assert!(arena.follow_reduced_motion(false));
        assert!(
            !arena.reduced_motion,
            "same as the system again, so it follows"
        );
    }

    #[test]
    fn loop_phase_should_wrap_and_request_frames() {
        let mut arena = UiArena {
            elapsed_secs: 2.5,
            ..UiArena::default()
        };
        assert!((arena.loop_phase(2.0) - 0.25).abs() < 1e-5);
        assert!(arena.wants_continuous_frame);
    }

    #[test]
    fn collapsible_box_should_measure_full_content_height_while_opening_from_closed() {
        use crate::layout::compute_layout;
        use crate::text::TextEngine;

        let mut arena = UiArena::default();
        let mut engine = TextEngine::new();
        let key = 0xACC0_1234;

        // Frame 0: closed — nothing allocated, no measured height yet.
        assert!(
            arena
                .collapsible_box(key, false, |a| div().h(80.0).build(a))
                .is_none()
        );

        // Frame 1: user clicks open — max_h starts at 0.0, inner child must NOT shrink.
        let box_id = arena
            .collapsible_box(key, true, |a| div().w_full().h(80.0).build(a))
            .expect("opening collapsible_box should emit node");
        let root = div().col().w(300.0).child(box_id).build(&mut arena);
        compute_layout(&mut arena, root, 300.0, 400.0, &mut engine).expect("layout");

        let measured = arena.measured_heights.get(&key).copied().unwrap_or(0.0);
        assert!(
            (measured - 80.0).abs() < 1.0,
            "expected natural height ~80.0, got {measured}"
        );
    }
}
