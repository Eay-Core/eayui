use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div};

use crate::BORDER_W;

/// Orientation of a [`Separator`] divider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SeparatorOrientation {
    /// Horizontal hairline spanning available width.
    #[default]
    Horizontal,
    /// Vertical hairline spanning an explicit height (or parent cross-axis).
    Vertical,
}

/// Per-instance style overrides for [`Separator`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SeparatorStyle {
    /// Override divider stroke colour.
    pub color: Option<Rgba>,
    /// Override divider thickness in logical pixels (default `1.0`).
    pub thickness: Option<f32>,
    /// Override outer margin along the cross axis in logical pixels.
    pub margin: Option<f32>,
    /// Override explicit length in logical pixels (optional).
    pub length: Option<f32>,
}

/// Fully resolved visual properties for [`Separator`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedSeparatorStyle {
    /// Divider stroke colour.
    pub color: Rgba,
    /// Divider thickness in logical pixels.
    pub thickness: f32,
    /// Margin applied around the divider along the cross axis.
    pub margin: f32,
    /// Optional explicit length in logical pixels.
    pub length: Option<f32>,
}

/// Pure style-resolution function for [`Separator`].
#[must_use]
pub fn resolve_separator_style(
    theme: &EayTheme,
    overrides: SeparatorStyle,
) -> ResolvedSeparatorStyle {
    ResolvedSeparatorStyle {
        color: overrides.color.unwrap_or(theme.colors.border),
        thickness: overrides.thickness.unwrap_or(BORDER_W).max(0.5),
        margin: overrides.margin.unwrap_or(0.0).max(0.0),
        length: overrides.length,
    }
}

/// Horizontal or vertical hairline divider using `theme.colors.border`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Separator {
    orientation: SeparatorOrientation,
    style: SeparatorStyle,
}

impl Separator {
    /// Creates a new horizontal [`Separator`].
    #[must_use]
    pub const fn horizontal() -> Self {
        Self {
            orientation: SeparatorOrientation::Horizontal,
            style: SeparatorStyle {
                color: None,
                thickness: None,
                margin: None,
                length: None,
            },
        }
    }

    /// Creates a new vertical [`Separator`] with an optional height in logical pixels.
    #[must_use]
    pub const fn vertical() -> Self {
        Self {
            orientation: SeparatorOrientation::Vertical,
            style: SeparatorStyle {
                color: None,
                thickness: None,
                margin: None,
                length: None,
            },
        }
    }

    /// Sets the divider thickness in logical pixels.
    #[must_use]
    pub fn thickness(mut self, thickness: f32) -> Self {
        self.style.thickness = Some(thickness);
        self
    }

    /// Sets outer margin around the divider in logical pixels.
    #[must_use]
    pub fn margin(mut self, margin: f32) -> Self {
        self.style.margin = Some(margin);
        self
    }

    /// Sets an explicit length (width for horizontal, height for vertical).
    #[must_use]
    pub fn length(mut self, length: f32) -> Self {
        self.style.length = Some(length);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: SeparatorStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the separator into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_separator_style(theme, self.style);
        let mut line = div().bg(s.color);
        match self.orientation {
            SeparatorOrientation::Horizontal => {
                // `grow` fills a row; inside a column it would grow vertically, so cap the height.
                line = line.h(s.thickness).max_h(s.thickness).shrink_0();
                if let Some(len) = s.length {
                    line = line.w(len);
                } else {
                    line = line.grow(1.0);
                }
            }
            SeparatorOrientation::Vertical => {
                line = line.w(s.thickness);
                if let Some(len) = s.length {
                    line = line.h(len);
                } else {
                    line = line.h(theme.space.lg);
                }
            }
        }
        let line_id = line.build(arena);

        if s.margin <= 0.0 {
            return line_id;
        }

        match self.orientation {
            SeparatorOrientation::Horizontal => {
                div().row().py(s.margin).child(line_id).build(arena)
            }
            SeparatorOrientation::Vertical => div().col().px(s.margin).child(line_id).build(arena),
        }
    }
}
