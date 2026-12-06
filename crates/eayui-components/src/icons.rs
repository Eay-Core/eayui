//! Crisp geometric GPU icon primitives rendered via instanced SDF rectangles.

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div};

/// Standard icon glyphs rendered natively via GPU SDF geometry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    /// Downward chevron.
    ChevronDown,
    /// Rightward chevron.
    ChevronRight,
    /// Leftward chevron.
    ChevronLeft,
    /// Checkmark glyph.
    Check,
    /// Close (`X`) glyph.
    Close,
    /// Plus (`+`) glyph.
    Plus,
    /// Minus (`-`) glyph.
    Minus,
    /// Search magnifier glyph.
    Search,
    /// Copy double-rect glyph.
    Copy,
    /// Horizontal 3-bar menu / sidebar toggle glyph.
    Menu,
    /// 2x2 dashboard grid glyph.
    Grid,
}

/// Builder for a crisp GPU-rendered [`Icon`].
#[derive(Debug, Clone, Copy)]
pub struct Icon {
    kind: IconKind,
    size: f32,
    color: Option<Rgba>,
}

impl Icon {
    /// Creates a new [`Icon`] of `kind` with default `14px` size.
    #[must_use]
    pub const fn new(kind: IconKind) -> Self {
        Self {
            kind,
            size: 14.0,
            color: None,
        }
    }

    /// Sets the icon square size in logical pixels.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(8.0);
        self
    }

    /// Overrides the icon foreground colour (defaults to `theme.colors.text_secondary`).
    #[must_use]
    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    /// Emits the geometric icon node tree into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let fg = self.color.unwrap_or(theme.colors.text_secondary);
        let s = self.size;
        let stroke = (s * 0.13).clamp(1.25, 2.5);
        let half = s * 0.5;

        let mut parts = Vec::new();
        match self.kind {
            IconKind::Plus => {
                let h_bar = div()
                    .absolute()
                    .inset(Some(half - stroke * 0.5), None, None, Some(s * 0.18))
                    .w(s * 0.64)
                    .h(stroke)
                    .bg(fg)
                    .rounded(stroke)
                    .build(arena);
                let v_bar = div()
                    .absolute()
                    .inset(Some(s * 0.18), None, None, Some(half - stroke * 0.5))
                    .w(stroke)
                    .h(s * 0.64)
                    .bg(fg)
                    .rounded(stroke)
                    .build(arena);
                parts.extend([h_bar, v_bar]);
            }
            IconKind::Minus => {
                let h_bar = div()
                    .absolute()
                    .inset(Some(half - stroke * 0.5), None, None, Some(s * 0.18))
                    .w(s * 0.64)
                    .h(stroke)
                    .bg(fg)
                    .rounded(stroke)
                    .build(arena);
                parts.push(h_bar);
            }
            IconKind::Check => {
                for (dx, dy) in [
                    (0.20, 0.54),
                    (0.32, 0.66),
                    (0.44, 0.72),
                    (0.58, 0.54),
                    (0.72, 0.34),
                ] {
                    parts.push(
                        div()
                            .absolute()
                            .inset(Some(s * dy), None, None, Some(s * dx))
                            .w(stroke * 1.15)
                            .h(stroke * 1.15)
                            .bg(fg)
                            .rounded(stroke)
                            .build(arena),
                    );
                }
            }
            IconKind::Close => {
                for i in 0..5 {
                    let t = 0.22 + (i as f32) * 0.13;
                    parts.push(
                        div()
                            .absolute()
                            .inset(Some(s * t), None, None, Some(s * t))
                            .w(stroke * 1.1)
                            .h(stroke * 1.1)
                            .bg(fg)
                            .rounded(stroke)
                            .build(arena),
                    );
                    parts.push(
                        div()
                            .absolute()
                            .inset(Some(s * t), None, None, Some(s * (0.96 - t)))
                            .w(stroke * 1.1)
                            .h(stroke * 1.1)
                            .bg(fg)
                            .rounded(stroke)
                            .build(arena),
                    );
                }
            }
            IconKind::ChevronDown => {
                for (dx, dy) in [
                    (0.22, 0.36),
                    (0.34, 0.48),
                    (0.46, 0.60),
                    (0.58, 0.48),
                    (0.70, 0.36),
                ] {
                    parts.push(
                        div()
                            .absolute()
                            .inset(Some(s * dy), None, None, Some(s * dx))
                            .w(stroke * 1.1)
                            .h(stroke * 1.1)
                            .bg(fg)
                            .rounded(stroke)
                            .build(arena),
                    );
                }
            }
            IconKind::ChevronRight => {
                for (dx, dy) in [
                    (0.36, 0.22),
                    (0.48, 0.34),
                    (0.60, 0.46),
                    (0.48, 0.58),
                    (0.36, 0.70),
                ] {
                    parts.push(
                        div()
                            .absolute()
                            .inset(Some(s * dy), None, None, Some(s * dx))
                            .w(stroke * 1.1)
                            .h(stroke * 1.1)
                            .bg(fg)
                            .rounded(stroke)
                            .build(arena),
                    );
                }
            }
            IconKind::ChevronLeft => {
                for (dx, dy) in [
                    (0.60, 0.22),
                    (0.48, 0.34),
                    (0.36, 0.46),
                    (0.48, 0.58),
                    (0.60, 0.70),
                ] {
                    parts.push(
                        div()
                            .absolute()
                            .inset(Some(s * dy), None, None, Some(s * dx))
                            .w(stroke * 1.1)
                            .h(stroke * 1.1)
                            .bg(fg)
                            .rounded(stroke)
                            .build(arena),
                    );
                }
            }
            IconKind::Search => {
                let ring = div()
                    .absolute()
                    .inset(Some(s * 0.14), None, None, Some(s * 0.14))
                    .w(s * 0.54)
                    .h(s * 0.54)
                    .border(stroke, fg)
                    .rounded(theme.radius.full)
                    .build(arena);
                let handle = div()
                    .absolute()
                    .inset(Some(s * 0.66), None, None, Some(s * 0.66))
                    .w(s * 0.22)
                    .h(stroke * 1.2)
                    .bg(fg)
                    .rounded(stroke)
                    .build(arena);
                parts.extend([ring, handle]);
            }
            IconKind::Copy => {
                let back = div()
                    .absolute()
                    .inset(Some(s * 0.14), None, None, Some(s * 0.14))
                    .w(s * 0.52)
                    .h(s * 0.58)
                    .border(stroke, fg.with_alpha(0.65))
                    .rounded(2.0)
                    .build(arena);
                let front = div()
                    .absolute()
                    .inset(Some(s * 0.30), None, None, Some(s * 0.34))
                    .w(s * 0.52)
                    .h(s * 0.58)
                    .bg(theme.colors.elevated)
                    .border(stroke, fg)
                    .rounded(2.0)
                    .build(arena);
                parts.extend([back, front]);
            }
            IconKind::Menu => {
                for row_y in [0.22_f32, 0.48, 0.74] {
                    parts.push(
                        div()
                            .absolute()
                            .inset(Some(s * row_y), None, None, Some(s * 0.14))
                            .w(s * 0.72)
                            .h(stroke)
                            .bg(fg)
                            .rounded(stroke)
                            .build(arena),
                    );
                }
            }
            IconKind::Grid => {
                let cell = s * 0.32;
                for (y, x) in [
                    (0.14_f32, 0.14_f32),
                    (0.14, 0.54),
                    (0.54, 0.14),
                    (0.54, 0.54),
                ] {
                    parts.push(
                        div()
                            .absolute()
                            .inset(Some(s * y), None, None, Some(s * x))
                            .w(cell)
                            .h(cell)
                            .border(stroke, fg)
                            .rounded(2.0)
                            .build(arena),
                    );
                }
            }
        }

        div().w(s).h(s).children(parts).build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_should_allocate_geometric_primitives_inside_square_bounds() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();
        let id = Icon::new(IconKind::Plus).size(16.0).build(&mut arena, &t);
        assert_eq!(arena.nodes[id].style.width, Some(16.0));
        assert_eq!(arena.nodes[id].style.height, Some(16.0));
        assert_eq!(arena.nodes[id].children.len(), 2);
    }
}
