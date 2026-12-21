//! `cargo xtask docs` regenerates every count, the version and the component catalog from code.
//!
//! Counts in prose are wrapped in markers so the generator can rewrite them:
//!
//! ```text
//! <!-- gen:components -->170<!-- /gen:components -->
//! ```
//!
//! Supported keys: `components`, `icons` (thousands separator), `icon_categories`, `version`,
//! `version_pin` (major.minor), and `catalog` (the generated body of `docs/COMPONENTS.md`).
//! `--check` never writes; it fails when any generated file is stale (#122).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

/// Markdown files that may contain generated markers.
const MARKED_FILES: &[&str] = &[
    "README.md",
    "CLAUDE.md",
    "AGENTS.md",
    "CONTRIBUTING.md",
    "docs/COMPONENTS.md",
    "docs/ARCHITECTURE.md",
    "docs/ROADMAP.md",
    "docs/RFC_STATE_MODEL.md",
    "skills/eayui/SKILL.md",
    "skills/eayui/references/components.md",
    "skills/eayui/references/contributing.md",
];

/// Catalog document that must carry the `catalog` marker.
const CATALOG_DOC: &str = "docs/COMPONENTS.md";

/// Runs the docs generator. With `check`, reports stale files and writes nothing.
pub fn run_docs(root: &Path, check: bool) -> Result<(), String> {
    println!("==> docs {}", if check { "(check)" } else { "(generate)" });
    let stats = read_stats(root)?;
    let values = build_values(&stats, &read_catalog_markdown(root)?)?;

    let mut updates: Vec<(String, String)> = Vec::new();
    for rel in MARKED_FILES {
        let path = root.join(rel);
        let old = read(&path)?;
        let new = replace_markers(&old, &values).map_err(|e| format!("{rel}: {e}"))?;
        if rel == &CATALOG_DOC && !new.contains("<!-- gen:catalog -->") {
            return Err(format!(
                "{rel} is missing the `<!-- gen:catalog -->` marker"
            ));
        }
        push_if_changed(&mut updates, rel, old, new);
    }

    let version = stats.get("version").ok_or("doc_stats printed no version")?;
    let pkg = root.join("package.json");
    let old = read(&pkg)?;
    let new = set_between(&old, "\"version\": \"", "\"", version)?;
    push_if_changed(&mut updates, "package.json", old, new);

    let landing = root.join("landing/index.html");
    let old = read(&landing)?;
    let new = set_between(&old, "const VERSION = \"", "\"", version)?;
    let new = set_between(&new, "id=\"boot-version\">v", "<", version)?;
    push_if_changed(&mut updates, "landing/index.html", old, new);

    if check {
        if updates.is_empty() {
            return Ok(());
        }
        eprintln!("generated docs are out of date:");
        for (rel, _) in &updates {
            eprintln!("  - {rel}");
        }
        return Err("run `cargo xtask docs` and commit the result".into());
    }

    for (rel, content) in &updates {
        fs::write(root.join(rel), content).map_err(|e| format!("write {rel}: {e}"))?;
        println!("  updated {rel}");
    }
    if updates.is_empty() {
        println!("  already up to date");
    }
    Ok(())
}

fn push_if_changed(updates: &mut Vec<(String, String)>, rel: &str, old: String, new: String) {
    if old != new {
        updates.push((rel.to_string(), new));
    }
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))
}

/// Runs `doc_stats` and parses its `key=value` lines.
fn read_stats(root: &Path) -> Result<BTreeMap<String, String>, String> {
    let out = run_doc_stats(root, &[])?;
    let mut map = BTreeMap::new();
    for line in out.lines() {
        if let Some((k, v)) = line.split_once('=') {
            map.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    Ok(map)
}

fn read_catalog_markdown(root: &Path) -> Result<String, String> {
    run_doc_stats(root, &["--catalog-md"])
}

fn run_doc_stats(root: &Path, extra: &[&str]) -> Result<String, String> {
    let output = Command::new("cargo")
        .current_dir(root)
        .args([
            "run",
            "-q",
            "--locked",
            "-p",
            "eayui-docs",
            "--bin",
            "doc_stats",
            "--",
        ])
        .args(extra)
        .output()
        .map_err(|e| format!("failed to run doc_stats: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "doc_stats failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    String::from_utf8(output.stdout).map_err(|e| e.to_string())
}

fn build_values(
    stats: &BTreeMap<String, String>,
    catalog_md: &str,
) -> Result<BTreeMap<&'static str, String>, String> {
    let get = |key: &str| {
        stats
            .get(key)
            .cloned()
            .ok_or_else(|| format!("doc_stats missing `{key}`"))
    };
    let version = get("version")?;
    let pin = version.split('.').take(2).collect::<Vec<_>>().join(".");
    let icons: usize = get("icons")?.parse().map_err(|e| format!("icons: {e}"))?;
    let mut values = BTreeMap::new();
    values.insert("components", get("components")?);
    values.insert("icons", thousands(icons));
    values.insert("icon_categories", get("icon_categories")?);
    values.insert("version", version);
    values.insert("version_pin", pin);
    values.insert("catalog", format!("\n{catalog_md}\n"));
    Ok(values)
}

/// Replaces the inner text of every `<!-- gen:KEY -->…<!-- /gen:KEY -->` marker.
fn replace_markers(
    content: &str,
    values: &BTreeMap<&'static str, String>,
) -> Result<String, String> {
    const OPEN: &str = "<!-- gen:";
    let mut out = String::with_capacity(content.len());
    let mut rest = content;
    while let Some(start) = rest.find(OPEN) {
        out.push_str(&rest[..start]);
        let after_open = &rest[start + OPEN.len()..];
        let key_end = after_open
            .find(" -->")
            .ok_or("unterminated `<!-- gen:` marker")?;
        let key = &after_open[..key_end];
        let value = values
            .get(key)
            .ok_or_else(|| format!("unknown generated key `{key}`"))?;
        let open_tag = format!("{OPEN}{key} -->");
        let close_tag = format!("<!-- /gen:{key} -->");
        let body_start = start + open_tag.len();
        let close_at = rest[body_start..]
            .find(&close_tag)
            .ok_or_else(|| format!("missing `{close_tag}`"))?;
        out.push_str(&open_tag);
        out.push_str(value);
        out.push_str(&close_tag);
        rest = &rest[body_start + close_at + close_tag.len()..];
    }
    out.push_str(rest);
    Ok(out)
}

/// Sets the text between the first `open` and the next `close` to `value`.
fn set_between(content: &str, open: &str, close: &str, value: &str) -> Result<String, String> {
    let start = content
        .find(open)
        .ok_or_else(|| format!("missing `{open}`"))?
        + open.len();
    let end = content[start..]
        .find(close)
        .ok_or_else(|| format!("missing closing `{close}` after `{open}`"))?
        + start;
    Ok(format!("{}{value}{}", &content[..start], &content[end..]))
}

fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values() -> BTreeMap<&'static str, String> {
        let mut v = BTreeMap::new();
        v.insert("components", "170".to_string());
        v.insert("icons", "1,064".to_string());
        v
    }

    #[test]
    fn replaces_marked_counts_and_keeps_surrounding_text() {
        let src = "We ship <!-- gen:components -->169<!-- /gen:components --> parts.";
        let out = replace_markers(src, &values()).unwrap();
        assert_eq!(
            out,
            "We ship <!-- gen:components -->170<!-- /gen:components --> parts."
        );
    }

    #[test]
    fn leaves_unmarked_numbers_alone() {
        let src = "Changelog: 169 components in v0.16.";
        assert_eq!(replace_markers(src, &values()).unwrap(), src);
    }

    #[test]
    fn unknown_key_is_an_error() {
        let src = "<!-- gen:nope -->1<!-- /gen:nope -->";
        assert!(replace_markers(src, &values()).is_err());
    }

    #[test]
    fn set_between_rewrites_first_match_only() {
        let src = r#"{ "version": "0.9.0", "x": "0.9.0" }"#;
        let out = set_between(src, "\"version\": \"", "\"", "0.21.0").unwrap();
        assert_eq!(out, r#"{ "version": "0.21.0", "x": "0.9.0" }"#);
    }

    #[test]
    fn thousands_matches_docs_style() {
        assert_eq!(thousands(1064), "1,064");
    }
}
