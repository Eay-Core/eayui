use super::*;
use eayui_core::element::NodeKind;
use eayui_core::{EayApp, Message, NamedKey, Rect, TestHarness, UiNode, text};

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Msg {
    Toggle,
    Inside,
}
impl Message for Msg {}

struct App {
    theme: EayTheme,
    open: bool,
    rows: usize,
    pill: f32,
    anchor: IslandAnchor,
    inside: usize,
}

impl EayApp for App {
    type Msg = Msg;

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Toggle => self.open = !self.open,
            Msg::Inside => self.inside += 1,
        }
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let pill = div().w(self.pill).h(32.0).shrink_0().build(arena);
        let words = "Several words that need more than one line in a panel this wide";
        let rows: Vec<_> = (0..self.rows)
            .map(|_| div().h(40.0).shrink_0().build(arena))
            .collect();
        let button = div()
            .w(80.0)
            .h(20.0)
            .on_click(Msg::Inside)
            .accessible(Accessible::new(AccessRole::Button, "Inside"))
            .build(arena);
        let words = text(arena, words, theme.colors.text, 14.0);
        let panel = div().col().child(button).child(words).children(rows);
        let panel = panel.build(arena);
        let island = Island::new(pill, panel)
            .open(self.open)
            .width(300.0)
            .max_height(200.0)
            .anchor(self.anchor)
            .label("Player")
            .on_toggle(Msg::Toggle)
            .build(arena, theme);
        div()
            .row()
            .w_full()
            .justify_center()
            .items_start()
            .child(island)
            .build(arena)
    }
}

fn harness(open: bool, rows: usize) -> TestHarness<App> {
    let app = App {
        theme: EayTheme::dark(),
        open,
        rows,
        pill: 120.0,
        anchor: IslandAnchor::Top,
        inside: 0,
    };
    let mut h = TestHarness::with_size(app, 800.0, 600.0);
    h.render();
    h
}

/// Runs for `secs`, frame by frame.
fn run(h: &mut TestHarness<App>, secs: f32) {
    for _ in 0..(secs * 60.0).ceil().max(1.0) as usize {
        h.advance(1.0 / 60.0);
    }
}

fn surface(h: &TestHarness<App>) -> Rect {
    let id = h.find_by_label("Player").expect("island");
    h.node_bounds(id).expect("bounds")
}

fn size(h: &TestHarness<App>) -> (f32, f32) {
    let b = surface(h);
    (b.width, b.height)
}

fn words_height(h: &TestHarness<App>) -> Option<f32> {
    let arena = h.arena();
    let text = |n: &&UiNode| matches!(n.kind, NodeKind::Text { .. });
    let bounds = arena.nodes.iter().find(text)?.computed_bounds;
    (bounds.width > 0.0).then_some(bounds.height)
}

fn close_to(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 0.6 && (a.1 - b.1).abs() < 0.6
}

#[test]
fn it_shows_its_content_at_once_and_grows_without_wrapping_again() {
    let mut h = harness(false, 1);
    assert_eq!(size(&h), (120.0, 32.0), "right on the first frame");
    run(&mut h, 0.5);
    assert_eq!(size(&h), (120.0, 32.0));

    h.app_mut().open = true;
    let (mut last, mut heights) = (120.0, vec![]);
    for _ in 0..8 {
        run(&mut h, 1.0 / 60.0);
        let (width, _) = size(&h);
        assert!(width >= last, "no jump back: {width} after {last}");
        last = width;
        heights.extend(words_height(&h));
    }
    assert!((130.0..299.0).contains(&last), "still moving: {last}");
    run(&mut h, 2.0);
    let open = size(&h);
    assert_eq!(open.0, 300.0);
    assert!(
        (90.0..110.0).contains(&open.1),
        "button, text and a row: {open:?}"
    );
    heights.extend(words_height(&h));
    assert!(heights.windows(2).all(|w| w[0] == w[1]), "{heights:?}");

    let h = harness(true, 1);
    assert_eq!(size(&h), open, "an island that starts open does not grow");
}

#[test]
fn turning_back_half_way_keeps_the_speed() {
    let mut h = harness(false, 1);
    h.app_mut().open = true;
    run(&mut h, 0.1);
    let before = size(&h).0;
    h.app_mut().open = false;
    run(&mut h, 1.0 / 120.0);
    assert!(size(&h).0 > before, "still opening for a moment");
    run(&mut h, 2.0);
    assert_eq!(size(&h), (120.0, 32.0));
}

#[test]
fn the_open_height_follows_the_content_and_then_scrolls() {
    let mut h = harness(true, 1);
    run(&mut h, 1.0);
    let one = size(&h).1;
    h.app_mut().rows = 2;
    run(&mut h, 0.1);
    let moving = size(&h).1;
    assert!(moving > one && moving < one + 40.0, "{one} {moving}");
    run(&mut h, 2.0);
    assert!(close_to(size(&h), (300.0, one + 40.0)));

    h.app_mut().rows = 9;
    run(&mut h, 2.0);
    assert!(close_to(size(&h), (300.0, 200.0)));
    let scrolls = h.arena().nodes.iter().any(|n| n.max_scroll_y > 100.0);
    assert!(scrolls, "the rest can be scrolled to");
}

#[test]
fn the_closed_size_follows_the_content_too() {
    let mut h = harness(false, 1);
    h.app_mut().pill = 180.0;
    run(&mut h, 2.0);
    assert!(close_to(size(&h), (180.0, 32.0)));
}

#[test]
fn clicks_escape_and_screen_readers_open_and_close_it() {
    let mut h = harness(false, 1);
    let expanded = |h: &TestHarness<App>| {
        let id = h.find_by_label("Player").expect("island");
        let info = h.arena().accessible(id).expect("info");
        (info.role, info.expanded)
    };
    assert_eq!(expanded(&h), (AccessRole::Button, Some(false)));
    h.arena_mut().rebuild_focus_order();
    assert_eq!(h.arena().focus_order.len(), 1, "the content is not there");
    h.press_key(NamedKey::Escape);
    assert!(!h.app().open, "Escape does not open it");

    h.press_key(NamedKey::Tab);
    h.press_key(NamedKey::Enter);
    run(&mut h, 2.0);
    assert!(h.app().open);
    assert_eq!(expanded(&h), (AccessRole::Group, Some(true)));

    let b = surface(&h);
    h.click_at(b.x + b.width - 4.0, b.y + b.height - 4.0);
    assert!(h.app().open, "a click next to the controls does nothing");
    h.press_key(NamedKey::Tab);
    h.press_key(NamedKey::Enter);
    assert_eq!(h.app().inside, 1, "Tab goes on into the content");

    let button = h.find_by_label("Inside").and_then(|id| h.node_bounds(id));
    let button = button.expect("bounds");
    h.press_key(NamedKey::Escape);
    assert!(!h.app().open);
    run(&mut h, 0.02);
    h.click_at(button.x + 40.0, button.y + 10.0);
    assert_eq!(
        h.app().inside,
        1,
        "the content that fades out is not clicked"
    );
    assert!(h.app().open, "the click opens it again");
}

#[test]
fn it_stays_at_its_edge_with_square_corners_there() {
    for anchor in [
        IslandAnchor::Top,
        IslandAnchor::Bottom,
        IslandAnchor::Center,
    ] {
        let mut h = harness(false, 1);
        h.app_mut().anchor = anchor;
        h.app_mut().open = true;
        run(&mut h, 0.12);
        let id = h.find_by_label("Player").expect("island");
        let radii = h.arena().nodes[id].style.radii;
        let (top, bottom) = (radii.top_left, radii.bottom_right);
        let button = h.find_by_label("Inside").and_then(|id| h.node_bounds(id));
        let (island, button) = (surface(&h), button.expect("bounds"));
        match anchor {
            IslandAnchor::Top => {
                assert!(top == 0.0 && bottom > 0.0);
                assert!((button.y - island.y).abs() < 0.1);
            }
            IslandAnchor::Bottom => {
                assert!(top > 0.0 && bottom == 0.0);
                assert!(button.y < island.y, "its end is at the edge");
            }
            IslandAnchor::Center => assert!(top > 0.0 && top == bottom),
        }
    }
}

#[test]
fn reduced_motion_switches_at_once() {
    let mut h = harness(false, 1);
    h.arena_mut().reduced_motion = true;
    h.app_mut().open = true;
    run(&mut h, 1.0 / 60.0);
    run(&mut h, 1.0 / 60.0);
    assert_eq!(size(&h).0, 300.0);
    h.app_mut().open = false;
    run(&mut h, 1.0 / 60.0);
    assert_eq!(size(&h), (120.0, 32.0));
}

#[test]
fn long_text_in_a_padded_panel_leaves_no_empty_space() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let mut engine = eayui_core::text::TextEngine::new();
    let mut heights = (0.0, 0.0);
    for _ in 0..3 {
        arena.clear();
        let words = "182 of 284 crates, about a minute left and some more words so that it wraps";
        let words = text(&mut arena, words, theme.colors.text, 12.0);
        let button = crate::Button::new("Hide").build(&mut arena, &theme);
        let bar = crate::ProgressBar::new(268.0, 0.6).build(&mut arena, &theme);
        let panel = div().col().gap(12.0).p(16.0).children([words, bar, button]);
        let panel = panel.build(&mut arena);
        let pill = div().w(100.0).h(32.0).build(&mut arena);
        let island = Island::new(pill, panel).open(true).width(300.0);
        let island = island.build(&mut arena, &theme);
        let root = div().row().w(800.0).h(210.0).items_start().child(island);
        let root = root.build(&mut arena);
        eayui_core::layout::compute_layout(&mut arena, root, 800.0, 210.0, &mut engine)
            .expect("layout");
        let bounds = |id: NodeId| arena.nodes[id].computed_bounds;
        let end = bounds(button).y + bounds(button).height + 16.0;
        heights = (bounds(island).height, end - bounds(island).y);
    }
    assert!((heights.0 - heights.1).abs() < 0.6, "{heights:?}");
}
