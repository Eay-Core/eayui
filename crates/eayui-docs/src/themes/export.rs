//! Code & token exporters (`Rust Builder`, `theme.toml`, and `globals.css`)
//! reproducing the active customized [`eayui_core::EayTheme`].

use super::state::{ACCENT_PRESETS, RADIUS_PRESETS};
use crate::DocsApp;
use eayui_components::{chart_dark_palette, chart_light_palette};
use eayui_core::{BaseColor, ThemeMode};

impl DocsApp {
    /// Generates a concise copy-ready snippet for the active customizer format tab
    /// (`0 = Rust`, `1 = TOML`, `2 = CSS Variables`).
    pub(crate) fn theme_export_snippet(&self, tab: usize) -> String {
        let ts = &self.theme_studio;
        let bc = ts.base_color;
        let mode = ts.mode;
        let radius = RADIUS_PRESETS[ts.radius_idx.min(RADIUS_PRESETS.len() - 1)];
        let accent = ACCENT_PRESETS[ts.accent_idx.min(ACCENT_PRESETS.len() - 1)];

        match tab {
            1 => {
                let mode_slug = if mode.is_dark() { "dark" } else { "light" };
                let _ = accent;
                theme_to_toml(&self.theme, &format!("{}-{mode_slug}", bc.slug()))
            }
            2 => {
                let c = &self.theme.colors;
                let charts = self.theme.colors.chart;
                let sel = if mode.is_dark() { ".dark" } else { ":root" };
                format!(
                    "{sel} {{\n  --radius: {};\n  --background: {};\n  --foreground: {};\n  --card: {};\n  --popover: {};\n  --primary: {};\n  --primary-foreground: {};\n  --muted-foreground: {};\n  --accent: {};\n  --destructive: {};\n  --border: {};\n  --ring: {};\n  --chart-1: {};\n  --chart-2: {};\n  --chart-3: {};\n}}",
                    radius.css_rem,
                    c.canvas.to_hex_string(),
                    c.text.to_hex_string(),
                    c.surface.to_hex_string(),
                    c.elevated.to_hex_string(),
                    c.accent.to_hex_string(),
                    c.on_accent.to_hex_string(),
                    c.text_muted.to_hex_string(),
                    c.hover.to_hex_string(),
                    c.danger.to_hex_string(),
                    c.border.to_hex_string(),
                    c.focus_ring.to_hex_string(),
                    charts[0].to_hex_string(),
                    charts[1].to_hex_string(),
                    charts[2].to_hex_string(),
                )
            }
            _ => {
                let mode_expr = if mode.is_dark() {
                    "ThemeMode::Dark"
                } else {
                    "ThemeMode::Light"
                };
                let bc_expr = match bc {
                    BaseColor::Neutral => "BaseColor::Neutral",
                    BaseColor::Stone => "BaseColor::Stone",
                    BaseColor::Zinc => "BaseColor::Zinc",
                    BaseColor::Mauve => "BaseColor::Mauve",
                    BaseColor::Olive => "BaseColor::Olive",
                    BaseColor::Mist => "BaseColor::Mist",
                    BaseColor::Taupe => "BaseColor::Taupe",
                };
                let accent_lines = if let Some((acc, on_acc)) = accent.override_hex {
                    format!(
                        "\n    .accent_hex(\"{acc}\")\n    .color_hex(ColorRole::OnAccent, \"{on_acc}\")\n    .color_hex(ColorRole::FocusRing, \"{acc}\")"
                    )
                } else {
                    String::new()
                };
                format!(
                    "use eayui_core::{{BaseColor, ColorRole, EayTheme, ThemeMode}};\n\nlet theme = EayTheme::from_base_color({bc_expr}, {mode_expr})\n    .to_builder(){accent_lines}\n    .base_radius({:.1})\n    .build()?;",
                    radius.base_px
                )
            }
        }
    }

    /// Generates the full collapsible Default Theme Scaffold (`0 = Rust`, `1 = TOML`, `2 = CSS`)
    /// containing both Light and Dark token sets plus derived radius tokens.
    pub(crate) fn theme_scaffold_snippet(&self, tab: usize) -> String {
        let bc = self.theme_studio.base_color;
        let light = bc.colors(ThemeMode::Light);
        let dark = bc.colors(ThemeMode::Dark);
        let l_charts = chart_light_palette();
        let d_charts = chart_dark_palette();
        let rad = RADIUS_PRESETS[self.theme_studio.radius_idx.min(RADIUS_PRESETS.len() - 1)];

        match tab {
            1 => format!(
                "# Full {} Dark theme scaffold (eayui theme.toml)\nbase = \"{}-dark\"\n\n[colors]\ncanvas = \"{}\"\nsurface = \"{}\"\nelevated = \"{}\"\nhover = \"{}\"\nborder = \"{}\"\nborder_strong = \"{}\"\nfocus_ring = \"{}\"\ntext = \"{}\"\ntext_secondary = \"{}\"\ntext_muted = \"{}\"\naccent = \"{}\"\naccent_hover = \"{}\"\non_accent = \"{}\"\nsuccess = \"{}\"\nwarning = \"{}\"\ndanger = \"{}\"\n\n[radius]\nsm = {:.1}\nmd = {:.1}\nlg = {:.1}\nfull = 9999.0",
                bc.label(),
                bc.slug(),
                dark.canvas.to_hex_string(),
                dark.surface.to_hex_string(),
                dark.elevated.to_hex_string(),
                dark.hover.to_hex_string(),
                dark.border.to_hex_string(),
                dark.border_strong.to_hex_string(),
                dark.focus_ring.to_hex_string(),
                dark.text.to_hex_string(),
                dark.text_secondary.to_hex_string(),
                dark.text_muted.to_hex_string(),
                dark.accent.to_hex_string(),
                dark.accent_hover.to_hex_string(),
                dark.on_accent.to_hex_string(),
                dark.success.to_hex_string(),
                dark.warning.to_hex_string(),
                dark.danger.to_hex_string(),
                self.theme.radius.sm,
                self.theme.radius.md,
                self.theme.radius.lg,
            ),
            2 => format!(
                "/* {} base scaffold — light (:root) & dark (.dark) */\n:root {{\n  --radius: {};\n  --background: {};\n  --foreground: {};\n  --card: {};\n  --popover: {};\n  --primary: {};\n  --primary-foreground: {};\n  --secondary: {};\n  --muted-foreground: {};\n  --accent: {};\n  --destructive: {};\n  --border: {};\n  --input: {};\n  --ring: {};\n  --chart-1: {};\n  --chart-2: {};\n  --chart-3: {};\n  --chart-4: {};\n  --chart-5: {};\n  --sidebar: {};\n}}\n\n.dark {{\n  --background: {};\n  --foreground: {};\n  --card: {};\n  --popover: {};\n  --primary: {};\n  --primary-foreground: {};\n  --secondary: {};\n  --muted-foreground: {};\n  --accent: {};\n  --destructive: {};\n  --border: {};\n  --input: {};\n  --ring: {};\n  --chart-1: {};\n  --chart-2: {};\n  --chart-3: {};\n  --chart-4: {};\n  --chart-5: {};\n  --sidebar: {};\n}}",
                bc.label(),
                rad.css_rem,
                light.canvas.to_hex_string(),
                light.text.to_hex_string(),
                light.surface.to_hex_string(),
                light.elevated.to_hex_string(),
                light.accent.to_hex_string(),
                light.on_accent.to_hex_string(),
                light.surface.to_hex_string(),
                light.text_muted.to_hex_string(),
                light.hover.to_hex_string(),
                light.danger.to_hex_string(),
                light.border.to_hex_string(),
                light.border_strong.to_hex_string(),
                light.focus_ring.to_hex_string(),
                l_charts[0].to_hex_string(),
                l_charts[1].to_hex_string(),
                l_charts[2].to_hex_string(),
                l_charts[3].to_hex_string(),
                l_charts[4].to_hex_string(),
                light.surface.to_hex_string(),
                dark.canvas.to_hex_string(),
                dark.text.to_hex_string(),
                dark.surface.to_hex_string(),
                dark.elevated.to_hex_string(),
                dark.accent.to_hex_string(),
                dark.on_accent.to_hex_string(),
                dark.elevated.to_hex_string(),
                dark.text_muted.to_hex_string(),
                dark.hover.to_hex_string(),
                dark.danger.to_hex_string(),
                dark.border.to_hex_string(),
                dark.border_strong.to_hex_string(),
                dark.focus_ring.to_hex_string(),
                d_charts[0].to_hex_string(),
                d_charts[1].to_hex_string(),
                d_charts[2].to_hex_string(),
                d_charts[3].to_hex_string(),
                d_charts[4].to_hex_string(),
                dark.surface.to_hex_string(),
            ),
            _ => format!(
                "// Complete {} theme pair in pure Rust (eayui-core)\nuse eayui_core::{{BaseColor, ColorRole, EayTheme, RadiusScale, ThemeMode}};\n\npub fn app_theme(mode: ThemeMode) -> EayTheme {{\n    let base = EayTheme::from_base_color(BaseColor::{:?}, mode);\n    base.to_builder()\n        .radius(RadiusScale::from_base({:.1}))\n        .color_hex(ColorRole::Warning, \"{}\")\n        .build()\n        .unwrap_or(base)\n}}\n\n// Derived radius scale from --radius ({}):\n//   radius.sm   = {:.1}px (0.6x)\n//   radius.md   = {:.1}px (0.8x)\n//   radius.lg   = {:.1}px (1.0x)\n//   radius.xl() = {:.1}px (1.4x)\n//   radius.xxl()= {:.1}px (1.8x)",
                bc.label(),
                bc,
                rad.base_px,
                dark.warning.to_hex_string(),
                rad.css_rem,
                self.theme.radius.sm,
                self.theme.radius.md,
                self.theme.radius.lg,
                self.theme.radius.xl(),
                self.theme.radius.xxl(),
            ),
        }
    }
}

/// Serialises every token of `theme` as a `theme.toml` that
/// [`eayui_core::EayTheme::from_toml_str`] reads back.
pub(crate) fn theme_to_toml(theme: &eayui_core::EayTheme, base: &str) -> String {
    use eayui_core::{ColorRole, FontFamily, FontWeight};
    use std::fmt::Write as _;
    let mut out =
        format!("# theme.toml — load via EayTheme::from_toml_str\nbase = \"{base}\"\n\n[colors]\n");
    for role in ColorRole::ALL {
        let _ = writeln!(
            out,
            "{} = \"{}\"",
            role.name(),
            theme.colors.get(role).to_hex_string()
        );
    }
    let s = theme.space;
    let _ = write!(
        out,
        "\n[space]\nxs = {:.1}\nsm = {:.1}\nmd = {:.1}\nlg = {:.1}\nxl = {:.1}\nxxl = {:.1}\n",
        s.xs, s.sm, s.md, s.lg, s.xl, s.xxl
    );
    let r = theme.radius;
    let _ = write!(
        out,
        "\n[radius]\nsm = {:.1}\nmd = {:.1}\nlg = {:.1}\nfull = 9999.0\n",
        r.sm, r.md, r.lg
    );
    let ty = theme.type_scale;
    let _ = write!(
        out,
        "\n[type_scale]\ncaption = {:.1}\nsmall = {:.1}\nbody = {:.1}\nlabel = {:.1}\nheading = {:.1}\ntitle = {:.1}\n\n[shadow]\n",
        ty.caption, ty.small, ty.body, ty.label, ty.heading, ty.title
    );
    for (name, sh) in [
        ("sm", theme.shadow.sm),
        ("md", theme.shadow.md),
        ("lg", theme.shadow.lg),
    ] {
        let _ = writeln!(
            out,
            "{name} = {{ y = {:.1}, blur = {:.1}, spread = {:.1}, opacity = {:.2} }}",
            sh.offset_y, sh.blur, sh.spread, sh.color.a
        );
    }
    let m = theme.motion;
    let easing = match m.easing {
        eayui_core::Easing::Linear => "linear",
        eayui_core::Easing::EaseIn => "ease_in",
        eayui_core::Easing::EaseInOut => "ease_in_out",
        eayui_core::Easing::EaseOutBack => "ease_out_back",
        eayui_core::Easing::EaseOutElastic => "ease_out_elastic",
        eayui_core::Easing::EaseOutBounce => "ease_out_bounce",
        eayui_core::Easing::EaseOutQuart => "ease_out_quart",
        eayui_core::Easing::EaseOutQuint => "ease_out_quint",
        eayui_core::Easing::EaseOutExpo => "ease_out_expo",
        eayui_core::Easing::EaseInOutQuart => "ease_in_out_quart",
        _ => "ease_out",
    };
    let _ = write!(
        out,
        "\n[motion]\nfast_ms = {}\nnormal_ms = {}\nslow_ms = {}\neasing = \"{easing}\"\n",
        m.fast_ms, m.normal_ms, m.slow_ms
    );
    let f = theme.font;
    let family = if f.ui_family == FontFamily::Mono {
        "mono"
    } else {
        "sans"
    };
    let weight = match f.heading_weight {
        FontWeight::Regular => "regular",
        FontWeight::Medium => "medium",
        FontWeight::SemiBold => "semibold",
        FontWeight::Bold => "bold",
    };
    let _ = write!(
        out,
        "\n[font]\nui_family = \"{family}\"\nline_height = {:.2}\nheading_weight = \"{weight}\"\n",
        f.line_height
    );
    out
}

#[cfg(test)]
mod tests {
    use super::theme_to_toml;
    use eayui_core::{EayTheme, FontFamily};

    #[test]
    fn full_toml_should_roundtrip() {
        let mut theme = EayTheme::light();
        theme.font.ui_family = FontFamily::Mono;
        theme.motion.normal_ms = 320;
        theme.colors.chart[2] = eayui_core::Rgba::hex(0x123456);
        let back = EayTheme::from_toml_str(&theme_to_toml(&theme, "light")).unwrap();
        assert_eq!(back.colors.chart[2], theme.colors.chart[2]);
        assert_eq!(back.colors.info, theme.colors.info);
        assert_eq!(back.font, theme.font);
        assert_eq!(back.motion, theme.motion);
        assert_eq!(back.space, theme.space);
        assert!((back.shadow.md.color.a - theme.shadow.md.color.a).abs() < 0.01);
    }
}
