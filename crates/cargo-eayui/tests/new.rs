//! Integration tests for `cargo-eayui` CLI subcommands.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("eayui-cli-{label}-{nanos}"));
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn cargo_eayui() -> Command {
    Command::new(env!("CARGO_BIN_EXE_cargo-eayui"))
}

#[test]
fn new_writes_a_desktop_starter_pinned_to_this_version() {
    let dir = temp_dir("desktop");
    let status = cargo_eayui()
        .current_dir(&dir)
        .args(["new", "my-app"])
        .status()
        .expect("run cargo-eayui");
    assert!(status.success());

    let root = dir.join("my-app");
    let cargo = fs::read_to_string(root.join("Cargo.toml")).expect("Cargo.toml");
    assert!(cargo.contains(&format!("eayui = \"{}\"", env!("CARGO_PKG_VERSION"))));
    assert!(cargo.contains(&format!("eayui-core = \"{}\"", env!("CARGO_PKG_VERSION"))));
    let main = fs::read_to_string(root.join("src/main.rs")).expect("main.rs");
    assert!(main.contains("use eayui::prelude::*;"));
    assert!(main.contains("ui!(arena, theme =>"));
    assert!(!root.join("index.html").exists());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn wasm_writes_the_host_page_and_lib() {
    let dir = temp_dir("wasm");
    let status = cargo_eayui()
        .current_dir(&dir)
        .args(["eayui", "new", "web-app", "--wasm"])
        .status()
        .expect("run cargo-eayui");
    assert!(status.success());

    let root = dir.join("web-app");
    let cargo = fs::read_to_string(root.join("Cargo.toml")).expect("Cargo.toml");
    assert!(cargo.contains("crate-type = [\"cdylib\", \"rlib\"]"));
    assert!(cargo.contains("default-features = false"));
    assert!(cargo.contains("wasm-bindgen"));
    let html = fs::read_to_string(root.join("index.html")).expect("index.html");
    assert!(html.contains("eayui-canvas"));
    assert!(html.contains("./pkg/web_app.js"));
    assert!(root.join("src/lib.rs").exists());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn new_supports_dashboard_and_chat_templates() {
    let dir = temp_dir("templates");
    for (name, template, marker) in [
        ("dash-app", "dashboard", "ChartKind::Bar"),
        ("chat-app", "chat", "InputPrompt::new"),
    ] {
        let status = cargo_eayui()
            .current_dir(&dir)
            .args(["new", name, "--template", template, "--wasm"])
            .status()
            .expect("run cargo-eayui");
        assert!(status.success(), "template {template} failed");
        let lib = fs::read_to_string(dir.join(name).join("src/lib.rs")).expect("lib.rs");
        assert!(lib.contains(marker), "missing {marker} in {template}");
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn new_refuses_an_existing_directory() {
    let dir = temp_dir("exists");
    fs::create_dir(dir.join("taken")).unwrap();
    let output = cargo_eayui()
        .current_dir(&dir)
        .args(["new", "taken"])
        .output()
        .expect("run cargo-eayui");
    assert!(!output.status.success());
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(err.contains("already exists"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn doctor_runs_offline_and_reports_rustc_and_cargo() {
    let output = cargo_eayui()
        .args(["eayui", "doctor"])
        .output()
        .expect("run doctor");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("rustc:"));
    assert!(stdout.contains("cargo:"));
    assert!(stdout.contains("wasm-bindgen:"));
}

#[test]
fn build_wasm_rejects_desktop_only_project_cleanly() {
    let dir = temp_dir("build-no-lib");
    let status = cargo_eayui()
        .current_dir(&dir)
        .args(["new", "desktop-only"])
        .status()
        .expect("run new");
    assert!(status.success());
    let output = cargo_eayui()
        .current_dir(dir.join("desktop-only"))
        .args(["build", "--wasm"])
        .output()
        .expect("run build --wasm");
    assert!(!output.status.success());
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(err.contains("[lib]"));
    let _ = fs::remove_dir_all(&dir);
}
