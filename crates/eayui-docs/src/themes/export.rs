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
                let mut out = format!(
                    "# theme.toml — load via EayTheme::from_toml_str\nbase = \"{}-{mode_slug}\"\n",
                    bc.slug()
                );
                if let Some((acc, on_acc)) = accent.override_hex {
                    out.push_str(&format!(
                        "\n[colors]\naccent = \"{acc}\"\non_accent = \"{on_acc}\"\nfocus_ring = \"{acc}\"\n"
                    ));
                }
                let r = self.theme.radius;
                out.push_str(&format!(
                    "\n[radius]\nsm = {:.1}\nmd = {:.1}\nlg = {:.1}\nfull = 9999.0\n",
                    r.sm, r.md, r.lg
                ));
                out
            }
            2 => {
                let c = &self.theme.colors;
                let charts = if mode.is_dark() {
                    chart_dark_palette()
                } else {
                    chart_light_palette()
                };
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
