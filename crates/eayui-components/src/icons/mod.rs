//! Crisp geometric GPU icon primitives rendered via instanced SDF rectangles.
//!
//! Icons are a curated Lucide-inspired set (not a full SVG port). Every
//! [`IconKind`] supports [`IconStyle::Outline`] and [`IconStyle::Fill`].

mod glyphs_basic;
mod glyphs_extra;
mod glyphs_ui;
mod kinds;
mod prim;
#[cfg(test)]
mod tests;

pub use kinds::{IconKind, IconStyle};

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div};
use prim::Ctx;

/// Builder for a crisp GPU-rendered [`Icon`].
#[derive(Debug, Clone, Copy)]
pub struct Icon {
    kind: IconKind,
    size: f32,
    color: Option<Rgba>,
    style: IconStyle,
}

impl Icon {
    /// Creates a new outline [`Icon`] of `kind` with default `14px` size.
    #[must_use]
    pub const fn new(kind: IconKind) -> Self {
        Self {
            kind,
            size: 14.0,
            color: None,
            style: IconStyle::Outline,
        }
    }

    /// Convenience: filled solid variant of `kind`.
    #[must_use]
    pub const fn filled(kind: IconKind) -> Self {
        Self {
            kind,
            size: 14.0,
            color: None,
            style: IconStyle::Fill,
        }
    }

    /// Sets the icon square size in logical pixels.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(8.0);
        self
    }

    /// Overrides the icon foreground colour (defaults to `theme.colors.text`).
    #[must_use]
    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    /// Selects Outline (default) or Fill (solid) rendering.
    #[must_use]
    pub fn style(mut self, style: IconStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the GPU SDF icon container into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = self.size;
        let color = self.color.unwrap_or(theme.colors.text);
        let stroke = (s * 0.115).clamp(1.2, 2.4);
        let mut ctx = Ctx {
            arena,
            theme,
            s,
            stroke,
            fg: color,
            style: self.style,
        };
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
            | IconKind::ArrowUp
            | IconKind::ArrowDown
            | IconKind::ExternalLink
            | IconKind::Share
            | IconKind::Search
            | IconKind::Copy
            | IconKind::CircleCheck
            | IconKind::CircleX
            | IconKind::CircleHelp
            | IconKind::Ban
            | IconKind::Pencil
            | IconKind::Save
            | IconKind::Clipboard
            | IconKind::Scissors
            | IconKind::Paperclip
            | IconKind::Filter => glyphs_basic::build(&mut ctx, self.kind),
            IconKind::Menu
            | IconKind::Grid
            | IconKind::Layout
            | IconKind::PanelLeft
            | IconKind::MoreHorizontal
            | IconKind::MoreVertical
            | IconKind::Home
            | IconKind::Maximize
            | IconKind::Minimize
            | IconKind::Sun
            | IconKind::Moon
            | IconKind::Command
            | IconKind::Sparkles
            | IconKind::Folder
            | IconKind::File
            | IconKind::Star
            | IconKind::Eye
            | IconKind::EyeOff
            | IconKind::Settings
            | IconKind::Info
            | IconKind::AlertTriangle
            | IconKind::Calendar
            | IconKind::Clock
            | IconKind::GitHub
            | IconKind::Trash
            | IconKind::HardDrive => glyphs_ui::build(&mut ctx, self.kind),
            _ => glyphs_extra::build(&mut ctx, self.kind),
        };
        div().w(s).h(s).shrink_0().children(parts).build(arena)
    }
}
