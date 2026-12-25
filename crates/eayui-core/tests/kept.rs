//! State that outlives the app (#312).

use eayui_core::{EayApp, EayTheme, NodeId, TestHarness, UiArena, div, text};

const DRAFT: u64 = 0xD4AF7;
const PASSWORD: u64 = 0x5EC4E7;
const OWNED: u64 = 0x0E4ED;
const SCROLL: u64 = 0x5C011;

#[derive(Default)]
struct App {
    theme: EayTheme,
    page: String,
    heard: Vec<(u64, String)>,
}

impl EayApp for App {
    type Msg = ();

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn save_state(&self) -> Option<String> {
        Some(self.page.clone())
    }

    fn restore_state(&mut self, state: &str) {
        self.page = state.into();
    }

    fn on_field_change(&mut self, field: u64, text: &str) {
        self.heard.push((field, text.into()));
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        // Not kept: like a menu that is open.
        arena.scope("menu", |arena| arena.auto_bool(1, false));
        if self.page == "other" {
            return text(arena, "other", theme.colors.text, 14.0);
        }
        arena.scope("form", |arena| {
            arena.keep_state();
            arena.auto_field(DRAFT, "", Some(|_| true));
            arena.auto_field(PASSWORD, "", None);
            arena.set_auto_field_masked(PASSWORD, true);
            arena.set_auto_field_masked(PASSWORD, false);
            arena.text_field(OWNED, "from the app", None);
            arena.scope("inner", |arena| {
                arena.auto_bool(2, false);
                arena.auto_int(3, 0, 0, 10);
                arena.auto_ratio(4, 0.0);
                arena.auto_f32(5, 0.0);
            });
        });
        assert_eq!(arena.auto_ratio(6, 0.5), 0.5, "outside of the scope again");
        let list = arena.scope("list", |arena| {
            arena.keep_state();
            let tall = div().h(5000.0).shrink(0.0).build(arena);
            div().h(100.0).scroll_y(SCROLL).child(tall).build(arena)
        });
        div().child(list).build(arena)
    }
}

/// Uses every control and scrolls.
fn used() -> TestHarness<App> {
    let mut h = TestHarness::new(App::default());
    for (field, words) in [(DRAFT, "two\nlines \\n"), (PASSWORD, "hunter2")] {
        h.arena_mut().focus_auto_field(field);
        assert!(h.arena_mut().auto_field_insert(words));
    }
    let arena = h.arena_mut();
    for key in [1, 2] {
        arena.auto_state_action(eayui_core::auto_toggle_action(key));
    }
    arena.set_auto_int(3, 7);
    arena.set_auto_ratio(4, 0.25);
    arena.set_auto_ratio(6, 0.5);
    arena.set_auto_f32(5, 240.5);
    arena.set_scroll_offset(SCROLL, 800.0);
    h.render();
    h
}

#[test]
fn kept_parts_should_come_back_and_nothing_else() {
    let saved = used().saved_state();
    assert!(!saved.contains("hunter2"), "a password that was shown once");
    assert!(!saved.contains("from the app"));

    let mut h = TestHarness::restored(App::default(), &saved);
    let arena = h.arena_mut();
    let draft = arena.auto_field(DRAFT, "", None).0;
    assert_eq!(draft, "two\nlines \\n");
    assert_eq!(arena.auto_field(PASSWORD, "", None).0, "");
    assert!(arena.auto_bool(2, false));
    assert!(!arena.auto_bool(1, false), "the menu is closed");
    assert_eq!(arena.auto_int(3, 0, 0, 10), 7);
    assert_eq!(arena.auto_ratio(4, 0.0), 0.25);
    assert_eq!(arena.auto_f32(5, 0.0), 240.5);
    assert_eq!(arena.scroll_offset(SCROLL), 800.0);
    assert_eq!(h.saved_state(), saved, "the third run finds the same");
}

#[test]
fn a_page_that_nobody_opens_should_keep_its_state() {
    let mut first = used();
    first.app_mut().page = "other".into();
    first.render();
    let saved = first.saved_state();

    let mut h = TestHarness::restored(App::default(), &saved);
    assert_eq!(h.app().page, "other");
    h.advance(400.0);
    assert_eq!(h.saved_state(), saved, "longer than idle state lives");
    h.app_mut().page.clear();
    h.render();
    assert_eq!(h.arena().scroll_offset(SCROLL), 800.0);
}

#[test]
fn the_app_should_hear_the_text_that_came_back() {
    let mut h = TestHarness::restored(App::default(), &used().saved_state());
    h.hover_files(1.0, 1.0);
    h.click_at(1.0, 1.0);
    let heard: Vec<_> = h.app().heard.iter().map(|(field, _)| *field).collect();
    assert_eq!(heard, [DRAFT], "once");
}

#[test]
fn nonsense_should_be_left_out() {
    let nonsense = "eayui-state 1\nfloat 5 NaN\nbool 2 maybe\nint 3\nscroll 1 inf\n\n???\ntext x y";
    let mut h = TestHarness::restored(App::default(), nonsense);
    assert_eq!(
        h.arena_mut().auto_f32(5, 1.5),
        0.0,
        "the first value of the view"
    );
    assert!(!h.arena_mut().auto_bool(2, false));
}
