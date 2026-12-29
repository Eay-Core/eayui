use super::*;
use eayui_core::{EayApp, InputEvent, Message, PointerButton, TestHarness, text};

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Msg {
    Swipe(i8),
}
impl Message for Msg {}

struct App {
    theme: EayTheme,
    owned: bool,
    only_right: bool,
    index: usize,
    swipes: Vec<i8>,
}

impl EayApp for App {
    type Msg = Msg;

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn update(&mut self, Msg::Swipe(side): Msg) {
        self.swipes.push(side);
        self.index += 1;
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let cards: Vec<_> = (0..4)
            .map(|i| {
                let label = text(arena, format!("card {i}"), theme.colors.text, 14.0);
                div().p(20.0).w_full().h_full().child(label).build(arena)
            })
            .collect();
        let mut deck = SwipeDeck::new(1).children(cards).size(200.0, 200.0);
        if !self.owned {
            deck = deck.index(self.index).on_right(Msg::Swipe(1));
            if !self.only_right {
                deck = deck.on_left(Msg::Swipe(-1));
            }
        }
        let deck = deck.build(arena, theme);
        div().col().p(200.0).items_start().child(deck).build(arena)
    }
}

fn harness(owned: bool, only_right: bool) -> TestHarness<App> {
    let mut h = TestHarness::with_size(
        App {
            theme: EayTheme::dark(),
            owned,
            only_right,
            index: 0,
            swipes: Vec::new(),
        },
        800.0,
        800.0,
    );
    h.render();
    h
}

const BUTTON: PointerButton = PointerButton::Left;

fn grab(h: &mut TestHarness<App>, dx: f32) {
    h.send(InputEvent::PointerMove { x: 300.0, y: 300.0 });
    h.send(InputEvent::PointerDown { button: BUTTON });
    h.send(InputEvent::PointerMove {
        x: 300.0 + dx,
        y: 300.0,
    });
}

fn release(h: &mut TestHarness<App>) {
    h.send(InputEvent::PointerUp { button: BUTTON });
}

fn shift(h: &TestHarness<App>, label: &str) -> f32 {
    let id = h.find_by_label(label).expect(label);
    h.arena().nodes[id].style.translate_x
}

/// Sideways shift of the card that holds `words`.
fn card_shift(h: &TestHarness<App>, words: &str) -> f32 {
    let arena = h.arena();
    let label = h.find_by_label(words).expect(words);
    let parent = |child| {
        arena
            .nodes
            .iter()
            .position(|n| n.children.contains(&child))
            .expect("parent")
    };
    arena.nodes[parent(parent(label))].style.translate_x
}

#[test]
fn swipe_style_should_follow_the_theme_and_overrides() {
    let theme = EayTheme::dark();
    let s = resolve_swipe_deck_style(&theme, SwipeDeckStyle::default());
    assert_eq!(
        (s.bg, s.right),
        (theme.colors.elevated, theme.colors.success)
    );
    let over = SwipeDeckStyle {
        radius: Some(3.0),
        ..Default::default()
    };
    assert_eq!(resolve_swipe_deck_style(&theme, over).radius, 3.0);
}

#[test]
fn swipe_side_should_need_the_threshold() {
    assert_eq!(swipe_side(60.0, 200.0, 0.35), None);
    assert_eq!(swipe_side(80.0, 200.0, 0.35), Some(SwipeSide::Right));
    assert_eq!(swipe_side(-80.0, 200.0, 0.35), Some(SwipeSide::Left));
}

#[test]
fn a_short_drag_should_spring_back_and_a_long_one_should_swipe() {
    let mut h = harness(true, false);
    grab(&mut h, 40.0);
    assert_eq!(shift(&h, "Card 1 of 4"), 40.0);
    release(&mut h);
    h.advance(2.0);
    assert_eq!(shift(&h, "Card 1 of 4"), 0.0);

    grab(&mut h, -120.0);
    release(&mut h);
    h.advance(0.1);
    assert!(h.find_by_label("Card 2 of 4").is_some());
    assert!(card_shift(&h, "card 0") < -120.0);

    h.advance(1.0);
    assert!(h.click("Keep"));
    h.advance(0.1);
    assert!(h.find_by_label("Card 3 of 4").is_some());
    assert!(card_shift(&h, "card 1") > 0.0);
}

#[test]
fn a_controlled_deck_should_report_the_side_and_resist_a_closed_one() {
    let mut h = harness(false, false);
    grab(&mut h, 120.0);
    release(&mut h);
    h.advance(1.0);
    assert!(h.click("Skip"));
    h.advance(0.1);
    assert_eq!(h.app().swipes, [1, -1]);
    assert!(card_shift(&h, "card 1") < 0.0);

    let mut h = harness(false, true);
    grab(&mut h, -150.0);
    assert!(shift(&h, "Card 1 of 4") > -40.0);
    release(&mut h);
    assert!(h.app().swipes.is_empty());
}

#[test]
fn an_empty_or_finished_deck_should_build() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    SwipeDeck::new(1).build(&mut arena, &theme);
    let card = div().build(&mut arena);
    let deck = SwipeDeck::new(2)
        .children([card])
        .index(5)
        .build(&mut arena, &theme);
    let stack = arena.nodes[deck].children[0];
    assert!(arena.nodes[stack].children.is_empty());
}
