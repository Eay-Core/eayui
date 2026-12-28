//! Pure-Rust starter project templates (`Cargo.toml`, `src/main.rs`, `index.html`,
//! and one-line shell scaffold script) generated from `StarterGenState`.

use super::{StarterGenState, StarterTemplate};
use crate::changelog::parser::WORKSPACE_VERSION;
use eayui_core::{Density, NamedTheme};

/// Generates a complete `Cargo.toml` matching the selected template & features.
pub(super) fn generate_cargo_toml(st: &StarterGenState) -> String {
    let pkg = st.template.crate_name();
    let mut out =
        format!("[package]\nname = \"{pkg}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n");
    if st.feat_wasm {
        out.push_str("[lib]\ncrate-type = [\"cdylib\", \"rlib\"]\n\n");
        out.push_str(&format!(
            "[dependencies]\n# Smaller web build: skips the ~11 MB bundled colour emoji font and Arabic font.\n# Add \"color-emoji\" / \"arabic-font\" to features when your app needs them.\neayui = {{ version = \"{WORKSPACE_VERSION}\", default-features = false, features = [\"components\", \"macros\", \"system-fonts\"] }}\neayui-core = {{ version = \"{WORKSPACE_VERSION}\", default-features = false, features = [\"system-fonts\"] }}\n\n[target.'cfg(target_arch = \"wasm32\")'.dependencies]\nwasm-bindgen = \"0.2\"\n"
        ));
    } else {
        out.push_str(&format!(
            "[dependencies]\neayui = \"{WORKSPACE_VERSION}\"\neayui-core = \"{WORKSPACE_VERSION}\"\n"
        ));
    }
    out.push_str("\n[profile.release]\nopt-level = \"s\"\nlto = true\ncodegen-units = 1\n");
    out
}

/// Generates a runnable `src/main.rs` using either the `ui!` macro DSL or Builder API.
pub(super) fn generate_main_rs(st: &StarterGenState) -> String {
    let theme_name = named_ident(st.named_theme);
    let mode_ident = if st.dark_mode { "Dark" } else { "Light" };
    let density_ident = density_ident(st.density);
    let density_chain = if st.density == Density::Default {
        String::new()
    } else {
        format!(".with_density(Density::{density_ident})")
    };

    let extra_imports = build_extra_imports(st);
    let app_name = st.template.struct_name();
    let title = st.template.window_title();
    let view_body = if st.use_ui_macro {
        build_ui_macro_body(st)
    } else {
        build_builder_body(st)
    };

    let main_fn = if st.feat_wasm {
        format!(
            "/// Starts the application window or web canvas.\npub fn run() -> eayui::Result<()> {{\n    // Mode: ThemeMode::{mode_ident}, Recipe: NamedTheme::{theme_name}\n    run_app({app_name}::new())\n}}\n\n#[cfg(target_arch = \"wasm32\")]\n#[wasm_bindgen::prelude::wasm_bindgen(start)]\npub fn wasm_start() {{\n    let _ = run();\n}}\n"
        )
    } else {
        format!(
            "fn main() -> eayui::Result<()> {{\n    // Mode: ThemeMode::{mode_ident}, Recipe: NamedTheme::{theme_name}\n    run_app({app_name}::new())\n}}\n"
        )
    };

    format!(
        "use eayui::prelude::*;\n{extra_imports}\n#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]\nenum Msg {{ Primary, ToggleMode }}\nimpl Message for Msg {{}}\n\nstruct {app_name} {{\n    theme: EayTheme,\n    dark: bool,\n    count: i32,\n}}\n\nimpl {app_name} {{\n    fn new() -> Self {{\n        let dark = {dark};\n        let theme = Self::build_theme(dark);\n        Self {{ theme, dark, count: 1 }}\n    }}\n\n    fn build_theme(dark: bool) -> EayTheme {{\n        let mode = if dark {{ ThemeMode::Dark }} else {{ ThemeMode::Light }};\n        EayTheme::named(NamedTheme::{theme_name}, mode){density_chain}\n    }}\n}}\n\nimpl EayApp for {app_name} {{\n    type Msg = Msg;\n\n    fn title(&self) -> &str {{\n        \"{title}\"\n    }}\n\n    fn theme(&self) -> &EayTheme {{\n        &self.theme\n    }}\n\n    fn update(&mut self, msg: Msg) {{\n        match msg {{\n            Msg::Primary => self.count += 1,\n            Msg::ToggleMode => {{\n                self.dark = !self.dark;\n                self.theme = Self::build_theme(self.dark);\n            }}\n        }}\n    }}\n\n    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {{\n{view_body}\n    }}\n}}\n\n{main_fn}",
        dark = st.dark_mode,
    )
}

/// Generates a minimal WebGPU/WASM `index.html` host page.
pub(super) fn generate_index_html(st: &StarterGenState) -> String {
    let pkg = st.template.crate_name().replace('-', "_");
    let title = st.template.window_title();
    let bg = if st.dark_mode { "#09090b" } else { "#fafafa" };
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n  <meta charset=\"utf-8\" />\n  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />\n  <title>{title}</title>\n  <style>\n    html, body, #eayui-canvas {{ margin: 0; width: 100%; height: 100%; overflow: hidden; background: {bg}; }}\n  </style>\n</head>\n<body>\n  <canvas id=\"eayui-canvas\"></canvas>\n  <script type=\"module\">\n    import init from \"./pkg/{pkg}.js\";\n    init();\n  </script>\n</body>\n</html>\n"
    )
}

/// Generates a single-paste POSIX shell command that scaffolds the entire project.
pub(super) fn generate_scaffold_script(st: &StarterGenState) -> String {
    let dir = st.template.crate_name();
    let cargo = generate_cargo_toml(st);
    let source = generate_main_rs(st);
    if st.feat_wasm {
        let lib_ident = dir.replace('-', "_");
        let html = generate_index_html(st);
        format!(
            "mkdir -p {dir}/src && cd {dir}\ncat <<'EOF' > Cargo.toml\n{cargo}EOF\ncat <<'EOF' > src/lib.rs\n{source}EOF\ncat <<'EOF' > src/main.rs\nfn main() -> eayui::Result<()> {{\n    {lib_ident}::run()\n}}\nEOF\ncat <<'EOF' > index.html\n{html}EOF\ncargo run\n"
        )
    } else {
        format!(
            "mkdir -p {dir}/src && cd {dir}\ncat <<'EOF' > Cargo.toml\n{cargo}EOF\ncat <<'EOF' > src/main.rs\n{source}EOF\ncargo run\n"
        )
    }
}

fn build_extra_imports(st: &StarterGenState) -> String {
    if st.density == Density::Default {
        "use eayui::{NamedTheme, ThemeMode};\n".to_string()
    } else {
        "use eayui::{Density, NamedTheme, ThemeMode};\n".to_string()
    }
}

fn build_ui_macro_body(st: &StarterGenState) -> String {
    let icon_line = if st.feat_icons {
        "\n                        leading_icon: IconKind::Sparkles,"
    } else {
        ""
    };
    let glass_header = if st.feat_glass {
        "        let header = div().row().w_full().p(theme.space.md).justify_between()\n            .liquid_glass(LiquidGlass::REGULAR.dark(theme.is_dark()))\n            .child(text_semibold(arena, self.title(), theme.colors.text, 16.0))\n            .build(arena);\n"
    } else {
        "        let header = div().row().w_full().p(theme.space.md).justify_between()\n            .bg(theme.colors.surface).border(1.0, theme.colors.border)\n            .child(text_semibold(arena, self.title(), theme.colors.text, 16.0))\n            .build(arena);\n"
    };
    let template_body = match st.template {
        StarterTemplate::MinimalAppShell => format!(
            "        let content = ui!(arena, theme => Column(\n            gap: theme.space.md,\n            p: theme.space.lg,\n            w_full,\n            children: [\n                Text(format!(\"Counter: {{}}\", self.count), size: theme.type_scale.title, weight: Bold),\n                Row(\n                    gap: theme.space.sm,\n                    children: [\n                        Button(\"Increment\", variant: ButtonVariant::Primary,{icon_line} on_click: Msg::Primary),\n                        Button(\"Toggle Theme\", variant: ButtonVariant::Outline, on_click: Msg::ToggleMode),\n                    ],\n                ),\n            ],\n        ));"
        ),
        StarterTemplate::SaasDashboard => format!(
            "        let compact = arena.is_compact();\n        let content = ui!(arena, theme => Column(\n            gap: theme.space.md,\n            p: theme.space.lg,\n            w_full,\n            children: [\n                Row(\n                    wrap,\n                    gap: theme.space.md,\n                    w_full,\n                    children: [\n                        Card(\"Monthly Revenue\", children: [Text(\"$84,290 (+18.4%)\", size: 22.0, weight: Bold)]),\n                        Card(\"Active Seats\", children: [Text(format!(\"{{}} workspaces\", 1420 + self.count), size: 22.0, weight: Bold)]),\n                    ],\n                ),\n                Row(\n                    gap: theme.space.sm,\n                    children: [\n                        Button(if compact {{ \"Refresh\" }} else {{ \"Sync Live Metrics\" }}, variant: ButtonVariant::Primary,{icon_line} on_click: Msg::Primary),\n                        Button(\"Switch Mode\", variant: ButtonVariant::Outline, on_click: Msg::ToggleMode),\n                    ],\n                ),\n            ],\n        ));"
        ),
        StarterTemplate::LiquidGlassWorkspace => format!(
            "        let content = ui!(arena, theme => Column(\n            gap: theme.space.md,\n            p: theme.space.lg,\n            w_full,\n            children: [\n                Card(\n                    \"Spatial Inspector\",\n                    children: [\n                        Text(\"Floating refraction surfaces powered by eayui-core GPU glass pass.\", color: theme.colors.text_muted),\n                        Row(\n                            gap: theme.space.sm,\n                            children: [\n                                Button(format!(\"Layer #{{}}\", self.count), variant: ButtonVariant::Primary,{icon_line} on_click: Msg::Primary),\n                                Button(\"Toggle Mode\", variant: ButtonVariant::Secondary, on_click: Msg::ToggleMode),\n                            ],\n                        ),\n                    ],\n                ),\n            ],\n        ));"
        ),
        StarterTemplate::AiAgentChat => format!(
            "        let content = ui!(arena, theme => Column(\n            gap: theme.space.md,\n            p: theme.space.lg,\n            w_full,\n            children: [\n                Card(\n                    \"Agent Thread\",\n                    children: [\n                        Text(\"Ask eayui to compose pure-Rust GPU layouts with zero HTML/CSS.\", color: theme.colors.text_muted),\n                        Badge(format!(\"Turn {{}}\", self.count), tone: BadgeTone::Accent),\n                    ],\n                ),\n                Row(\n                    gap: theme.space.sm,\n                    children: [\n                        Button(\"Run Next Step\", variant: ButtonVariant::Primary,{icon_line} on_click: Msg::Primary),\n                        Button(\"Switch Theme\", variant: ButtonVariant::Outline, on_click: Msg::ToggleMode),\n                    ],\n                ),\n            ],\n        ));"
        ),
    };
    let motion_wrap = if st.feat_motion {
        "\n        let content = AnimatedSwitcher::new(0x57A2_0001, self.count as u64, content)\n            .preset(AnimatePreset::SlideUp)\n            .motion(theme.motion)\n            .build(arena);"
    } else {
        ""
    };
    format!(
        "{glass_header}{template_body}{motion_wrap}\n        div().col().w_full().h_full().bg(theme.colors.canvas).children([header, content]).build(arena)"
    )
}

fn build_builder_body(st: &StarterGenState) -> String {
    let icon_chain = if st.feat_icons {
        ".leading_icon(IconKind::Sparkles)"
    } else {
        ""
    };
    let glass_chain = if st.feat_glass {
        ".liquid_glass(LiquidGlass::REGULAR.dark(theme.is_dark()))"
    } else {
        ".bg(theme.colors.surface).border(1.0, theme.colors.border)"
    };
    let label = match st.template {
        StarterTemplate::MinimalAppShell => "Increment Counter",
        StarterTemplate::SaasDashboard => "Refresh Analytics",
        StarterTemplate::LiquidGlassWorkspace => "Add Glass Layer",
        StarterTemplate::AiAgentChat => "Send Agent Step",
    };
    let motion_line = if st.feat_motion {
        "\n        let card = AnimatedSwitcher::new(0x57A2_0001, self.count as u64, card)\n            .preset(AnimatePreset::Fade)\n            .motion(theme.motion)\n            .build(arena);"
    } else {
        ""
    };
    format!(
        "        let header = div().row().w_full().p(theme.space.md){glass_chain}\n            .child(text_semibold(arena, self.title(), theme.colors.text, 16.0))\n            .build(arena);\n        let primary = Button::new(format!(\"{label} ({{}})\", self.count))\n            .variant(ButtonVariant::Primary){icon_chain}\n            .on_click(Msg::Primary)\n            .build(arena, theme);\n        let mode_btn = Button::new(\"Toggle Theme\")\n            .variant(ButtonVariant::Outline)\n            .on_click(Msg::ToggleMode)\n            .build(arena, theme);\n        let card = Card::new(self.title())\n            .children([primary, mode_btn])\n            .build(arena, theme);{motion_line}\n        let body = div().col().w_full().p(theme.space.lg).child(card).build(arena);\n        div().col().w_full().h_full().bg(theme.colors.canvas).children([header, body]).build(arena)"
    )
}

const fn named_ident(n: NamedTheme) -> &'static str {
    match n {
        NamedTheme::Ocean => "Ocean",
        NamedTheme::Forest => "Forest",
        NamedTheme::Sunset => "Sunset",
        NamedTheme::Grape => "Grape",
        NamedTheme::Rose => "Rose",
        NamedTheme::Graphite => "Graphite",
    }
}

const fn density_ident(d: Density) -> &'static str {
    match d {
        Density::Compact => "Compact",
        Density::Default => "Default",
        Density::Comfortable => "Comfortable",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_macro_templates_use_current_dsl_and_umbrella_imports() {
        for template in StarterTemplate::ALL {
            let st = StarterGenState {
                template,
                use_ui_macro: true,
                feat_glass: true,
                feat_motion: true,
                feat_icons: true,
                feat_wasm: true,
                ..StarterGenState::default()
            };
            let main = generate_main_rs(&st);
            assert!(
                !main.contains("use eayui_components::"),
                "generated main.rs should import through eayui, not eayui_components"
            );
            assert!(
                !main.contains("_ => {}"),
                "generated update match should not emit an unreachable wildcard arm"
            );
            assert!(
                main.contains("children: ["),
                "ui! template {template:?} should use `children: [...]` syntax"
            );
            let cargo = generate_cargo_toml(&st);
            assert!(cargo.contains("default-features = false"));
            assert!(cargo.contains("crate-type = [\"cdylib\", \"rlib\"]"));
            let script = generate_scaffold_script(&st);
            assert!(script.contains("> src/lib.rs"));
            assert!(script.contains("::run()"));
        }
    }

    #[test]
    fn builder_templates_omit_unused_density_import_by_default() {
        let st = StarterGenState {
            use_ui_macro: false,
            density: Density::Default,
            ..StarterGenState::default()
        };
        let main = generate_main_rs(&st);
        assert!(!main.contains("Density"));
        let compact = StarterGenState {
            density: Density::Compact,
            ..st
        };
        assert!(generate_main_rs(&compact).contains("Density::Compact"));
    }
}
