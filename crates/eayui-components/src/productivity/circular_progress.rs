//! Determinate [`CircularProgress`] ring with an optional percent label.

use std::f32::consts::{FRAC_PI_2, TAU};

use eayui_core::{EayTheme, GpuShape, NodeId, Rgba, UiArena, div, text_medium};

/// Style overrides for [`CircularProgress`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CircularProgressStyle {
    /// Override track colour.
    pub track: Option<Rgba>,
    /// Override progress colour.
    pub fill: Option<Rgba>,
}

/// Resolved ring colours.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedCircularProgressStyle {
    /// Full-circle track.
    pub track: Rgba,
    /// Progress arc.
    pub fill: Rgba,
}

/// Resolves [`CircularProgress`] colours.
#[must_use]
pub fn resolve_circular_progress_style(
    theme: &EayTheme,
    overrides: CircularProgressStyle,
) -> ResolvedCircularProgressStyle {
    ResolvedCircularProgressStyle {
        track: overrides.track.unwrap_or(theme.colors.border),
        fill: overrides.fill.unwrap_or(theme.colors.accent),
    }
}

/// Determinate progress ring (`0.0..=1.0`) with an optional center label.
#[derive(Debug, Clone, Copy)]
pub struct CircularProgress {
    value: f32,
    size: f32,
    show_label: bool,
    style: CircularProgressStyle,
}

impl CircularProgress {
    /// Creates a ring for `value` clamped to `0.0..=1.0`.
    #[must_use]
    pub fn new(value: f32) -> Self {
        Self {
            value,
            size: 56.0,
            show_label: true,
            style: CircularProgressStyle::default(),
        }
    }

    /// Outer diameter in logical pixels.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(24.0);
        self
    }

    /// Shows a percent label in the hole.
    #[must_use]
    pub fn show_label(mut self, show: bool) -> Self {
        self.show_label = show;
        self
    }

    /// Applies colour overrides.
    #[must_use]
    pub fn style(mut self, style: CircularProgressStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the ring.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_circular_progress_style(theme, self.style);
        let v = if self.value.is_finite() {
            self.value.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let d = self.size;
        let track = ring(arena, d, s.track, TAU);
        let fill = ring(arena, d, s.fill, TAU * v);
        let mut kids = vec![track, fill];
        if self.show_label {
            let pct = format!("{}%", (v * 100.0).round() as i32);
            kids.push(text_medium(
                arena,
                pct,
                theme.colors.text,
                theme.type_scale.caption,
            ));
        }
        div()
            .row()
            .w(d)
            .h(d)
            .items_center()
            .justify_center()
            .children(kids)
            .build(arena)
    }
}

fn ring(arena: &mut UiArena, size: f32, color: Rgba, sweep: f32) -> NodeId {
    div()
        .absolute()
        .inset_all(0.0)
        .w(size)
        .h(size)
        .bg(color)
        .gpu_shape(GpuShape::Arc {
            inner_ratio: 0.72,
            start_rad: -FRAC_PI_2,
            sweep_rad: sweep.max(0.0),
            gap_px: 0.0,
            rounded_caps: true,
        })
        .build(arena)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_style_should_use_accent_fill() {
        let t = EayTheme::dark();
        let s = resolve_circular_progress_style(&t, CircularProgressStyle::default());
        assert_eq!(s.fill, t.colors.accent);
        let mut arena = UiArena::default();
        let id = CircularProgress::new(0.5).build(&mut arena, &t);
        assert_eq!(arena.nodes[id].children.len(), 3);
    }
}
