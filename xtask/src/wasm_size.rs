//! Web build size gate for the minimal example (`cargo xtask wasm-size`).
//!
//! Builds `eayui-minimal` for `wasm32-unknown-unknown` in release and fails when
//! the `.wasm` grows past [`MINIMAL_WASM_LIMIT_BYTES`]. The minimal example opts
//! out of the colour emoji and Arabic fonts (see its `Cargo.toml`), so the limit
//! catches a font or large dependency slipping into the default web build.

use super::step;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Release `.wasm` ceiling for `eayui-minimal`, in bytes (about 10.0 MB today).
pub(crate) const MINIMAL_WASM_LIMIT_BYTES: u64 = 10_500_000;

/// Builds the minimal example for the web and checks its `.wasm` size.
pub(crate) fn run_wasm_size(root: &Path) -> Result<(), String> {
    step(
        "wasm build (eayui-minimal, release)",
        Command::new("cargo").current_dir(root).args([
            "build",
            "-p",
            "eayui-minimal",
            "--target",
            "wasm32-unknown-unknown",
            "--release",
            "--locked",
        ]),
    )?;
    let target_dir = env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("target"));
    let wasm = target_dir.join("wasm32-unknown-unknown/release/eayui-minimal.wasm");
    let size = fs::metadata(&wasm)
        .map_err(|e| format!("{}: {e}", wasm.display()))?
        .len();
    println!("eayui-minimal.wasm: {size} bytes (limit {MINIMAL_WASM_LIMIT_BYTES} bytes)");
    if size > MINIMAL_WASM_LIMIT_BYTES {
        return Err(format!(
            "minimal web build is {size} bytes, over the {MINIMAL_WASM_LIMIT_BYTES}-byte limit; \
             look for a font or large dependency added to the default features"
        ));
    }
    Ok(())
}
