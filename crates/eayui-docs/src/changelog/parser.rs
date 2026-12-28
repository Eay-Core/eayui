//! Compile-time `CHANGELOG.md` parser and crates.io / GitHub release metadata.
//!
//! Reads `/CHANGELOG.md` once via `include_str!` + `OnceLock` so rendering the
//! `/changelog` page has zero per-frame parsing allocations and always stays in
//! sync with the repository changelog and `Cargo.toml` workspace version.

use std::collections::HashMap;
use std::sync::OnceLock;

/// Live workspace crate version read directly from `Cargo.toml`.
pub(crate) const WORKSPACE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Public GitHub repository URL.
pub(crate) const GITHUB_REPO_URL: &str = "https://github.com/Eay-Core/eayui";

/// GitHub Releases index URL.
pub(crate) const GITHUB_RELEASES_URL: &str = "https://github.com/Eay-Core/eayui/releases";

/// Root `crates.io` page for the umbrella `eayui` crate.
pub(crate) const CRATES_IO_ROOT_URL: &str = "https://crates.io/crates/eayui";

/// Root `docs.rs` API reference for `eayui`.
pub(crate) const DOCS_RS_ROOT_URL: &str = "https://docs.rs/eayui";

/// A published workspace crate available on `crates.io` and `docs.rs`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PublishedCrate {
    pub(crate) name: &'static str,
    pub(crate) role: &'static str,
    pub(crate) summary: &'static str,
    pub(crate) crates_io_url: &'static str,
    pub(crate) docs_rs_url: &'static str,
    pub(crate) cargo_add: &'static str,
}

/// All six published crates in the `eayui` Cargo workspace.
pub(crate) const PUBLISHED_CRATES: [PublishedCrate; 6] = [
    PublishedCrate {
        name: "eayui",
        role: "Umbrella",
        summary: "Recommended entry crate re-exporting core, components, icons & ui! macro.",
        crates_io_url: "https://crates.io/crates/eayui",
        docs_rs_url: "https://docs.rs/eayui",
        cargo_add: "cargo add eayui",
    },
    PublishedCrate {
        name: "cargo-eayui",
        role: "Project CLI",
        summary: "Scaffold desktop and WebAssembly starter apps via `cargo eayui new <name>`.",
        crates_io_url: "https://crates.io/crates/cargo-eayui",
        docs_rs_url: "https://docs.rs/crate/cargo-eayui",
        cargo_add: "cargo install cargo-eayui",
    },
    PublishedCrate {
        name: "eayui-core",
        role: "GPU Engine",
        summary: "Flat UiArena, wgpu SDF renderer, taffy Flexbox layout, cosmic-text & motion.",
        crates_io_url: "https://crates.io/crates/eayui-core",
        docs_rs_url: "https://docs.rs/eayui-core",
        cargo_add: "cargo add eayui-core",
    },
    PublishedCrate {
        name: "eayui-components",
        role: "156+ Widgets",
        summary: "Forms, overlays, data tables, 43 GPU charts, motion, AI blocks & themes.",
        crates_io_url: "https://crates.io/crates/eayui-components",
        docs_rs_url: "https://docs.rs/eayui-components",
        cargo_add: "cargo add eayui-components",
    },
    PublishedCrate {
        name: "eayui-icons",
        role: "1,064+ Icons",
        summary: "Pure-Rust GPU SDF icons across 47 categories with Outline, Fill & Duotone.",
        crates_io_url: "https://crates.io/crates/eayui-icons",
        docs_rs_url: "https://docs.rs/eayui-icons",
        cargo_add: "cargo add eayui-icons",
    },
    PublishedCrate {
        name: "eayui-macros",
        role: "ui! Macro",
        summary: "Flutter-style declarative ui! proc-macro with control flow & shorthands.",
        crates_io_url: "https://crates.io/crates/eayui-macros",
        docs_rs_url: "https://docs.rs/eayui-macros",
        cargo_add: "cargo add eayui-macros",
    },
];

/// Keep a Changelog section category.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SectionKind {
    Added,
    Changed,
    Fixed,
}

impl SectionKind {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Added => "Added",
            Self::Changed => "Changed",
            Self::Fixed => "Fixed",
        }
    }
}

/// One bullet item inside a release section, optionally split into a bold lead
/// headline plus nested sub-bullets.
#[derive(Debug, Clone)]
pub(crate) struct ChangelogItem {
    pub(crate) lead: Option<String>,
    pub(crate) body: String,
    pub(crate) sub_items: Vec<String>,
}

/// A grouped section (`Added`, `Changed`, or `Fixed`) inside a release.
#[derive(Debug, Clone)]
pub(crate) struct ReleaseSection {
    pub(crate) kind: SectionKind,
    pub(crate) items: Vec<ChangelogItem>,
}

/// One parsed release from `/CHANGELOG.md`.
#[derive(Debug, Clone)]
pub(crate) struct ReleaseEntry {
    pub(crate) version: String,
    pub(crate) date: String,
    pub(crate) sections: Vec<ReleaseSection>,
    pub(crate) tag_url: String,
    pub(crate) compare_url: Option<String>,
}

impl ReleaseEntry {
    pub(crate) fn count_kind(&self, kind: SectionKind) -> usize {
        self.sections
            .iter()
            .filter(|s| s.kind == kind)
            .map(|s| s.items.len())
            .sum()
    }
}

const RAW_CHANGELOG: &str = include_str!("../../../../CHANGELOG.md");

static PARSED_RELEASES: OnceLock<Vec<ReleaseEntry>> = OnceLock::new();

/// Returns all parsed releases from `/CHANGELOG.md`, newest first.
pub(crate) fn releases() -> &'static [ReleaseEntry] {
    PARSED_RELEASES
        .get_or_init(|| parse_changelog(RAW_CHANGELOG))
        .as_slice()
}

/// Returns the latest release entry if present.
pub(crate) fn latest_release() -> Option<&'static ReleaseEntry> {
    releases().first()
}

fn parse_changelog(src: &str) -> Vec<ReleaseEntry> {
    // First pass: collect reference compare links at the bottom of CHANGELOG.md.
    let mut ref_links: HashMap<&str, &str> = HashMap::new();
    for line in src.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix('[')
            && let Some((key, url)) = rest.split_once("]:")
        {
            let url = url.trim();
            if url.starts_with("http") {
                ref_links.insert(key.trim(), url);
            }
        }
    }

    let mut out: Vec<ReleaseEntry> = Vec::new();
    let mut current_release: Option<ReleaseEntry> = None;
    let mut current_section: Option<ReleaseSection> = None;

    let flush_section = |rel: &mut Option<ReleaseEntry>, sec: &mut Option<ReleaseSection>| {
        if let (Some(r), Some(s)) = (rel.as_mut(), sec.take())
            && !s.items.is_empty()
        {
            r.sections.push(s);
        }
    };

    for line in src.lines() {
        if let Some(rest) = line.strip_prefix("## [") {
            flush_section(&mut current_release, &mut current_section);
            if let Some(rel) = current_release.take()
                && !rel.sections.is_empty()
            {
                out.push(rel);
            }

            if let Some((ver, tail)) = rest.split_once(']') {
                let ver = ver.trim();
                if ver.eq_ignore_ascii_case("unreleased") || ver.is_empty() {
                    continue;
                }
                let date = tail
                    .trim()
                    .strip_prefix('-')
                    .map(str::trim)
                    .unwrap_or("")
                    .to_string();
                let tag_url = format!("{GITHUB_RELEASES_URL}/tag/v{ver}");
                let compare_url = ref_links.get(ver).and_then(|&u| {
                    if u.contains("/compare/") {
                        Some(u.to_string())
                    } else {
                        None
                    }
                });
                current_release = Some(ReleaseEntry {
                    version: ver.to_string(),
                    date,
                    sections: Vec::new(),
                    tag_url,
                    compare_url,
                });
            }
            continue;
        }

        if current_release.is_none() {
            continue;
        }

        if let Some(heading) = line.strip_prefix("### ") {
            flush_section(&mut current_release, &mut current_section);
            let kind = match heading.trim() {
                "Added" => Some(SectionKind::Added),
                "Changed" => Some(SectionKind::Changed),
                "Fixed" => Some(SectionKind::Fixed),
                _ => None,
            };
            if let Some(kind) = kind {
                current_section = Some(ReleaseSection {
                    kind,
                    items: Vec::new(),
                });
            }
            continue;
        }

        if let Some(sub) = line.strip_prefix("  - ") {
            if let Some(sec) = current_section.as_mut()
                && let Some(last) = sec.items.last_mut()
            {
                last.sub_items.push(clean_markdown(sub.trim()));
            }
            continue;
        }

        if let Some(bullet) = line.strip_prefix("- ")
            && let Some(sec) = current_section.as_mut()
        {
            sec.items.push(parse_bullet(bullet.trim()));
        }
    }

    flush_section(&mut current_release, &mut current_section);
    if let Some(rel) = current_release.take()
        && !rel.sections.is_empty()
    {
        out.push(rel);
    }

    out
}

fn parse_bullet(raw: &str) -> ChangelogItem {
    if let Some(after_open) = raw.strip_prefix("**")
        && let Some((lead_raw, rest)) = after_open.split_once("**")
    {
        let lead = clean_markdown(lead_raw.trim());
        let body = clean_markdown(rest.trim_start_matches([':', ' ']).trim());
        return ChangelogItem {
            lead: if lead.is_empty() { None } else { Some(lead) },
            body,
            sub_items: Vec::new(),
        };
    }

    ChangelogItem {
        lead: None,
        body: clean_markdown(raw),
        sub_items: Vec::new(),
    }
}

fn clean_markdown(s: &str) -> String {
    s.replace("**", "")
}
