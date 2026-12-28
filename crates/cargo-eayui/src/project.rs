//! Minimal Cargo project inspection and polling file watcher (zero dependencies).

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Basic metadata extracted from a project's `Cargo.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProjectInfo {
    /// Directory containing `Cargo.toml`.
    pub(crate) root: PathBuf,
    /// `[package] name`.
    pub(crate) package: String,
    /// Rust library crate name (`my-app` -> `my_app`, or explicit `[lib] name`).
    pub(crate) lib_name: String,
    /// Default binary name (`[[bin]] name`, or `[package] name`).
    pub(crate) bin_name: String,
    /// Whether the project has a `[lib]` section or `src/lib.rs`.
    pub(crate) has_lib: bool,
    /// Auto-detected `dev-state` feature string (`eayui/dev-state` or `eayui-core/dev-state`).
    pub(crate) dev_state_feature: Option<&'static str>,
}

impl ProjectInfo {
    /// Loads `Cargo.toml` from `dir` (walking up parent directories if needed).
    pub(crate) fn discover(start: &Path) -> Result<Self, String> {
        let mut cur = start.to_path_buf();
        loop {
            let manifest = cur.join("Cargo.toml");
            if manifest.is_file() {
                return Self::from_manifest(&cur, &manifest);
            }
            if !cur.pop() {
                return Err(format!(
                    "could not find `Cargo.toml` in `{}` or any parent directory",
                    start.display()
                ));
            }
        }
    }

    /// Parses `Cargo.toml` at `manifest`.
    pub(crate) fn from_manifest(root: &Path, manifest: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(manifest)
            .map_err(|e| format!("read {}: {e}", manifest.display()))?;
        let mut section = "";
        let mut package = None;
        let mut lib_name = None;
        let mut bin_name = None;
        let mut has_lib_section = false;
        let mut has_eayui = false;
        let mut has_eayui_core = false;

        for raw_line in text.lines() {
            let line = strip_comment(raw_line).trim();
            if line.is_empty() {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                section = line;
                if section == "[lib]" {
                    has_lib_section = true;
                }
                continue;
            }
            let Some((key, val)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim();
            let val = val.trim();
            match section {
                "[package]" if key == "name" && package.is_none() => {
                    package = parse_quoted(val);
                }
                "[lib]" if key == "name" && lib_name.is_none() => {
                    lib_name = parse_quoted(val);
                }
                "[[bin]]" if key == "name" && bin_name.is_none() => {
                    bin_name = parse_quoted(val);
                }
                "[dependencies]" => {
                    if key == "eayui" {
                        has_eayui = true;
                    } else if key == "eayui-core" {
                        has_eayui_core = true;
                    }
                }
                _ => {}
            }
        }

        let Some(package) = package else {
            return Err(format!(
                "{} has no `[package] name` (run inside an app crate, not a virtual workspace root)",
                manifest.display()
            ));
        };
        let lib_name = lib_name.unwrap_or_else(|| package.replace('-', "_"));
        let bin_name = bin_name.unwrap_or_else(|| package.clone());
        let has_lib = has_lib_section || root.join("src/lib.rs").is_file();
        let dev_state_feature = if has_eayui {
            Some("eayui/dev-state")
        } else if has_eayui_core {
            Some("eayui-core/dev-state")
        } else {
            None
        };

        Ok(Self {
            root: root.to_path_buf(),
            package,
            lib_name,
            bin_name,
            has_lib,
            dev_state_feature,
        })
    }

    /// Returns Cargo's target directory, honoring `CARGO_TARGET_DIR`.
    pub(crate) fn target_dir(&self) -> PathBuf {
        env::var_os("CARGO_TARGET_DIR").map_or_else(|| self.root.join("target"), PathBuf::from)
    }
}

/// Snapshot of watched files: count + latest modification timestamp.
///
/// Tracking both count and newest mtime ensures additions, edits, and deletions
/// all register as a change.
pub(crate) fn snapshot(root: &Path, entries: &[&str]) -> (usize, Option<SystemTime>) {
    let mut found = (0usize, None::<SystemTime>);
    let mut stack: Vec<PathBuf> = entries.iter().map(|p| root.join(p)).collect();
    while let Some(path) = stack.pop() {
        let Ok(meta) = fs::metadata(&path) else {
            continue;
        };
        if meta.is_file() {
            found.0 += 1;
            found.1 = found.1.max(meta.modified().ok());
            continue;
        }
        if meta.is_dir() {
            for entry in fs::read_dir(&path).into_iter().flatten().flatten() {
                if entry.file_name().to_string_lossy().starts_with('.') {
                    continue;
                }
                stack.push(entry.path());
            }
        }
    }
    found
}

fn strip_comment(line: &str) -> &str {
    let mut in_quotes = false;
    for (idx, ch) in line.char_indices() {
        match ch {
            '"' => in_quotes = !in_quotes,
            '#' if !in_quotes => return &line[..idx],
            _ => {}
        }
    }
    line
}

fn parse_quoted(val: &str) -> Option<String> {
    let trimmed = val.trim();
    if let Some(inner) = trimmed.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
        return Some(inner.to_string());
    }
    if let Some(inner) = trimmed
        .strip_prefix('\'')
        .and_then(|s| s.strip_suffix('\''))
    {
        return Some(inner.to_string());
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_package_lib_and_dev_state_feature() {
        let dir = env::temp_dir().join(format!("eayui-proj-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("src")).unwrap();
        let manifest = dir.join("Cargo.toml");
        fs::write(
            &manifest,
            "[package]\nname = \"my-cool-app\" # comment\nversion = \"0.1.0\"\n\n[lib]\ncrate-type = [\"cdylib\", \"rlib\"]\n\n[dependencies]\neayui = \"0.29.0\"\n",
        )
        .unwrap();
        let info = ProjectInfo::from_manifest(&dir, &manifest).unwrap();
        assert_eq!(info.package, "my-cool-app");
        assert_eq!(info.lib_name, "my_cool_app");
        assert_eq!(info.bin_name, "my-cool-app");
        assert!(info.has_lib);
        assert_eq!(info.dev_state_feature, Some("eayui/dev-state"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn snapshot_ignores_hidden_files_and_notices_deletes() {
        let dir = env::temp_dir().join(format!("eayui-snap-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("src")).unwrap();
        assert_eq!(snapshot(&dir, &["src", "Cargo.toml"]), (0, None));
        fs::write(dir.join("src/main.rs"), "fn main() {}").unwrap();
        let one = snapshot(&dir, &["src", "Cargo.toml"]);
        assert_eq!(one.0, 1);
        fs::write(dir.join("src/.swp"), "tmp").unwrap();
        assert_eq!(snapshot(&dir, &["src", "Cargo.toml"]), one);
        fs::remove_file(dir.join("src/main.rs")).unwrap();
        assert_eq!(snapshot(&dir, &["src", "Cargo.toml"]), (0, None));
        let _ = fs::remove_dir_all(&dir);
    }
}
