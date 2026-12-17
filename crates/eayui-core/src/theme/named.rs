//! Ready-made theme recipes ([`NamedTheme`]) and spacing [`Density`].

use super::contrast::{derive_accent_hover, derive_accent_subtle, derive_on_accent};
use super::{BaseColor, EayTheme, RadiusScale, Rgba, SpaceScale, ThemeMode};

/// Overall spacing density; scales every `theme.space` step, which drives
/// control padding, gaps and card insets across all components.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Density {
    /// Dense data tools and dashboards (`x0.75`).
    Compact,
    /// The default 4px grid (`x1.0`).
    #[default]
    Default,
    /// Airy marketing pages and touch UIs (`x1.25`).
    Comfortable,
}

impl Density {
    /// All densities, tightest first.
    pub const ALL: [Self; 3] = [Self::Compact, Self::Default, Self::Comfortable];

    /// Multiplier applied to the spacing scale.
    #[must_use]
    pub const fn factor(self) -> f32 {
        match self {
            Self::Compact => 0.75,
            Self::Default => 1.0,
            Self::Comfortable => 1.25,
        }
    }

    /// Display name.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Compact => "Compact",
            Self::Default => "Default",
            Self::Comfortable => "Comfortable",
        }
    }
}

impl SpaceScale {
    /// Every step multiplied by `k`, rounded to whole pixels.
    #[must_use]
    pub fn scaled(self, k: f32) -> Self {
        let r = |v: f32| (v * k).round();
        Self {
            xs: r(self.xs),
            sm: r(self.sm),
            md: r(self.md),
            lg: r(self.lg),
            xl: r(self.xl),
            xxl: r(self.xxl),
        }
    }
}

/// Curated full themes: a neutral [`BaseColor`], a brand accent, a corner
/// radius and a matching chart palette. Works in both [`ThemeMode`]s.
///
/// ```
/// use eayui_core::{EayTheme, NamedTheme, ThemeMode};
/// let theme = EayTheme::named(NamedTheme::Ocean, ThemeMode::Dark);
/// assert_eq!(theme.colors.accent, NamedTheme::Ocean.accent());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NamedTheme {
    /// Cool slate with a sky-blue accent.
    Ocean,
    /// Sage neutrals with an emerald accent.
    Forest,
    /// Warm bronze with an orange accent, soft corners.
    Sunset,
    /// Plum neutrals with a violet accent, round corners.
    Grape,
    /// Warm stone with a rose accent.
    Rose,
    /// Steel zinc with an amber accent and square corners.
    Graphite,
}

impl NamedTheme {
    /// All named themes in showcase order.
    pub const ALL: [Self; 6] = [
        Self::Ocean,
        Self::Forest,
        Self::Sunset,
        Self::Grape,
        Self::Rose,
        Self::Graphite,
    ];

    /// Display name.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Ocean => "Ocean",
            Self::Forest => "Forest",
            Self::Sunset => "Sunset",
            Self::Grape => "Grape",
            Self::Rose => "Rose",
            Self::Graphite => "Graphite",
        }
    }

    /// Neutral ramp the theme is built on.
    #[must_use]
    pub const fn base(self) -> BaseColor {
        match self {
            Self::Ocean => BaseColor::Mist,
            Self::Forest => BaseColor::Olive,
            Self::Sunset => BaseColor::Taupe,
            Self::Grape => BaseColor::Mauve,
            Self::Rose => BaseColor::Stone,
            Self::Graphite => BaseColor::Zinc,
        }
    }

    /// Brand accent colour.
    #[must_use]
    pub const fn accent(self) -> Rgba {
        Rgba::hex(match self {
            Self::Ocean => 0x0EA5E9,
            Self::Forest => 0x10B981,
            Self::Sunset => 0xF97316,
            Self::Grape => 0x8B5CF6,
            Self::Rose => 0xF43F5E,
            Self::Graphite => 0xF59E0B,
        })
    }

    /// Base corner radius (`--radius`) in logical pixels.
    #[must_use]
    pub const fn radius_px(self) -> f32 {
        match self {
            Self::Sunset => 12.0,
            Self::Grape => 14.0,
            Self::Graphite => 4.0,
            _ => 10.0,
        }
    }

    const fn chart(self) -> [u32; 5] {
        match self {
            Self::Ocean => [0x0EA5E9, 0x06B6D4, 0x3B82F6, 0x6366F1, 0x14B8A6],
            Self::Forest => [0x10B981, 0x84CC16, 0x14B8A6, 0xEAB308, 0x22C55E],
            Self::Sunset => [0xF97316, 0xEF4444, 0xF59E0B, 0xEC4899, 0xA855F7],
            Self::Grape => [0x8B5CF6, 0xD946EF, 0x6366F1, 0xEC4899, 0x06B6D4],
            Self::Rose => [0xF43F5E, 0xFB923C, 0xE879F9, 0xFACC15, 0x38BDF8],
            Self::Graphite => [0xF59E0B, 0x71717A, 0x38BDF8, 0xA1A1AA, 0xEF4444],
        }
    }
}

impl EayTheme {
    /// Builds the [`NamedTheme`] recipe in `mode`.
    #[must_use]
    pub fn named(theme: NamedTheme, mode: ThemeMode) -> Self {
        let mut t = Self::from_base_color(theme.base(), mode);
        let c = &mut t.colors;
        c.accent = theme.accent();
        c.focus_ring = c.accent;
        c.on_accent = derive_on_accent(c.accent, c.canvas, c.text);
        c.accent_hover = derive_accent_hover(c.accent, c.on_accent);
        c.accent_subtle = derive_accent_subtle(c.accent);
        c.chart = theme.chart().map(Rgba::hex);
        t.radius = RadiusScale::from_base(theme.radius_px());
        t
    }

    /// Returns this theme with its spacing scaled for `density`.
    #[must_use]
    pub fn with_density(mut self, density: Density) -> Self {
        self.space = self.space.scaled(density.factor());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_named_theme_should_pass_builder_validation_in_both_modes() {
        for n in NamedTheme::ALL {
            for mode in [ThemeMode::Dark, ThemeMode::Light] {
                let t = EayTheme::named(n, mode);
                assert!(t.to_builder().build().is_ok(), "{n:?} {mode:?}");
                assert_eq!(t.colors.accent, n.accent());
            }
        }
    }

    #[test]
    fn density_should_scale_spacing_only() {
        let base = EayTheme::dark();
        let compact = base.with_density(Density::Compact);
        assert_eq!(compact.space.md, 9.0);
        assert_eq!(compact.radius, base.radius);
        assert_eq!(base.with_density(Density::Default), base);
    }
}
