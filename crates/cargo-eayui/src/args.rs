//! Command-line parsing for `cargo eayui`.

/// Help text printed by `help` and after a parse error.
pub(crate) const HELP: &str = "\
eayui — project CLI for the eayui UI framework

Usage:
  cargo eayui new <name> [--wasm]
  cargo eayui help

Commands:
  new     Create a starter app in ./<name>
  help    Show this message

Options:
  --wasm  Also write index.html and the wasm host files
";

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
    },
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
        Some(other) => Err(format!("unknown command `{other}`")),
    }
}

fn parse_new(args: &[String]) -> Result<Command, String> {
    let mut name = None;
    let mut wasm = false;
    for arg in args {
        match arg.as_str() {
            "--wasm" => wasm = true,
            "-h" | "--help" => return Ok(Command::Help),
            flag if flag.starts_with('-') => {
                return Err(format!("unknown option `{flag}`"));
            }
            value if name.is_none() => name = Some(value.to_string()),
            extra => return Err(format!("unexpected argument `{extra}`")),
        }
    }
    let Some(name) = name else {
        return Err("cargo eayui new needs a project name".into());
    };
    Ok(Command::New { name, wasm })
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
                wasm: false
            }
        );
    }

    #[test]
    fn wasm_flag_can_come_before_or_after_the_name() {
        assert_eq!(
            parse_str(&["new", "--wasm", "demo"]).unwrap(),
            Command::New {
                name: "demo".into(),
                wasm: true
            }
        );
        assert_eq!(
            parse_str(&["new", "demo", "--wasm"]).unwrap(),
            Command::New {
                name: "demo".into(),
                wasm: true
            }
        );
    }
}
