use super::*;
use eayui_core::{EayTheme, NodeId, ScrollId, UiArena, layout::compute_layout, text::TextEngine};

/// Lays out `root` and returns `(viewport height, max scroll)` of the node scrolled by `id`.
fn scroll_box(arena: &mut UiArena, root: NodeId, id: ScrollId) -> (f32, f32) {
    let mut text = TextEngine::new();
    compute_layout(arena, root, 900.0, 4000.0, &mut text).expect("layout");
    let n = arena
        .nodes
        .iter()
        .find(|n| n.style.scroll_id == Some(id))
        .expect("scroll node");
    (n.computed_bounds.height, n.max_scroll_y)
}

#[test]
fn csv_viewer_scrolls_all_rows_instead_of_truncating() {
    let csv: String = std::iter::once("id,name\n".to_string())
        .chain((0..100).map(|i| format!("{i},row{i}\n")))
        .collect();
    let mut arena = UiArena::default();
    let root = CsvViewer::new(csv.as_str())
        .scroll_y(77)
        .build(&mut arena, &EayTheme::dark());
    let (h, max) = scroll_box(&mut arena, root, 77);
    assert!(h <= 14.0 * 27.0 + 1.0, "viewport {h}");
    assert!(max > 0.0, "should scroll");
}

#[test]
fn json_viewer_scrolls_long_documents() {
    let json = format!(
        "[{}]",
        (0..100)
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(",")
    );
    let mut arena = UiArena::default();
    let root = JsonViewer::new(json.as_str())
        .scroll_y(78)
        .build(&mut arena, &EayTheme::dark());
    let (_, max) = scroll_box(&mut arena, root, 78);
    assert!(max > 0.0, "should scroll");
}

#[test]
fn terminal_scrolls_full_history() {
    let lines = (0..100).map(|i| TerminalLine::out(format!("line {i}")));
    let mut arena = UiArena::default();
    let root = Terminal::new("sh", lines)
        .scroll_y(79)
        .build(&mut arena, &EayTheme::dark());
    let (_, max) = scroll_box(&mut arena, root, 79);
    assert!(max > 0.0, "should scroll");
}
