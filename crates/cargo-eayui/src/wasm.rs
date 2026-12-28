//! `cargo eayui build --wasm` and `cargo eayui serve`: one-command WebAssembly bundling,
//! optional `wasm-opt`, embedded HTTP static server, and file-watch auto-rebuild.

use crate::args::{BuildArgs, ServeArgs};
use crate::project::{ProjectInfo, snapshot};
use std::env;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

const POLL: Duration = Duration::from_millis(250);
const WATCHED: [&str; 3] = ["src", "Cargo.toml", "index.html"];

/// Runs `cargo eayui build --wasm`.
pub(crate) fn run_build(args: &BuildArgs) -> Result<(), String> {
    let cwd = env::current_dir().map_err(|e| format!("current_dir: {e}"))?;
    let project = ProjectInfo::discover(&cwd)?;
    build_wasm(&project, args.release, &args.out_dir)?;
    Ok(())
}

/// Runs `cargo eayui serve`: initial wasm build, local HTTP server, and watch-rebuild loop.
pub(crate) fn run_serve(args: &ServeArgs) -> Result<(), String> {
    let cwd = env::current_dir().map_err(|e| format!("current_dir: {e}"))?;
    let project = ProjectInfo::discover(&cwd)?;
    build_wasm(&project, args.release, &args.out_dir)?;

    let addr = format!("127.0.0.1:{}", args.port);
    let listener = TcpListener::bind(&addr).map_err(|e| format!("bind {addr}: {e}"))?;
    let actual_port = listener
        .local_addr()
        .map_or(args.port, |local| local.port());
    let url = format!("http://127.0.0.1:{actual_port}/");
    println!("serving {url} (watching src/, Cargo.toml, index.html; Ctrl-C to stop)");

    if args.open {
        open_browser(&url);
    }

    let serve_root = project.root.clone();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let root = serve_root.clone();
            thread::spawn(move || handle_http(stream, &root));
        }
    });

    let mut seen = snapshot(&project.root, &WATCHED);
    loop {
        thread::sleep(POLL);
        let now = snapshot(&project.root, &WATCHED);
        if now == seen {
            continue;
        }
        seen = now;
        println!("change detected; rebuilding wasm...");
        if let Err(err) = build_wasm(&project, args.release, &args.out_dir) {
            eprintln!("rebuild failed: {err}");
        } else {
            println!("ready at {url} — refresh the browser tab");
        }
    }
}

/// Builds the project for `wasm32-unknown-unknown`, runs `wasm-bindgen`, and optionally `wasm-opt`.
pub(crate) fn build_wasm(
    project: &ProjectInfo,
    release: bool,
    out_dir: &str,
) -> Result<PathBuf, String> {
    if !project.has_lib {
        return Err(
            "this crate has no `[lib]` target (`src/lib.rs`); create one or scaffold with `cargo eayui new <name> --wasm`".into(),
        );
    }
    ensure_wasm_tools()?;

    let mut cargo = Command::new("cargo");
    cargo
        .current_dir(&project.root)
        .args(["build", "--lib", "--target", "wasm32-unknown-unknown"]);
    if release {
        cargo.arg("--release");
    }
    let status = cargo
        .status()
        .map_err(|e| format!("failed to run cargo: {e}"))?;
    if !status.success() {
        return Err("cargo wasm build failed".into());
    }

    let profile = if release { "release" } else { "debug" };
    let wasm_in = project
        .target_dir()
        .join("wasm32-unknown-unknown")
        .join(profile)
        .join(format!("{}.wasm", project.lib_name));
    if !wasm_in.is_file() {
        return Err(format!("expected wasm artifact at {}", wasm_in.display()));
    }

    let out_path = project.root.join(out_dir);
    fs::create_dir_all(&out_path).map_err(|e| format!("create {}: {e}", out_path.display()))?;

    let status = Command::new("wasm-bindgen")
        .current_dir(&project.root)
        .args([
            "--target",
            "web",
            "--out-dir",
            out_dir,
            "--out-name",
            &project.lib_name,
        ])
        .arg(&wasm_in)
        .status()
        .map_err(|e| format!("failed to run wasm-bindgen: {e}"))?;
    if !status.success() {
        return Err("wasm-bindgen failed".into());
    }

    let bg_wasm = out_path.join(format!("{}_bg.wasm", project.lib_name));
    if release && has_tool("wasm-opt") && bg_wasm.is_file() {
        let opt = Command::new("wasm-opt")
            .args(["-Os", "-o"])
            .arg(&bg_wasm)
            .arg(&bg_wasm)
            .status();
        if opt.is_ok_and(|s| s.success()) {
            println!("optimized {} with wasm-opt -Os", bg_wasm.display());
        }
    }

    if let Ok(meta) = fs::metadata(&bg_wasm) {
        println!("built {} ({})", bg_wasm.display(), format_bytes(meta.len()));
    }
    Ok(bg_wasm)
}

fn ensure_wasm_tools() -> Result<(), String> {
    if let Ok(output) = Command::new("rustup")
        .args(["target", "list", "--installed"])
        .output()
        && output.status.success()
    {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if !stdout.lines().any(|l| l.trim() == "wasm32-unknown-unknown") {
            return Err(
                "missing Rust target `wasm32-unknown-unknown`; install it with:\n  rustup target add wasm32-unknown-unknown".into(),
            );
        }
    }
    if !has_tool("wasm-bindgen") {
        return Err(
            "missing `wasm-bindgen` CLI; install it with:\n  cargo install wasm-bindgen-cli".into(),
        );
    }
    Ok(())
}

fn has_tool(name: &str) -> bool {
    Command::new(name)
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

fn open_browser(url: &str) {
    #[cfg(target_os = "macos")]
    let _ = Command::new("open").arg(url).spawn();
    #[cfg(target_os = "linux")]
    let _ = Command::new("xdg-open").arg(url).spawn();
    #[cfg(target_os = "windows")]
    let _ = Command::new("cmd").args(["/C", "start", "", url]).spawn();
}

fn handle_http(mut stream: TcpStream, root: &Path) {
    let mut reader = BufReader::new(&stream);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).is_err() {
        return;
    }
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let raw_target = parts.next().unwrap_or("/");
    if method != "GET" && method != "HEAD" {
        let _ = write_response(
            &mut stream,
            "405 Method Not Allowed",
            "text/plain",
            b"Method Not Allowed",
            false,
        );
        return;
    }

    let Some(file_path) = resolve_static_path(root, raw_target) else {
        let _ = write_response(
            &mut stream,
            "404 Not Found",
            "text/plain",
            b"Not Found",
            false,
        );
        return;
    };
    let Ok(bytes) = fs::read(&file_path) else {
        let _ = write_response(
            &mut stream,
            "404 Not Found",
            "text/plain",
            b"Not Found",
            false,
        );
        return;
    };
    let mime = content_type(&file_path);
    let _ = write_response(&mut stream, "200 OK", mime, &bytes, method == "HEAD");
}

fn write_response(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &[u8],
    head_only: bool,
) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    if !head_only {
        stream.write_all(body)?;
    }
    stream.flush()
}

/// Resolves an HTTP request path under `root`, rejecting directory traversal.
pub(crate) fn resolve_static_path(root: &Path, raw_target: &str) -> Option<PathBuf> {
    let clean = raw_target.split('?').next().unwrap_or("/");
    let rel = clean.trim_start_matches('/');
    let rel = if rel.is_empty() { "index.html" } else { rel };
    let mut joined = root.to_path_buf();
    for comp in Path::new(rel).components() {
        match comp {
            Component::Normal(part) => joined.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    if joined.is_dir() {
        joined.push("index.html");
    }
    joined.is_file().then_some(joined)
}

/// Returns the HTTP `Content-Type` for a static file path.
pub(crate) fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("html" | "htm") => "text/html; charset=utf-8",
        Some("js" | "mjs") => "text/javascript; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("ico") => "image/x-icon",
        _ => "application/octet-stream",
    }
}

/// Formats a byte count into a readable KiB / MiB string.
pub(crate) fn format_bytes(bytes: u64) -> String {
    const MIB: f64 = 1024.0 * 1024.0;
    const KIB: f64 = 1024.0;
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / MIB)
    } else if bytes >= 1024 {
        format!("{:.1} KB", bytes as f64 / KIB)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_path_blocks_parent_traversal_and_strips_query() {
        let dir = env::temp_dir().join(format!("eayui-http-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("pkg")).unwrap();
        fs::write(dir.join("index.html"), "<html></html>").unwrap();
        fs::write(dir.join("pkg/app_bg.wasm"), [0u8, 1, 2]).unwrap();

        assert_eq!(resolve_static_path(&dir, "/"), Some(dir.join("index.html")));
        assert_eq!(
            resolve_static_path(&dir, "/pkg/app_bg.wasm?v=52"),
            Some(dir.join("pkg/app_bg.wasm"))
        );
        assert_eq!(resolve_static_path(&dir, "/../etc/passwd"), None);
        assert_eq!(content_type(Path::new("app_bg.wasm")), "application/wasm");
        assert_eq!(format_bytes(8 * 1024 * 1024), "8.0 MB");

        let _ = fs::remove_dir_all(&dir);
    }
}
