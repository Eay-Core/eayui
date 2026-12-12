//! Crisp geometric GPU icon primitives rendered via instanced SDF rectangles.

mod glyphs_basic;
mod glyphs_ui;
#[cfg(test)]
mod tests;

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
    /// Calendar grid glyph.
    Calendar,
    /// Clock / time dial glyph.
    Clock,
    /// GitHub Octocat repository glyph.
    GitHub,
    /// Trash can glyph (delete / move to trash).
    Trash,
    /// Hard drive / disk volume glyph.
    HardDrive,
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
    /// Emits the GPU SDF icon container into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = self.size;
        let color = self.color.unwrap_or(theme.colors.text);
        let stroke = (s * 0.115).clamp(1.2, 2.4);
        let parts = match self.kind {
            IconKind::Plus
            | IconKind::Minus
            | IconKind::Check
            | IconKind::Close
            | IconKind::ChevronDown
            | IconKind::ChevronUp
            | IconKind::ChevronRight
            | IconKind::ChevronLeft
            | IconKind::ArrowRight
            | IconKind::ArrowLeft
            | IconKind::Search
            | IconKind::Copy => {
                glyphs_basic::build_basic_glyph(arena, theme, self.kind, s, stroke, color)
            }
            _ => glyphs_ui::build_ui_glyph(arena, theme, self.kind, s, stroke, color),
        };
        div().w(s).h(s).shrink_0().children(parts).build(arena)
    }
}
