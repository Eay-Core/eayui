//! Counts and version shown in the docs, read from the code (#122).
//!
//! `cargo xtask docs` reads these values through the `doc_stats` binary and rewrites every
//! marked count in the repository docs, so the numbers cannot drift from the catalog.

use crate::catalog::{COMPONENTS, Category};
use eayui_components::{IconCategory, IconKind};

/// Number of documented components in the catalog (`COMPONENTS`).
pub const COMPONENT_COUNT: usize = COMPONENTS.len();
/// Number of rounded-line GPU SDF icons (`IconKind`).
pub const ICON_COUNT: usize = IconKind::ALL.len();
/// Number of icon categories (`IconCategory`).
pub const ICON_CATEGORY_COUNT: usize = IconCategory::ALL.len();
/// Number of component categories shown in the sidebar.
pub const COMPONENT_CATEGORY_COUNT: usize = Category::ALL.len();
/// Workspace version this docs build was compiled from.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Formats `n` with thousands separators, e.g. `1064` becomes `"1,064"`.
#[must_use]
pub fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Number of catalog components in `category`.
#[must_use]
pub fn category_count(category: Category) -> usize {
    COMPONENTS.iter().filter(|c| c.category == category).count()
}

/// Engine label on the detail pages, e.g. `"eayui 0.24 · wgpu"`.
#[must_use]
pub fn engine_label() -> String {
    let minor = VERSION.rsplit_once('.').map_or(VERSION, |(minor, _)| minor);
    format!("eayui {minor} · wgpu")
}

/// One-line status shown in the docs terminal panel.
#[must_use]
pub fn terminal_status() -> String {
    format!(
        "eayui v{VERSION} · {COMPONENT_COUNT} components · {} icons · zero DOM",
        thousands(ICON_COUNT)
    )
}

/// One-line "ready" status shown in the media preview console.
#[must_use]
pub fn ready_status() -> String {
    format!("wgpu instanced pipeline active · {COMPONENT_COUNT} GPU widgets ready")
}

/// Markdown for the generated part of `docs/COMPONENTS.md`: a summary table, then one
/// section per category listing every catalog entry.
#[must_use]
pub fn catalog_markdown() -> String {
    let mut out = String::new();
    out.push_str("| Category | Components |\n| :--- | ---: |\n");
    for cat in Category::ALL {
        out.push_str(&format!("| {} | {} |\n", cat.label(), category_count(cat)));
    }
    out.push_str(&format!("| **Total** | **{COMPONENT_COUNT}** |\n\n---\n"));
    for cat in Category::ALL {
        out.push_str(&format!(
            "\n## {} ({})\n\n| Component | Description |\n| :--- | :--- |\n",
            cat.label(),
            category_count(cat)
        ));
        for doc in COMPONENTS.iter().filter(|c| c.category == cat) {
            out.push_str(&format!("| `{}` | {} |\n", doc.name, doc.summary));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn category_counts_add_up_to_the_catalog_total() {
        let sum: usize = Category::ALL.iter().map(|c| category_count(*c)).sum();
        assert_eq!(sum, COMPONENT_COUNT);
    }

    #[test]
    fn thousands_inserts_separators() {
        assert_eq!(thousands(999), "999");
        assert_eq!(thousands(1064), "1,064");
        assert_eq!(thousands(1_000_000), "1,000,000");
    }

    #[test]
    fn catalog_markdown_lists_every_component_once() {
        let md = catalog_markdown();
        for doc in COMPONENTS.iter() {
            let row = format!("| `{}` |", doc.name);
            assert_eq!(md.matches(&row).count(), 1, "{} must appear once", doc.name);
        }
    }
}
