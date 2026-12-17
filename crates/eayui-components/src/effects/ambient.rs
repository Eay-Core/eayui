//! Ambient looping decorations: [`OrbitingCircles`], [`PulseRings`] and
//! [`WordRotate`]. All of them hold still when `arena.reduced_motion` is set.

use crate::{AnimatePreset, AnimatedSwitcher};
use eayui_core::{EayTheme, FontWeight, NodeId, Rgba, UiArena, div, text_weighted};

/// Position of orbiter `i` of `n` at loop `phase` (`0..1`) on a circle of
/// `radius` around the origin; `reverse` orbits counter-clockwise.
#[must_use]
pub fn orbit_position(i: usize, n: usize, phase: f32, radius: f32, reverse: bool) -> (f32, f32) {
    let dir = if reverse { -1.0 } else { 1.0 };
    let a = std::f32::consts::TAU * (i as f32 / n.max(1) as f32 + dir * phase);
    (radius * a.cos(), radius * a.sin())
}

#[derive(Debug, Clone)]
struct Orbit {
    radius: f32,
    items: Vec<NodeId>,
    period_secs: f32,
    reverse: bool,
}

/// A centre element with one or more rings of items orbiting around it
/// (integration logos, team avatars, tech stacks).
#[derive(Debug, Clone)]
pub struct OrbitingCircles {
    center: NodeId,
    orbits: Vec<Orbit>,
    item_size: f32,
    show_paths: bool,
}

impl OrbitingCircles {
    /// Creates the decoration around `center`.
    #[must_use]
    pub const fn new(center: NodeId) -> Self {
        Self {
            center,
            orbits: Vec::new(),
            item_size: 36.0,
            show_paths: true,
        }
    }

    /// Adds a ring of `items` at `radius` px taking `period_secs` per lap.
    #[must_use]
    pub fn orbit(
        mut self,
        radius: f32,
        period_secs: f32,
        items: impl IntoIterator<Item = NodeId>,
    ) -> Self {
        self.orbits.push(Orbit {
            radius,
            items: items.into_iter().collect(),
            period_secs,
            reverse: self.orbits.len() % 2 == 1,
        });
        self
    }

    /// Box each orbiting item is centred in (default `36`).
    #[must_use]
    pub const fn item_size(mut self, size: f32) -> Self {
        self.item_size = size;
        self
    }

    /// Draws the faint circular paths (default `true`).
    #[must_use]
    pub const fn show_paths(mut self, show: bool) -> Self {
        self.show_paths = show;
        self
    }

    /// Emits the decoration into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let outer = self.orbits.iter().map(|o| o.radius).fold(0.0, f32::max);
        let side = (outer + self.item_size) * 2.0;
        let mid = side / 2.0;
        let mut kids = Vec::new();
        for o in &self.orbits {
            if self.show_paths {
                kids.push(
                    div()
                        .absolute()
                        .inset(Some(mid - o.radius), None, None, Some(mid - o.radius))
                        .w(o.radius * 2.0)
                        .h(o.radius * 2.0)
                        .rounded(o.radius)
                        .border(1.0, theme.colors.border)
                        .build(arena),
                );
            }
            let phase = if arena.reduced_motion {
                0.0
            } else {
                arena.loop_phase(o.period_secs)
            };
            let n = o.items.len();
            for (i, &item) in o.items.iter().enumerate() {
                let (x, y) = orbit_position(i, n, phase, o.radius, o.reverse);
                let half = self.item_size / 2.0;
                kids.push(
                    div()
                        .row()
                        .absolute()
                        .inset(Some(mid - half), None, None, Some(mid - half))
                        // translate is not pixel-rounded by layout, so motion stays smooth.
                        .translate(x, y)
                        .w(self.item_size)
                        .h(self.item_size)
                        .items_center()
                        .justify_center()
                        .child(item)
                        .build(arena),
                );
            }
        }
        kids.push(
            div()
                .row()
                .absolute()
                .inset_all(0.0)
                .items_center()
                .justify_center()
                .child(self.center)
                .build(arena),
        );
        div().w(side).h(side).shrink_0().children(kids).build(arena)
    }
}

/// Concentric rings that expand and fade out from a centre element, like a
/// live / recording / "click here" beacon.
#[derive(Debug, Clone, Copy)]
pub struct PulseRings {
    child: NodeId,
    size: f32,
    rings: usize,
    period_secs: f32,
    color: Option<Rgba>,
}

impl PulseRings {
    /// Wraps `child` (centred in a `size` x `size` core, default `48`).
    #[must_use]
    pub const fn new(child: NodeId) -> Self {
        Self {
            child,
            size: 48.0,
            rings: 3,
            period_secs: 2.4,
            color: None,
        }
    }

    /// Core diameter in logical pixels.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Number of staggered rings (default `3`).
    #[must_use]
    pub const fn rings(mut self, rings: usize) -> Self {
        self.rings = rings;
        self
    }

    /// Seconds for one ring to expand and fade (default `2.4`).
    #[must_use]
    pub const fn period_secs(mut self, secs: f32) -> Self {
        self.period_secs = secs;
        self
    }

    /// Ring colour (defaults to `theme.colors.accent`).
    #[must_use]
    pub const fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    /// Emits the beacon into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let color = self.color.unwrap_or(theme.colors.accent);
        let side = self.size * 2.6;
        let mid = side / 2.0;
        let mut kids = Vec::with_capacity(self.rings + 1);
        if !arena.reduced_motion {
            let phase = arena.loop_phase(self.period_secs);
            for r in 0..self.rings {
                let t = (phase + r as f32 / self.rings.max(1) as f32).fract();
                // Grow via scale (not layout size) so the ring never snaps to whole pixels.
                let grow = 1.0 + 1.6 * t;
                let d = self.size;
                kids.push(
                    div()
                        .absolute()
                        .inset(Some(mid - d / 2.0), None, None, Some(mid - d / 2.0))
                        .w(d)
                        .h(d)
                        .scale(grow)
                        .rounded(d / 2.0)
                        .border(1.5 / grow, color.with_alpha(0.7 * (1.0 - t)))
                        .bg(color.with_alpha(0.10 * (1.0 - t)))
                        .build(arena),
                );
            }
        }
        kids.push(
            div()
                .row()
                .absolute()
                .inset(
                    Some(mid - self.size / 2.0),
                    None,
                    None,
                    Some(mid - self.size / 2.0),
                )
                .w(self.size)
                .h(self.size)
                .rounded(self.size / 2.0)
                .items_center()
                .justify_center()
                .bg(color)
                .child(self.child)
                .build(arena),
        );
        div().w(side).h(side).shrink_0().children(kids).build(arena)
    }
}

/// Headline word that cycles through `words`, sliding each new one up into
/// place ("Build for **web** / **desktop** / **mobile**").
#[derive(Debug, Clone)]
pub struct WordRotate<'a> {
    key: u64,
    words: Vec<&'a str>,
    interval_secs: f32,
    size: f32,
    color: Option<Rgba>,
}

impl<'a> WordRotate<'a> {
    /// Creates the rotator; `key` must be stable.
    #[must_use]
    pub fn new(key: u64, words: impl IntoIterator<Item = &'a str>) -> Self {
        Self {
            key,
            words: words.into_iter().collect(),
            interval_secs: 2.2,
            size: 28.0,
            color: None,
        }
    }

    /// Seconds each word stays on screen (default `2.2`).
    #[must_use]
    pub const fn interval_secs(mut self, secs: f32) -> Self {
        self.interval_secs = secs;
        self
    }

    /// Font size (default `28`).
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Text colour (defaults to `theme.colors.accent`).
    #[must_use]
    pub const fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    /// Emits the rotating word into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let n = self.words.len().max(1);
        let idx = if arena.reduced_motion || self.words.len() < 2 {
            0
        } else {
            // shortcut: keeps frames flowing to notice the switch; fine for hero text,
            // swap for a timer wake-up if this ever sits on an otherwise idle screen.
            arena.wants_continuous_frame = true;
            (arena.elapsed_secs / self.interval_secs.max(0.2)) as usize % n
        };
        let word = self.words.get(idx).copied().unwrap_or("");
        let color = self.color.unwrap_or(theme.colors.accent);
        let node = text_weighted(arena, word, color, self.size, FontWeight::Bold);
        AnimatedSwitcher::new(self.key, idx as u64, node)
            .preset(AnimatePreset::SlideUp)
            .distance(self.size * 0.6)
            .motion(theme.motion)
            .w_full(false)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orbiters_should_spread_evenly_and_move_with_phase() {
        let (x0, y0) = orbit_position(0, 4, 0.0, 10.0, false);
        let (x1, y1) = orbit_position(1, 4, 0.0, 10.0, false);
        assert!((x0 - 10.0).abs() < 1e-4 && y0.abs() < 1e-4);
        assert!(x1.abs() < 1e-4 && (y1 - 10.0).abs() < 1e-4);
        let (xr, _) = orbit_position(0, 4, 0.25, 10.0, true);
        assert!(
            xr.abs() < 1e-4,
            "quarter lap moves the first orbiter off the x axis"
        );
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn ambient_effects_should_freeze_under_reduced_motion() {
        let theme = EayTheme::dark();
        let mut arena = UiArena::default();
        arena.reduced_motion = true;
        let core = div().build(&mut arena);
        let beacon = PulseRings::new(core).build(&mut arena, &theme);
        assert_eq!(arena.nodes[beacon].children.len(), 1, "only the core");
        assert!(!arena.wants_continuous_frame);
        let _ = WordRotate::new(1, ["web", "desktop"]).build(&mut arena, &theme);
        assert!(!arena.wants_continuous_frame);
    }
}
