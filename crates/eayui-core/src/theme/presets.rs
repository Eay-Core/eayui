//! Base colour palettes (`Neutral`, `Stone`, `Zinc`, `Mauve`, `Olive`, `Mist`,
//! `Taupe`), polarity (`ThemeMode`), derived [`RadiusScale`] helpers, and hex
//! formatting for [`EayTheme`].

use super::{
    ColorTokens, EayTheme, RADIUS_DEFAULT, RadiusScale, Rgba, SPACE_DEFAULT, TYPE_DEFAULT,
};

/// Polarity of a theme surface hierarchy (`Dark` or `Light`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ThemeMode {
    /// Deep low-luminance canvas with light foreground text.
    #[default]
    Dark,
    /// Bright high-luminance canvas with near-black foreground text.
    Light,
}

impl ThemeMode {
    /// Human-readable label (`"Dark"` or `"Light"`).
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
        }
    }

    /// Returns `true` when `self` is [`ThemeMode::Dark`].
    #[must_use]
    pub const fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }

    /// Toggles between [`ThemeMode::Dark`] and [`ThemeMode::Light`].
    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }
}

/// The seven semantic neutral base colour families inspired by `shadcn/ui`.
///
/// Each family supplies harmonized dark and light surface, border, and text
/// ramps while preserving WCAG AA legibility across all roles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum BaseColor {
    /// Pure achromatic grays with zero chroma tint.
    Neutral,
    /// Warm mineral-tinted grays.
    Stone,
    /// Cool architectural grays (the classic `eayui` default).
    #[default]
    Zinc,
    /// Subtle plum-violet neutral undertones.
    Mauve,
    /// Organic sage-olive neutral undertones.
    Olive,
    /// Crisp glacier-slate neutral undertones.
    Mist,
    /// Warm parchment-bronze neutral undertones.
    Taupe,
}

impl BaseColor {
    /// All seven base colour families in showcase order.
    pub const ALL: [Self; 7] = [
        Self::Neutral,
        Self::Stone,
        Self::Zinc,
        Self::Mauve,
        Self::Olive,
        Self::Mist,
        Self::Taupe,
    ];

    /// Display name for UI pickers and documentation.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Neutral => "Neutral",
            Self::Stone => "Stone",
            Self::Zinc => "Zinc",
            Self::Mauve => "Mauve",
            Self::Olive => "Olive",
            Self::Mist => "Mist",
            Self::Taupe => "Taupe",
        }
    }

    /// Lowercase identifier for TOML presets and code generation.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Stone => "stone",
            Self::Zinc => "zinc",
            Self::Mauve => "mauve",
            Self::Olive => "olive",
            Self::Mist => "mist",
            Self::Taupe => "taupe",
        }
    }

    /// Short character description of the base colour undertone.
    #[must_use]
    pub const fn undertone(self) -> &'static str {
        match self {
            Self::Neutral => "Pure achromatic gray",
            Self::Stone => "Warm mineral neutral",
            Self::Zinc => "Cool steel neutral",
            Self::Mauve => "Soft plum undertone",
            Self::Olive => "Organic sage undertone",
            Self::Mist => "Crisp glacier undertone",
            Self::Taupe => "Warm bronze undertone",
        }
    }

    /// Parses a lowercase base colour slug (e.g. `"stone"`, `"mauve"`).
    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "neutral" => Some(Self::Neutral),
            "stone" => Some(Self::Stone),
            "zinc" => Some(Self::Zinc),
            "mauve" => Some(Self::Mauve),
            "olive" => Some(Self::Olive),
            "mist" => Some(Self::Mist),
            "taupe" => Some(Self::Taupe),
            _ => None,
        }
    }

    /// Representative mid-tone swatch colour for visual picker dots.
    #[must_use]
    pub const fn swatch(self) -> Rgba {
        match self {
            Self::Neutral => Rgba::hex(0x737373),
            Self::Stone => Rgba::hex(0x78716C),
            Self::Zinc => Rgba::hex(0x71717A),
            Self::Mauve => Rgba::hex(0x7E6E85),
            Self::Olive => Rgba::hex(0x727A66),
            Self::Mist => Rgba::hex(0x64788A),
            Self::Taupe => Rgba::hex(0x827368),
        }
    }

    /// Returns the complete dark or light [`ColorTokens`] ramp for this base colour.
    #[must_use]
    pub const fn colors(self, mode: ThemeMode) -> ColorTokens {
        match (self, mode) {
            (Self::Neutral, ThemeMode::Dark) => dark_ramp(
                0x0A0A0A, 0x141414, 0x1E1E1E, 0x262626, 0x2A2A2A, 0x404040, 0xFAFAFA, 0xB8B8B8,
                0x8F8F8F,
            ),
            (Self::Neutral, ThemeMode::Light) => light_ramp(
                0xFFFFFF, 0xF7F7F7, 0xFFFFFF, 0xECECEC, 0xE5E5E5, 0xA3A3A3, 0x0A0A0A, 0x404040,
                0x737373, 0x171717,
            ),
            (Self::Stone, ThemeMode::Dark) => dark_ramp(
                0x0C0A09, 0x151210, 0x1C1917, 0x292524, 0x2E2A27, 0x44403C, 0xFAFAF9, 0xBEB8B2,
                0x968E87,
            ),
            (Self::Stone, ThemeMode::Light) => light_ramp(
                0xFAFAF9, 0xF5F5F4, 0xFFFFFF, 0xE7E5E4, 0xDDD9D5, 0xA8A29E, 0x0C0A09, 0x44403C,
                0x6B645E, 0x1C1917,
            ),
            (Self::Zinc, ThemeMode::Dark) => EayTheme::dark().colors,
            (Self::Zinc, ThemeMode::Light) => EayTheme::light().colors,
            (Self::Mauve, ThemeMode::Dark) => dark_ramp(
                0x0D0A0F, 0x161119, 0x1E1823, 0x2A2230, 0x312738, 0x4C3D57, 0xFBF9FC, 0xBFB4C7,
                0x9688A1,
            ),
            (Self::Mauve, ThemeMode::Light) => light_ramp(
                0xFBF9FC, 0xF4EFF7, 0xFFFFFF, 0xE9E0EE, 0xDED3E5, 0xAA98B5, 0x140E18, 0x46394F,
                0x695975, 0x201726,
            ),
            (Self::Olive, ThemeMode::Dark) => dark_ramp(
                0x0B0C09, 0x131510, 0x1A1D16, 0x252920, 0x2B3025, 0x434A3A, 0xFAFBF8, 0xB8BEB0,
                0x8E9685,
            ),
            (Self::Olive, ThemeMode::Light) => light_ramp(
                0xFAFBF8, 0xF2F4EE, 0xFFFFFF, 0xE4E8DD, 0xD7DDD0, 0x9CA691, 0x11140D, 0x3E4536,
                0x5F6854, 0x1A1E16,
            ),
            (Self::Mist, ThemeMode::Dark) => dark_ramp(
                0x080B0F, 0x10151C, 0x161D26, 0x1F2936, 0x24303F, 0x3B4D63, 0xF8FAFC, 0xB0BECE,
                0x8597AB,
            ),
            (Self::Mist, ThemeMode::Light) => light_ramp(
                0xF8FAFC, 0xEFF4F8, 0xFFFFFF, 0xE1EAF1, 0xD2DFE9, 0x93A8BA, 0x0C131A, 0x364758,
                0x566A7E, 0x15202B,
            ),
            (Self::Taupe, ThemeMode::Dark) => dark_ramp(
                0x0D0B0A, 0x161311, 0x1F1B18, 0x2B2521, 0x332C27, 0x4D433C, 0xFAF9F7, 0xC1B7AE,
                0x988C82,
            ),
            (Self::Taupe, ThemeMode::Light) => light_ramp(
                0xFAF9F7, 0xF3F0EC, 0xFFFFFF, 0xE8E2DC, 0xDDD5CC, 0xA99E93, 0x14110E, 0x473F38,
                0x6C6157, 0x211C18,
            ),
        }
    }
}

#[allow(clippy::too_many_arguments)]
const fn dark_ramp(
    canvas: u32,
    surface: u32,
    elevated: u32,
    hover: u32,
    border: u32,
    border_strong: u32,
    text: u32,
    text_secondary: u32,
    text_muted: u32,
) -> ColorTokens {
    ColorTokens {
        canvas: Rgba::hex(canvas),
        surface: Rgba::hex(surface),
        elevated: Rgba::hex(elevated),
        hover: Rgba::hex(hover),
        border: Rgba::hex(border),
        border_strong: Rgba::hex(border_strong),
        input_border: Rgba::hex(0x6E6E78),
        focus_ring: Rgba::hex(text_secondary),
        text: Rgba::hex(text),
        text_secondary: Rgba::hex(text_secondary),
        text_muted: Rgba::hex(text_muted),
        accent: Rgba::hex(text),
        accent_hover: Rgba::hex(0xE4E4E7),
        accent_subtle: Rgba::hex(text).with_alpha(0.12),
        on_accent: Rgba::hex(canvas),
        success: Rgba::hex(0x10B981),
        warning: Rgba::hex(0xF59E0B),
        danger: Rgba::hex(0xEF4444),
        info: Rgba::hex(0x3B82F6),
        chart: super::CHART_DARK,
    }
}

#[allow(clippy::too_many_arguments)]
const fn light_ramp(
    canvas: u32,
    surface: u32,
    elevated: u32,
    hover: u32,
    border: u32,
    border_strong: u32,
    text: u32,
    text_secondary: u32,
    text_muted: u32,
    accent: u32,
) -> ColorTokens {
    ColorTokens {
        canvas: Rgba::hex(canvas),
        surface: Rgba::hex(surface),
        elevated: Rgba::hex(elevated),
        hover: Rgba::hex(hover),
        border: Rgba::hex(border),
        border_strong: Rgba::hex(border_strong),
        input_border: Rgba::hex(0x71717A),
        focus_ring: Rgba::hex(text_secondary),
        text: Rgba::hex(text),
        text_secondary: Rgba::hex(text_secondary),
        text_muted: Rgba::hex(text_muted),
        accent: Rgba::hex(accent),
        accent_hover: Rgba::hex(text_secondary),
        accent_subtle: Rgba::hex(accent).with_alpha(0.08),
        on_accent: Rgba::hex(canvas),
        success: Rgba::hex(0x047857),
        warning: Rgba::hex(0xB45309),
        danger: Rgba::hex(0xB91C1C),
        info: Rgba::hex(0x2563EB),
        chart: super::CHART_LIGHT,
    }
}

impl RadiusScale {
    /// Derives the complete corner radius scale from a single base radius
    /// (`--radius` in logical pixels), mirroring shadcn's proportional scale:
    ///
    /// - `sm = base * 0.6`
    /// - `md = base * 0.8`
    /// - `lg = base`
    /// - `full = 9999.0`
    #[must_use]
    pub fn from_base(base_px: f32) -> Self {
        let base = base_px.max(0.0);
        Self {
            sm: (base * 0.6 * 10.0).round() / 10.0,
            md: (base * 0.8 * 10.0).round() / 10.0,
            lg: (base * 10.0).round() / 10.0,
            full: 9999.0,
        }
    }

    /// Derived extra-large corner radius (`lg * 1.4`).
    #[must_use]
    pub fn xl(self) -> f32 {
        (self.lg * 1.4 * 10.0).round() / 10.0
    }

    /// Derived 2xl corner radius (`lg * 1.8`).
    #[must_use]
    pub fn xxl(self) -> f32 {
        (self.lg * 1.8 * 10.0).round() / 10.0
    }

    /// Derived 3xl corner radius (`lg * 2.2`).
    #[must_use]
    pub fn xxxl(self) -> f32 {
        (self.lg * 2.2 * 10.0).round() / 10.0
    }

    /// Derived 4xl corner radius (`lg * 2.6`).
    #[must_use]
    pub fn xxxxl(self) -> f32 {
        (self.lg * 2.6 * 10.0).round() / 10.0
    }
}

impl Rgba {
    /// Formats this colour as an uppercase `#RRGGBB` string (or `#RRGGBBAA` when translucent).
    #[must_use]
    pub fn to_hex_string(self) -> String {
        let r = (self.r.clamp(0.0, 1.0) * 255.0).round() as u8;
        let g = (self.g.clamp(0.0, 1.0) * 255.0).round() as u8;
        let b = (self.b.clamp(0.0, 1.0) * 255.0).round() as u8;
        let a = (self.a.clamp(0.0, 1.0) * 255.0).round() as u8;
        if a == 255 {
            format!("#{r:02X}{g:02X}{b:02X}")
        } else {
            format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
        }
    }
}

impl EayTheme {
    /// Builds a preset [`EayTheme`] from any of the seven semantic [`BaseColor`]
    /// palettes (`Neutral`, `Stone`, `Zinc`, `Mauve`, `Olive`, `Mist`, `Taupe`)
    /// in either [`ThemeMode::Dark`] or [`ThemeMode::Light`].
    #[must_use]
    pub const fn from_base_color(base: BaseColor, mode: ThemeMode) -> Self {
        Self {
            colors: base.colors(mode),
            space: SPACE_DEFAULT,
            radius: RADIUS_DEFAULT,
            type_scale: TYPE_DEFAULT,
            shadow: if mode.is_dark() {
                super::SHADOW_DARK
            } else {
                super::SHADOW_LIGHT
            },
            motion: super::MOTION_DEFAULT,
            font: super::FONT_DEFAULT,
        }
    }

    /// Returns `true` when the active canvas background is perceptually dark.
    #[must_use]
    pub fn is_dark(&self) -> bool {
        let c = self.colors.canvas;
        (0.299 * c.r + 0.587 * c.g + 0.114 * c.b) < 0.5
    }
}
