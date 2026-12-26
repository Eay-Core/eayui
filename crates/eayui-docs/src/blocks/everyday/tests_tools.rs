//! Tests of the blocks for models, code, boards and tables.

use super::tests::{One, begins, open, shows, tap};
use eayui_core::{InputEvent, PointerButton, TestHarness, element::NodeKind};
use winit::keyboard::NamedKey;

/// Lets `secs` pass in small steps.
fn wait(h: &mut TestHarness<One>, secs: f32) {
    for _ in 0..(secs * 10.0) as usize {
        h.advance(0.1);
    }
}

#[test]
fn the_models_stay_unnamed_until_you_chose() {
    let mut h = open(420);
    assert!(shows(&h, "Answer A") && !shows(&h, "Harbour 2"));
    for (vote, next) in [
        ("A is better", "Next question"),
        ("Just as good", "Next question"),
        ("B is better", "See the result"),
    ] {
        wait(&mut h, 6.0);
        tap(&mut h, vote);
        assert!(shows(&h, "Harbour 2") && shows(&h, "Lantern mini"));
        tap(&mut h, next);
    }
    // The last one had the models the other way round.
    assert!(shows(&h, "You prefer Harbour 2"));
    assert!(begins(&h, "Harbour 2 was better 2 times"));
    tap(&mut h, "Ask again");
    assert!(shows(&h, "Question 1 of 3") && shows(&h, "writing"));
}

#[test]
fn a_letter_promises_no_money_that_was_refused() {
    let mut h = open(421);
    wait(&mut h, 3.0);
    assert!(shows(&h, "Give €48.00 back to Nora Lind?"));
    tap(&mut h, "No: Give money back");
    assert!(shows(
        &h,
        "“Sorry about the scratch! We will send you a new shade.”"
    ));
    tap(&mut h, "Allow");
    wait(&mut h, 1.5);
    tap(&mut h, "Allow");
    wait(&mut h, 1.5);
    assert!(begins(&h, "4 of 5 steps done"));
    tap(&mut h, "Start again");
    wait(&mut h, 3.0);
    assert!(shows(&h, "Give €48.00 back to Nora Lind?"));
}

#[test]
fn no_more_goes_back_than_was_paid() {
    let mut h = open(421);
    wait(&mut h, 3.0);
    tap(&mut h, "Change it");
    tap(&mut h, "Amount in euros");
    h.press_key(NamedKey::Home);
    h.type_text("9");
    h.advance(0.1);
    assert!(shows(&h, "Give that back to Nora Lind?"), "948 is too much");
    h.press_key(NamedKey::Backspace);
    h.type_text("1");
    h.press_key(NamedKey::Delete);
    h.advance(0.1);
    tap(&mut h, "Allow");
    wait(&mut h, 1.5);
    assert!(begins(&h, "“Sorry about the scratch! €18.00"));
}

/// Drags `from` onto the node called `to`.
fn drag(h: &mut TestHarness<One>, from: &str, to: &str) {
    let middle = |h: &TestHarness<One>, label: &str| {
        let nodes = &h.arena().nodes;
        let node = nodes
            .iter()
            .find(|n| matches!(&n.kind, NodeKind::Text { content, .. } if content == label));
        let b = node.expect("the text").computed_bounds;
        (b.x + b.width / 2.0, b.y + b.height / 2.0)
    };
    let (x, y) = middle(h, from);
    let to = middle(h, to);
    h.send(InputEvent::PointerMove { x, y });
    h.send(InputEvent::PointerDown {
        button: PointerButton::Left,
    });
    h.send(InputEvent::PointerMove {
        x: (x + to.0) / 2.0,
        y: to.1,
    });
    h.advance(0.05);
    h.send(InputEvent::PointerMove { x: to.0, y: to.1 });
    h.advance(0.05);
    h.send(InputEvent::PointerUp {
        button: PointerButton::Left,
    });
    h.advance(0.1);
}

#[test]
fn a_full_column_gives_the_card_back() {
    let mut h = open(422);
    let (making, checking) = ("1 of 2", "1 of 1");
    assert!(shows(&h, "2 of 2") && shows(&h, checking));
    drag(&mut h, "Glaze for the moss shade", "Making");
    assert!(shows(&h, "2 of 2"), "there is no room for a third");
    drag(&mut h, "Test the dimmer at 110 V", "Done");
    assert!(shows(&h, "0 of 1"));
    tap(&mut h, "Cable in two lengths: to Checking");
    assert!(shows(&h, making) && shows(&h, checking));
    drag(&mut h, "Glaze for the moss shade", "Making");
    assert!(shows(&h, "2 of 2"));
}

#[test]
fn the_file_has_only_the_pieces_that_were_taken() {
    let mut h = open(423);
    tap(&mut h, "Take everything");
    assert!(shows(&h, "+8") && shows(&h, "−4"));
    tap(&mut h, "Print the sum: old");
    tap(&mut h, "Result");
    assert!(shows(&h, "    if sum >= FREE { 0 } else { 6 }"));
    assert!(!begins(&h, "    println!"));
    tap(&mut h, "Save the file");
    assert!(shows(
        &h,
        "2 of 3 pieces taken: 7 lines more, 4 lines less."
    ));
    tap(&mut h, "Read it again");
    assert!(shows(&h, "3 pieces are still open."));
}

#[test]
fn a_page_is_ready_sooner_without_the_waits_it_does_not_need() {
    let mut h = open(424);
    assert!(shows(&h, "Ready after 1,365 ms"));
    tap(&mut h, "Do not wait for api/orders");
    assert!(shows(&h, "Ready after 970 ms") && shows(&h, "395 ms sooner than before."));
}

#[test]
fn folding_and_grouping_never_lose_a_row() {
    let mut h = open(425);
    let total = |h: &TestHarness<One>| shows(h, "155") && shows(h, "13,861");
    assert!(total(&h) && shows(&h, "12 rows in 4 groups"));
    tap(&mut h, "Osaka, 3 rows, 3,727 euros");
    assert!(shows(&h, "1,199"), "Oslo stays open");
    assert!(!shows(&h, "2,196") && total(&h));
    tap(&mut h, "Sort by Name");
    assert!(!shows(&h, "2,196"), "the same group stays folded");
    tap(&mut h, "By lamp");
    assert!(shows(&h, "2,196") && total(&h) && shows(&h, "12 rows in 3 groups"));
    tap(&mut h, "Fold all");
    assert!(!shows(&h, "2,196") && total(&h));
    tap(&mut h, "Unfold all");
    assert!(shows(&h, "2,196"));
}

#[test]
fn a_sentence_falls_with_its_last_source() {
    let mut h = open(426);
    assert!(shows(&h, "Every sentence has a source."));
    tap(&mut h, "Leave out: Lindholm for families");
    assert!(shows(&h, "1 sentence has no source left."), "the kiosk");
    tap(&mut h, "Leave out: Harbour rules");
    assert!(shows(&h, "3 sentences have no source left."));
    tap(&mut h, "Use again: Harbour rules");
    assert!(shows(&h, "1 sentence has no source left."));
}

#[test]
fn every_night_adds_up() {
    let mut h = open(427);
    assert!(shows(&h, "Night to Sunday"));
    tap(&mut h, "Thursday, 5 h 30");
    assert!(shows(&h, "5 h 30") && shows(&h, "0:25") && shows(&h, "7:25"));
}
