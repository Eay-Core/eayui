//! Local developer checks for the eayui workspace.
//!
//! ```text
//! cargo xtask check          # fmt + clippy + tests + 600 LOC + token lint
//! cargo xtask check --full   # also rustdoc + wasm32 check
//! cargo xtask bench          # run engine & virtual_list benchmarks
//! cargo xtask bench --check  # run benchmarks and check against baseline
//! cargo xtask docs           # regenerate counts, version and catalog in docs
//! cargo xtask docs --check   # fail (no writes) when generated docs are stale
//! cargo xtask dev <package>  # run an app, rebuild and restart it on changes, keep its state
//! cargo xtask wasm-size     # build the minimal web example and enforce its size limit
//! cargo xtask pixel-refs     # regenerate GPU pixel regression reference PNGs
//! cargo xtask lint-tokens    # theme-token hardcode scan (core UI dirs)
//! cargo xtask pre-commit     # fast gate: fmt + 600 LOC + tokens
//! cargo xtask install-hooks  # git config core.hooksPath .githooks
//! ```

mod bench;
mod dev;
mod docs;
mod wasm_size;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const MAX_RS_LINES: usize = 600;

/// Design-system surfaces that must stay theme-token first.
const TOKEN_ROOTS: &[&str] = &[
    "crates/eayui-components/src/display",
    "crates/eayui-components/src/form_controls",
    "crates/eayui-components/src/navigation",
    "crates/eayui-components/src/overlays",
    "crates/eayui-components/src/button",
    "crates/eayui-components/src/text_input.rs",
    "crates/eayui-components/src/button_group.rs",
];

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let cmd = args.next().unwrap_or_else(|| "check".into());
    let rest: Vec<String> = args.collect();
    let full = rest.iter().any(|a| a == "--full");

    match cmd.as_str() {
        "check" => dispatch("check", || run_check(full)),
        "bench" => dispatch("bench", || bench::run_bench(&workspace_root()?, &rest)),
        "docs" => dispatch("docs", || {
            let check = rest.iter().any(|a| a == "--check");
            docs::run_docs(&workspace_root()?, check)
        }),
        "pixel-refs" => dispatch("pixel-refs", || {
            let root = workspace_root()?;
            step(
                "pixel-refs",
                Command::new("cargo")
                    .current_dir(&root)
                    .env("EAYUI_UPDATE_PIXEL_REFS", "1")
                    .args([
                        "test",
                        "-p",
                        "eayui-components",
                        "--test",
                        "pixel_regression",
                        "--locked",
                    ]),
            )
        }),
        "lint-tokens" => dispatch("lint-tokens", || {
            lint_tokens(&workspace_root()?)?;
            Ok(())
        }),
        "dev" => dispatch("dev", || dev::run_dev(&workspace_root()?, &rest)),
        "wasm-size" => dispatch("wasm-size", || wasm_size::run_wasm_size(&workspace_root()?)),
        "pre-commit" => dispatch("pre-commit", run_pre_commit),
        "install-hooks" => dispatch("install-hooks", install_hooks),
        other => {
            eprintln!("unknown xtask command: {other}");
            eprintln!(
                "usage: cargo xtask <check [--full]|bench [--check|--write-baseline]|docs [--check]|dev <package>|wasm-size|lint-tokens|pre-commit|install-hooks>"
            );
            ExitCode::FAILURE
        }
    }
}

fn dispatch(name: &str, f: impl FnOnce() -> Result<(), String>) -> ExitCode {
    match f() {
        Ok(()) => {
            println!("xtask {name} passed");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("xtask {name} failed: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run_check(full: bool) -> Result<(), String> {
    let root = workspace_root()?;

    step(
        "fmt",
        Command::new("cargo")
            .current_dir(&root)
            .args(["fmt", "--all", "--", "--check"]),
    )?;
    step(
        "clippy",
        Command::new("cargo").current_dir(&root).args([
            "clippy",
            "--all-targets",
            "--all-features",
            "--locked",
            "--",
            "-D",
            "warnings",
        ]),
    )?;
    step(
        "test",
        Command::new("cargo").current_dir(&root).args([
            "test",
            "--workspace",
            "--all-features",
            "--locked",
        ]),
    )?;
    check_rust_file_lengths(&root.join("crates"))?;
    lint_tokens(&root)?;
    docs::run_docs(&root, true)?;

    if full {
        step(
            "doc",
            Command::new("cargo")
                .current_dir(&root)
                .env("RUSTDOCFLAGS", "-D warnings")
                .args([
                    "doc",
                    "--workspace",
                    "--all-features",
                    "--no-deps",
                    "--locked",
                ]),
        )?;
        step(
            "wasm32",
            Command::new("cargo").current_dir(&root).args([
                "check",
                "-p",
                "eayui-docs",
                "--target",
                "wasm32-unknown-unknown",
                "--locked",
            ]),
        )?;
    }

    Ok(())
}

fn run_pre_commit() -> Result<(), String> {
    let root = workspace_root()?;
    // Apply fmt so the hook is useful, not just punitive.
    step(
        "fmt",
        Command::new("cargo")
            .current_dir(&root)
            .args(["fmt", "--all"]),
    )?;
    check_rust_file_lengths(&root.join("crates"))?;
    lint_tokens(&root)?;
    Ok(())
}

fn install_hooks() -> Result<(), String> {
    let root = workspace_root()?;
    let hooks = root.join(".githooks");
    if !hooks.join("pre-commit").is_file() {
        return Err(".githooks/pre-commit missing — pull latest main".into());
    }
    let status = Command::new("git")
        .current_dir(&root)
        .args(["config", "core.hooksPath", ".githooks"])
        .status()
        .map_err(|e| format!("git config failed: {e}"))?;
    if !status.success() {
        return Err(format!("git config exited with {status}"));
    }
    println!("core.hooksPath = .githooks");
    Ok(())
}

fn step(name: &str, cmd: &mut Command) -> Result<(), String> {
    println!("==> {name}");
    let status = cmd
        .status()
        .map_err(|e| format!("failed to spawn {name}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{name} exited with {status}"))
    }
}

fn workspace_root() -> Result<PathBuf, String> {
    let mut dir = env::current_dir().map_err(|e| e.to_string())?;
    loop {
        if dir.join("Cargo.toml").is_file() && dir.join("crates").is_dir() {
            return Ok(dir);
        }
        dir = dir
            .parent()
            .ok_or_else(|| "could not find workspace root".to_string())?
            .to_path_buf();
    }
}

fn check_rust_file_lengths(crates_dir: &Path) -> Result<(), String> {
    println!("==> 600 LOC guardrail");
    let mut offenders = Vec::new();
    collect_rs(crates_dir, &mut offenders)?;
    let mut bad: Vec<(PathBuf, usize)> = offenders
        .into_iter()
        .filter(|(_, n)| *n > MAX_RS_LINES)
        .collect();
    bad.sort_by_key(|b| std::cmp::Reverse(b.1));
    if bad.is_empty() {
        return Ok(());
    }
    eprintln!("Rust file length guardrail failed (max {MAX_RS_LINES} LOC per .rs file):");
    for (path, lines) in &bad {
        eprintln!("  - {}: {lines} lines", path.display());
    }
    Err("file length guardrail failed".into())
}

fn lint_tokens(root: &Path) -> Result<(), String> {
    println!("==> token lint (core UI)");
    let mut hits = Vec::new();
    for rel in TOKEN_ROOTS {
        let path = root.join(rel);
        if path.is_file() {
            scan_token_file(root, &path, &mut hits)?;
        } else if path.is_dir() {
            let mut files = Vec::new();
            collect_rs(&path, &mut files)?;
            for (file, _) in files {
                scan_token_file(root, &file, &mut hits)?;
            }
        }
    }
    if hits.is_empty() {
        return Ok(());
    }
    eprintln!("Hardcoded colours in core UI (use theme tokens; tests are exempt):");
    for (file, line_no, line) in &hits {
        eprintln!("  - {file}:{line_no}: {line}");
    }
    Err("token lint failed".into())
}

fn scan_token_file(
    root: &Path,
    path: &Path,
    hits: &mut Vec<(String, usize, String)>,
) -> Result<(), String> {
    if path
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n == "tests.rs" || n.ends_with("_tests.rs"))
    {
        return Ok(());
    }
    let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let rel = path
        .strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string();
    for (idx, line) in content.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("//") {
            continue;
        }
        if trimmed.contains("Rgba::hex(") || trimmed.contains("rgba8(") {
            hits.push((rel.clone(), idx + 1, trimmed.to_string()));
        }
    }
    Ok(())
}

fn collect_rs(dir: &Path, out: &mut Vec<(PathBuf, usize)>) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| format!("read_dir {}: {e}", dir.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if path.is_dir() {
            collect_rs(&path, out)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            let content = fs::read_to_string(&path).map_err(|e| e.to_string())?;
            let lines = if content.is_empty() {
                0
            } else {
                content.lines().count()
            };
            out.push((path, lines));
        }
    }
    Ok(())
}
