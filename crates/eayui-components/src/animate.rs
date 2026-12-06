//! GPU entrance & staggered motion wrappers: [`Animate`] and [`AnimateGroup`],
//! inspired by `rust-ui.com/docs/components/animate-group` in 100% Pure Rust GPU.

use eayui_core::{NodeId, UiArena, div};

/// Motion preset applied by [`Animate`] and [`AnimateGroup`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AnimatePreset {
    /// Pure opacity fade-in (`0.0 -> 1.0`).
    Fade,
    /// Smooth upward glide + fade-in (default, classic modern UI entrance).
    #[default]
    SlideUp,
    /// Smooth downward glide + fade-in.
    SlideDown,
    /// Smooth right-to-left slide + fade-in.
    SlideLeft,
    /// Smooth left-to-right slide + fade-in.
    SlideRight,
    /// Snappy micro-pop upward glide with subtle overshoot feel.
    Pop,
}

/// Computes visual `(dx, dy)` pixel offset for `preset`, `distance`, and eased `progress` (`0..=1`).
#[must_use]
pub fn compute_animate_offset(preset: AnimatePreset, distance: f32, progress: f32) -> (f32, f32) {
    let rem = (1.0 - progress.clamp(0.0, 1.0)).max(0.0);
    let d = distance.max(0.0);
    match preset {
        AnimatePreset::Fade => (0.0, 0.0),
        AnimatePreset::SlideUp => (0.0, d * rem),
        AnimatePreset::SlideDown => (0.0, -d * rem),
        AnimatePreset::SlideLeft => (d * rem, 0.0),
        AnimatePreset::SlideRight => (-d * rem, 0.0),
        AnimatePreset::Pop => (0.0, d * 0.65 * rem),
    }
}

/// Single-child GPU entrance animation wrapper with cubic ease-out opacity & translation.
#[derive(Debug, Clone, Copy)]
pub struct Animate {
    child: NodeId,
    id: u64,
    preset: AnimatePreset,
    delay_ms: u32,
    duration_ms: u32,
    distance: f32,
    grow: bool,
    w_full: bool,
}

impl Animate {
    /// Wraps `child` in an [`Animate`] container keyed by `id`.
    #[must_use]
    pub const fn new(id: u64, child: NodeId) -> Self {
        Self {
            child,
            id,
            preset: AnimatePreset::SlideUp,
            delay_ms: 0,
            duration_ms: 320,
            distance: 16.0,
            grow: false,
            w_full: false,
        }
    }

    /// Sets the motion preset (`Fade`, `SlideUp`, `SlideDown`, `SlideLeft`, `SlideRight`, `Pop`).
    #[must_use]
    pub const fn preset(mut self, preset: AnimatePreset) -> Self {
        self.preset = preset;
        self
    }

    /// Sets entrance delay in milliseconds (default `0`).
    #[must_use]
    pub const fn delay_ms(mut self, delay_ms: u32) -> Self {
        self.delay_ms = delay_ms;
        self
    }

    /// Sets animation duration in milliseconds (default `320`).
    #[must_use]
    pub const fn duration_ms(mut self, duration_ms: u32) -> Self {
        self.duration_ms = duration_ms;
        self
    }

    /// Sets travel distance in logical pixels for slide presets (default `16.0`).
    #[must_use]
    pub const fn distance(mut self, distance: f32) -> Self {
        self.distance = distance;
        self
    }

    /// Makes the wrapper stretch with `flex_grow = 1.0`.
    #[must_use]
    pub const fn grow(mut self, grow: bool) -> Self {
        self.grow = grow;
        self
    }

    /// Makes the wrapper span `100%` of its parent width.
    #[must_use]
    pub const fn w_full(mut self, w_full: bool) -> Self {
        self.w_full = w_full;
        self
    }

    /// Emits the animated wrapper node into `arena`.
    pub fn build(self, arena: &mut UiArena) -> NodeId {
        let key = 0x414E_494D_0000_0000 ^ self.id;
        let t = arena.animate_stagger(
            key,
            self.delay_ms as f32 / 1000.0,
            self.duration_ms.max(16) as f32 / 1000.0,
        );
        let (dx, dy) = compute_animate_offset(self.preset, self.distance, t);
        let mut b = div().col().opacity(t).translate(dx, dy).child(self.child);
        if self.grow {
            b = b.grow(1.0);
        }
        if self.w_full {
            b = b.w_full();
        }
        b.build(arena)
    }
}

/// Staggered multi-child GPU entrance container that animates each child in
/// sequence (`delay = base_delay + idx * stagger_ms`).
#[derive(Debug, Clone)]
pub struct AnimateGroup {
    id: u64,
    children: Vec<NodeId>,
    preset: AnimatePreset,
    base_delay_ms: u32,
    stagger_ms: u32,
    duration_ms: u32,
    distance: f32,
    horizontal: bool,
    gap: f32,
    w_full: bool,
}

impl AnimateGroup {
    /// Creates a vertical [`AnimateGroup`] keyed by `id` wrapping `children`.
    #[must_use]
    pub fn new(id: u64, children: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            id,
            children: children.into_iter().collect(),
            preset: AnimatePreset::SlideUp,
            base_delay_ms: 0,
            stagger_ms: 55,
            duration_ms: 320,
            distance: 16.0,
            horizontal: false,
            gap: 12.0,
            w_full: true,
        }
    }

    /// Sets the motion preset applied to every child.
    #[must_use]
    pub const fn preset(mut self, preset: AnimatePreset) -> Self {
        self.preset = preset;
        self
    }

    /// Sets initial delay before the first child animates (default `0`).
    #[must_use]
    pub const fn base_delay_ms(mut self, ms: u32) -> Self {
        self.base_delay_ms = ms;
        self
    }

    /// Sets stagger delay between consecutive children in milliseconds (default `55`).
    #[must_use]
    pub const fn stagger_ms(mut self, ms: u32) -> Self {
        self.stagger_ms = ms;
        self
    }

    /// Sets each child's animation duration in milliseconds (default `320`).
    #[must_use]
    pub const fn duration_ms(mut self, ms: u32) -> Self {
        self.duration_ms = ms;
        self
    }

    /// Sets slide distance in logical pixels (default `16.0`).
    #[must_use]
    pub const fn distance(mut self, distance: f32) -> Self {
        self.distance = distance;
        self
    }

    /// Lays children out horizontally in a row instead of a vertical column.
    #[must_use]
    pub const fn row(mut self) -> Self {
        self.horizontal = true;
        self
    }

    /// Sets gap between children in logical pixels (default `12.0`).
    #[must_use]
    pub const fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Controls whether the group spans `100%` of its parent width (default `true`).
    #[must_use]
    pub const fn w_full(mut self, w_full: bool) -> Self {
        self.w_full = w_full;
        self
    }

    /// Emits the staggered animated group into `arena`.
    pub fn build(self, arena: &mut UiArena) -> NodeId {
        let wrapped: Vec<NodeId> = self
            .children
            .into_iter()
            .enumerate()
            .map(|(i, child)| {
                let item_key = (self.id.wrapping_mul(131)) ^ (i as u64 + 1);
                let delay = self
                    .base_delay_ms
                    .saturating_add(self.stagger_ms * i as u32);
                Animate::new(item_key, child)
                    .preset(self.preset)
                    .delay_ms(delay)
                    .duration_ms(self.duration_ms)
                    .distance(self.distance)
                    .grow(self.horizontal)
                    .w_full(!self.horizontal && self.w_full)
                    .build(arena)
            })
            .collect();

        let mut container = if self.horizontal {
            div().row()
        } else {
            div().col()
        };
        if self.w_full {
            container = container.w_full();
        }
        container.gap(self.gap).children(wrapped).build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute_animate_offset_should_reach_zero_at_completion() {
        assert_eq!(
            compute_animate_offset(AnimatePreset::SlideUp, 20.0, 0.0),
            (0.0, 20.0)
        );
        assert_eq!(
            compute_animate_offset(AnimatePreset::SlideUp, 20.0, 1.0),
            (0.0, 0.0)
        );
        assert_eq!(
            compute_animate_offset(AnimatePreset::SlideLeft, 16.0, 0.0),
            (16.0, 0.0)
        );
        assert_eq!(
            compute_animate_offset(AnimatePreset::Fade, 20.0, 0.0),
            (0.0, 0.0)
        );
    }

    #[test]
    fn animate_and_animate_group_should_set_opacity_and_request_frames() {
        let mut arena = UiArena::default();
        let c1 = div().h(20.0).build(&mut arena);
        let c2 = div().h(20.0).build(&mut arena);
        let grp = AnimateGroup::new(7, [c1, c2])
            .preset(AnimatePreset::SlideUp)
            .stagger_ms(50)
            .build(&mut arena);
        assert!(arena.wants_continuous_frame);
        assert_eq!(arena.nodes[grp].children.len(), 2);
    }
}
