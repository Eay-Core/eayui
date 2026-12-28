//! `cargo eayui doctor`: offline environment check for Rust 2024 and WebAssembly tooling.

use std::process::Command;

/// Minimum Rust minor version supporting Edition 2024 (Rust 1.85).
const MIN_RUST_MINOR: u32 = 85;

/// Runs all toolchain checks and returns `Err` only when hard requirements fail.
pub(crate) fn run() -> Result<(), String> {
    let mut hard_failures = 0usize;

    match command_stdout("rustc", &["--version"]) {
        Some(ver) => match parse_rustc_version(&ver) {
            Some((major, minor)) if major > 1 || (major == 1 && minor >= MIN_RUST_MINOR) => {
                println!("[ok]   rustc: {ver} (Edition 2024 supported)");
            }
            Some(_) => {
                println!("[fail] rustc: {ver} (Edition 2024 requires Rust 1.{MIN_RUST_MINOR}+)");
                println!("       fix: rustup update stable");
                hard_failures += 1;
            }
            None => println!("[warn] rustc: {ver} (could not parse version)"),
        },
        None => {
            println!("[fail] rustc: not found on PATH");
            println!("       fix: install Rust from https://rustup.rs");
            hard_failures += 1;
        }
    }

    match command_stdout("cargo", &["--version"]) {
        Some(ver) => println!("[ok]   cargo: {ver}"),
        None => {
            println!("[fail] cargo: not found on PATH");
            hard_failures += 1;
        }
    }

    match command_stdout("rustup", &["target", "list", "--installed"]) {
        Some(list) if list.lines().any(|l| l.trim() == "wasm32-unknown-unknown") => {
            println!("[ok]   wasm target: wasm32-unknown-unknown installed");
        }
        Some(_) => {
            println!(
                "[warn] wasm target: wasm32-unknown-unknown not installed (needed for --wasm)"
            );
            println!("       fix: rustup target add wasm32-unknown-unknown");
        }
        None => {
            println!("[warn] rustup: not found on PATH (skipping wasm target check)");
        }
    }

    match command_stdout("wasm-bindgen", &["--version"]) {
        Some(ver) => println!("[ok]   wasm-bindgen: {ver}"),
        None => {
            println!(
                "[warn] wasm-bindgen: not found (needed for `cargo eayui build --wasm` / `serve`)"
            );
            println!("       fix: cargo install wasm-bindgen-cli");
        }
    }

    match command_stdout("wasm-opt", &["--version"]) {
        Some(ver) => println!("[ok]   wasm-opt: {ver} (optional size optimization enabled)"),
        None => {
            println!("[info] wasm-opt: not installed (optional; shrinks release .wasm files)");
            println!("       tip: brew install binaryen  # or install binaryen for your OS");
        }
    }

    if hard_failures > 0 {
        Err(format!("{hard_failures} required check(s) failed"))
    } else {
        Ok(())
    }
}

fn command_stdout(bin: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(bin).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!text.is_empty()).then_some(text)
}

/// Parses `"rustc 1.88.0 (…)"` into `(1, 88)`.
pub(crate) fn parse_rustc_version(raw: &str) -> Option<(u32, u32)> {
    let version = raw.split_whitespace().nth(1)?;
    let mut nums = version.split('.');
    let major: u32 = nums.next()?.parse().ok()?;
    let minor: u32 = nums.next()?.split('-').next()?.parse().ok()?;
    Some((major, minor))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_stable_and_nightly_rustc_versions() {
        assert_eq!(
            parse_rustc_version("rustc 1.85.0 (4d91de4e4 2025-02-17)"),
            Some((1, 85))
        );
        assert_eq!(
            parse_rustc_version("rustc 1.97.1-nightly (abcdef 2026-12-01)"),
            Some((1, 97))
        );
        assert_eq!(parse_rustc_version("unexpected"), None);
    }
}
