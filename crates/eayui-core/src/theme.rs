//! Design tokens for eayui.
//!
//! A theme is described by **roles**, never by hues: components ask for
//! `colors.accent` or `space.md`, not "cyan" or `12.0`. Swapping the palette
//! (dark, light, monochrome, or an app's own brand) therefore never requires
//! touching component code.
//!
//! Build a custom theme with [`EayTheme::builder`]; colour math used by the
//! builder (and by contrast checks) lives in [`contrast`].

mod builder;
pub mod contrast;

pub use builder::EayThemeBuilder;

use crate::error::{EayError, Result};

/// A linear RGBA colour with components in `0.0..=1.0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgba {
    /// Red channel.
    pub r: f32,
    /// Green channel.
    pub g: f32,
    /// Blue channel.
    pub b: f32,
    /// Alpha channel (`1.0` = opaque).
    pub a: f32,
}

impl Rgba {
    /// Builds an opaque colour from a `0xRRGGBB` literal.
    ///
    /// ```
    /// use eayui_core::Rgba;
    /// let white = Rgba::hex(0xFFFFFF);
    /// assert_eq!(white.to_array(), [1.0, 1.0, 1.0, 1.0]);
    /// ```
    pub const fn hex(hex: u32) -> Self {
        Self {
            r: ((hex >> 16) & 0xFF) as f32 / 255.0,
            g: ((hex >> 8) & 0xFF) as f32 / 255.0,
            b: (hex & 0xFF) as f32 / 255.0,
            a: 1.0,
        }
    }

    /// Returns the same colour with its alpha replaced by `a`.
    pub const fn with_alpha(mut self, a: f32) -> Self {
        self.a = a;
        self
    }

    /// Parses `#RGB`, `#RRGGBB` or `#RRGGBBAA` (the leading `#` is optional).
    ///
    /// ```
    /// use eayui_core::Rgba;
    /// assert_eq!(Rgba::parse_hex("#fff")?, Rgba::hex(0xFFFFFF));
    /// assert_eq!(Rgba::parse_hex("#00000080")?.a, 128.0 / 255.0);
    /// assert!(Rgba::parse_hex("#12345").is_err());
    /// # Ok::<(), eayui_core::EayError>(())
    /// ```
    ///
    /// # Errors
    /// [`EayError::InvalidColor`] if the length is not 3, 6 or 8 hex digits or
    /// any character is not a hex digit.
    pub fn parse_hex(input: &str) -> Result<Self> {
        let invalid = |reason: &'static str| EayError::InvalidColor {
            input: input.to_owned(),
            reason,
        };
        let digits = input.strip_prefix('#').unwrap_or(input).as_bytes();
        let nibble = |b: u8| -> Result<u8> {
            char::from(b)
                .to_digit(16)
                .and_then(|d| u8::try_from(d).ok())
                .ok_or_else(|| invalid("contains a character that is not a hex digit"))
        };
        let byte = |hi: u8, lo: u8| -> Result<u8> { Ok(nibble(hi)? << 4 | nibble(lo)?) };

        let [r, g, b, a] = match *digits {
            [r, g, b] => {
                let (r, g, b) = (nibble(r)?, nibble(g)?, nibble(b)?);
                [r * 17, g * 17, b * 17, 0xFF]
            }
            [r1, r2, g1, g2, b1, b2] => [byte(r1, r2)?, byte(g1, g2)?, byte(b1, b2)?, 0xFF],
            [r1, r2, g1, g2, b1, b2, a1, a2] => {
                [byte(r1, r2)?, byte(g1, g2)?, byte(b1, b2)?, byte(a1, a2)?]
            }
            _ => return Err(invalid("expected #RGB, #RRGGBB or #RRGGBBAA")),
        };
        Ok(Self::rgba8(r, g, b, a))
    }

    /// Builds a colour from 8-bit channels.
    pub const fn rgba8(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a: a as f32 / 255.0,
        }
    }

    /// Returns `[r, g, b, a]`, the layout expected by GPU instance buffers.
    pub fn to_array(self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }

    /// Converts to a `wgpu::Color` (used for the frame clear colour).
    pub fn to_wgpu_color(self) -> wgpu::Color {
        wgpu::Color {
            r: f64::from(self.r),
            g: f64::from(self.g),
            b: f64::from(self.b),
            a: f64::from(self.a),
        }
    }
}

/// Colour roles. Every colour a component draws must come from one of these.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorTokens {
    /// Window background; the lowest layer.
    pub canvas: Rgba,
    /// Cards, panels and grouped regions sitting on the canvas.
    pub surface: Rgba,
    /// Controls and raised areas inside a surface (inputs, secondary buttons).
    pub elevated: Rgba,
    /// Background of an interactive element under the pointer.
    pub hover: Rgba,
    /// Default hairline border separating regions.
    pub border: Rgba,
    /// Higher-contrast border for emphasis (e.g. hovered or selected outlines).
    pub border_strong: Rgba,
    /// Outline drawn around the keyboard-focused element.
    pub focus_ring: Rgba,
    /// Primary text and icons.
    pub text: Rgba,
    /// Supporting text: descriptions, secondary labels.
    pub text_secondary: Rgba,
    /// De-emphasised text: placeholders, captions, inactive tabs.
    pub text_muted: Rgba,
    /// The main emphasis colour (Primary buttons, active progress, switch-on).
    pub accent: Rgba,
    /// `accent` while hovered.
    pub accent_hover: Rgba,
    /// Low-intensity accent wash for tinted backgrounds.
    pub accent_subtle: Rgba,
    /// Foreground drawn on top of a solid `accent` fill.
    pub on_accent: Rgba,
    /// Positive status.
    pub success: Rgba,
    /// Cautionary status.
    pub warning: Rgba,
    /// Destructive or error status.
    pub danger: Rgba,
}

/// Names one field of [`ColorTokens`], so roles can be set generically
/// (builder, theme files) and reported by name in errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ColorRole {
    /// [`ColorTokens::canvas`]
    Canvas,
    /// [`ColorTokens::surface`]
    Surface,
    /// [`ColorTokens::elevated`]
    Elevated,
    /// [`ColorTokens::hover`]
    Hover,
    /// [`ColorTokens::border`]
    Border,
    /// [`ColorTokens::border_strong`]
    BorderStrong,
    /// [`ColorTokens::focus_ring`]
    FocusRing,
    /// [`ColorTokens::text`]
    Text,
    /// [`ColorTokens::text_secondary`]
    TextSecondary,
    /// [`ColorTokens::text_muted`]
    TextMuted,
    /// [`ColorTokens::accent`]
    Accent,
    /// [`ColorTokens::accent_hover`]
    AccentHover,
    /// [`ColorTokens::accent_subtle`]
    AccentSubtle,
    /// [`ColorTokens::on_accent`]
    OnAccent,
    /// [`ColorTokens::success`]
    Success,
    /// [`ColorTokens::warning`]
    Warning,
    /// [`ColorTokens::danger`]
    Danger,
}

impl ColorRole {
    /// Every role, in declaration order.
    pub const ALL: [Self; 17] = [
        Self::Canvas,
        Self::Surface,
        Self::Elevated,
        Self::Hover,
        Self::Border,
        Self::BorderStrong,
        Self::FocusRing,
        Self::Text,
        Self::TextSecondary,
        Self::TextMuted,
        Self::Accent,
        Self::AccentHover,
        Self::AccentSubtle,
        Self::OnAccent,
        Self::Success,
        Self::Warning,
        Self::Danger,
    ];

    /// The field name in [`ColorTokens`], e.g. `"border_strong"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Canvas => "canvas",
            Self::Surface => "surface",
            Self::Elevated => "elevated",
            Self::Hover => "hover",
            Self::Border => "border",
            Self::BorderStrong => "border_strong",
            Self::FocusRing => "focus_ring",
            Self::Text => "text",
            Self::TextSecondary => "text_secondary",
            Self::TextMuted => "text_muted",
            Self::Accent => "accent",
            Self::AccentHover => "accent_hover",
            Self::AccentSubtle => "accent_subtle",
            Self::OnAccent => "on_accent",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
        }
    }
}

impl ColorTokens {
    /// Reads the colour for `role`.
    pub fn get(&self, role: ColorRole) -> Rgba {
        match role {
            ColorRole::Canvas => self.canvas,
            ColorRole::Surface => self.surface,
            ColorRole::Elevated => self.elevated,
            ColorRole::Hover => self.hover,
            ColorRole::Border => self.border,
            ColorRole::BorderStrong => self.border_strong,
            ColorRole::FocusRing => self.focus_ring,
            ColorRole::Text => self.text,
            ColorRole::TextSecondary => self.text_secondary,
            ColorRole::TextMuted => self.text_muted,
            ColorRole::Accent => self.accent,
            ColorRole::AccentHover => self.accent_hover,
            ColorRole::AccentSubtle => self.accent_subtle,
            ColorRole::OnAccent => self.on_accent,
            ColorRole::Success => self.success,
            ColorRole::Warning => self.warning,
            ColorRole::Danger => self.danger,
        }
    }

    /// Mutable access to the colour for `role`.
    pub fn get_mut(&mut self, role: ColorRole) -> &mut Rgba {
        match role {
            ColorRole::Canvas => &mut self.canvas,
            ColorRole::Surface => &mut self.surface,
            ColorRole::Elevated => &mut self.elevated,
            ColorRole::Hover => &mut self.hover,
            ColorRole::Border => &mut self.border,
            ColorRole::BorderStrong => &mut self.border_strong,
            ColorRole::FocusRing => &mut self.focus_ring,
            ColorRole::Text => &mut self.text,
            ColorRole::TextSecondary => &mut self.text_secondary,
            ColorRole::TextMuted => &mut self.text_muted,
            ColorRole::Accent => &mut self.accent,
            ColorRole::AccentHover => &mut self.accent_hover,
            ColorRole::AccentSubtle => &mut self.accent_subtle,
            ColorRole::OnAccent => &mut self.on_accent,
            ColorRole::Success => &mut self.success,
            ColorRole::Warning => &mut self.warning,
            ColorRole::Danger => &mut self.danger,
        }
    }
}

/// Spacing scale on a 4px grid. Use for padding, gaps and offsets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpaceScale {
    /// 4px — tight inner padding (badges, chips).
    pub xs: f32,
    /// 8px — default gap between related items.
    pub sm: f32,
    /// 12px — control padding, gap inside cards.
    pub md: f32,
    /// 16px — card padding, gap between cards.
    pub lg: f32,
    /// 24px — page gutters.
    pub xl: f32,
    /// 32px — separation between major sections.
    pub xxl: f32,
}

/// Corner radius scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RadiusScale {
    /// Small controls: buttons, badges, tabs.
    pub sm: f32,
    /// Inputs, cards, banners.
    pub md: f32,
    /// Large containers and overlays.
    pub lg: f32,
    /// Pill / circle. The renderer clamps radius to half the box size, so any
    /// value at least that large produces a fully rounded shape.
    pub full: f32,
}

/// Font size scale, in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TypeScale {
    /// 11px — badges, tile labels.
    pub caption: f32,
    /// 12px — subtitles, helper text, list rows.
    pub small: f32,
    /// 13px — default UI text: buttons, inputs, tabs.
    pub body: f32,
    /// 15px — card titles.
    pub label: f32,
    /// 18px — page or section headings.
    pub heading: f32,
    /// 22px — large figures (stat values).
    pub title: f32,
}

/// Default 4px-grid spacing.
pub const SPACE_DEFAULT: SpaceScale = SpaceScale {
    xs: 4.0,
    sm: 8.0,
    md: 12.0,
    lg: 16.0,
    xl: 24.0,
    xxl: 32.0,
};

/// Default corner radii.
pub const RADIUS_DEFAULT: RadiusScale = RadiusScale {
    sm: 4.0,
    md: 8.0,
    lg: 12.0,
    full: 9999.0,
};

/// Default font sizes.
pub const TYPE_DEFAULT: TypeScale = TypeScale {
    caption: 11.0,
    small: 12.0,
    body: 13.0,
    label: 15.0,
    heading: 18.0,
    title: 22.0,
};

/// The full set of design tokens passed to every component.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EayTheme {
    /// Colour roles.
    pub colors: ColorTokens,
    /// Spacing scale.
    pub space: SpaceScale,
    /// Corner radius scale.
    pub radius: RadiusScale,
    /// Font size scale.
    pub type_scale: TypeScale,
}

impl Default for EayTheme {
    fn default() -> Self {
        Self::dark()
    }
}

impl EayTheme {
    /// Monochrome dark preset (also [`Default::default`]).
    ///
    /// Hierarchy comes from zinc luminance steps, crisp hairline borders, and
    /// an inverted monochrome accent (`#FAFAFA` on `#09090B` canvas). Semantic
    /// hues are reserved strictly for `success`, `warning`, and `danger`.
    pub const fn dark() -> Self {
        Self {
            colors: ColorTokens {
                canvas: Rgba::hex(0x09090B),
                surface: Rgba::hex(0x111114),
                elevated: Rgba::hex(0x18181B),
                hover: Rgba::hex(0x222226),
                border: Rgba::hex(0x27272A),
                border_strong: Rgba::hex(0x3F3F46),
                focus_ring: Rgba::hex(0xFAFAFA),
                text: Rgba::hex(0xFAFAFA),
                text_secondary: Rgba::hex(0xB4B4BD),
                text_muted: Rgba::hex(0x8E8E98),
                accent: Rgba::hex(0xFAFAFA),
                accent_hover: Rgba::hex(0xE4E4E7),
                accent_subtle: Rgba::hex(0xFAFAFA).with_alpha(0.12),
                on_accent: Rgba::hex(0x09090B),
                success: Rgba::hex(0x10B981),
                warning: Rgba::hex(0xF59E0B),
                danger: Rgba::hex(0xEF4444),
            },
            space: SPACE_DEFAULT,
            radius: RADIUS_DEFAULT,
            type_scale: TYPE_DEFAULT,
        }
    }

    /// Monochrome light preset.
    ///
    /// Warm-neutral alabaster surfaces with near-black inverted accent
    /// (`#18181B` on `#FAFAFA` canvas) and darkened semantic hues tuned for
    /// WCAG AA contrast on light surfaces.
    pub const fn light() -> Self {
        Self {
            colors: ColorTokens {
                canvas: Rgba::hex(0xFAFAFA),
                surface: Rgba::hex(0xF4F4F5),
                elevated: Rgba::hex(0xFFFFFF),
                hover: Rgba::hex(0xE4E4E7),
                border: Rgba::hex(0xD4D4D8),
                border_strong: Rgba::hex(0xA1A1AA),
                focus_ring: Rgba::hex(0x181818),
                text: Rgba::hex(0x09090B),
                text_secondary: Rgba::hex(0x3F3F46),
                text_muted: Rgba::hex(0x52525B),
                accent: Rgba::hex(0x181818),
                accent_hover: Rgba::hex(0x272727),
                accent_subtle: Rgba::hex(0x181818).with_alpha(0.08),
                on_accent: Rgba::hex(0xFAFAFA),
                success: Rgba::hex(0x047857),
                warning: Rgba::hex(0xB45309),
                danger: Rgba::hex(0xDC2626),
            },
            space: SPACE_DEFAULT,
            radius: RADIUS_DEFAULT,
            type_scale: TYPE_DEFAULT,
        }
    }

    /// Starts a [`EayThemeBuilder`] from the default (`dark`) preset.
    pub fn builder() -> EayThemeBuilder {
        EayThemeBuilder::from_base(Self::default())
    }

    /// Starts a [`EayThemeBuilder`] from this theme, so any preset (or an
    /// already customised theme) can be the base.
    pub fn to_builder(self) -> EayThemeBuilder {
        EayThemeBuilder::from_base(self)
    }
}

/// Legacy hue-named accessors, kept so downstream code keeps compiling while
/// it migrates to role-based tokens. Removed in the contract step (EAYU-19).
impl EayTheme {
    /// Use `colors.canvas`.
    #[deprecated(note = "use `theme.colors.canvas`")]
    pub fn bg_canvas(&self) -> Rgba {
        self.colors.canvas
    }
    /// Use `colors.surface`.
    #[deprecated(note = "use `theme.colors.surface`")]
    pub fn bg_surface(&self) -> Rgba {
        self.colors.surface
    }
    /// Use `colors.elevated`.
    #[deprecated(note = "use `theme.colors.elevated`")]
    pub fn bg_elevated(&self) -> Rgba {
        self.colors.elevated
    }
    /// Use `colors.hover`.
    #[deprecated(note = "use `theme.colors.hover`")]
    pub fn bg_hover(&self) -> Rgba {
        self.colors.hover
    }
    /// Use `colors.border`.
    #[deprecated(note = "use `theme.colors.border`")]
    pub fn border_hairline(&self) -> Rgba {
        self.colors.border
    }
    /// Use `colors.border_strong`.
    #[deprecated(note = "use `theme.colors.border_strong`")]
    pub fn border_focus(&self) -> Rgba {
        self.colors.border_strong
    }
    /// Use `colors.text`.
    #[deprecated(note = "use `theme.colors.text`")]
    pub fn text_primary(&self) -> Rgba {
        self.colors.text
    }
    /// Use `colors.text_secondary`.
    #[deprecated(note = "use `theme.colors.text_secondary`")]
    pub fn text_secondary(&self) -> Rgba {
        self.colors.text_secondary
    }
    /// Use `colors.text_muted`.
    #[deprecated(note = "use `theme.colors.text_muted`")]
    pub fn text_muted(&self) -> Rgba {
        self.colors.text_muted
    }
    /// Use `colors.accent`.
    #[deprecated(note = "use `theme.colors.accent`")]
    pub fn accent_cyan(&self) -> Rgba {
        self.colors.accent
    }
    /// Use `colors.accent_hover`.
    #[deprecated(note = "use `theme.colors.accent_hover`")]
    pub fn accent_cyan_hover(&self) -> Rgba {
        self.colors.accent_hover
    }
    /// Use `colors.accent_subtle`.
    #[deprecated(note = "use `theme.colors.accent_subtle`")]
    pub fn accent_cyan_dim(&self) -> Rgba {
        self.colors.accent_subtle
    }
    /// Use `colors.success`.
    #[deprecated(note = "use `theme.colors.success`")]
    pub fn status_success(&self) -> Rgba {
        self.colors.success
    }
    /// Use `colors.warning`.
    #[deprecated(note = "use `theme.colors.warning`")]
    pub fn status_warning(&self) -> Rgba {
        self.colors.warning
    }
    /// Use `colors.danger`.
    #[deprecated(note = "use `theme.colors.danger`")]
    pub fn status_danger(&self) -> Rgba {
        self.colors.danger
    }
    /// Use `radius.sm`.
    #[deprecated(note = "use `theme.radius.sm`")]
    pub fn radius_sm(&self) -> f32 {
        self.radius.sm
    }
    /// Use `radius.md`.
    #[deprecated(note = "use `theme.radius.md`")]
    pub fn radius_md(&self) -> f32 {
        self.radius.md
    }
    /// Use `radius.lg`.
    #[deprecated(note = "use `theme.radius.lg`")]
    pub fn radius_lg(&self) -> f32 {
        self.radius.lg
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_should_decode_channels() {
        assert_eq!(
            Rgba::hex(0xFF8000).to_array(),
            [1.0, 128.0 / 255.0, 0.0, 1.0]
        );
    }

    #[test]
    fn hex_should_produce_opaque_colour() {
        assert_eq!(Rgba::hex(0x000000).a, 1.0);
    }

    #[test]
    fn hex_should_ignore_bits_above_24() {
        assert_eq!(Rgba::hex(0xAB_FFFFFF), Rgba::hex(0xFFFFFF));
    }

    #[test]
    fn with_alpha_should_only_change_alpha() {
        let c = Rgba::hex(0x123456).with_alpha(0.5);
        assert_eq!(
            c,
            Rgba {
                a: 0.5,
                ..Rgba::hex(0x123456)
            }
        );
    }

    #[test]
    fn dark_preset_should_satisfy_wcag_aa_contrast_and_monochrome_accent() {
        let t = EayTheme::dark();
        let c = &t.colors;
        // Normal text on canvas & surface >= 4.5:1 (WCAG AA)
        assert!(
            contrast::contrast_ratio(c.text, c.canvas) >= 4.5,
            "text on canvas: {}",
            contrast::contrast_ratio(c.text, c.canvas)
        );
        assert!(
            contrast::contrast_ratio(c.text, c.surface) >= 4.5,
            "text on surface: {}",
            contrast::contrast_ratio(c.text, c.surface)
        );
        assert!(
            contrast::contrast_ratio(c.text_secondary, c.canvas) >= 4.5,
            "text_secondary on canvas: {}",
            contrast::contrast_ratio(c.text_secondary, c.canvas)
        );
        assert!(
            contrast::contrast_ratio(c.text_muted, c.canvas) >= 4.5,
            "text_muted on canvas: {}",
            contrast::contrast_ratio(c.text_muted, c.canvas)
        );
        // on_accent on accent >= 4.5:1 (WCAG AA)
        assert!(
            contrast::contrast_ratio(c.on_accent, c.accent) >= 4.5,
            "on_accent on accent: {}",
            contrast::contrast_ratio(c.on_accent, c.accent)
        );
        // Focus ring on surface >= 3.0:1 (WCAG UI components)
        assert!(
            contrast::contrast_ratio(c.focus_ring, c.surface) >= 3.0,
            "focus_ring on surface: {}",
            contrast::contrast_ratio(c.focus_ring, c.surface)
        );
        // Semantic status hues on surface >= 3.0:1
        assert!(contrast::contrast_ratio(c.success, c.surface) >= 3.0);
        assert!(contrast::contrast_ratio(c.warning, c.surface) >= 3.0);
        assert!(contrast::contrast_ratio(c.danger, c.surface) >= 3.0);
        // Monochrome accent: equal RGB channels (no electric cyan).
        assert!((c.accent.r - c.accent.g).abs() < 1e-6);
        assert!((c.accent.g - c.accent.b).abs() < 1e-6);
    }

    #[test]
    fn light_preset_should_satisfy_wcag_aa_contrast_and_monochrome_accent() {
        let t = EayTheme::light();
        let c = &t.colors;
        // Normal text on canvas & surface >= 4.5:1 (WCAG AA)
        assert!(
            contrast::contrast_ratio(c.text, c.canvas) >= 4.5,
            "text on canvas: {}",
            contrast::contrast_ratio(c.text, c.canvas)
        );
        assert!(
            contrast::contrast_ratio(c.text, c.surface) >= 4.5,
            "text on surface: {}",
            contrast::contrast_ratio(c.text, c.surface)
        );
        assert!(
            contrast::contrast_ratio(c.text_secondary, c.surface) >= 4.5,
            "text_secondary on surface: {}",
            contrast::contrast_ratio(c.text_secondary, c.surface)
        );
        assert!(
            contrast::contrast_ratio(c.text_muted, c.surface) >= 4.5,
            "text_muted on surface: {}",
            contrast::contrast_ratio(c.text_muted, c.surface)
        );
        // on_accent on accent >= 4.5:1 (WCAG AA)
        assert!(
            contrast::contrast_ratio(c.on_accent, c.accent) >= 4.5,
            "on_accent on accent: {}",
            contrast::contrast_ratio(c.on_accent, c.accent)
        );
        // Focus ring on surface >= 3.0:1 (WCAG UI components)
        assert!(
            contrast::contrast_ratio(c.focus_ring, c.surface) >= 3.0,
            "focus_ring on surface: {}",
            contrast::contrast_ratio(c.focus_ring, c.surface)
        );
        // Semantic status hues on surface >= 3.0:1
        assert!(contrast::contrast_ratio(c.success, c.surface) >= 3.0);
        assert!(contrast::contrast_ratio(c.warning, c.surface) >= 3.0);
        assert!(contrast::contrast_ratio(c.danger, c.surface) >= 3.0);
        // Monochrome accent: equal RGB channels.
        assert!((c.accent.r - c.accent.g).abs() < 1e-6);
        assert!((c.accent.g - c.accent.b).abs() < 1e-6);
    }

    #[test]
    fn default_theme_should_equal_dark_preset() {
        assert_eq!(EayTheme::default(), EayTheme::dark());
    }

    #[test]
    fn default_theme_should_keep_previous_canvas() {
        assert_eq!(EayTheme::default().colors.canvas, Rgba::hex(0x09090B));
    }

    #[test]
    fn default_theme_on_accent_should_match_previous_primary_foreground() {
        // The old Primary button drew its label in `bg_canvas`.
        let t = EayTheme::default();
        assert_eq!(t.colors.on_accent, t.colors.canvas);
    }

    #[test]
    fn default_space_scale_should_sit_on_4px_grid() {
        let s = SPACE_DEFAULT;
        let all = [s.xs, s.sm, s.md, s.lg, s.xl, s.xxl];
        assert!(all.iter().all(|v| v % 4.0 == 0.0), "{all:?}");
    }

    #[test]
    fn default_space_scale_should_be_ascending() {
        let s = SPACE_DEFAULT;
        let all = [s.xs, s.sm, s.md, s.lg, s.xl, s.xxl];
        assert!(all.windows(2).all(|w| w[0] < w[1]), "{all:?}");
    }

    #[test]
    fn default_type_scale_should_be_ascending() {
        let t = TYPE_DEFAULT;
        let all = [t.caption, t.small, t.body, t.label, t.heading, t.title];
        assert!(all.windows(2).all(|w| w[0] < w[1]), "{all:?}");
    }

    #[test]
    #[expect(deprecated, reason = "verifying the legacy alias still resolves")]
    fn legacy_accent_cyan_should_alias_accent() {
        let t = EayTheme::default();
        assert_eq!(t.accent_cyan(), t.colors.accent);
    }

    #[test]
    fn parse_hex_should_expand_short_form() {
        assert_eq!(Rgba::parse_hex("#f80").unwrap(), Rgba::hex(0xFF8800));
    }

    #[test]
    fn parse_hex_should_read_six_digits() {
        assert_eq!(Rgba::parse_hex("#06B6D4").unwrap(), Rgba::hex(0x06B6D4));
    }

    #[test]
    fn parse_hex_should_read_alpha_from_eight_digits() {
        assert_eq!(Rgba::parse_hex("#FFFFFF00").unwrap().a, 0.0);
    }

    #[test]
    fn parse_hex_should_accept_missing_hash() {
        assert_eq!(Rgba::parse_hex("0a0a0b").unwrap(), Rgba::hex(0x0A0A0B));
    }

    #[test]
    fn parse_hex_should_reject_bad_length() {
        assert!(matches!(
            Rgba::parse_hex("#12345"),
            Err(EayError::InvalidColor { .. })
        ));
    }

    #[test]
    fn parse_hex_should_reject_non_hex_digit() {
        assert!(matches!(
            Rgba::parse_hex("#12345G"),
            Err(EayError::InvalidColor { .. })
        ));
    }

    #[test]
    fn parse_hex_should_reject_multibyte_input_without_panicking() {
        assert!(Rgba::parse_hex("#ééé").is_err());
    }

    #[test]
    fn parse_hex_should_reject_empty_input() {
        assert!(Rgba::parse_hex("#").is_err());
    }

    #[test]
    fn color_role_get_mut_should_write_the_named_field() {
        let mut c = EayTheme::default().colors;
        *c.get_mut(ColorRole::BorderStrong) = Rgba::hex(0x123456);
        assert_eq!(c.border_strong, Rgba::hex(0x123456));
    }

    #[test]
    fn color_role_names_should_be_unique() {
        let mut names: Vec<_> = ColorRole::ALL.iter().map(|r| r.name()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), ColorRole::ALL.len());
    }
}
