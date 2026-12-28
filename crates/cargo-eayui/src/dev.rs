//! `cargo eayui dev`: watch `src/` and `Cargo.toml`, rebuild, and restart the desktop app
//! while preserving state via `dev-state` (`EAYUI_STATE_FILE`).

use crate::args::DevArgs;
use crate::project::{ProjectInfo, snapshot};
use std::env;
use std::fs;
use std::path::Path;
use std::process::{Child, Command};
use std::thread::sleep;
use std::time::Duration;

const POLL: Duration = Duration::from_millis(200);
const WATCHED: [&str; 2] = ["src", "Cargo.toml"];

/// Stops the running child process cleanly on drop.
struct RunningApp(Child);

impl Drop for RunningApp {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Runs the watch-rebuild-restart dev loop in the current Cargo project.
pub(crate) fn run(args: &DevArgs) -> Result<(), String> {
    let cwd = env::current_dir().map_err(|e| format!("current_dir: {e}"))?;
    let project = ProjectInfo::discover(&cwd)?;
    run_in(&project, args)
}

fn run_in(project: &ProjectInfo, args: &DevArgs) -> Result<(), String> {
    let bin = args.bin.as_deref().unwrap_or(&project.bin_name);
    let profile = if args.release { "release" } else { "debug" };
    let target = project.target_dir();
    let exe = format!("{bin}{}", env::consts::EXE_SUFFIX);
    let built = target.join(profile).join(&exe);
    let dev_dir = target.join("dev");
    fs::create_dir_all(&dev_dir).map_err(|e| format!("create {}: {e}", dev_dir.display()))?;
    let state_file = dev_dir.join(format!("{bin}.state"));
    // Each new `cargo eayui dev` session starts fresh; restarts within it keep state.
    let _ = fs::remove_file(&state_file);

    let features = combined_features(args.features.as_deref(), project.dev_state_feature);

    let spawn_app = || -> Result<RunningApp, String> {
        // Run from a copy so Windows can overwrite target/<profile>/<bin>.exe on rebuild.
        let copy = dev_dir.join(&exe);
        fs::copy(&built, &copy).map_err(|e| format!("copy {}: {e}", built.display()))?;
        Command::new(&copy)
            .current_dir(&project.root)
            .args(&args.app_args)
            .env("EAYUI_STATE_FILE", &state_file)
            .spawn()
            .map(RunningApp)
            .map_err(|e| format!("spawn {}: {e}", copy.display()))
    };

    let mut seen = snapshot(&project.root, &WATCHED);
    if !build(&project.root, args, features.as_deref()) {
        return Err("initial build failed".into());
    }
    let mut app = spawn_app()?;
    println!(
        "watching {} for changes; close the app window to stop",
        WATCHED.join(" and ")
    );

    loop {
        sleep(POLL);
        if let Ok(Some(status)) = app.0.try_wait() {
            println!("app exited with {status}");
            return Ok(());
        }
        let now = snapshot(&project.root, &WATCHED);
        if now == seen {
            continue;
        }
        // Record before building so edits saved mid-build trigger another rebuild.
        seen = now;
        println!("change detected; rebuilding...");
        if build(&project.root, args, features.as_deref()) {
            drop(app);
            app = spawn_app()?;
        } else {
            println!("build failed; keeping the previous app running");
        }
    }
}

fn build(root: &Path, args: &DevArgs, features: Option<&str>) -> bool {
    let mut cmd = Command::new("cargo");
    cmd.current_dir(root).arg("build");
    if let Some(bin) = &args.bin {
        cmd.args(["--bin", bin]);
    }
    if args.release {
        cmd.arg("--release");
    }
    if let Some(feat) = features {
        cmd.args(["--features", feat]);
    }
    cmd.status().is_ok_and(|s| s.success())
}

/// Merges user-specified `--features` with auto-detected `dev-state` without duplicating it.
pub(crate) fn combined_features(user: Option<&str>, dev_state: Option<&str>) -> Option<String> {
    match (user.map(str::trim).filter(|s| !s.is_empty()), dev_state) {
        (Some(u), Some(d)) if u.split(',').any(|f| f.trim() == d) => Some(u.to_string()),
        (Some(u), Some(d)) => Some(format!("{u},{d}")),
        (Some(u), None) => Some(u.to_string()),
        (None, Some(d)) => Some(d.to_string()),
        (None, None) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_features_without_duplicating_dev_state() {
        assert_eq!(
            combined_features(None, Some("eayui/dev-state")).as_deref(),
            Some("eayui/dev-state")
        );
        assert_eq!(
            combined_features(Some("color-emoji"), Some("eayui/dev-state")).as_deref(),
            Some("color-emoji,eayui/dev-state")
        );
        assert_eq!(
            combined_features(Some("eayui/dev-state"), Some("eayui/dev-state")).as_deref(),
            Some("eayui/dev-state")
        );
        assert_eq!(combined_features(None, None), None);
    }
}
