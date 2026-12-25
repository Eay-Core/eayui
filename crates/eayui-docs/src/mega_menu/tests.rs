use super::*;
use crate::Route;
use crate::blocks::catalog::BlockCategory;
use eayui_core::{InputEvent, TestHarness};

fn harness() -> TestHarness<DocsApp> {
    let mut h = TestHarness::with_size(DocsApp::new(Route::Docs), 1440.0, 900.0);
    h.advance(0.5);
    h
}

/// Runs frame by frame, as the app does, until every move has ended.
fn settle(h: &mut TestHarness<DocsApp>) {
    for _ in 0..45 {
        h.advance(0.016);
    }
}

fn hover(h: &mut TestHarness<DocsApp>, i: u64) {
    let b = h.arena().tracked_bounds(TRIGGER + i).unwrap();
    point(h, b.x + b.width * 0.5, b.y + b.height * 0.5);
}

fn point(h: &mut TestHarness<DocsApp>, x: f32, y: f32) {
    h.send(InputEvent::PointerMove { x, y });
    h.render();
}

fn panel(h: &TestHarness<DocsApp>) -> f32 {
    h.arena().tracked_bounds(PANEL).map_or(0.0, |b| b.height)
}

#[test]
fn hovering_a_link_grows_the_panel_and_leaving_shrinks_it() {
    let mut h = harness();
    assert_eq!(panel(&h), 0.0);
    hover(&mut h, 1);
    h.advance(0.05);
    let early = panel(&h);
    settle(&mut h);
    let full = panel(&h);
    assert!(
        early > 0.0 && early < full && full > 200.0,
        "{early} {full}"
    );
    // Into the panel: it stays. Another link: it goes to that size without closing.
    point(&mut h, 700.0, 200.0);
    settle(&mut h);
    assert_eq!(panel(&h), full);
    hover(&mut h, 0);
    for _ in 0..40 {
        h.advance(0.016);
        assert!(panel(&h) > 150.0);
    }
    assert_eq!(h.app().mega.get().open, Some(0));
    point(&mut h, 700.0, 850.0);
    settle(&mut h);
    assert_eq!((h.app().mega.get().open, panel(&h)), (None, 0.0));
}

#[test]
fn the_pointer_cannot_outrun_the_growing_panel() {
    let mut h = harness();
    hover(&mut h, 2);
    h.advance(0.03);
    point(&mut h, 700.0, 240.0);
    settle(&mut h);
    assert_eq!(h.app().mega.get().open, Some(2));
}

#[test]
fn a_click_goes_to_the_page_and_closes_the_menu() {
    let mut h = harness();
    hover(&mut h, 1);
    settle(&mut h);
    assert!(h.click("Charts"));
    settle(&mut h);
    assert_eq!(h.app().route, Route::Charts);
    assert_eq!(panel(&h), 0.0);
    hover(&mut h, 2);
    settle(&mut h);
    assert!(h.click("Forms"));
    assert_eq!(h.app().route, Route::Blocks);
    assert_eq!(h.app().blocks.filter_category, Some(BlockCategory::Forms));
}

#[test]
fn a_tap_opens_the_menu_and_a_second_one_its_page() {
    let mut h = harness();
    let b = h.arena().tracked_bounds(TRIGGER + 3).unwrap();
    let (x, y) = (b.x + b.width * 0.5, b.y + b.height * 0.5);
    h.touch_tap(x, y);
    settle(&mut h);
    assert_eq!((h.app().route, panel(&h) > 100.0), (Route::Docs, true));
    h.touch_tap(x, y);
    settle(&mut h);
    assert_eq!((h.app().route, panel(&h)), (Route::Themes, 0.0));
    h.touch_tap(x, y);
    settle(&mut h);
    h.touch_tap(700.0, 850.0);
    settle(&mut h);
    assert_eq!(panel(&h), 0.0);
}

#[test]
fn the_keyboard_opens_a_menu_and_goes_into_it() {
    let mut h = harness();
    let link = Action::from(Msg::MegaLink(1)).id();
    for _ in 0..12 {
        h.press_key(NamedKey::Tab);
        if h.arena().focused_action() == Some(link) {
            break;
        }
    }
    settle(&mut h);
    assert_eq!(h.app().mega.get().open, Some(1));
    // The harness has no arrow keys, so follow the binding by hand.
    let down = h.arena().focus_key_binding(NamedKey::ArrowDown);
    let button = Action::from(Msg::MegaOpen(1)).id();
    assert!(down.is_some());
    h.arena_mut().set_keyboard_focus_action(Some(button));
    h.arena_mut().set_keyboard_focus_visible(true);
    h.press_key(NamedKey::Tab);
    settle(&mut h);
    assert_eq!(h.app().mega.get().open, Some(1));
    h.press_key(NamedKey::Escape);
    settle(&mut h);
    assert_eq!(panel(&h), 0.0);
}

#[test]
fn narrow_viewports_have_a_sheet_with_every_menu() {
    let mut h = TestHarness::with_size(DocsApp::new(Route::Docs), 390.0, 844.0);
    h.advance(0.5);
    let shows = |h: &TestHarness<DocsApp>, s: &str| h.texts().iter().any(|t| t == s);
    assert!(h.arena().tracked_bounds(TRIGGER).is_none());
    // The page behind has some of the same words, but not as buttons.
    let tap = |h: &mut TestHarness<DocsApp>, label: &str| {
        let id = h.find_by_role_and_label(AccessRole::Button, label).unwrap();
        let b = h.node_bounds(id).unwrap();
        h.touch_tap(b.x + b.width * 0.5, b.y + b.height * 0.5);
        settle(h);
    };
    tap(&mut h, "Menu");
    assert!(shows(&h, "Components") && shows(&h, "Liquid glass"));
    assert!(!shows(&h, "Charts"));
    tap(&mut h, "Components");
    assert!(shows(&h, "Charts"));
    // One part at a time.
    tap(&mut h, "Design");
    assert!(shows(&h, "Motion") && !shows(&h, "Charts"));
    let id = h
        .find_by_role_and_label(AccessRole::Link, "Motion")
        .unwrap();
    let b = h.node_bounds(id).unwrap();
    h.touch_tap(b.x + b.width * 0.5, b.y + b.height * 0.5);
    settle(&mut h);
    assert_eq!(
        (h.app().route, h.app().mega.get().sheet),
        (Route::Motion, 0.0)
    );
}

#[test]
fn medium_viewports_keep_the_links() {
    let mut h = TestHarness::with_size(DocsApp::new(Route::Docs), 768.0, 900.0);
    h.advance(0.5);
    let last = h.arena().tracked_bounds(TRIGGER + 3).unwrap();
    assert!(last.x + last.width < 560.0, "{last:?}");
    hover(&mut h, 1);
    settle(&mut h);
    assert!(panel(&h) > 200.0);
}
