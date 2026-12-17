//! [`PatternBackground`]: a dot / grid / plus pattern that fades out towards
//! its edges and swells under the pointer. Drop it behind a hero or section.

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div};

/// The mark repeated by a [`PatternBackground`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PatternKind {
    /// Round dots on every cell (halftone look).
    #[default]
    Dots,
    /// Hairline grid lines.
    Grid,
    /// Small `+` marks (drafting-board look).
    Plus,
}

/// A repeating dot / grid / plus pattern with an elliptical edge fade and an
/// optional pointer lens. Fills its parent (`absolute`, inset 0) at the given
/// `width` x `height`, so place it first inside a relative container.
#[derive(Debug, Clone, Copy)]
pub struct PatternBackground {
    kind: PatternKind,
    width: f32,
    height: f32,
    gap: f32,
    size: f32,
    color: Option<Rgba>,
    accent: Option<Rgba>,
    fade: f32,
    focus: [f32; 2],
    offset: [f32; 2],
    track: Option<u64>,
    lens: f32,
}

/// Opacity mask at normalised position `(u, v)`: 1 inside the focus ellipse,
/// easing to 0 at the edges. `fade = 0` disables the mask.
#[must_use]
pub fn pattern_mask(u: f32, v: f32, focus: [f32; 2], fade: f32) -> f32 {
    if fade <= 0.0 {
        return 1.0;
    }
    let dx = (u - focus[0]) / 0.75;
    let dy = (v - focus[1]) / 0.75;
    let r = (dx * dx + dy * dy).sqrt();
    let inner = (1.0 - fade).clamp(0.0, 0.95);
    1.0 - smoothstep(inner, 1.0, r)
}

/// Lens strength (`0..1`) for a mark at distance `d` from the pointer.
#[must_use]
pub fn pattern_lens(d: f32, radius: f32) -> f32 {
    if radius <= 0.0 {
        return 0.0;
    }
    1.0 - smoothstep(0.0, 1.0, d / radius)
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl PatternBackground {
    /// A dot pattern covering `width` x `height` logical pixels.
    #[must_use]
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            kind: PatternKind::Dots,
            width: width.max(1.0),
            height: height.max(1.0),
            gap: 24.0,
            size: 1.5,
            color: None,
            accent: None,
            fade: 0.6,
            focus: [0.5, 0.35],
            offset: [0.0, 0.0],
            track: None,
            lens: 160.0,
        }
    }

    /// Dots, grid lines or plus marks.
    #[must_use]
    pub fn kind(mut self, kind: PatternKind) -> Self {
        self.kind = kind;
        self
    }

    /// Cell pitch in pixels (clamped to at least 8).
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(8.0);
        self
    }

    /// Dot radius, line width or plus arm thickness in pixels.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(0.5);
        self
    }

    /// Mark colour (defaults to the theme's muted text at low alpha).
    #[must_use]
    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    /// Colour marks blend towards under the pointer lens (defaults to the accent).
    #[must_use]
    pub fn accent(mut self, accent: Rgba) -> Self {
        self.accent = Some(accent);
        self
    }

    /// Edge fade amount `0..1`: 0 = no fade, 1 = only the focus point is solid.
    #[must_use]
    pub fn fade(mut self, fade: f32) -> Self {
        self.fade = fade.clamp(0.0, 1.0);
        self
    }

    /// Centre of the visible area, normalised (`[0.5, 0.5]` = middle).
    #[must_use]
    pub fn focus(mut self, x: f32, y: f32) -> Self {
        self.focus = [x, y];
        self
    }

    /// Scrolls the pattern (e.g. scroll parallax). Wraps every `gap`, so any
    /// value is fine.
    #[must_use]
    pub fn offset(mut self, x: f32, y: f32) -> Self {
        self.offset = [x, y];
        self
    }

    /// Enables the pointer lens: marks near the cursor grow and take the
    /// accent colour. `key` tracks this node's bounds; give each instance its own.
    #[must_use]
    pub fn interactive(mut self, key: u64) -> Self {
        self.track = Some(key);
        self
    }

    /// Pointer lens radius in pixels (0 disables the lens).
    #[must_use]
    pub fn lens_radius(mut self, radius: f32) -> Self {
        self.lens = radius.max(0.0);
        self
    }

    /// Builds the pattern layer.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let base = self.color.unwrap_or_else(|| {
            c.text_muted
                .with_alpha(if theme.is_dark() { 0.32 } else { 0.38 })
        });
        let accent = self.accent.unwrap_or(c.accent);
        let pointer = self
            .track
            .and_then(|k| arena.pointer_in(k))
            .map(|(x, y, _)| (x, y));
        let (w, h, g) = (self.width, self.height, self.gap);
        let ox = self.offset[0].rem_euclid(g);
        let oy = self.offset[1].rem_euclid(g);
        let cols = (w / g).ceil() as i32 + 1;
        let rows = (h / g).ceil() as i32 + 1;

        let mut kids = Vec::new();
        let mark = |x: f32, y: f32| -> Option<(f32, Rgba, f32)> {
            let m = pattern_mask(x / w, y / h, self.focus, self.fade);
            let k = pointer.map_or(0.0, |(px, py)| {
                pattern_lens(((x - px).powi(2) + (y - py).powi(2)).sqrt(), self.lens)
            });
            let alpha = base.a * m + (1.0 - base.a * m) * 0.7 * k;
            (alpha > 0.015).then(|| (k, base.lerp(accent, k).with_alpha(alpha), 1.0 + 1.3 * k))
        };

        match self.kind {
            PatternKind::Grid => {
                // Lines take the mask at their midpoint on the focus axis.
                for i in 0..cols {
                    let x = i as f32 * g + ox - g;
                    if let Some((_, col, _)) = mark(x, h * self.focus[1]) {
                        kids.push(line(arena, x, 0.0, self.size, h, col));
                    }
                }
                for j in 0..rows {
                    let y = j as f32 * g + oy - g;
                    if let Some((_, col, _)) = mark(w * self.focus[0], y) {
                        kids.push(line(arena, 0.0, y, w, self.size, col));
                    }
                }
                // Light the crossings under the pointer.
                if let Some((px, py)) = pointer {
                    let reach = (self.lens / g).ceil() as i32;
                    let (ci, cj) = (
                        ((px - ox) / g).round() as i32,
                        ((py - oy) / g).round() as i32,
                    );
                    for i in ci - reach..=ci + reach {
                        for j in cj - reach..=cj + reach {
                            let (x, y) = (i as f32 * g + ox, j as f32 * g + oy);
                            if let Some((k, col, _)) = mark(x, y)
                                && k > 0.05
                            {
                                let d = 2.0 + 3.0 * k;
                                kids.push(dot(arena, x, y, d, col));
                            }
                        }
                    }
                }
            }
            PatternKind::Dots | PatternKind::Plus => {
                for j in 0..rows {
                    for i in 0..cols {
                        let x = i as f32 * g + ox - g * 0.5;
                        let y = j as f32 * g + oy - g * 0.5;
                        let Some((_, col, grow)) = mark(x, y) else {
                            continue;
                        };
                        if self.kind == PatternKind::Dots {
                            kids.push(dot(arena, x, y, self.size * 2.0 * grow, col));
                        } else {
                            let arm = (g * 0.22).max(4.0) * grow;
                            kids.push(line(
                                arena,
                                x - arm,
                                y - self.size * 0.5,
                                arm * 2.0,
                                self.size,
                                col,
                            ));
                            kids.push(line(
                                arena,
                                x - self.size * 0.5,
                                y - arm,
                                self.size,
                                arm * 2.0,
                                col,
                            ));
                        }
                    }
                }
            }
        }

        let mut root = div().absolute().inset_all(0.0).clip().children(kids);
        if let Some(k) = self.track {
            root = root.track_bounds(k);
        }
        root.build(arena)
    }
}

fn dot(arena: &mut UiArena, cx: f32, cy: f32, d: f32, color: Rgba) -> NodeId {
    div()
        .absolute()
        .inset(Some(cy - d * 0.5), None, None, Some(cx - d * 0.5))
        .w(d)
        .h(d)
        .rounded(d * 0.5)
        .bg(color)
        .build(arena)
}

fn line(arena: &mut UiArena, x: f32, y: f32, w: f32, h: f32, color: Rgba) -> NodeId {
    div()
        .absolute()
        .inset(Some(y), None, None, Some(x))
        .w(w)
        .h(h)
        .bg(color)
        .build(arena)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask_should_be_solid_at_focus_and_clear_at_far_corner() {
        assert!((pattern_mask(0.5, 0.35, [0.5, 0.35], 0.6) - 1.0).abs() < 1e-5);
        assert!(pattern_mask(1.5, 1.5, [0.5, 0.35], 0.6) < 1e-5);
        assert!((pattern_mask(1.5, 1.5, [0.5, 0.35], 0.0) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn lens_should_peak_under_pointer_and_vanish_past_radius() {
        assert!((pattern_lens(0.0, 100.0) - 1.0).abs() < 1e-5);
        assert!(pattern_lens(120.0, 100.0) < 1e-5);
        assert!(pattern_lens(10.0, 0.0) < 1e-5);
    }

    #[test]
    fn faded_cells_should_be_skipped() {
        let theme = EayTheme::dark();
        let mut arena = UiArena::default();
        let before = arena.nodes.len();
        PatternBackground::new(400.0, 400.0)
            .fade(0.0)
            .build(&mut arena, &theme);
        let full = arena.nodes.len() - before;
        let before = arena.nodes.len();
        PatternBackground::new(400.0, 400.0)
            .fade(0.9)
            .build(&mut arena, &theme);
        assert!(arena.nodes.len() - before < full);
    }
}
