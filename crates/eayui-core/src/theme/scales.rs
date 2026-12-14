//! Non-colour token groups: elevation shadows, motion timing and font settings,
//! plus the default chart palettes.

use super::Rgba;
use crate::element::{BoxShadow, FontFamily, FontWeight};
use crate::motion::Easing;

/// Elevation shadow scale. Apply with `div().box_shadow(theme.shadow.md)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShadowScale {
    /// Tight contact shadow for inputs, buttons and cards.
    pub sm: BoxShadow,
    /// Popovers, menus, tooltips and toasts.
    pub md: BoxShadow,
    /// Modals, dialogs, drawers and command palettes.
    pub lg: BoxShadow,
}

/// Standard motion timing. `Animate`, `AnimateGroup` and `AnimatedSwitcher`
/// default to `normal_ms` (via `UiArena::motion`); `.motion(theme.motion)` also
/// applies the theme easing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionScale {
    /// Micro feedback (hover, press, toggles), in milliseconds.
    pub fast_ms: u32,
    /// Panels, page content and list entrances, in milliseconds.
    pub normal_ms: u32,
    /// Large surfaces and emphasis motion, in milliseconds.
    pub slow_ms: u32,
    /// Default timing curve.
    pub easing: Easing,
}

/// Typography settings beyond the size scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FontTokens {
    /// Face used for UI (sans) text. `FontFamily::Mono` gives a terminal look;
    /// text explicitly marked mono (code) always stays mono.
    pub ui_family: FontFamily,
    /// Line height as a multiple of the font size (CSS `line-height`).
    pub line_height: f32,
    /// Weight for titles and headings (card, modal and section titles).
    pub heading_weight: FontWeight,
}

const fn shadow(y: f32, blur: f32, spread: f32, alpha: u8) -> BoxShadow {
    BoxShadow::new(0.0, y, blur, spread, Rgba::rgba8(0, 0, 0, alpha))
}

/// Shadows tuned for dark canvases.
pub const SHADOW_DARK: ShadowScale = ShadowScale {
    sm: shadow(1.0, 3.0, 0.0, 70),
    md: shadow(6.0, 16.0, 0.0, 115),
    lg: shadow(12.0, 28.0, 0.0, 155),
};

/// Softer shadows for light canvases.
pub const SHADOW_LIGHT: ShadowScale = ShadowScale {
    sm: shadow(1.0, 3.0, 0.0, 26),
    md: shadow(6.0, 16.0, -2.0, 36),
    lg: shadow(12.0, 28.0, -4.0, 52),
};

/// Default motion timing (150 / 300 / 450 ms, ease-out).
pub const MOTION_DEFAULT: MotionScale = MotionScale {
    fast_ms: 150,
    normal_ms: 300,
    slow_ms: 450,
    easing: Easing::EaseOut,
};

/// Default typography: Inter, 1.35 line height, semibold headings.
pub const FONT_DEFAULT: FontTokens = FontTokens {
    ui_family: FontFamily::Sans,
    line_height: 1.35,
    heading_weight: FontWeight::SemiBold,
};

/// Light-mode chart palette (`--chart-1` .. `--chart-5`).
pub const CHART_LIGHT: [Rgba; 5] = [
    Rgba::hex(0xE76E50),
    Rgba::hex(0x2A9D8F),
    Rgba::hex(0x264653),
    Rgba::hex(0xE9C46A),
    Rgba::hex(0xF4A261),
];

/// Dark-mode chart palette (`--chart-1` .. `--chart-5`).
pub const CHART_DARK: [Rgba; 5] = [
    Rgba::hex(0x2662D9),
    Rgba::hex(0x2EB88A),
    Rgba::hex(0xE88C30),
    Rgba::hex(0xAF57DB),
    Rgba::hex(0xE23670),
];
