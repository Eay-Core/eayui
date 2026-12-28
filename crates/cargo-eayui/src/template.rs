//! Starter file contents for `cargo eayui new`.

use crate::args::Template;
use crate::templates_extra::{CHAT_BODY, DASHBOARD_BODY};

/// `eayui` version pinned in generated `Cargo.toml` files.
pub(crate) const EAYUI_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Validated package, crate, and type names for one starter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Names {
    /// Cargo package and directory name.
    pub(crate) package: String,
    /// Rust crate identifier (`my-app` → `my_app`).
    pub(crate) krate: String,
    /// App struct name (`my-app` → `MyApp`).
    pub(crate) app: String,
}

impl Names {
    /// Parses a Cargo package name.
    pub(crate) fn parse(name: &str) -> Result<Self, String> {
        if !valid_package_name(name) {
            return Err(format!(
                "`{name}` is not a valid package name; use letters, digits, `-` or `_`, starting with a letter"
            ));
        }
        Ok(Self {
            package: name.to_string(),
            krate: name.replace('-', "_"),
            app: type_name(name),
        })
    }
}

fn valid_package_name(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        && !name.ends_with('-')
        && !name.ends_with('_')
}

fn type_name(name: &str) -> String {
    name.split(['-', '_'])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

/// Generated `Cargo.toml`.
pub(crate) fn cargo_toml(names: &Names, wasm: bool) -> String {
    let mut out = format!(
        "[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n",
        names.package
    );
    if wasm {
        out.push_str("[lib]\ncrate-type = [\"cdylib\", \"rlib\"]\n\n");
        out.push_str(&format!(
            "[[bin]]\nname = \"{}\"\npath = \"src/main.rs\"\n\n",
            names.package
        ));
    }
    if wasm {
        out.push_str(&format!(
            "[dependencies]\n# Smaller web build: skips the ~11 MB bundled colour emoji font and Arabic font.\n# Add \"color-emoji\" / \"arabic-font\" to features when your app needs them.\neayui = {{ version = \"{EAYUI_VERSION}\", default-features = false, features = [\"components\", \"macros\", \"system-fonts\"] }}\n# The ui! macro expands to ::eayui_core on 0.29, so the app depends on it directly.\neayui-core = {{ version = \"{EAYUI_VERSION}\", default-features = false, features = [\"system-fonts\"] }}\n\n[target.'cfg(target_arch = \"wasm32\")'.dependencies]\nwasm-bindgen = \"0.2\"\n"
        ));
    } else {
        out.push_str(&format!(
            "[dependencies]\neayui = \"{EAYUI_VERSION}\"\n# The ui! macro expands to ::eayui_core on 0.29, so the app depends on it directly.\neayui-core = \"{EAYUI_VERSION}\"\n"
        ));
    }
    out
}

/// Desktop `src/main.rs`.
pub(crate) fn main_rs(names: &Names, template: Template) -> String {
    let mut out = app_source(names, template);
    out.push_str("\nfn main() -> Result<()> {\n    run_app(");
    out.push_str(&names.app);
    out.push_str("::new())\n}\n");
    out
}

/// Wasm `src/lib.rs` with the shared app and the browser start function.
pub(crate) fn lib_rs(names: &Names, template: Template) -> String {
    let mut out = app_source(names, template);
    out.push_str("\n/// Starts the app in a desktop window or a browser.\npub fn run() -> Result<()> {\n    run_app(");
    out.push_str(&names.app);
    out.push_str("::new())\n}\n\n/// Browser entry point.\n#[cfg(target_arch = \"wasm32\")]\n#[wasm_bindgen::prelude::wasm_bindgen(start)]\npub fn wasm_start() {\n    let _ = run();\n}\n");
    out
}

fn app_source(names: &Names, template: Template) -> String {
    let body = match template {
        Template::Minimal => APP_BODY,
        Template::Dashboard => DASHBOARD_BODY,
        Template::Chat => CHAT_BODY,
    };
    body.replace("{app}", &names.app)
}

/// Thin desktop binary used by a `--wasm` project.
pub(crate) fn main_rs_wasm(names: &Names) -> String {
    format!(
        "fn main() -> eayui::Result<()> {{\n    {krate}::run()\n}}\n",
        krate = names.krate
    )
}

/// Minimal wasm host page. The canvas id matches the `eayui` web runner.
pub(crate) fn index_html(names: &Names) -> String {
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n  <meta charset=\"utf-8\" />\n  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />\n  <title>{title}</title>\n  <style>\n    html, body, #eayui-canvas {{ margin: 0; width: 100%; height: 100%; overflow: hidden; background: #09090b; }}\n  </style>\n</head>\n<body>\n  <canvas id=\"eayui-canvas\"></canvas>\n  <script type=\"module\">\n    import init from \"./pkg/{krate}.js\";\n    init();\n  </script>\n</body>\n</html>\n",
        title = names.package,
        krate = names.krate
    )
}

const APP_BODY: &str = r#"use eayui::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Msg {
    Increment,
}

impl Message for Msg {}

struct {app} {
    theme: EayTheme,
    count: i32,
}

impl {app} {
    fn new() -> Self {
        Self {
            theme: EayTheme::dark(),
            count: 0,
        }
    }
}

impl EayApp for {app} {
    type Msg = Msg;

    fn title(&self) -> &str {
        "{app}"
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Increment => self.count += 1,
        }
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        ui!(arena, theme =>
            Column(
                w_full,
                h_full,
                items_center,
                justify_center,
                gap: theme.space.md,
                bg: theme.colors.canvas,
                children: [
                    Text(format!("Count: {}", self.count), size: theme.type_scale.title, weight: Bold),
                    Button("Increment", variant: ButtonVariant::Primary, on_click: Msg::Increment),
                ],
            )
        )
    }
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_names_become_crate_and_type_names() {
        let names = Names::parse("my-app").unwrap();
        assert_eq!(names.krate, "my_app");
        assert_eq!(names.app, "MyApp");
        assert!(Names::parse("1bad").is_err());
        assert!(Names::parse("has space").is_err());
    }
}
