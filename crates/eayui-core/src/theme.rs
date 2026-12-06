//! Design tokens for eayui.
//!
//! A theme is described by **roles**, never by hues: components ask for
//! `colors.accent` or `space.md`, not "cyan" or `12.0`. Swapping the palette
//! (dark, light, monochrome, or an app's own brand) therefore never requires
//! touching component code.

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
        Self {
            colors: ColorTokens {
                canvas: Rgba::hex(0x09090B),
                surface: Rgba::hex(0x111114),
                elevated: Rgba::hex(0x18181B),
                hover: Rgba::hex(0x222226),
                border: Rgba::hex(0x27272A),
                border_strong: Rgba::hex(0x3F3F46),
                focus_ring: Rgba::hex(0x06B6D4),
                text: Rgba::hex(0xFAFAFA),
                text_secondary: Rgba::hex(0xA1A1AA),
                text_muted: Rgba::hex(0x71717A),
                accent: Rgba::hex(0x06B6D4),
                accent_hover: Rgba::hex(0x22D3EE),
                accent_subtle: Rgba::hex(0x06B6D4).with_alpha(0.14),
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
}
