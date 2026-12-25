//! The blocks from 387 on.

use super::key;
use super::tests::{begins, open, shows, tap};
use eayui_core::{AccessRole, InputEvent, PointerButton};

#[test]
fn a_job_filter_never_leads_to_a_wrong_count() {
    let mut h = open(387);
    assert!(shows(&h, "All teams 6"));
    tap(&mut h, "Remote only");
    assert!(shows(&h, "All teams 3") && shows(&h, "Workshop 0"));
    tap(&mut h, "Workshop 0");
    assert!(shows(&h, "Nothing here right now"));
}

#[test]
fn an_application_needs_a_name_a_mail_and_a_reason() {
    let mut h = open(388);
    for (missing, place, words) in [
        ("Add your name", "Robin Vale", "Nora"),
        ("Add your email", "robin@mill.lane", "nora@sea.no"),
        ("Tell us why", "One sentence is fine", "Light"),
    ] {
        assert!(shows(&h, missing));
        tap(&mut h, place);
        h.type_text(words);
        h.advance(0.1);
    }
    tap(&mut h, "Send");
    assert!(shows(&h, "We have your letter"));
}

#[test]
fn only_differences_hides_the_rows_all_agree_on() {
    let mut h = open(389);
    assert!(shows(&h, "7 of 8") && shows(&h, "Export everything"));
    tap(&mut h, "Only the differences");
    assert!(shows(&h, "5 of 6") && !shows(&h, "Export everything"));
}

#[test]
fn a_cheap_sheet_costs_less_than_moving() {
    let mut h = open(390);
    assert!(shows(&h, "€2016 less a year"));
    tap(&mut h, "A spreadsheet");
    assert!(shows(&h, "€1080 more a year"));
}

#[test]
fn two_talks_at_one_hour_clash() {
    let mut h = open(391);
    assert!(!shows(&h, "Same hour"));
    tap(&mut h, "Your first wick");
    let marks = h.texts().iter().filter(|t| *t == "Same hour").count();
    assert_eq!(marks, 2);
    tap(&mut h, "Saturday");
    assert!(shows(&h, "Your plan, 3 talks"), "the plan keeps Friday");
}

#[test]
fn an_invoice_adds_up_to_the_cent() {
    let mut h = open(393);
    assert!(shows(&h, "€179.70") && shows(&h, "€37.74") && shows(&h, "€217.44"));
    tap(&mut h, "0%");
    tap(&mut h, "Send invoice");
    assert!(shows(&h, "€179.70 from Harbour Hotel, due in 14 days."));
}

#[test]
fn a_paid_invoice_moves_its_money() {
    let mut h = open(394);
    assert!(shows(&h, "€1305.50") && shows(&h, "€1093.00"));
    tap(&mut h, "Invoice 2036 is paid");
    assert!(shows(&h, "€45.50") && shows(&h, "€2353.00"));
}

#[test]
fn letters_need_a_topic_and_a_whole_address() {
    let mut h = open(395);
    tap(&mut h, "Email");
    h.type_text("nora@sea");
    h.advance(0.1);
    assert!(shows(&h, "Add your email"));
    h.type_text(".no");
    h.advance(0.1);
    tap(&mut h, "Send me these");
    assert!(shows(&h, "Look in your mail"));
}

#[test]
fn friends_bring_you_to_the_front_and_no_further() {
    let mut h = open(396);
    tap(&mut h, "you@example.com");
    h.type_text("nora@sea.no");
    h.advance(0.1);
    tap(&mut h, "Join the line");
    for _ in 0..6 {
        tap(&mut h, "I brought a friend");
    }
    for _ in 0..40 {
        h.advance(0.1);
    }
    assert!(shows(&h, "You are number 1") && shows(&h, "Nobody is in front of you."));
}

#[test]
fn a_friend_is_invited_once() {
    let mut h = open(399);
    for left in ["2 more mails today.", "2 more mails today."] {
        tap(&mut h, "friend@example.com");
        h.type_text("ben@sea.no");
        h.advance(0.1);
        h.click("Invite");
        h.advance(0.1);
        h.advance(0.1);
        assert!(shows(&h, left));
    }
}

#[test]
fn a_chapter_starts_where_it_is_tapped() {
    let mut h = open(401);
    tap(&mut h, "Breath");
    h.advance(0.1);
    assert!(shows(&h, "0:24 of 0:48") && shows(&h, "Slow, and never all of it."));
}

#[test]
fn a_course_goes_on_at_the_first_lesson_not_seen() {
    let mut h = open(402);
    tap(&mut h, "I have seen it");
    assert!(begins(&h, "Lesson 4 of 6") && shows(&h, "3 of 6 lessons"));
    tap(&mut h, "Not seen yet: What you need");
    assert!(begins(&h, "Lesson 1 of 6"));
}

#[test]
fn a_line_and_a_hand_move_the_song() {
    let mut h = open(403);
    let at = |h: &mut eayui_core::TestHarness<super::tests::One>| {
        h.arena_mut().auto_f32(key(403, 1), -1.0)
    };
    h.advance(0.1);
    tap(&mut h, "turn to copper, turn to grey");
    assert_eq!(at(&mut h), 15.0);

    let record = h
        .find_by_role_and_label(AccessRole::Slider, "Copper Windows")
        .expect("record");
    let b = h.node_bounds(record).expect("bounds");
    let (cx, cy, r) = (b.x + b.width * 0.5, b.y + b.height * 0.5, b.width * 0.4);
    let on = |turn: f32| {
        (
            cx + r * turn.to_radians().sin(),
            cy - r * turn.to_radians().cos(),
        )
    };
    let (x, y) = on(0.0);
    h.send(InputEvent::PointerMove { x, y });
    h.send(InputEvent::PointerDown {
        button: PointerButton::Left,
    });
    for step in 1..=9 {
        let (x, y) = on(step as f32 * 10.0);
        h.send(InputEvent::PointerMove { x, y });
        h.advance(0.02);
    }
    h.send(InputEvent::PointerUp {
        button: PointerButton::Left,
    });
    h.advance(0.1);
    // A quarter of a turn is a thirty-second part of the song.
    assert!((at(&mut h) - 16.0).abs() < 0.05, "{}", at(&mut h));

    tap(&mut h, "Play");
    for _ in 0..100 {
        h.advance(0.1);
    }
    assert!((at(&mut h) - 26.0).abs() < 0.5, "{}", at(&mut h));
}

#[test]
fn the_desk_plays_and_stops_with_its_tape() {
    let mut h = open(404);
    assert!(shows(&h, "0:00 of 0:48"));
    tap(&mut h, "Play Rough mix, take 3");
    for _ in 0..12 {
        h.advance(0.1);
    }
    assert!(shows(&h, "0:01 of 0:48"));
    tap(&mut h, "Stop Rough mix, take 3");
    h.advance(0.2);
    h.advance(2.0);
    assert!(shows(&h, "0:01 of 0:48"));
}
