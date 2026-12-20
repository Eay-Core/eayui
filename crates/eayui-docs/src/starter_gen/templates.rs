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
    }
    out.push_str(&format!(
        "[dependencies]\neayui = \"{WORKSPACE_VERSION}\"\n"
    ));
    if st.feat_icons {
        out.push_str(&format!("eayui-icons = \"{WORKSPACE_VERSION}\"\n"));
    }
    if st.feat_wasm {
        out.push_str(
            "\n[target.'cfg(target_arch = \"wasm32\")'.dependencies]\nwasm-bindgen = \"0.2\"\nweb-sys = { version = \"0.3\", features = [\"Window\", \"Document\"] }\n",
        );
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

    let wasm_entry = if st.feat_wasm {
        format!(
            "\n#[cfg(target_arch = \"wasm32\")]\n#[wasm_bindgen::prelude::wasm_bindgen(start)]\npub fn wasm_start() {{\n    let _ = run_app({app_name}::new());\n}}\n"
        )
    } else {
        String::new()
    };

    format!(
        "use eayui::prelude::*;\n{extra_imports}\n#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]\nenum Msg {{ Primary, ToggleMode }}\nimpl Message for Msg {{}}\n\nstruct {app_name} {{\n    theme: EayTheme,\n    dark: bool,\n    count: i32,\n}}\n\nimpl {app_name} {{\n    fn new() -> Self {{\n        let dark = {dark};\n        let theme = Self::build_theme(dark);\n        Self {{ theme, dark, count: 1 }}\n    }}\n\n    fn build_theme(dark: bool) -> EayTheme {{\n        let mode = if dark {{ ThemeMode::Dark }} else {{ ThemeMode::Light }};\n        EayTheme::named(NamedTheme::{theme_name}, mode){density_chain}\n    }}\n}}\n\nimpl EayApp for {app_name} {{\n    type Msg = Msg;\n\n    fn title(&self) -> &str {{\n        \"{title}\"\n    }}\n\n    fn theme(&self) -> &EayTheme {{\n        &self.theme\n    }}\n\n    fn update(&mut self, msg: Msg) {{\n        match msg {{\n            Msg::Primary => self.count += 1,\n            Msg::ToggleMode => {{\n                self.dark = !self.dark;\n                self.theme = Self::build_theme(self.dark);\n            }}\n            _ => {{}}\n        }}\n    }}\n\n    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {{\n{view_body}\n    }}\n}}\n\nfn main() -> eayui::Result<()> {{\n    // Mode: ThemeMode::{mode_ident}, Recipe: NamedTheme::{theme_name}\n    run_app({app_name}::new())\n}}\n{wasm_entry}",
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
    let main = generate_main_rs(st);
    let mut script = format!(
        "mkdir -p {dir}/src && cd {dir}\ncat <<'EOF' > Cargo.toml\n{cargo}EOF\ncat <<'EOF' > src/main.rs\n{main}EOF\n"
    );
    if st.feat_wasm {
        let html = generate_index_html(st);
        script.push_str(&format!("cat <<'EOF' > index.html\n{html}EOF\n"));
    }
    script.push_str("cargo run\n");
    script
}

fn build_extra_imports(st: &StarterGenState) -> String {
    let mut lines = Vec::new();
    if st.use_ui_macro {
        lines.push("use eayui_components::ui;");
    }
    if st.feat_glass {
        lines.push("use eayui_components::LiquidGlass;");
    }
    if st.feat_motion {
        lines.push("use eayui_components::{AnimatePreset, AnimatedSwitcher};");
    }
    if st.feat_icons {
        lines.push("use eayui_components::IconKind;");
    }
    if lines.is_empty() {
        String::new()
    } else {
        format!("{}\n", lines.join("\n"))
    }
}

fn build_ui_macro_body(st: &StarterGenState) -> String {
    let icon_line = if st.feat_icons {
        "\n                    leading_icon: IconKind::Sparkles,"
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
            "        let content = ui!(arena, theme => {{\n            Column(gap: theme.space.md, p: theme.space.lg, w_full) {{\n                Text(format!(\"Counter: {{}}\", self.count), size: theme.type_scale.title, bold),\n                Row(gap: theme.space.sm) {{\n                    Button(\"Increment\", variant: ButtonVariant::Primary,{icon_line} on_click: Msg::Primary),\n                    Button(\"Toggle Theme\", variant: ButtonVariant::Outline, on_click: Msg::ToggleMode),\n                }}\n            }}\n        }});"
        ),
        StarterTemplate::SaasDashboard => format!(
            "        let compact = arena.is_compact();\n        let content = ui!(arena, theme => {{\n            Column(gap: theme.space.md, p: theme.space.lg, w_full) {{\n                Row(wrap, gap: theme.space.md, w_full) {{\n                    Card(\"Monthly Revenue\") {{ Text(\"$84,290 (+18.4%)\", size: 22.0, bold) }},\n                    Card(\"Active Seats\") {{ Text(format!(\"{{}} workspaces\", 1420 + self.count), size: 22.0, bold) }},\n                }},\n                Row(gap: theme.space.sm) {{\n                    Button(if compact {{ \"Refresh\" }} else {{ \"Sync Live Metrics\" }}, variant: ButtonVariant::Primary,{icon_line} on_click: Msg::Primary),\n                    Button(\"Switch Mode\", variant: ButtonVariant::Outline, on_click: Msg::ToggleMode),\n                }}\n            }}\n        }});"
        ),
        StarterTemplate::LiquidGlassWorkspace => format!(
            "        let content = ui!(arena, theme => {{\n            Column(gap: theme.space.md, p: theme.space.lg, w_full) {{\n                Card(\"Spatial Inspector\") {{\n                    Text(\"Floating refraction surfaces powered by eayui-core GPU glass pass.\", color: theme.colors.text_muted),\n                    Row(gap: theme.space.sm) {{\n                        Button(format!(\"Layer #{{}}\", self.count), variant: ButtonVariant::Primary,{icon_line} on_click: Msg::Primary),\n                        Button(\"Toggle Mode\", variant: ButtonVariant::Secondary, on_click: Msg::ToggleMode),\n                    }}\n                }}\n            }}\n        }});"
        ),
        StarterTemplate::AiAgentChat => format!(
            "        let content = ui!(arena, theme => {{\n            Column(gap: theme.space.md, p: theme.space.lg, w_full) {{\n                Card(\"Agent Thread\") {{\n                    Text(\"Ask eayui to compose pure-Rust GPU layouts with zero HTML/CSS.\", color: theme.colors.text_muted),\n                    Badge(format!(\"Turn {{}}\", self.count), tone: BadgeTone::Accent),\n                }},\n                Row(gap: theme.space.sm) {{\n                    Button(\"Run Next Step\", variant: ButtonVariant::Primary,{icon_line} on_click: Msg::Primary),\n                    Button(\"Switch Theme\", variant: ButtonVariant::Outline, on_click: Msg::ToggleMode),\n                }}\n            }}\n        }});"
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
