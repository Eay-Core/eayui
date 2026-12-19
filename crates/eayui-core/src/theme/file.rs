//! Load an [`EayTheme`] from a TOML string (`feature = "theme-file"`).
//!
//! A theme file declares a `base` preset (`"dark"` or `"light"`, defaulting to
//! `"dark"`) and overrides any subset of `[colors]`, `[space]`, `[radius]`,
//! `[type_scale]`, `[shadow]`, `[motion]`, or `[font]`. Unknown keys are rejected via `#[serde(deny_unknown_fields)]`
//! so typos surface as [`EayError::InvalidThemeFile`].

use serde::Deserialize;

use super::{ColorRole, EayTheme, FontTokens, MotionScale, RadiusScale, SpaceScale, TypeScale};
use crate::element::{BoxShadow, FontFamily, FontWeight};
use crate::error::{EayError, Result};
use crate::motion::Easing;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ThemeFile {
    base: Option<String>,
    colors: Option<ColorsTable>,
    space: Option<SpaceTable>,
    radius: Option<RadiusTable>,
    type_scale: Option<TypeScaleTable>,
    shadow: Option<ShadowTable>,
    motion: Option<MotionTable>,
    font: Option<FontTable>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ShadowTable {
    sm: Option<ShadowEntry>,
    md: Option<ShadowEntry>,
    lg: Option<ShadowEntry>,
}

/// `{ y = 6.0, blur = 16.0, spread = 0.0, opacity = 0.45 }` — black drop shadow.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ShadowEntry {
    y: f32,
    blur: f32,
    #[serde(default)]
    spread: f32,
    opacity: f32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MotionTable {
    fast_ms: Option<u32>,
    normal_ms: Option<u32>,
    slow_ms: Option<u32>,
    easing: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FontTable {
    ui_family: Option<String>,
    line_height: Option<f32>,
    heading_weight: Option<String>,
}

fn bad(token: &str, reason: String) -> EayError {
    EayError::InvalidThemeToken {
        token: token.to_owned(),
        reason,
    }
}

fn parse_easing(v: &str) -> Result<Easing> {
    Easing::ALL
        .into_iter()
        .find(|e| easing_slug(*e) == v)
        .ok_or_else(|| bad("motion.easing", format!("unknown easing `{v}`")))
}

/// Slug used by theme files, e.g. `"ease_out_back"`.
pub(crate) fn easing_slug(e: Easing) -> &'static str {
    match e {
        Easing::Linear => "linear",
        Easing::EaseIn => "ease_in",
        Easing::EaseOut => "ease_out",
        Easing::EaseInOut => "ease_in_out",
        Easing::EaseOutBack => "ease_out_back",
        Easing::EaseOutElastic => "ease_out_elastic",
        Easing::EaseOutBounce => "ease_out_bounce",
        Easing::EaseOutQuart => "ease_out_quart",
        Easing::EaseOutQuint => "ease_out_quint",
        Easing::EaseOutExpo => "ease_out_expo",
        Easing::EaseInOutQuart => "ease_in_out_quart",
        Easing::CubicBezier(..) => "cubic_bezier",
    }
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
    info: Option<String>,
    chart_1: Option<String>,
    chart_2: Option<String>,
    chart_3: Option<String>,
    chart_4: Option<String>,
    chart_5: Option<String>,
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
                (ColorRole::Info, c.info),
                (ColorRole::Chart1, c.chart_1),
                (ColorRole::Chart2, c.chart_2),
                (ColorRole::Chart3, c.chart_3),
                (ColorRole::Chart4, c.chart_4),
                (ColorRole::Chart5, c.chart_5),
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

        if let Some(sh) = parsed.shadow {
            let mut scale = base.shadow;
            for (slot, entry) in [
                (&mut scale.sm, sh.sm),
                (&mut scale.md, sh.md),
                (&mut scale.lg, sh.lg),
            ] {
                if let Some(e) = entry {
                    let color =
                        crate::Rgba::rgba8(0, 0, 0, 0).with_alpha(e.opacity.clamp(0.0, 1.0));
                    *slot = BoxShadow::new(0.0, e.y, e.blur, e.spread, color);
                }
            }
            builder = builder.shadow(scale);
        }

        if let Some(m) = parsed.motion {
            let b = base.motion;
            builder = builder.motion(MotionScale {
                fast_ms: m.fast_ms.unwrap_or(b.fast_ms),
                normal_ms: m.normal_ms.unwrap_or(b.normal_ms),
                slow_ms: m.slow_ms.unwrap_or(b.slow_ms),
                easing: m
                    .easing
                    .as_deref()
                    .map(parse_easing)
                    .transpose()?
                    .unwrap_or(b.easing),
            });
        }

        if let Some(f) = parsed.font {
            let b = base.font;
            let ui_family = match f.ui_family.as_deref() {
                None => b.ui_family,
                Some("sans") => FontFamily::Sans,
                Some("mono") => FontFamily::Mono,
                Some(o) => {
                    return Err(bad(
                        "font.ui_family",
                        format!("`{o}` (expected \"sans\" or \"mono\")"),
                    ));
                }
            };
            let heading_weight = match f.heading_weight.as_deref() {
                None => b.heading_weight,
                Some("regular") => FontWeight::Regular,
                Some("medium") => FontWeight::Medium,
                Some("semibold") => FontWeight::SemiBold,
                Some("bold") => FontWeight::Bold,
                Some(o) => return Err(bad("font.heading_weight", format!("unknown weight `{o}`"))),
            };
            builder = builder.font(FontTokens {
                ui_family,
                line_height: f.line_height.unwrap_or(b.line_height),
                heading_weight,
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
    fn from_toml_str_should_read_new_token_groups() {
        let toml = r##"
[colors]
info = "#0EA5E9"
chart_1 = "#FF0000"

[shadow]
md = { y = 4.0, blur = 10.0, opacity = 0.5 }

[motion]
normal_ms = 340
easing = "ease_out_back"

[font]
ui_family = "mono"
line_height = 1.5
heading_weight = "bold"
"##;
        let t = EayTheme::from_toml_str(toml).unwrap();
        assert_eq!(t.colors.info, Rgba::hex(0x0EA5E9));
        assert_eq!(t.colors.chart[0], Rgba::hex(0xFF0000));
        assert_eq!(t.colors.chart[1], EayTheme::dark().colors.chart[1]);
        assert_eq!(t.shadow.md.blur, 10.0);
        assert_eq!(t.motion.normal_ms, 340);
        assert_eq!(t.motion.easing, Easing::EaseOutBack);
        assert_eq!(t.font.ui_family, FontFamily::Mono);
        assert_eq!(t.font.heading_weight, FontWeight::Bold);
        assert!(EayTheme::from_toml_str("[font]\nline_height = 9.0").is_err());
    }

    #[test]
    fn example_monochrome_theme_file_should_parse() {
        let example = include_str!("../../../../examples/monochrome-slate.toml");
        let theme = EayTheme::from_toml_str(example).unwrap();
        assert_eq!(theme.colors.canvas, Rgba::hex(0x0B0C0E));
    }
}
