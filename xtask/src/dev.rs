//! `cargo xtask dev <package> [-- app args]`: rebuilds and restarts an app when a source file
//! changes, and keeps its state (#262).
//!
//! The app keeps running while the next version builds, and when that build fails.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::thread::sleep;
use std::time::{Duration, SystemTime};

const POLL: Duration = Duration::from_millis(200);
/// Folders whose files are part of a build.
const WATCHED: [&str; 2] = ["crates", "examples"];

/// Stops the app when the command ends, however it ends.
struct App(Child);

impl Drop for App {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub(crate) fn run_dev(root: &Path, args: &[String]) -> Result<(), String> {
    let (package, app_args) = match args {
        [package, rest @ ..] if !package.starts_with('-') => (
            package,
            rest.strip_prefix(&["--".to_string()]).unwrap_or(rest),
        ),
        _ => return Err("usage: cargo xtask dev <package> [-- app args]".into()),
    };
    let target = env::var_os("CARGO_TARGET_DIR").map_or_else(|| root.join("target"), PathBuf::from);
    let exe = format!("{package}{}", env::consts::EXE_SUFFIX);
    let built = target.join("debug").join(&exe);
    let dir = target.join("dev");
    fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let state = dir.join(format!("{package}.state"));
    // Every session starts fresh; only restarts within it keep the state.
    let _ = fs::remove_file(&state);

    let start = || -> Result<App, String> {
        // Run a copy: Windows cannot replace a program that is running.
        let copy = dir.join(&exe);
        fs::copy(&built, &copy).map_err(|e| format!("{}: {e}", built.display()))?;
        Command::new(&copy)
            .args(app_args)
            .env("EAYUI_STATE_FILE", &state)
            .spawn()
            .map(App)
            .map_err(|e| format!("{}: {e}", copy.display()))
    };

    let mut seen = newest(root);
    if !build(root, package) {
        return Err("the first build failed".into());
    }
    let mut app = start()?;
    println!(
        "watching {} for changes; close the app to stop",
        WATCHED.join(" and ")
    );
    loop {
        sleep(POLL);
        if let Ok(Some(status)) = app.0.try_wait() {
            println!("the app exited with {status}");
            return Ok(());
        }
        let now = newest(root);
        if now == seen {
            continue;
        }
        // Read before building, so a save during the build starts another one.
        seen = now;
        if build(root, package) {
            drop(app);
            app = start()?;
        } else {
            println!("build failed; the running app stays as it is");
        }
    }
}

fn build(root: &Path, package: &str) -> bool {
    Command::new("cargo")
        .current_dir(root)
        .args(["build", "-p", package, "--features", "eayui-core/dev-state"])
        .status()
        .is_ok_and(|status| status.success())
}

/// Number of files and the latest change among them, so a deleted file counts as a change too.
fn newest(root: &Path) -> (usize, Option<SystemTime>) {
    let mut found = (0, None);
    let mut dirs: Vec<PathBuf> = WATCHED.iter().map(|d| root.join(d)).collect();
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
            // Hidden files are editor and system leftovers.
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_dir() {
                dirs.push(entry.path());
            } else {
                found.0 += 1;
                found.1 = found.1.max(meta.modified().ok());
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changed_added_and_deleted_files_are_noticed_and_hidden_ones_are_not() {
        let root = env::temp_dir().join(format!("eayui-xtask-dev-{}", std::process::id()));
        let src = root.join("examples/app/src");
        fs::create_dir_all(&src).unwrap();
        assert_eq!(newest(&root), (0, None));
        fs::write(src.join("main.rs"), "").unwrap();
        let one = newest(&root);
        fs::write(src.join(".main.rs.swp"), "").unwrap();
        assert_eq!(newest(&root), one);
        let later = SystemTime::now() + Duration::from_secs(5);
        let file = fs::File::options()
            .write(true)
            .open(src.join("main.rs"))
            .unwrap();
        file.set_modified(later).unwrap();
        assert!(newest(&root) > one);
        fs::remove_file(src.join("main.rs")).unwrap();
        assert_eq!(newest(&root), (0, None));
        fs::remove_dir_all(root).unwrap();
    }
}
