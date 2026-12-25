//! Motion of the thumb shared by [`crate::Switch`], [`crate::Slider`],
//! [`crate::RangeSlider`], [`crate::SegmentedControl`] and [`crate::FloatingTabBar`]: it lifts
//! while held, follows the pointer on a spring, and stretches as it speeds up and brakes.
//! Constants come from `rust-glass` (MIT/Apache-2.0,
//! <https://github.com/MasterKPG/rust-glass>).

use eayui_core::{Action, ActionId, Spring, UiArena, rubber_band};

const LIFT_KEY: u64 = 0x4C1F_7000_0000_0000;
const CHASE_KEY: u64 = 0xC4A5_E000_0000_0000;

/// Spring from its settle time in seconds and its damping ratio (`1.0` does not overshoot).
pub(crate) fn tuned(response: f32, ratio: f32) -> Spring {
    Spring::with_duration(response, 1.0 - ratio)
}

/// How a lifted thumb gives way to acceleration.
#[derive(Clone, Copy)]
pub(crate) enum Flex {
    /// Small thumbs: wobble a little.
    Thumb,
    /// The large blob of a tab bar: stretches wide, settles without a wobble.
    Blob,
}

/// A thumb for this frame. Positions count in `unit`s, so a control that is resized keeps its
/// thumb in place.
pub(crate) struct Thumb {
    pub(crate) key: u64,
    /// Logical pixels per unit of position.
    pub(crate) unit: f32,
    /// Size at rest.
    pub(crate) rest: (f32, f32),
    /// Size while held.
    pub(crate) lifted: (f32, f32),
    pub(crate) flex: Flex,
    /// Also lift for the trip when the target jumps without a press.
    pub(crate) hop: bool,
}

/// Where a thumb is drawn.
pub(crate) struct ThumbPose {
    /// Position in units; passes its target a little while it settles.
    pub(crate) pos: f32,
    /// `0` at rest, about `1` while held.
    pub(crate) lift: f32,
    pub(crate) size: (f32, f32),
}

/// `t` kept in `lo..=hi`, giving at the ends by at most `limit` pixels.
pub(crate) fn elastic(t: f32, lo: f32, hi: f32, unit: f32, limit: f32) -> f32 {
    let unit = unit.max(1.0);
    let inside = t.clamp(lo, hi);
    inside + rubber_band((t - inside) * unit, limit) / unit
}

impl Thumb {
    /// Position of the thumb `key` now, or `initial` before its first frame.
    pub(crate) fn now(arena: &UiArena, key: u64, initial: f32) -> f32 {
        arena.spring_values.get(&key).map_or(initial, |s| s.0)
    }

    /// Moves the thumb towards `target`; `raised` while it is held.
    pub(crate) fn step(
        &self,
        arena: &mut UiArena,
        target: f32,
        follow: Spring,
        raised: bool,
    ) -> ThumbPose {
        let before = arena.spring_values.get(&self.key).map(|s| s.2);
        let pos = arena.animate_spring_with(self.key, target, follow);
        if arena.reduced_motion {
            return ThumbPose {
                pos,
                lift: if raised { 1.0 } else { 0.0 },
                size: self.rest,
            };
        }
        let lift_key = self.key ^ LIFT_KEY;
        let lift = arena.spring_values.get(&lift_key).map_or(0.0, |s| s.0);
        let jumped = before.is_some_and(|b| (b - target).abs() * self.unit > self.rest.0 * 0.5);
        let lift = if self.hop && jumped && !raised && lift < 0.3 {
            arena.spring_values.insert(lift_key, (0.31, 0.0, 1.0));
            0.31
        } else {
            lift
        };
        // Stay up until nearly home.
        let far = (pos - target).abs() * self.unit > self.rest.0 * 0.18;
        let up = raised || (far && lift > 0.3);
        let (chase, amount, at, settle) = match self.flex {
            Flex::Thumb => {
                // Larger thumbs travel further for the same feel.
                let at = 2.4 * (self.rest.1 / 24.0).clamp(1.0, 3.0);
                (tuned(0.628, 0.5), 0.159, at, tuned(0.36, 0.76))
            }
            Flex::Blob => (tuned(0.42, 0.90), 0.16, 2.3, tuned(0.20, 0.95)),
        };
        let (target_lift, spring) = if up {
            (1.0, tuned(0.27, 0.72))
        } else {
            (0.0, settle)
        };
        let lift = arena
            .animate_spring_with(lift_key, target_lift, spring)
            .max(0.0);

        // The chase follows the speed (in 1000 px/s); its own rate of change is the smoothed
        // acceleration that shapes the thumb.
        let speed = arena.spring_values[&self.key].1 * self.unit / 1000.0;
        let chase_key = self.key ^ CHASE_KEY;
        arena.animate_spring_with(chase_key, speed, chase);
        let push = arena.spring_values[&chase_key].1;
        let stretch = 1.0 + amount * (push / at).tanh() * (0.2 + 0.8 * lift.min(1.0));
        let base = |rest: f32, lifted: f32| rest + (lifted - rest) * lift;
        ThumbPose {
            pos,
            lift,
            // What it gains in width it loses in height.
            size: (
                base(self.rest.0, self.lifted.0) * stretch,
                base(self.rest.1, self.lifted.1) / stretch,
            ),
        }
    }
}

/// What the pointer does to a row of clickable cells with one shared thumb.
pub(crate) struct SlideRow {
    /// Position the thumb should take, in cells.
    pub(crate) target: f32,
    /// Pixels it is pulled past either end.
    pub(crate) past: f32,
    /// Cell that was pressed.
    pub(crate) held: Option<usize>,
    pub(crate) dragged: bool,
}

impl SlideRow {
    /// Reads the press on `actions`, whose cells have the `(left, width)` of `spans`. Letting
    /// go after a drag selects the cell under the thumb.
    pub(crate) fn read(
        arena: &mut UiArena,
        spans: &[(f32, f32)],
        actions: &[ActionId],
        active: usize,
    ) -> Self {
        let mut row = Self {
            target: active as f32,
            past: 0.0,
            held: None,
            dragged: false,
        };
        for (i, &action) in actions.iter().enumerate() {
            let Some(slide) = arena.slide_press(Action::from_id(action)) else {
                continue;
            };
            (row.held, row.target) = (Some(i), i as f32);
            if let Some(dx) = slide.travel_x() {
                (row.target, row.past) = dragged_position(spans, i, dx);
                row.dragged = true;
                let over = row.target.round() as usize;
                let pick = (over != active).then(|| actions[over]);
                arena.slide_release(Action::from_id(action), pick);
            }
        }
        row
    }
}

/// Fractional position of the thumb after it was dragged `dx` pixels from segment `from`, and
/// the pixels it was pulled past either end.
fn dragged_position(segments: &[(f32, f32)], from: usize, dx: f32) -> (f32, f32) {
    let center = |i: usize| segments[i].0 + segments[i].1 * 0.5;
    let last = segments.len() - 1;
    let x = center(from) + dx;
    let inside = x.clamp(center(0), center(last));
    let next = (1..last).find(|&i| center(i) >= inside).unwrap_or(last);
    let prev = next.saturating_sub(1);
    let pitch = (center(next) - center(prev)).max(1.0);
    (
        (prev as f32 + (inside - center(prev)) / pitch).min(last as f32),
        x - inside,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const FOLLOW: Spring = Spring::new(700.0, 40.0);

    fn thumb() -> Thumb {
        Thumb {
            key: 9,
            unit: 200.0,
            rest: (20.0, 20.0),
            lifted: (30.0, 25.0),
            flex: Flex::Thumb,
            hop: true,
        }
    }

    fn frames(arena: &mut UiArena, target: f32, raised: bool, n: usize) -> Vec<ThumbPose> {
        (0..n)
            .map(|_| {
                arena.step_animations(1.0 / 60.0);
                thumb().step(arena, target, FOLLOW, raised)
            })
            .collect()
    }

    #[test]
    fn a_held_thumb_lifts_and_a_released_one_returns_to_its_exact_size() {
        let mut arena = UiArena::default();
        assert_eq!(
            thumb().step(&mut arena, 0.0, FOLLOW, false).size,
            (20.0, 20.0)
        );
        let held = frames(&mut arena, 0.0, true, 60).pop().unwrap();
        assert!((held.size.0 - 30.0).abs() < 0.2 && (held.size.1 - 25.0).abs() < 0.2);
        let home = frames(&mut arena, 0.0, false, 240).pop().unwrap();
        assert_eq!((home.size, home.lift), ((20.0, 20.0), 0.0));
        assert!(
            !arena.has_pending_motion(),
            "an idle thumb asks for no frames"
        );
    }

    #[test]
    fn speeding_up_stretches_the_thumb_and_keeps_its_area() {
        let mut arena = UiArena::default();
        frames(&mut arena, 0.0, true, 60);
        let trip = frames(&mut arena, 1.0, true, 40);
        let widest = trip.iter().map(|p| p.size.0).fold(0.0, f32::max);
        assert!(widest > 31.0 && widest < 30.0 * 1.17, "{widest}");
        for p in &trip {
            assert!((p.size.0 * p.size.1 / 750.0 - 1.0).abs() < 0.03);
        }
    }

    #[test]
    fn a_jump_without_a_press_hops_but_a_nudge_does_not() {
        let mut arena = UiArena::default();
        frames(&mut arena, 0.0, false, 2);
        let nudge = frames(&mut arena, 0.02, false, 20);
        assert!(nudge.iter().all(|p| p.lift == 0.0));
        let hop = frames(&mut arena, 1.0, false, 20);
        assert!(hop.iter().any(|p| p.lift > 0.4));
    }

    #[test]
    fn reduced_motion_moves_at_once_and_never_changes_size() {
        let mut arena = UiArena::default();
        arena.reduced_motion = true;
        frames(&mut arena, 0.0, false, 2);
        let p = frames(&mut arena, 1.0, true, 1).pop().unwrap();
        assert_eq!((p.pos, p.size), (1.0, (20.0, 20.0)));
    }

    #[test]
    fn elastic_gives_only_past_the_ends() {
        assert_eq!(elastic(0.4, 0.0, 1.0, 100.0, 5.0), 0.4);
        let past = elastic(9.0, 0.0, 1.0, 100.0, 5.0);
        assert!(past > 1.03 && past <= 1.05);
    }

    #[test]
    fn dragging_should_follow_segments_of_different_widths() {
        let segs = [(4.0, 60.0), (67.0, 100.0), (170.0, 40.0)];
        assert_eq!(dragged_position(&segs, 1, 0.0), (1.0, 0.0));
        assert_eq!(dragged_position(&segs, 0, 41.5), (0.5, 0.0));
        assert_eq!(dragged_position(&segs, 2, 12.0), (2.0, 12.0));
        assert_eq!(dragged_position(&segs, 1, -103.0), (0.0, -20.0));
        assert_eq!(dragged_position(&segs[..1], 0, 9.0), (0.0, 9.0));
    }
}
