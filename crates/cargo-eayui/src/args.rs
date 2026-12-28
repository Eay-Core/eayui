//! Command-line parsing for `cargo eayui`.

/// Starter template kind for `cargo eayui new`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Template {
    /// Minimal single-file counter starter (default).
    #[default]
    Minimal,
    /// Responsive analytics dashboard with KPI cards, chart switcher, and sidebar.
    Dashboard,
    /// AI chat workspace with message thread, prompt composer, and theme toggle.
    Chat,
}

impl Template {
    /// Parses a `--template` CLI value.
    pub(crate) fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "minimal" => Ok(Self::Minimal),
            "dashboard" => Ok(Self::Dashboard),
            "chat" => Ok(Self::Chat),
            other => Err(format!(
                "unknown template `{other}`; expected `minimal`, `dashboard`, or `chat`"
            )),
        }
    }
}

/// Help text printed by `help` and after a parse error.
pub(crate) const HELP: &str = "\
eayui — project CLI for the eayui UI framework

Usage:
  cargo eayui new <name> [--wasm] [--template <minimal|dashboard|chat>]
  cargo eayui dev [--bin <name>] [--features <list>] [--release] [-- <app args>]
  cargo eayui build --wasm [--debug|--release] [--out-dir <dir>]
  cargo eayui serve [--port <port>] [--open] [--debug|--release] [--out-dir <dir>]
  cargo eayui doctor
  cargo eayui help

Commands:
  new     Create a starter app in ./<name>
  dev     Watch src/ & Cargo.toml, rebuild, and restart the desktop app
  build   Build a WebAssembly bundle into pkg/ (requires --wasm)
  serve   Build WebAssembly, serve over HTTP, and rebuild on save
  doctor  Check Rust 2024, wasm32 target, wasm-bindgen, and wasm-opt
  help    Show this message
";

/// Options for `cargo eayui dev`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct DevArgs {
    /// Specific binary target (`--bin <name>`).
    pub(crate) bin: Option<String>,
    /// Extra Cargo features (`--features <list>`).
    pub(crate) features: Option<String>,
    /// Build in release mode (`--release`).
    pub(crate) release: bool,
    /// Arguments forwarded after `--` to the app process.
    pub(crate) app_args: Vec<String>,
}

/// Options for `cargo eayui build --wasm`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BuildArgs {
    /// Build with `--release` (default `true` for `build --wasm`).
    pub(crate) release: bool,
    /// Output directory for `wasm-bindgen` artifacts (default `pkg`).
    pub(crate) out_dir: String,
}

/// Options for `cargo eayui serve`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ServeArgs {
    /// Local TCP port (default `8080`).
    pub(crate) port: u16,
    /// Open the URL in the default browser (`--open`).
    pub(crate) open: bool,
    /// Build with `--release` (default `false` for fast dev rebuilds).
    pub(crate) release: bool,
    /// Output directory for `wasm-bindgen` artifacts (default `pkg`).
    pub(crate) out_dir: String,
}

/// Parsed `cargo eayui` command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Command {
    /// Print help and exit.
    Help,
    /// Create a starter app.
    New {
        /// Package and directory name.
        name: String,
        /// Write the wasm host files as well.
        wasm: bool,
        /// Starter template variant.
        template: Template,
    },
    /// Watch and restart the desktop app.
    Dev(DevArgs),
    /// Build a WebAssembly bundle.
    Build(BuildArgs),
    /// Build, serve over HTTP, and watch WebAssembly changes.
    Serve(ServeArgs),
    /// Inspect local toolchain readiness.
    Doctor,
}

/// Parses arguments after the binary name.
///
/// Cargo invokes the binary as `cargo-eayui eayui …`, so a leading `eayui` is ignored.
pub(crate) fn parse(args: impl IntoIterator<Item = String>) -> Result<Command, String> {
    let mut args: Vec<String> = args.into_iter().collect();
    if args.first().is_some_and(|a| a == "eayui") {
        args.remove(0);
    }
    match args.first().map(String::as_str) {
        None | Some("help" | "-h" | "--help") => Ok(Command::Help),
        Some("new") => parse_new(&args[1..]),
        Some("dev") => parse_dev(&args[1..]),
        Some("build") => parse_build(&args[1..]),
        Some("serve") => parse_serve(&args[1..]),
        Some("doctor") => parse_doctor(&args[1..]),
        Some(other) => Err(format!("unknown command `{other}`")),
    }
}

fn parse_new(args: &[String]) -> Result<Command, String> {
    let mut name = None;
    let mut wasm = false;
    let mut template = Template::Minimal;
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        match arg.as_str() {
            "--wasm" => wasm = true,
            "-t" | "--template" => {
                let value = next_val(args, &mut i, "--template")?;
                template = Template::parse(value)?;
            }
            "-h" | "--help" => return Ok(Command::Help),
            flag if flag.starts_with("--template=") => {
                let raw = flag.trim_start_matches("--template=");
                template = Template::parse(raw)?;
            }
            flag if flag.starts_with('-') => {
                return Err(format!("unknown option `{flag}`"));
            }
            value if name.is_none() => name = Some(value.to_string()),
            extra => return Err(format!("unexpected argument `{extra}`")),
        }
        i += 1;
    }
    let Some(name) = name else {
        return Err("cargo eayui new needs a project name".into());
    };
    Ok(Command::New {
        name,
        wasm,
        template,
    })
}

fn parse_dev(args: &[String]) -> Result<Command, String> {
    let mut out = DevArgs::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--" => {
                out.app_args = args[i + 1..].to_vec();
                break;
            }
            "--bin" => out.bin = Some(next_val(args, &mut i, "--bin")?.to_string()),
            "--features" => out.features = Some(next_val(args, &mut i, "--features")?.to_string()),
            "--release" => out.release = true,
            "-h" | "--help" => return Ok(Command::Help),
            flag if flag.starts_with("--bin=") => {
                out.bin = Some(flag.trim_start_matches("--bin=").to_string());
            }
            flag if flag.starts_with("--features=") => {
                out.features = Some(flag.trim_start_matches("--features=").to_string());
            }
            other => return Err(format!("unknown option `{other}` for `dev`")),
        }
        i += 1;
    }
    Ok(Command::Dev(out))
}

fn parse_build(args: &[String]) -> Result<Command, String> {
    let mut wasm = false;
    let mut release = true;
    let mut out_dir = "pkg".to_string();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--wasm" => wasm = true,
            "--release" => release = true,
            "--debug" => release = false,
            "--out-dir" => out_dir = next_val(args, &mut i, "--out-dir")?.to_string(),
            "-h" | "--help" => return Ok(Command::Help),
            flag if flag.starts_with("--out-dir=") => {
                out_dir = flag.trim_start_matches("--out-dir=").to_string();
            }
            other => return Err(format!("unknown option `{other}` for `build`")),
        }
        i += 1;
    }
    if !wasm {
        return Err("cargo eayui build currently requires `--wasm`".into());
    }
    Ok(Command::Build(BuildArgs { release, out_dir }))
}

fn parse_serve(args: &[String]) -> Result<Command, String> {
    let mut port: u16 = 8080;
    let mut open = false;
    let mut release = false;
    let mut out_dir = "pkg".to_string();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--port" | "-p" => {
                let raw = next_val(args, &mut i, "--port")?;
                port = parse_port(raw)?;
            }
            "--open" => open = true,
            "--release" => release = true,
            "--debug" => release = false,
            "--out-dir" => out_dir = next_val(args, &mut i, "--out-dir")?.to_string(),
            "-h" | "--help" => return Ok(Command::Help),
            flag if flag.starts_with("--port=") => {
                port = parse_port(flag.trim_start_matches("--port="))?;
            }
            flag if flag.starts_with("--out-dir=") => {
                out_dir = flag.trim_start_matches("--out-dir=").to_string();
            }
            other => return Err(format!("unknown option `{other}` for `serve`")),
        }
        i += 1;
    }
    Ok(Command::Serve(ServeArgs {
        port,
        open,
        release,
        out_dir,
    }))
}

fn parse_doctor(args: &[String]) -> Result<Command, String> {
    match args.first().map(String::as_str) {
        None => Ok(Command::Doctor),
        Some("-h" | "--help") => Ok(Command::Help),
        Some(other) => Err(format!("unknown option `{other}` for `doctor`")),
    }
}

fn next_val<'a>(args: &'a [String], i: &mut usize, flag: &str) -> Result<&'a str, String> {
    *i += 1;
    args.get(*i)
        .map(String::as_str)
        .ok_or_else(|| format!("option `{flag}` requires a value"))
}

fn parse_port(raw: &str) -> Result<u16, String> {
    raw.parse::<u16>()
        .map_err(|_| format!("invalid port `{raw}`; expected 0..65535"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_str(args: &[&str]) -> Result<Command, String> {
        parse(args.iter().map(|s| (*s).to_string()))
    }

    #[test]
    fn cargo_passes_the_eayui_subcommand_name() {
        assert_eq!(
            parse_str(&["eayui", "new", "my-app"]).unwrap(),
            Command::New {
                name: "my-app".into(),
                wasm: false,
                template: Template::Minimal,
            }
        );
    }

    #[test]
    fn new_supports_wasm_and_template_in_any_order() {
        assert_eq!(
            parse_str(&["new", "--wasm", "--template", "dashboard", "demo"]).unwrap(),
            Command::New {
                name: "demo".into(),
                wasm: true,
                template: Template::Dashboard,
            }
        );
        assert_eq!(
            parse_str(&["new", "demo", "--template=chat", "--wasm"]).unwrap(),
            Command::New {
                name: "demo".into(),
                wasm: true,
                template: Template::Chat,
            }
        );
        assert!(parse_str(&["new", "demo", "--template", "nope"]).is_err());
    }

    #[test]
    fn dev_parses_flags_and_forwarded_app_args() {
        assert_eq!(
            parse_str(&[
                "dev",
                "--bin",
                "demo",
                "--features",
                "color-emoji",
                "--release",
                "--",
                "--flag",
                "1"
            ])
            .unwrap(),
            Command::Dev(DevArgs {
                bin: Some("demo".into()),
                features: Some("color-emoji".into()),
                release: true,
                app_args: vec!["--flag".into(), "1".into()],
            })
        );
    }

    #[test]
    fn build_and_serve_parse_wasm_options() {
        assert!(parse_str(&["build"]).is_err());
        assert_eq!(
            parse_str(&["build", "--wasm", "--debug", "--out-dir", "dist"]).unwrap(),
            Command::Build(BuildArgs {
                release: false,
                out_dir: "dist".into(),
            })
        );
        assert_eq!(
            parse_str(&["serve", "--port", "3000", "--open", "--release"]).unwrap(),
            Command::Serve(ServeArgs {
                port: 3000,
                open: true,
                release: true,
                out_dir: "pkg".into(),
            })
        );
        assert_eq!(parse_str(&["doctor"]).unwrap(), Command::Doctor);
    }
}
