use super::*;
use crate::DocsApp;
use crate::blocks::catalog::{BLOCKS, BlockEntry};
use crate::catalog::COMPONENTS;
use eayui_core::{EayApp, EayTheme, NodeId, TestHarness, UiArena};

/// Checks one listing: complete, balanced, and holding the function that draws the page.
fn check(
    slug: &str,
    Listing {
        main, full: code, ..
    }: &Listing,
    root: Option<usize>,
) {
    let root = root.unwrap_or_else(|| panic!("{slug}: nothing draws it"));
    let name = INDEX.items[root].name;
    assert!(code.contains(&format!("fn {name}")), "{slug}: {name}");
    assert!(!code.contains("match index {"), "{slug}: other blocks");
    let lines = code.lines().count();
    assert!((12..1600).contains(&lines), "{slug}: {lines} lines");
    // The short version is part of the long one.
    assert!(main.lines().count() >= 10, "{slug}: {main}");
    let all: HashSet<&str> = code.lines().map(str::trim).collect();
    let extra = main.lines().find(|l| !all.contains(l.trim()));
    assert_eq!(extra, None, "{slug}");
}

#[test]
fn every_block_shows_the_code_that_draws_it() {
    for b in BLOCKS.iter() {
        let code = block_code(b.index);
        check(b.slug, code, block_root(b.index));
        assert!(code.main.contains("ui!("), "{}: no widget tree", b.slug);
    }
}

#[test]
fn every_component_shows_the_code_that_draws_it() {
    for c in COMPONENTS.iter() {
        let code = component_code(c.id);
        check(c.slug, code, component_root(c.id));
        let others = code.full.matches("ComponentId::").count();
        assert!(others < 12, "{}: {others} other components", c.slug);
    }
}

#[test]
fn helpers_and_imports_come_along() {
    // Drawn by a table entry in one file with a renderer in another.
    let code = &block_code(338).full;
    assert!(code.contains("fn help("));
    // A page links to the components it is built with.
    let parts = |code: &Listing| {
        code.parts
            .iter()
            .map(|i| COMPONENTS[*i].slug)
            .collect::<Vec<_>>()
    };
    assert!(parts(block_code(383)).contains(&"device-mockup"));
    assert!(!parts(component_code(ComponentId::Rating)).contains(&"rating"));
    // Its state has comments that name other components.
    assert_eq!(parts(component_code(ComponentId::SplitButton)), [""; 0]);
    // The shared kit is found through `use super::*`.
    assert!(code.contains("fn two_lines("));
    assert!(code.contains("use eayui_core::{"));
    // Only the fields a preview reads are shown.
    let rating = &component_code(ComponentId::Rating).full;
    assert!(rating.contains("pub rating_value: usize"));
    assert!(!rating.contains("pub meter_value"));
}

#[test]
fn all_blocks_are_whole_programs() {
    // One that is not still needs state or messages of this site.
    let alone = |b: &&BlockEntry| block_code(b.index).full.contains("fn main()");
    let rest: Vec<_> = BLOCKS
        .iter()
        .filter(|b| !alone(b))
        .map(|b| b.slug)
        .collect();
    assert!(rest.is_empty(), "{rest:?}");
    for b in BLOCKS.iter() {
        let code = &block_code(b.index).full;
        assert!(!code.contains("DocsApp"), "{}", b.slug);
        assert_eq!(
            code.matches("impl EayApp for BlockApp {").count(),
            1,
            "{}",
            b.slug
        );
    }
}

#[test]
#[ignore = "writes every block to a crate to compile: OUT=dir cargo test … -- --ignored"]
fn write_blocks() {
    let out = std::path::PathBuf::from(std::env::var("OUT").unwrap());
    let mut lib = String::from("#![allow(dead_code, unused)]\n");
    let alone = |b: &&BlockEntry| block_code(b.index).full.contains("fn main()");
    for b in BLOCKS.iter().filter(alone) {
        let file = out.join(format!("b{}.rs", b.index));
        std::fs::write(file, &block_code(b.index).full).unwrap();
        lib.push_str(&format!("mod b{};\n", b.index));
    }
    std::fs::write(out.join("lib.rs"), lib).unwrap();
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
        println!("===== {page}\n{}\n-----\n{}", code.main, code.full);
    }
}
/// A page with nothing but the code card of block 383.
struct Page(DocsApp);

impl EayApp for Page {
    type Msg = crate::Msg;

    fn theme(&self) -> &EayTheme {
        &self.0.theme
    }

    fn view(&self, arena: &mut UiArena, _: &EayTheme) -> NodeId {
        let copy = eayui_core::Action::from_id(1);
        let app = &self.0;
        app.render_source_card(arena, 1, "inbox.rs", block_code(383), copy, false)
    }
}

#[test]
fn the_rest_of_the_code_unfolds() {
    let mut h = TestHarness::with_size(Page(DocsApp::default()), 900.0, 900.0);
    let shows = |h: &TestHarness<Page>, s: &str| h.texts().iter().any(|t| t.contains(s));
    assert!(shows(&h, "main part, ") && shows(&h, "Copy full code"));
    assert!(shows(&h, "DeviceMockup"));
    assert!(h.click("Show helpers and imports"));
    h.advance(0.1);
    assert!(!shows(&h, "main part, ") && shows(&h, "Copy code"));
    assert!(h.click("Show the main part only"));
    h.advance(0.1);
    assert!(shows(&h, "main part, "));
}

#[test]
fn a_picked_arm_keeps_its_place_in_a_list() {
    let list =
        "[\n    match index {\n        1 => Row(a),\n        _ => Row(b),\n    }\n    Text(c),\n]";
    let picked = super::parse::pick_arms(list, "index", &|p| p == "1");
    assert_eq!(picked, "[\n    Row(a),\n    Text(c),\n]");
}

#[test]
fn every_component_is_shown_with_the_macro() {
    let without: Vec<_> = COMPONENTS
        .iter()
        .filter(|c| !component_code(c.id).main.contains("ui!("))
        .map(|c| c.slug)
        .collect();
    assert_eq!(without, [""; 0]);
}

#[test]
fn a_let_for_another_arm_is_left_out() {
    let code = "fn f() {\n    let a = 1;\n    let b = a + 1;\n    let c = 2;\n    g(c)\n}\n";
    let kept = super::parse::drop_unused(code.into());
    assert_eq!(kept, "fn f() {\n    let c = 2;\n    g(c)\n}\n");
}
