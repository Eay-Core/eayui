use super::overlay::Overlay;
use super::properties::{Property, properties};
use super::tree::Tree;
use super::*;
use crate::element::{div, text};
use crate::layout::compute_layout;
use crate::renderer::FrameDrawList;
use crate::text::TextEngine;
use crate::theme::Rgba;
use winit::keyboard::NamedKey;

const VIEW: (f32, f32) = (900.0, 600.0);
/// x of the panel's left edge at its default width.
const PANEL_X: f32 = VIEW.0 - 340.0;
/// Center of tree row `i`.
fn row_y(i: usize) -> f32 {
    28.0 + 18.0 * i as f32 + 9.0
}

/// Root > `Sidebar` > 200 x (`Item` > text "row n").
fn frame(engine: &mut TextEngine) -> InspectSnapshot {
    let arena = &mut UiArena::default();
    let mut items = Vec::new();
    for i in 0..200 {
        let label = text(
            arena,
            format!("row {i}"),
            Rgba::rgba8(255, 255, 255, 255),
            12.0,
        );
        items.push(
            div()
                .h(20.0)
                .shrink_0()
                .bg(Rgba::rgba8(1, 2, 3, 255))
                .items_start()
                .debug_label("Item")
                .child(label)
                .build(arena),
        );
    }
    let side = div()
        .col()
        .w(200.0)
        .h(300.0)
        .p(4.0)
        .scroll_y(1)
        .debug_label("Sidebar")
        .children(items);
    let side = side.build(arena);
    let root = div().row().items_start().child(side).build(arena);
    compute_layout(arena, root, VIEW.0, VIEW.1, engine).expect("layout");
    InspectSnapshot::capture(arena)
}

struct Ui {
    overlay: Overlay,
    frame: InspectSnapshot,
    engine: TextEngine,
    glyphs: usize,
}

impl Ui {
    /// Overlay open with the tree panel showing.
    fn new() -> Self {
        let mut engine = TextEngine::new();
        let mut ui = Self {
            overlay: Overlay::default(),
            frame: frame(&mut engine),
            engine,
            glyphs: 0,
        };
        ui.overlay.toggle();
        ui.draw();
        ui.switch(3);
        ui
    }

    /// Clicks the switch with this id in the badge.
    fn switch(&mut self, id: u64) {
        let button = (0..900)
            .flat_map(|x| (400..600).step_by(4).map(move |y| (x as f32, y as f32)))
            .find(|&(x, y)| self.overlay.arena_hit(x, y) == Some(id));
        let (x, y) = button.expect("switch");
        self.click(x, y);
    }

    fn draw(&mut self) {
        let mut list = FrameDrawList::default();
        self.overlay
            .emit(&self.frame, 1.0, &mut self.engine, &mut list)
            .expect("layout");
        self.glyphs = list.glyphs.len();
    }

    fn click(&mut self, x: f32, y: f32) {
        assert!(
            self.overlay.pressed(Some(&self.frame), x, y),
            "press at ({x}, {y})"
        );
        assert!(self.overlay.released());
        self.draw();
    }

    fn key(&mut self, key: NamedKey) -> bool {
        let used = self.overlay.key(key, false);
        self.draw();
        used
    }

    /// Name of the selected node, or its text.
    fn selected(&self) -> Option<String> {
        let node = &self.frame.nodes[self.overlay.selection()?];
        Some(
            node.text
                .clone()
                .unwrap_or_else(|| node.tag.map_or("root".into(), |t| t.name.into())),
        )
    }
}

#[test]
fn rows_follow_the_hierarchy_and_collapse() {
    let frame = frame(&mut TextEngine::new());
    let mut tree = Tree::default();
    let rows = tree.rows(&frame);
    assert_eq!(rows.len(), 402);
    assert_eq!(
        rows[..4].iter().map(|r| r.depth).collect::<Vec<_>>(),
        [0, 1, 2, 3]
    );
    assert_eq!((rows[2].expanded, rows[3].expanded), (Some(true), None));
    tree.collapsed.insert(rows[1].id);
    assert_eq!(tree.rows(&frame).len(), 2);

    // Revealing a hidden node opens what hides it.
    tree.query = "nothing".into();
    assert!(tree.rows(&frame).is_empty());
    tree.reveal(&frame, rows[3].id);
    assert_eq!(tree.rows(&frame).len(), 402);
    assert!(Tree::default().rows(&InspectSnapshot::default()).is_empty());
}

#[test]
fn search_finds_names_files_text_and_numbers() {
    let frame = frame(&mut TextEngine::new());
    let count = |query: &str| {
        let tree = Tree {
            query: query.into(),
            ..Tree::default()
        };
        tree.rows(&frame).len()
    };
    assert_eq!(count("side"), 1);
    assert_eq!(count(" ITEM "), 200);
    assert_eq!(count("panel_tests.rs"), 201);
    assert_eq!(count("row 19"), 11, "row 19 and row 190 to 199");
    assert_eq!(count("#0"), 1);
}

#[test]
fn a_row_selects_its_node_and_the_arrow_collapses_it() {
    let mut ui = Ui::new();
    ui.click(PANEL_X + 150.0, row_y(2));
    assert_eq!(ui.selected().as_deref(), Some("Item"));
    // The arrow of `Sidebar`, one level deep.
    ui.click(PANEL_X + 8.0 + 12.0 + 5.0, row_y(1));
    assert_eq!(
        ui.selected().as_deref(),
        Some("Item"),
        "collapsing does not select"
    );
    assert!(ui.key(NamedKey::ArrowUp) && ui.key(NamedKey::ArrowDown));
    assert_eq!(
        ui.selected().as_deref(),
        Some("Sidebar"),
        "only two rows are left"
    );
    assert!(ui.key(NamedKey::ArrowRight) && ui.key(NamedKey::ArrowDown));
    assert_eq!(ui.selected().as_deref(), Some("Item"));

    assert!(
        !ui.overlay.pressed(Some(&ui.frame), 400.0, 100.0),
        "the app gets its click"
    );
    assert!(!ui.key(NamedKey::ArrowDown), "and the keyboard");
}

#[test]
fn picking_a_widget_scrolls_the_tree_to_it() {
    let mut ui = Ui::new();
    ui.switch(1);
    // Item 14 is at 4 + 14 * 20; right of its text, so the item itself is hit.
    ui.click(150.0, 4.0 + 14.0 * 20.0 + 10.0);
    let picked = ui.overlay.selection();
    assert_eq!(ui.selected().as_deref(), Some("Item"));
    // Its row (2 + 14 * 2) was below the visible part. One step down is its text.
    ui.click(PANEL_X + 200.0, 10.0);
    ui.overlay.typed("row 14");
    ui.draw();
    assert!(ui.key(NamedKey::Enter));
    assert_eq!(ui.selected().as_deref(), Some("row 14"));
    assert_eq!(
        ui.overlay
            .selection()
            .and_then(|id| ui.frame.nodes[id].parent),
        picked
    );
}

#[test]
fn hovering_a_row_does_not_change_the_selection() {
    let mut ui = Ui::new();
    ui.click(PANEL_X + 150.0, row_y(1));
    assert!(
        ui.overlay
            .pointer_moved(Some(&ui.frame), PANEL_X + 150.0, row_y(2))
    );
    assert!(
        !ui.overlay
            .pointer_moved(Some(&ui.frame), PANEL_X + 160.0, row_y(2))
    );
    assert_eq!(ui.selected().as_deref(), Some("Sidebar"));
    assert!(ui.overlay.owns_pointer(PANEL_X + 150.0) && !ui.overlay.owns_pointer(400.0));
}

#[test]
fn only_visible_rows_are_built_and_the_wheel_scrolls_them() {
    let mut ui = Ui::new();
    assert!(ui.glyphs < 1500, "{} glyphs for 402 rows", ui.glyphs);
    assert!(ui.overlay.wheel(PANEL_X + 50.0, 100.0, -1e9));
    ui.draw();
    // The last row sits at the bottom of the tree area, which is 55% of the rest.
    ui.click(PANEL_X + 200.0, 28.0 + (572.0_f32 * 0.55).round() - 9.0);
    assert_eq!(ui.selected().as_deref(), Some("row 199"));
    assert!(
        !ui.overlay.wheel(100.0, 100.0, -50.0),
        "the app scrolls itself"
    );
}

#[test]
fn dragging_the_edge_resizes_the_panel() {
    let mut ui = Ui::new();
    assert!(ui.overlay.on_grip(PANEL_X + 2.0) && !ui.overlay.on_grip(PANEL_X + 50.0));
    assert!(ui.overlay.pressed(Some(&ui.frame), PANEL_X, 300.0));
    assert!(ui.overlay.pointer_moved(Some(&ui.frame), 450.0, 300.0));
    ui.overlay.released();
    ui.draw();
    assert!(ui.overlay.on_grip(450.0));
    // Never wider than the window or too narrow to grab.
    for (x, edge) in [(-500.0, 90.0), (899.0, 680.0)] {
        let from = if edge < 100.0 { 450.0 } else { 90.0 };
        ui.overlay.pressed(Some(&ui.frame), from, 300.0);
        ui.overlay.pointer_moved(Some(&ui.frame), x, 300.0);
        ui.overlay.released();
        ui.draw();
        assert!(ui.overlay.on_grip(edge), "{edge}");
    }
}

#[test]
fn search_text_goes_to_the_panel_only_while_it_is_focused() {
    let mut ui = Ui::new();
    assert!(!ui.overlay.typed("x"));
    ui.click(PANEL_X + 100.0, 10.0);
    assert!(ui.overlay.typed("sidex") && ui.key(NamedKey::Backspace));
    assert!(
        ui.key(NamedKey::Tab),
        "keys do not leak into the app's focused field"
    );
    assert!(ui.key(NamedKey::Enter));
    assert_eq!(ui.selected().as_deref(), Some("Sidebar"));
    ui.click(PANEL_X + 100.0, 10.0);
    assert!(ui.key(NamedKey::Escape) && !ui.overlay.wants_text());
}

#[test]
fn properties_list_what_is_set_and_skip_defaults() {
    let mut frame = frame(&mut TextEngine::new());
    let find = |name: &str| {
        frame
            .nodes
            .iter()
            .position(|n| n.tag.is_some_and(|t| t.name == name))
    };
    let (side, item) = (find("Sidebar").unwrap(), find("Item").unwrap());
    frame.focused = Some(side);
    let value = |id, name: &str| {
        properties(&frame, id).into_iter().find_map(|p| match p {
            Property::Value(n, v, _) if n == name => Some(v),
            _ => None,
        })
    };
    let side = |name| value(side, name);
    assert_eq!(side("bounds").as_deref(), Some("200 × 300 @ (0, 0)"));
    assert_eq!(side("display").as_deref(), Some("flex column"));
    assert_eq!(side("padding").as_deref(), Some("4"));
    assert_eq!(side("scroll").as_deref(), Some("(0, 0) of (0, 3708)"));
    assert_eq!(side("state").as_deref(), Some("focused"));
    assert_eq!(
        (side("margin"), side("fill"), side("opacity")),
        (None, None, None)
    );
    assert_eq!(value(item, "fill").as_deref(), Some("#010203"));
    assert_eq!(
        value(item, "clipped to").as_deref(),
        Some("200 × 300 @ (0, 0)")
    );
    assert!(properties(&frame, 9999).is_empty());
}

#[test]
fn a_detached_panel_fills_its_window_and_leaves_the_app_alone() {
    let mut ui = Ui::new();
    ui.click(PANEL_X + 150.0, row_y(2));
    ui.switch(5);
    assert!(ui.overlay.is_detached());
    // Where the panel was, the app gets its clicks, and its keys although the tree had them.
    assert!(!ui.overlay.owns_pointer(PANEL_X + 150.0) && !ui.overlay.on_grip(PANEL_X));
    assert!(
        !ui.overlay
            .pressed(Some(&ui.frame), PANEL_X + 150.0, row_y(1))
    );
    assert!(!ui.key(NamedKey::ArrowUp));

    // In its own window the panel starts at the left edge and has its keys.
    let size = (400.0, 500.0);
    let draw = |ui: &mut Ui| {
        let mut arena = UiArena::default();
        let root = ui.overlay.draw_panel_window(&mut arena, &ui.frame, size);
        compute_layout(&mut arena, root, size.0, size.1, &mut ui.engine).expect("layout");
        arena.nodes[arena.nodes[root].children[0]].computed_bounds
    };
    let panel = draw(&mut ui);
    assert_eq!((panel.x, panel.width, panel.height), (0.0, size.0, size.1));
    ui.overlay.press_panel(150.0, row_y(1));
    assert_eq!(ui.selected().as_deref(), Some("Sidebar"));
    assert!(ui.overlay.key(NamedKey::ArrowDown, true));
    assert_eq!(ui.selected().as_deref(), Some("Item"));

    // Back in the app it has the width it had before.
    ui.draw();
    ui.switch(5);
    assert!(!ui.overlay.is_detached());
    assert!(ui.overlay.owns_pointer(PANEL_X) && !ui.overlay.owns_pointer(PANEL_X - 9.0));
    ui.overlay.close_panel();
    assert!(!ui.overlay.owns_pointer(PANEL_X));
}
