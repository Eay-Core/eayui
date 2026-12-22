//! Integration tests for rich-text paragraphs with links (#254) and selectable static text (#255).

use eayui_components::ui;
use eayui_core::layout::compute_layout;
use eayui_core::renderer::{FrameDrawList, collect_instances};
use eayui_core::text::TextEngine;
use eayui_core::{
    EayApp, EayTheme, FontFamily, FontWeight, InputEvent, NamedKey, NodeId, PointerButton, Rgba,
    TestHarness, TextSpan, UiArena,
};

fn draw_list(arena: &mut UiArena, root: NodeId, width: f32, height: f32) -> FrameDrawList {
    let mut text = TextEngine::new();
    compute_layout(arena, root, width, height, &mut text).unwrap();
    let mut list = FrameDrawList::default();
    collect_instances(arena, root, arena.scale_factor, &mut text, &mut list);
    list
}

#[test]
fn rich_text_applies_per_span_colour_and_underline() {
    let theme = EayTheme::default();
    let red = Rgba::rgba8(220, 38, 38, 255);
    let blue = Rgba::rgba8(37, 99, 235, 255);
    let mut arena = UiArena::default();
    let root = ui!(&mut arena, &theme =>
        Column(w: 300.0, children: [
            Rich([
                TextSpan::new("Plain ").color(red),
                TextSpan::new("Link").color(blue).bold().underline(),
                TextSpan::new(" code").family(FontFamily::Mono).italic(),
            ])
        ])
    );
    let list = draw_list(&mut arena, root, 300.0, 100.0);
    assert!(list.glyphs.iter().any(|g| g.color == red.to_array()));
    assert!(list.glyphs.iter().any(|g| g.color == blue.to_array()));
    // Exactly one underline rect for the single underlined span ("Link"), coloured blue.
    let blue_rects = list
        .rects
        .iter()
        .filter(|r| r.fill_color == blue.to_array())
        .count();
    assert_eq!(blue_rects, 1, "only the underlined span draws a bar");
}

#[test]
fn rich_text_wraps_and_truncates_with_max_lines() {
    let theme = EayTheme::default();
    let spans = vec![
        TextSpan::new("alpha beta gamma delta ").bold(),
        TextSpan::new("epsilon zeta eta theta iota kappa lambda mu"),
    ];

    let mut arena = UiArena::default();
    let full = ui!(&mut arena, &theme => Column(w: 120.0, children: [Rich(spans.clone())]));
    let full_glyphs = draw_list(&mut arena, full, 120.0, 400.0).glyphs.len();
    let full_h = arena.nodes[arena.nodes[full].children[0]]
        .computed_bounds
        .height;

    let mut arena = UiArena::default();
    let cut = ui!(&mut arena, &theme =>
        Column(w: 120.0, children: [Rich(spans, max_lines: 2)])
    );
    let cut_glyphs = draw_list(&mut arena, cut, 120.0, 400.0).glyphs.len();
    let cut_h = arena.nodes[arena.nodes[cut].children[0]]
        .computed_bounds
        .height;

    assert!(
        cut_h < full_h,
        "limited rich text is shorter: {cut_h} < {full_h}"
    );
    assert!(
        cut_glyphs < full_glyphs,
        "limited rich text emits fewer glyphs"
    );
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Msg {
    OpenDocs,
    OpenApi,
}

impl eayui_core::Message for Msg {}

struct RichAndSelectableApp {
    clicks: Vec<Msg>,
    theme: EayTheme,
}

impl EayApp for RichAndSelectableApp {
    type Msg = Msg;

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn update(&mut self, msg: Msg) {
        self.clicks.push(msg);
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let primary = theme.colors.accent;
        ui!(arena, theme =>
            Column(w: 300.0, gap: 12.0, children: [
                Rich([
                    TextSpan::new("Visit "),
                    TextSpan::link("the documentation", primary, Msg::OpenDocs),
                    TextSpan::new(" or "),
                    TextSpan::link("API reference", primary, Msg::OpenApi),
                ]),
                Text("Hello selectable world", selectable),
            ])
        )
    }
}

#[test]
fn clicking_a_rich_text_link_dispatches_its_action() {
    let mut harness = TestHarness::with_size(
        RichAndSelectableApp {
            clicks: Vec::new(),
            theme: EayTheme::default(),
        },
        300.0,
        200.0,
    );
    harness.render();

    // Plain prefix "Visit " is at x ~ 10, y ~ 8 -> not a link.
    harness.click_at(10.0, 8.0);
    assert!(
        harness.app().clicks.is_empty(),
        "plain span is not clickable"
    );

    // Link "the documentation" starts right after "Visit " (~38px..140px).
    harness.click_at(70.0, 8.0);
    assert_eq!(harness.app().clicks, vec![Msg::OpenDocs]);
}

fn primary_mod() -> eayui_core::ModifiersState {
    #[cfg(target_os = "macos")]
    {
        eayui_core::ModifiersState::SUPER
    }
    #[cfg(not(target_os = "macos"))]
    {
        eayui_core::ModifiersState::CONTROL
    }
}

#[test]
fn selectable_static_text_copies_and_blocks_edits() {
    let mut harness = TestHarness::with_size(
        RichAndSelectableApp {
            clicks: Vec::new(),
            theme: EayTheme::default(),
        },
        300.0,
        200.0,
    );
    harness.render();

    // Find the selectable text node bounds (second child of root column).
    let root = harness.arena().root_node.unwrap();
    let sel_node = harness.arena().nodes[root].children[1];
    let b = harness.node_bounds(sel_node).unwrap();

    // Click inside the selectable text, select all (Cmd/Ctrl+A), copy (Cmd/Ctrl+C).
    harness.click_at(b.x + 12.0, b.y + b.height * 0.5);
    harness.press_shortcut("a", primary_mod());
    harness.press_shortcut("c", primary_mod());
    assert_eq!(harness.clipboard(), "Hello selectable world");

    // Read-only: typing and Backspace must not alter the text.
    harness.type_text("MUTATED");
    harness.press_key(NamedKey::Backspace);
    harness.press_shortcut("a", primary_mod());
    harness.press_shortcut("c", primary_mod());
    assert_eq!(
        harness.clipboard(),
        "Hello selectable world",
        "selectable text is read-only"
    );

    // Double-click on the first word ("Hello") selects and copies just that word.
    harness.advance(1.0);
    let wx = b.x + 12.0;
    let wy = b.y + b.height * 0.5;
    harness.send(InputEvent::PointerMove { x: wx, y: wy });
    harness.send(InputEvent::PointerDown {
        button: PointerButton::Left,
    });
    harness.send(InputEvent::PointerUp {
        button: PointerButton::Left,
    });
    harness.send(InputEvent::PointerDown {
        button: PointerButton::Left,
    });
    harness.send(InputEvent::PointerUp {
        button: PointerButton::Left,
    });
    harness.press_shortcut("c", primary_mod());
    assert_eq!(harness.clipboard(), "Hello");
}

#[test]
fn rich_text_font_weight_size_and_family_measure_cleanly() {
    let mut te = TextEngine::new();
    let small = vec![TextSpan::new("Hello").size(12.0)];
    let large = vec![TextSpan::new("Hello").size(24.0).weight(FontWeight::Bold)];
    let (sw, sh) = te.measure_rich_text(&small, 12.0, None, Default::default());
    let (lw, lh) = te.measure_rich_text(&large, 12.0, None, Default::default());
    assert!(
        lw > sw && lh > sh,
        "larger bold span measures bigger: ({lw},{lh}) vs ({sw},{sh})"
    );
}
