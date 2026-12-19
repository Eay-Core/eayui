//! [`Confetti`]: a burst of particles that celebrates a finished action.

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div};
use std::f32::consts::TAU;

const CONFETTI_KEY: u64 = 0x434F_4E46_0000_0000;
/// How quickly air drag slows a particle: it covers most of its reach in this many seconds.
const DRAG_SECS: f32 = 0.35;

/// Where one [`Confetti`] particle is, `secs` after the burst.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConfettiParticle {
    /// Horizontal distance from the burst centre in logical pixels.
    pub x: f32,
    /// Vertical distance from the burst centre (positive is down).
    pub y: f32,
    /// Clockwise rotation in degrees.
    pub rotation: f32,
    /// Size multiplier (`0.6..1.0`), so the pieces are not all alike.
    pub scale: f32,
}

/// Repeatable pseudo-random number in `0..1` for particle `index` and a `salt`.
fn noise(index: usize, salt: u32) -> f32 {
    let mut h = (index as u32)
        .wrapping_mul(0x9E37_79B9)
        .wrapping_add(salt.wrapping_mul(0x85EB_CA6B));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0xFFFF) as f32 / 65_535.0
}

/// Position of particle `index` of `count`, `secs` after a burst thrown with
/// initial speed `power` (logical px/s) under `gravity` (px/s²).
///
/// Directions are spread evenly around the circle with a little jitter and an
/// upward bias; drag slows each piece quickly, then gravity takes over. The
/// same arguments always give the same answer, so a burst looks identical on
/// every frame rate.
#[must_use]
pub fn confetti_particle(
    index: usize,
    count: usize,
    secs: f32,
    power: f32,
    gravity: f32,
) -> ConfettiParticle {
    let t = secs.max(0.0);
    let angle = (index as f32 + noise(index, 1)) / count.max(1) as f32 * TAU;
    let speed = power * (0.45 + 0.55 * noise(index, 2));
    let reach = DRAG_SECS * (1.0 - (-t / DRAG_SECS).exp());
    let spin = (noise(index, 3) - 0.5) * 1440.0;
    ConfettiParticle {
        x: angle.cos() * speed * reach,
        // Thrown slightly upward so the burst arcs instead of just dropping.
        y: (angle.sin() * speed - power * 0.35) * reach + 0.5 * gravity * t * t,
        rotation: spin * t,
        scale: 0.6 + 0.4 * noise(index, 4),
    }
}

/// Wraps `child` and throws a burst of confetti from its centre every time
/// `burst` changes (for example a counter you bump when a task completes).
///
/// Nothing plays on first appearance or under `UiArena::reduced_motion`. The
/// particles paint above nearby content and never take pointer events.
#[derive(Debug, Clone)]
pub struct Confetti {
    key: u64,
    burst: u64,
    child: NodeId,
    count: usize,
    power: f32,
    gravity: f32,
    duration_ms: u32,
    particle_size: f32,
    colors: Vec<Rgba>,
}

impl Confetti {
    /// Wraps `child`; `key` must be stable and unique on screen. Change `burst` to fire.
    #[must_use]
    pub const fn new(key: u64, burst: u64, child: NodeId) -> Self {
        Self {
            key,
            burst,
            child,
            count: 28,
            power: 520.0,
            gravity: 900.0,
            duration_ms: 1400,
            particle_size: 8.0,
            colors: Vec::new(),
        }
    }

    /// Number of particles (default `28`, at most `200`).
    #[must_use]
    pub const fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    /// Initial speed in logical px/s; higher throws the pieces farther (default `520`).
    #[must_use]
    pub const fn power(mut self, power: f32) -> Self {
        self.power = power;
        self
    }

    /// Downward pull in px/s² (default `900`; `0` for a weightless puff).
    #[must_use]
    pub const fn gravity(mut self, gravity: f32) -> Self {
        self.gravity = gravity;
        self
    }

    /// How long one burst stays on screen (default `1400` ms).
    #[must_use]
    pub const fn duration_ms(mut self, ms: u32) -> Self {
        self.duration_ms = ms;
        self
    }

    /// Length of the largest piece in logical pixels (default `8`).
    #[must_use]
    pub const fn particle_size(mut self, size: f32) -> Self {
        self.particle_size = size;
        self
    }

    /// Piece colours, used in turn (default: the theme's chart palette).
    #[must_use]
    pub fn colors(mut self, colors: impl IntoIterator<Item = Rgba>) -> Self {
        self.colors = colors.into_iter().collect();
        self
    }

    /// Emits the wrapper, plus the particles while a burst is playing.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let key = CONFETTI_KEY ^ self.key.wrapping_mul(8191);
        if let Some(seen) = arena.transition_keys.insert(key, self.burst)
            && seen != self.burst
        {
            arena.stagger_starts.insert(key, arena.elapsed_secs);
        }
        let duration = self.duration_ms.max(1) as f32 / 1000.0;
        let progress = if arena.stagger_starts.contains_key(&key) {
            arena.stagger_progress(key, 0.0, duration)
        } else {
            1.0
        };
        let wrapper = div().row().shrink_0().child(self.child);
        if progress >= 1.0 {
            return wrapper.build(arena);
        }

        let palette: &[Rgba] = if self.colors.is_empty() {
            &theme.colors.chart
        } else {
            &self.colors
        };
        let count = self.count.clamp(1, 200);
        let secs = progress * duration;
        // Hold full strength, then fade over the last 40%.
        let fade = ((1.0 - progress) / 0.4).min(1.0);
        let pieces: Vec<NodeId> = (0..count)
            .map(|i| {
                let p = confetti_particle(i, count, secs, self.power, self.gravity);
                let long = self.particle_size * p.scale;
                // Every third piece is a dot; the rest are paper strips.
                let (w, h, radius) = if i % 3 == 0 {
                    (long * 0.7, long * 0.7, long * 0.35)
                } else {
                    (long, long * 0.45, 1.0)
                };
                div()
                    .absolute()
                    .inset(Some(-h / 2.0), None, None, Some(-w / 2.0))
                    .w(w)
                    .h(h)
                    .rounded(radius)
                    .bg(palette[i % palette.len()])
                    .translate(p.x, p.y)
                    .rotate(p.rotation)
                    .opacity(fade)
                    .build(arena)
            })
            .collect();
        // A zero-size anchor centred over the child; pieces are placed around it.
        let anchor = div().w(0.0).h(0.0).children(pieces).build(arena);
        let layer = div()
            .absolute()
            .inset_all(0.0)
            .row()
            .items_center()
            .justify_center()
            .escape_clip()
            .z_index(40)
            .child(anchor)
            .build(arena);
        wrapper.child(layer).build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confetti_particle_should_start_at_the_centre_and_end_up_falling() {
        for i in 0..12 {
            let start = confetti_particle(i, 12, 0.0, 500.0, 900.0);
            assert_eq!((start.x, start.y, start.rotation), (0.0, 0.0, 0.0));
            assert!((0.6..=1.0).contains(&start.scale));
            // Same inputs, same answer.
            assert_eq!(start, confetti_particle(i, 12, 0.0, 500.0, 900.0));
            let early = confetti_particle(i, 12, 0.6, 500.0, 900.0);
            let late = confetti_particle(i, 12, 1.4, 500.0, 900.0);
            assert!(late.y > early.y, "piece {i} should be falling");
        }
        // Pieces leave in different directions.
        let xs: Vec<f32> = (0..12)
            .map(|i| confetti_particle(i, 12, 0.3, 500.0, 900.0).x)
            .collect();
        assert!(xs.iter().any(|x| *x > 20.0) && xs.iter().any(|x| *x < -20.0));
    }

    #[test]
    fn confetti_should_play_only_when_the_burst_value_changes() {
        let theme = EayTheme::dark();
        let mut arena = UiArena::default();
        let frame = |arena: &mut UiArena, burst: u64| {
            arena.clear();
            let child = div().w(80.0).h(32.0).build(arena);
            let node = Confetti::new(1, burst, child)
                .count(10)
                .build(arena, &theme);
            arena.nodes[node].children.len()
        };
        // First appearance and unchanged value: just the child.
        assert_eq!(frame(&mut arena, 0), 1);
        assert_eq!(frame(&mut arena, 0), 1);
        // A new value adds the particle layer and asks for full-rate frames.
        assert_eq!(frame(&mut arena, 1), 2);
        assert!(arena.wants_smooth_frame);
        arena.elapsed_secs += 2.0;
        assert_eq!(frame(&mut arena, 1), 1);
        // Reduced motion never shows particles.
        arena.reduced_motion = true;
        assert_eq!(frame(&mut arena, 2), 1);
    }
}
