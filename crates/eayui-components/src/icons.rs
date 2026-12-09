//! Crisp geometric GPU icon primitives rendered via instanced SDF rectangles.

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div};

/// Standard icon glyphs rendered natively via GPU SDF geometry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    /// Downward chevron.
    ChevronDown,
    /// Upward chevron.
    ChevronUp,
    /// Rightward chevron.
    ChevronRight,
    /// Leftward chevron.
    ChevronLeft,
    /// Rightward arrow (`->`).
    ArrowRight,
    /// Leftward arrow (`<-`).
    ArrowLeft,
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
    /// Sun light-mode glyph.
    Sun,
    /// Crescent moon dark-mode glyph.
    Moon,
    /// Command key (`⌘`) glyph.
    Command,
    /// Sparkles / highlight glyph.
    Sparkles,
    /// Folder / directory glyph.
    Folder,
    /// Document / file glyph.
    File,
    /// Five-point star glyph (rating / favorite).
    Star,
    /// Visible eye glyph.
    Eye,
    /// Hidden eye with slash glyph.
    EyeOff,
    /// Gear / settings glyph.
    Settings,
    /// Info (`i`) glyph.
    Info,
    /// Warning exclamation triangle glyph.
    AlertTriangle,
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
            IconKind::ChevronUp => {
                for (dx, dy) in [
                    (0.22, 0.60),
                    (0.34, 0.48),
                    (0.46, 0.36),
                    (0.58, 0.48),
                    (0.70, 0.60),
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
            IconKind::ArrowRight => {
                parts.push(
                    div()
                        .absolute()
                        .inset(Some(half - stroke * 0.5), None, None, Some(s * 0.16))
                        .w(s * 0.64)
                        .h(stroke)
                        .bg(fg)
                        .rounded(stroke)
                        .build(arena),
                );
                for (dx, dy) in [(0.56, 0.26), (0.68, 0.38), (0.68, 0.56), (0.56, 0.68)] {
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
            IconKind::ArrowLeft => {
                parts.push(
                    div()
                        .absolute()
                        .inset(Some(half - stroke * 0.5), None, None, Some(s * 0.20))
                        .w(s * 0.64)
                        .h(stroke)
                        .bg(fg)
                        .rounded(stroke)
                        .build(arena),
                );
                for (dx, dy) in [(0.36, 0.26), (0.24, 0.38), (0.24, 0.56), (0.36, 0.68)] {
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
            IconKind::Sun => {
                let core = div()
                    .absolute()
                    .inset(Some(s * 0.30), None, None, Some(s * 0.30))
                    .w(s * 0.40)
                    .h(s * 0.40)
                    .border(stroke, fg)
                    .rounded(theme.radius.full)
                    .build(arena);
                parts.push(core);
                for (x, y) in [
                    (0.46, 0.08),
                    (0.46, 0.82),
                    (0.08, 0.46),
                    (0.82, 0.46),
                    (0.18, 0.18),
                    (0.74, 0.18),
                    (0.18, 0.74),
                    (0.74, 0.74),
                ] {
                    parts.push(
                        div()
                            .absolute()
                            .inset(Some(s * y), None, None, Some(s * x))
                            .w(stroke)
                            .h(stroke)
                            .bg(fg)
                            .rounded(stroke)
                            .build(arena),
                    );
                }
            }
            IconKind::Moon => {
                let outer = div()
                    .absolute()
                    .inset(Some(s * 0.16), None, None, Some(s * 0.16))
                    .w(s * 0.68)
                    .h(s * 0.68)
                    .bg(fg)
                    .rounded(theme.radius.full)
                    .build(arena);
                let cutout = div()
                    .absolute()
                    .inset(Some(s * 0.12), None, None, Some(s * 0.36))
                    .w(s * 0.56)
                    .h(s * 0.56)
                    .bg(theme.colors.surface)
                    .rounded(theme.radius.full)
                    .build(arena);
                parts.extend([outer, cutout]);
            }
            IconKind::Command => {
                let loop_sz = s * 0.28;
                for (x, y) in [(0.14, 0.14), (0.58, 0.14), (0.14, 0.58), (0.58, 0.58)] {
                    parts.push(
                        div()
                            .absolute()
                            .inset(Some(s * y), None, None, Some(s * x))
                            .w(loop_sz)
                            .h(loop_sz)
                            .border(stroke, fg)
                            .rounded(loop_sz * 0.5)
                            .build(arena),
                    );
                }
                parts.push(
                    div()
                        .absolute()
                        .inset(Some(s * 0.36), None, None, Some(s * 0.36))
                        .w(s * 0.28)
                        .h(s * 0.28)
                        .border(stroke, fg)
                        .build(arena),
                );
            }
            IconKind::Sparkles => {
                // Large 4-point star
                parts.push(
                    div()
                        .absolute()
                        .inset(Some(s * 0.14), None, None, Some(s * 0.42))
                        .w(stroke * 1.1)
                        .h(s * 0.66)
                        .bg(fg)
                        .rounded(stroke)
                        .build(arena),
                );
                parts.push(
                    div()
                        .absolute()
                        .inset(Some(s * 0.42), None, None, Some(s * 0.14))
                        .w(s * 0.66)
                        .h(stroke * 1.1)
                        .bg(fg)
                        .rounded(stroke)
                        .build(arena),
                );
                // Small accent dot
                parts.push(
                    div()
                        .absolute()
                        .inset(Some(s * 0.16), None, None, Some(s * 0.72))
                        .w(stroke * 1.3)
                        .h(stroke * 1.3)
                        .bg(fg.with_alpha(0.75))
                        .rounded(theme.radius.full)
                        .build(arena),
                );
            }
            IconKind::Folder => {
                let tab = div()
                    .absolute()
                    .inset(Some(s * 0.18), None, None, Some(s * 0.12))
                    .w(s * 0.34)
                    .h(s * 0.18)
                    .border(stroke, fg)
                    .rounded(2.0)
                    .build(arena);
                let body = div()
                    .absolute()
                    .inset(Some(s * 0.30), None, None, Some(s * 0.12))
                    .w(s * 0.76)
                    .h(s * 0.52)
                    .bg(theme.colors.surface)
                    .border(stroke, fg)
                    .rounded(2.5)
                    .build(arena);
                parts.extend([tab, body]);
            }
            IconKind::File => {
                let page = div()
                    .absolute()
                    .inset(Some(s * 0.12), None, None, Some(s * 0.20))
                    .w(s * 0.60)
                    .h(s * 0.76)
                    .border(stroke, fg)
                    .rounded(2.0)
                    .build(arena);
                let line1 = div()
                    .absolute()
                    .inset(Some(s * 0.40), None, None, Some(s * 0.34))
                    .w(s * 0.32)
                    .h(stroke * 0.85)
                    .bg(fg.with_alpha(0.7))
                    .rounded(stroke)
                    .build(arena);
                let line2 = div()
                    .absolute()
                    .inset(Some(s * 0.58), None, None, Some(s * 0.34))
                    .w(s * 0.24)
                    .h(stroke * 0.85)
                    .bg(fg.with_alpha(0.7))
                    .rounded(stroke)
                    .build(arena);
                parts.extend([page, line1, line2]);
            }
            IconKind::Star => {
                // Crisp geometric diamond/star composite via SDF rects
                parts.push(
                    div()
                        .absolute()
                        .inset(Some(s * 0.26), None, None, Some(s * 0.26))
                        .w(s * 0.48)
                        .h(s * 0.48)
                        .bg(fg)
                        .rounded(s * 0.14)
                        .build(arena),
                );
                for (x, y, w, h) in [
                    (0.42, 0.10, 0.16, 0.80),
                    (0.10, 0.40, 0.80, 0.16),
                    (0.20, 0.62, 0.18, 0.24),
                    (0.62, 0.62, 0.18, 0.24),
                ] {
                    parts.push(
                        div()
                            .absolute()
                            .inset(Some(s * y), None, None, Some(s * x))
                            .w(s * w)
                            .h(s * h)
                            .bg(fg)
                            .rounded(stroke)
                            .build(arena),
                    );
                }
            }
            IconKind::Eye | IconKind::EyeOff => {
                parts.push(
                    div()
                        .absolute()
                        .inset(Some(s * 0.28), None, None, Some(s * 0.10))
                        .w(s * 0.80)
                        .h(s * 0.44)
                        .border(stroke, fg)
                        .rounded(theme.radius.full)
                        .build(arena),
                );
                parts.push(
                    div()
                        .absolute()
                        .inset(Some(s * 0.39), None, None, Some(s * 0.39))
                        .w(s * 0.22)
                        .h(s * 0.22)
                        .bg(fg)
                        .rounded(theme.radius.full)
                        .build(arena),
                );
                if self.kind == IconKind::EyeOff {
                    for i in 0..5 {
                        let t = 0.16 + (i as f32) * 0.15;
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
                    }
                }
            }
            IconKind::Settings => {
                parts.push(
                    div()
                        .absolute()
                        .inset(Some(s * 0.24), None, None, Some(s * 0.24))
                        .w(s * 0.52)
                        .h(s * 0.52)
                        .border(stroke * 1.2, fg)
                        .rounded(theme.radius.full)
                        .build(arena),
                );
                for (x, y) in [(0.44, 0.10), (0.44, 0.78), (0.10, 0.44), (0.78, 0.44)] {
                    parts.push(
                        div()
                            .absolute()
                            .inset(Some(s * y), None, None, Some(s * x))
                            .w(stroke * 1.2)
                            .h(stroke * 1.2)
                            .bg(fg)
                            .rounded(1.5)
                            .build(arena),
                    );
                }
            }
            IconKind::Info => {
                parts.push(
                    div()
                        .absolute()
                        .inset(Some(s * 0.12), None, None, Some(s * 0.12))
                        .w(s * 0.76)
                        .h(s * 0.76)
                        .border(stroke, fg)
                        .rounded(theme.radius.full)
                        .build(arena),
                );
                parts.push(
                    div()
                        .absolute()
                        .inset(Some(s * 0.28), None, None, Some(half - stroke * 0.5))
                        .w(stroke)
                        .h(stroke)
                        .bg(fg)
                        .rounded(stroke)
                        .build(arena),
                );
                parts.push(
                    div()
                        .absolute()
                        .inset(Some(s * 0.46), None, None, Some(half - stroke * 0.5))
                        .w(stroke)
                        .h(s * 0.26)
                        .bg(fg)
                        .rounded(stroke)
                        .build(arena),
                );
            }
            IconKind::AlertTriangle => {
                parts.push(
                    div()
                        .absolute()
                        .inset(Some(s * 0.14), None, None, Some(s * 0.14))
                        .w(s * 0.72)
                        .h(s * 0.72)
                        .border(stroke, fg)
                        .rounded(3.0)
                        .build(arena),
                );
                parts.push(
                    div()
                        .absolute()
                        .inset(Some(s * 0.28), None, None, Some(half - stroke * 0.5))
                        .w(stroke)
                        .h(s * 0.28)
                        .bg(fg)
                        .rounded(stroke)
                        .build(arena),
                );
                parts.push(
                    div()
                        .absolute()
                        .inset(Some(s * 0.64), None, None, Some(half - stroke * 0.5))
                        .w(stroke)
                        .h(stroke)
                        .bg(fg)
                        .rounded(stroke)
                        .build(arena),
                );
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

    #[test]
    fn all_icon_kinds_should_render_non_empty_geometry() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();
        let all = [
            IconKind::ChevronDown,
            IconKind::ChevronUp,
            IconKind::ChevronRight,
            IconKind::ChevronLeft,
            IconKind::ArrowRight,
            IconKind::ArrowLeft,
            IconKind::Check,
            IconKind::Close,
            IconKind::Plus,
            IconKind::Minus,
            IconKind::Search,
            IconKind::Copy,
            IconKind::Menu,
            IconKind::Grid,
            IconKind::Sun,
            IconKind::Moon,
            IconKind::Command,
            IconKind::Sparkles,
            IconKind::Folder,
            IconKind::File,
            IconKind::Star,
            IconKind::Eye,
            IconKind::EyeOff,
            IconKind::Settings,
            IconKind::Info,
            IconKind::AlertTriangle,
        ];
        for kind in all {
            let id = Icon::new(kind).size(16.0).build(&mut arena, &t);
            assert!(
                !arena.nodes[id].children.is_empty(),
                "icon {kind:?} should emit at least one SDF primitive"
            );
        }
    }
}
