use super::*;
use crate::blocks::catalog::BLOCKS;
use crate::catalog::COMPONENTS;

/// Checks one listing: complete, balanced, and holding the function that draws the page.
fn check(slug: &str, code: &str, root: Option<usize>) {
    let root = root.unwrap_or_else(|| panic!("{slug}: nothing draws it"));
    let name = INDEX.items[root].name;
    assert!(code.contains(&format!("fn {name}")), "{slug}: {name}");
    assert!(!code.contains("match index {"), "{slug}: other blocks");
    let lines = code.lines().count();
    assert!((12..1600).contains(&lines), "{slug}: {lines} lines");
}

#[test]
fn every_block_shows_the_code_that_draws_it() {
    for b in BLOCKS.iter() {
        check(b.slug, block_code(b.index), block_root(b.index));
    }
}

#[test]
fn every_component_shows_the_code_that_draws_it() {
    for c in COMPONENTS.iter() {
        let code = component_code(c.id);
        check(c.slug, code, component_root(c.id));
        let others = code.matches("ComponentId::").count();
        assert!(others < 12, "{}: {others} other components", c.slug);
    }
}

#[test]
fn helpers_and_imports_come_along() {
    // Drawn by a table entry in one file with a renderer in another.
    let code = block_code(338);
    assert!(code.contains("fn help("));
    // The shared kit is found through `use super::*`.
    assert!(code.contains("fn stage("));
    assert!(code.contains("use eayui_core::{"));
    // Only the fields a preview reads are shown.
    let rating = component_code(ComponentId::Rating);
    assert!(rating.contains("pub rating_value: usize"));
    assert!(!rating.contains("pub meter_value"));
}

#[test]
#[ignore = "prints listings: PAGES=338,rating cargo test … -- --ignored --nocapture"]
fn print_listings() {
    let pages = std::env::var("PAGES").unwrap_or_default();
    for page in pages.split(',') {
        let code = page.parse().map_or_else(
            |_| component_code(COMPONENTS.iter().find(|c| c.slug == page).unwrap().id),
            block_code,
        );
        println!("===== {page}\n{code}");
    }
}
