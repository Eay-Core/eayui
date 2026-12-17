//! [`EayThemeBuilder`]: build a custom theme from a base preset plus a few
//! overrides, with validation surfaced as an [`EayError`] instead of a panic.

use super::contrast::{derive_accent_hover, derive_accent_subtle, derive_on_accent};
use super::{
    ColorRole, ColorTokens, EayTheme, FontTokens, MotionScale, RadiusScale, Rgba, ShadowScale,
    SpaceScale, TypeScale,
};
use crate::error::{EayError, Result};

/// Builds an [`EayTheme`] from a base preset.
///
/// Setters consume and return the builder. Invalid input (a bad hex string,
/// a non-finite size) is remembered and reported by [`build`](Self::build),
/// so a chain of setters never panics. Only the first error is reported.
///
/// If `accent` is overridden but `accent_hover`, `accent_subtle` or
/// `on_accent` are not, those three are derived from the new accent so a
/// single brand colour produces a coherent theme.
///
/// ```
/// use eayui_core::{ColorRole, EayTheme};
///
/// let theme = EayTheme::builder()
///     .accent_hex("#3E63DD")
///     .color_hex(ColorRole::Danger, "#E5484D")
///     .build()?;
/// assert_eq!(theme.colors.on_accent, theme.colors.text); // dark accent → light label
/// # Ok::<(), eayui_core::EayError>(())
/// ```
#[derive(Debug)]
#[must_use = "call `.build()` to get the theme"]
pub struct EayThemeBuilder {
    theme: EayTheme,
    accent_set: bool,
    accent_hover_set: bool,
    accent_subtle_set: bool,
    on_accent_set: bool,
    error: Option<EayError>,
}

impl EayThemeBuilder {
    /// Starts from `base`; every token not overridden is inherited from it.
    pub fn from_base(base: EayTheme) -> Self {
        Self {
            theme: base,
            accent_set: false,
            accent_hover_set: false,
            accent_subtle_set: false,
            on_accent_set: false,
            error: None,
        }
    }

    /// Overrides one colour role.
    pub fn color(mut self, role: ColorRole, value: Rgba) -> Self {
        *self.theme.colors.get_mut(role) = value;
        match role {
            ColorRole::Accent => self.accent_set = true,
            ColorRole::AccentHover => self.accent_hover_set = true,
            ColorRole::AccentSubtle => self.accent_subtle_set = true,
            ColorRole::OnAccent => self.on_accent_set = true,
            _ => {}
        }
        self
    }

    /// Overrides one colour role from a hex string (`#RGB`, `#RRGGBB`,
    /// `#RRGGBBAA`). A parse failure is reported by [`build`](Self::build).
    pub fn color_hex(self, role: ColorRole, hex: &str) -> Self {
        match Rgba::parse_hex(hex) {
            Ok(value) => self.color(role, value),
            Err(err) => self.fail(EayError::InvalidThemeToken {
                token: role.name().to_owned(),
                reason: err.to_string(),
            }),
        }
    }

    /// Shorthand for `color(ColorRole::Accent, value)`.
    pub fn accent(self, value: Rgba) -> Self {
        self.color(ColorRole::Accent, value)
    }

    /// Shorthand for `color_hex(ColorRole::Accent, hex)`.
    pub fn accent_hex(self, hex: &str) -> Self {
        self.color_hex(ColorRole::Accent, hex)
    }

    /// Replaces every colour role at once. All roles count as explicitly
    /// set, so nothing is derived.
    pub fn colors(mut self, colors: ColorTokens) -> Self {
        self.theme.colors = colors;
        self.accent_set = true;
        self.accent_hover_set = true;
        self.accent_subtle_set = true;
        self.on_accent_set = true;
        self
    }

    /// Replaces the spacing scale.
    pub fn space(mut self, space: SpaceScale) -> Self {
        self.theme.space = space;
        self
    }

    /// Replaces the corner radius scale.
    pub fn radius(mut self, radius: RadiusScale) -> Self {
        self.theme.radius = radius;
        self
    }

    /// Derives `sm`, `md`, and `lg` corner radii proportionally from a single
    /// base radius (`--radius` in logical pixels).
    pub fn base_radius(mut self, base_px: f32) -> Self {
        self.theme.radius = RadiusScale::from_base(base_px);
        self
    }

    /// Scales the current spacing scale for `density` (see [`super::Density`]).
    pub fn density(mut self, density: super::Density) -> Self {
        self.theme.space = self.theme.space.scaled(density.factor());
        self
    }

    /// Replaces the font size scale.
    pub fn type_scale(mut self, type_scale: TypeScale) -> Self {
        self.theme.type_scale = type_scale;
        self
    }

    /// Replaces the elevation shadow scale.
    pub fn shadow(mut self, shadow: ShadowScale) -> Self {
        self.theme.shadow = shadow;
        self
    }

    /// Replaces the motion timing tokens.
    pub fn motion(mut self, motion: MotionScale) -> Self {
        self.theme.motion = motion;
        self
    }

    /// Replaces the font tokens (UI face, line height, heading weight).
    pub fn font(mut self, font: FontTokens) -> Self {
        self.theme.font = font;
        self
    }

    /// Replaces the five chart series colours (`--chart-1` .. `--chart-5`).
    pub fn chart_palette(mut self, chart: [Rgba; 5]) -> Self {
        self.theme.colors.chart = chart;
        self
    }

    /// Derives missing accent companions, validates every token and returns
    /// the theme.
    ///
    /// # Errors
    /// [`EayError::InvalidThemeToken`] naming the first offending token: a hex
    /// string that failed to parse, a colour channel outside `0.0..=1.0`, a
    /// negative or non-finite size, or a non-positive font size.
    pub fn build(self) -> Result<EayTheme> {
        if let Some(err) = self.error {
            return Err(err);
        }
        let mut theme = self.theme;
        if self.accent_set {
            let c = &mut theme.colors;
            if !self.on_accent_set {
                c.on_accent = derive_on_accent(c.accent, c.canvas, c.text);
            }
            if !self.accent_hover_set {
                c.accent_hover = derive_accent_hover(c.accent, c.on_accent);
            }
            if !self.accent_subtle_set {
                c.accent_subtle = derive_accent_subtle(c.accent);
            }
        }
        validate(&theme)?;
        Ok(theme)
    }

    fn fail(mut self, err: EayError) -> Self {
        self.error.get_or_insert(err);
        self
    }
}

impl From<EayTheme> for EayThemeBuilder {
    fn from(base: EayTheme) -> Self {
        Self::from_base(base)
    }
}

fn invalid(token: &str, reason: &str) -> EayError {
    EayError::InvalidThemeToken {
        token: token.to_owned(),
        reason: reason.to_owned(),
    }
}

fn validate(theme: &EayTheme) -> Result<()> {
    for role in ColorRole::ALL {
        let c = theme.colors.get(role);
        let in_range = [c.r, c.g, c.b, c.a]
            .iter()
            .all(|v| v.is_finite() && (0.0..=1.0).contains(v));
        if !in_range {
            return Err(invalid(
                role.name(),
                "colour channels must be finite and within 0.0..=1.0",
            ));
        }
    }

    let s = theme.space;
    let r = theme.radius;
    let sizes = [
        ("space.xs", s.xs),
        ("space.sm", s.sm),
        ("space.md", s.md),
        ("space.lg", s.lg),
        ("space.xl", s.xl),
        ("space.xxl", s.xxl),
        ("radius.sm", r.sm),
        ("radius.md", r.md),
        ("radius.lg", r.lg),
        ("radius.full", r.full),
    ];
    if let Some((token, _)) = sizes.iter().find(|(_, v)| !(v.is_finite() && *v >= 0.0)) {
        return Err(invalid(token, "must be a finite value of 0 or more"));
    }

    let t = theme.type_scale;
    let fonts = [
        ("type_scale.caption", t.caption),
        ("type_scale.small", t.small),
        ("type_scale.body", t.body),
        ("type_scale.label", t.label),
        ("type_scale.heading", t.heading),
        ("type_scale.title", t.title),
    ];
    if let Some((token, _)) = fonts.iter().find(|(_, v)| !(v.is_finite() && *v > 0.0)) {
        return Err(invalid(token, "font size must be a finite value above 0"));
    }
    let lh = theme.font.line_height;
    if !(lh.is_finite() && (0.8..=3.0).contains(&lh)) {
        return Err(invalid("font.line_height", "must be within 0.8..=3.0"));
    }
    let sh = theme.shadow;
    for (token, b) in [
        ("shadow.sm", sh.sm),
        ("shadow.md", sh.md),
        ("shadow.lg", sh.lg),
    ] {
        if !(b.blur.is_finite() && b.blur >= 0.0 && b.offset_y.is_finite() && b.spread.is_finite())
        {
            return Err(invalid(token, "blur must be finite and 0 or more"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::SPACE_DEFAULT;

    fn token_of(err: EayError) -> String {
        match err {
            EayError::InvalidThemeToken { token, .. } => token,
            other => panic!("unexpected error: {other}"),
        }
    }

    #[test]
    fn build_without_overrides_should_equal_base() {
        let base = EayTheme::default();
        assert_eq!(EayThemeBuilder::from_base(base).build().unwrap(), base);
    }

    #[test]
    fn accent_only_should_derive_on_accent_for_dark_accent() {
        let t = EayTheme::builder().accent_hex("#1E3A8A").build().unwrap();
        assert_eq!(t.colors.on_accent, t.colors.text);
    }

    #[test]
    fn accent_only_should_derive_subtle_from_new_accent() {
        let t = EayTheme::builder().accent_hex("#1E3A8A").build().unwrap();
        assert_eq!(t.colors.accent_subtle, Rgba::hex(0x1E3A8A).with_alpha(0.14));
    }

    #[test]
    fn accent_only_should_derive_hover_different_from_accent() {
        let t = EayTheme::builder().accent_hex("#1E3A8A").build().unwrap();
        assert_ne!(t.colors.accent_hover, t.colors.accent);
    }

    #[test]
    fn rederiving_default_accent_should_reproduce_default_on_accent() {
        let base = EayTheme::default();
        let t = EayTheme::builder()
            .accent(base.colors.accent)
            .build()
            .unwrap();
        assert_eq!(t.colors.on_accent, base.colors.on_accent);
    }

    #[test]
    fn explicit_on_accent_should_win_over_derivation_regardless_of_order() {
        let pink = Rgba::hex(0xFF00AA);
        let t = EayTheme::builder()
            .color(ColorRole::OnAccent, pink)
            .accent_hex("#1E3A8A")
            .build()
            .unwrap();
        assert_eq!(t.colors.on_accent, pink);
    }

    #[test]
    fn derivation_should_use_overridden_canvas_and_text() {
        // A light theme with a light (ink-on-paper inverted) accent: the
        // label must come from the overridden dark `text`, not the base.
        let dark_text = Rgba::hex(0x141416);
        let t = EayTheme::builder()
            .color_hex(ColorRole::Canvas, "#F7F7F8")
            .color(ColorRole::Text, dark_text)
            .accent_hex("#E4E4E7")
            .build()
            .unwrap();
        assert_eq!(t.colors.on_accent, dark_text);
    }

    #[test]
    fn no_accent_override_should_keep_base_companions() {
        let base = EayTheme::default();
        let t = EayTheme::builder()
            .color_hex(ColorRole::Canvas, "#000")
            .build()
            .unwrap();
        assert_eq!(t.colors.accent_hover, base.colors.accent_hover);
    }

    #[test]
    fn invalid_hex_should_name_the_role() {
        let err = EayTheme::builder()
            .color_hex(ColorRole::Danger, "#GG0000")
            .build()
            .unwrap_err();
        assert_eq!(token_of(err), "danger");
    }

    #[test]
    fn first_error_should_be_reported() {
        let err = EayTheme::builder()
            .accent_hex("nope")
            .color_hex(ColorRole::Text, "#12")
            .build()
            .unwrap_err();
        assert_eq!(token_of(err), "accent");
    }

    #[test]
    fn out_of_range_channel_should_fail() {
        let bad = Rgba {
            r: 1.5,
            ..Rgba::hex(0x000000)
        };
        let err = EayTheme::builder()
            .color(ColorRole::Surface, bad)
            .build()
            .unwrap_err();
        assert_eq!(token_of(err), "surface");
    }

    #[test]
    fn nan_spacing_should_fail() {
        let space = SpaceScale {
            md: f32::NAN,
            ..SPACE_DEFAULT
        };
        let err = EayTheme::builder().space(space).build().unwrap_err();
        assert_eq!(token_of(err), "space.md");
    }

    #[test]
    fn zero_font_size_should_fail() {
        let type_scale = TypeScale {
            body: 0.0,
            ..crate::theme::TYPE_DEFAULT
        };
        let err = EayTheme::builder()
            .type_scale(type_scale)
            .build()
            .unwrap_err();
        assert_eq!(token_of(err), "type_scale.body");
    }

    #[test]
    fn colors_setter_should_disable_derivation() {
        let mut colors = EayTheme::default().colors;
        colors.accent = Rgba::hex(0x1E3A8A);
        let t = EayTheme::builder().colors(colors).build().unwrap();
        assert_eq!(t.colors.on_accent, colors.on_accent);
    }
}
