//! Load an [`EayTheme`] from a TOML string (`feature = "theme-file"`).
//!
//! A theme file declares a `base` preset (`"dark"` or `"light"`, defaulting to
//! `"dark"`) and overrides any subset of `[colors]`, `[space]`, `[radius]`, or
//! `[type_scale]`. Unknown keys are rejected via `#[serde(deny_unknown_fields)]`
//! so typos surface as [`EayError::InvalidThemeFile`].

use serde::Deserialize;

use super::{ColorRole, EayTheme, RadiusScale, SpaceScale, TypeScale};
use crate::error::{EayError, Result};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ThemeFile {
    base: Option<String>,
    colors: Option<ColorsTable>,
    space: Option<SpaceTable>,
    radius: Option<RadiusTable>,
    type_scale: Option<TypeScaleTable>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ColorsTable {
    canvas: Option<String>,
    surface: Option<String>,
    elevated: Option<String>,
    hover: Option<String>,
    border: Option<String>,
    border_strong: Option<String>,
    focus_ring: Option<String>,
    text: Option<String>,
    text_secondary: Option<String>,
    text_muted: Option<String>,
    accent: Option<String>,
    accent_hover: Option<String>,
    accent_subtle: Option<String>,
    on_accent: Option<String>,
    success: Option<String>,
    warning: Option<String>,
    danger: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SpaceTable {
    xs: Option<f32>,
    sm: Option<f32>,
    md: Option<f32>,
    lg: Option<f32>,
    xl: Option<f32>,
    xxl: Option<f32>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RadiusTable {
    sm: Option<f32>,
    md: Option<f32>,
    lg: Option<f32>,
    full: Option<f32>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TypeScaleTable {
    caption: Option<f32>,
    small: Option<f32>,
    body: Option<f32>,
    label: Option<f32>,
    heading: Option<f32>,
    title: Option<f32>,
}

impl EayTheme {
    /// Parses a TOML theme definition, inheriting unspecified tokens from
    /// `base` (`"dark"` or `"light"`, defaulting to `"dark"`).
    ///
    /// # Errors
    /// Returns [`EayError::InvalidThemeFile`] on malformed TOML, unknown keys,
    /// or an unknown `base` preset, and [`EayError::InvalidThemeToken`] if any
    /// hex colour or numeric scale fails validation.
    pub fn from_toml_str(src: &str) -> Result<Self> {
        let parsed: ThemeFile =
            toml::from_str(src).map_err(|e| EayError::InvalidThemeFile(e.to_string()))?;

        let base = match parsed.base.as_deref() {
            None | Some("dark") => Self::dark(),
            Some("light") => Self::light(),
            Some(other) => {
                if let Some((bc_slug, mode_slug)) = other.split_once('-')
                    && let Some(bc) = super::BaseColor::from_slug(bc_slug)
                    && let Some(mode) = match mode_slug {
                        "dark" => Some(super::ThemeMode::Dark),
                        "light" => Some(super::ThemeMode::Light),
                        _ => None,
                    }
                {
                    Self::from_base_color(bc, mode)
                } else {
                    return Err(EayError::InvalidThemeFile(format!(
                        "unknown base preset `{other}` (expected \"dark\", \"light\", or \"<base>-dark\" / \"<base>-light\")"
                    )));
                }
            }
        };

        let mut builder = base.to_builder();

        if let Some(c) = parsed.colors {
            let pairs = [
                (ColorRole::Canvas, c.canvas),
                (ColorRole::Surface, c.surface),
                (ColorRole::Elevated, c.elevated),
                (ColorRole::Hover, c.hover),
                (ColorRole::Border, c.border),
                (ColorRole::BorderStrong, c.border_strong),
                (ColorRole::FocusRing, c.focus_ring),
                (ColorRole::Text, c.text),
                (ColorRole::TextSecondary, c.text_secondary),
                (ColorRole::TextMuted, c.text_muted),
                (ColorRole::Accent, c.accent),
                (ColorRole::AccentHover, c.accent_hover),
                (ColorRole::AccentSubtle, c.accent_subtle),
                (ColorRole::OnAccent, c.on_accent),
                (ColorRole::Success, c.success),
                (ColorRole::Warning, c.warning),
                (ColorRole::Danger, c.danger),
            ];
            for (role, value) in pairs {
                if let Some(hex) = value {
                    builder = builder.color_hex(role, &hex);
                }
            }
        }

        if let Some(s) = parsed.space {
            let base_s = base.space;
            builder = builder.space(SpaceScale {
                xs: s.xs.unwrap_or(base_s.xs),
                sm: s.sm.unwrap_or(base_s.sm),
                md: s.md.unwrap_or(base_s.md),
                lg: s.lg.unwrap_or(base_s.lg),
                xl: s.xl.unwrap_or(base_s.xl),
                xxl: s.xxl.unwrap_or(base_s.xxl),
            });
        }

        if let Some(r) = parsed.radius {
            let base_r = base.radius;
            builder = builder.radius(RadiusScale {
                sm: r.sm.unwrap_or(base_r.sm),
                md: r.md.unwrap_or(base_r.md),
                lg: r.lg.unwrap_or(base_r.lg),
                full: r.full.unwrap_or(base_r.full),
            });
        }

        if let Some(t) = parsed.type_scale {
            let base_t = base.type_scale;
            builder = builder.type_scale(TypeScale {
                caption: t.caption.unwrap_or(base_t.caption),
                small: t.small.unwrap_or(base_t.small),
                body: t.body.unwrap_or(base_t.body),
                label: t.label.unwrap_or(base_t.label),
                heading: t.heading.unwrap_or(base_t.heading),
                title: t.title.unwrap_or(base_t.title),
            });
        }

        builder.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rgba;

    #[test]
    fn from_toml_str_should_inherit_unspecified_tokens_from_base() {
        let toml = r##"
base = "light"

[colors]
accent = "#3E63DD"
"##;
        let theme = EayTheme::from_toml_str(toml).unwrap();
        assert_eq!(theme.colors.canvas, EayTheme::light().colors.canvas);
        assert_eq!(theme.colors.accent, Rgba::hex(0x3E63DD));
    }

    #[test]
    fn from_toml_str_should_reject_unknown_keys() {
        let toml = r##"
base = "dark"

[colors]
neon_pink = "#FF00FF"
"##;
        let err = EayTheme::from_toml_str(toml).unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("neon_pink"), "got: {msg}");
    }

    #[test]
    fn from_toml_str_should_reject_unknown_base_preset() {
        let err = EayTheme::from_toml_str(r#"base = "solarized""#).unwrap_err();
        assert!(err.to_string().contains("solarized"));
    }

    #[test]
    fn from_toml_str_should_reject_invalid_hex_with_token_name() {
        let toml = r##"
[colors]
border_strong = "#not-hex"
"##;
        let err = EayTheme::from_toml_str(toml).unwrap_err();
        assert!(err.to_string().contains("border_strong"));
    }

    #[test]
    fn example_monochrome_theme_file_should_parse() {
        let example = include_str!("../../../../examples/monochrome-slate.toml");
        let theme = EayTheme::from_toml_str(example).unwrap();
        assert_eq!(theme.colors.canvas, Rgba::hex(0x0B0C0E));
    }
}
