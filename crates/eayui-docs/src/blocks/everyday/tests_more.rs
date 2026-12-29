//! The blocks from 387 on.

use super::key;
use super::tests::{begins, open, shows, tap};
use eayui_core::{AccessRole, InputEvent, PointerButton};
use winit::keyboard::NamedKey;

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

#[test]
fn a_card_with_a_typo_is_not_charged() {
    let mut h = open(405);
    assert!(shows(&h, "16 digits to go"));
    tap(&mut h, "Card number");
    h.type_text("4242 4242 4242 4243");
    h.advance(0.1);
    assert!(shows(&h, "Check the number"));
    h.press_key(NamedKey::Backspace);
    h.type_text("2");
    for (label, words) in [
        ("Name on the card", "Nora Lind"),
        ("Valid until", "1329"),
        ("Security code", "123"),
    ] {
        tap(&mut h, label);
        h.type_text(words);
        h.advance(0.1);
    }
    assert!(shows(&h, "Add the date"), "there is no month 13");
    tap(&mut h, "Valid until");
    for _ in 0..4 {
        h.press_key(NamedKey::Backspace);
    }
    h.type_text("0929");
    h.advance(0.1);
    tap(&mut h, "Pay €173.00");
    assert!(shows(&h, "€173.00 from the card ending in 4242."));
}

#[test]
fn a_keyboard_costs_what_is_on_it() {
    let mut h = open(406);
    assert!(shows(&h, "€129") && !shows(&h, "7"));
    h.arena_mut().auto_state_action(super::toggle(406, 3).id());
    h.arena_mut().auto_state_action(super::toggle(406, 4).id());
    h.advance(0.1);
    tap(&mut h, "Keys: Sky");
    assert!(shows(&h, "€164") && shows(&h, "7"));
    assert!(shows(&h, "Chalk case, sky keys, ember for Return"));
}

#[test]
fn a_late_train_stays_until_it_is_gone() {
    let mut h = open(407);
    let late = "14:07 to OLD BRIDGE, platform 1";
    for _ in 0..2 {
        tap(&mut h, "Five minutes later");
    }
    tap(&mut h, late);
    assert!(shows(&h, "Platform 1, leaves in 2 min"));
    tap(&mut h, "Five minutes later");
    assert!(h.find_by_label(late).is_none() && shows(&h, "Left at 14:13"));
}

#[test]
fn a_round_counts_and_then_comes_a_break() {
    let mut h = open(408);
    assert!(shows(&h, "1 round today"));
    tap(&mut h, "Skip");
    h.advance(0.1);
    assert!(shows(&h, "2 rounds today") && begins(&h, "Stand up"));
    for rounds in ["2 rounds today", "3 rounds today", "3 rounds today"] {
        tap(&mut h, "Skip");
        h.advance(0.1);
        assert!(shows(&h, rounds));
    }
    tap(&mut h, "Skip");
    h.advance(0.1);
    assert!(begins(&h, "Four rounds done"));
}

#[test]
fn the_reminders_are_said_in_words() {
    let mut h = open(409);
    tap(&mut h, "Keep a seat for me");
    tap(&mut h, "One hour before");
    assert!(shows(
        &h,
        "Your seat is kept. We write to you the day before and one hour before."
    ));
}

#[test]
fn an_open_valve_brings_the_pressure_down() {
    let mut h = open(410);
    let wait = |h: &mut eayui_core::TestHarness<super::tests::One>| {
        for _ in 0..80 {
            h.advance(0.1);
        }
    };
    h.arena_mut().set_auto_ratio(key(410, 0), 1.0);
    wait(&mut h);
    assert!(shows(&h, "Too much pressure"));
    h.arena_mut().auto_state_action(super::toggle(410, 1).id());
    wait(&mut h);
    assert!(shows(&h, "Water is low"));
    h.arena_mut().auto_state_action(super::toggle(410, 2).id());
    wait(&mut h);
    assert!(shows(&h, "All is well"));
}

#[test]
fn a_line_in_the_chat_moves_up_and_away() {
    let mut h = open(411);
    tap(&mut h, "Say something");
    h.type_text("Hello from Bergen");
    h.press_key(NamedKey::Enter);
    h.advance(0.1);
    h.advance(0.1);
    assert!(shows(&h, "Hello from Bergen"));
    for _ in 0..240 {
        h.advance(0.1);
    }
    assert!(!shows(&h, "Hello from Bergen"));
}

#[test]
fn what_is_cleaned_away_comes_back() {
    let mut h = open(412);
    assert!(shows(&h, "43.2 GB of 50.0 GB used"));
    tap(&mut h, "Free up 8.7 GB");
    assert!(shows(&h, "34.5 GB of 50.0 GB used"));
    tap(&mut h, "Bring it all back");
    assert!(shows(&h, "43.2 GB of 50.0 GB used"));
}

#[test]
fn a_week_is_shared_once_it_is_right() {
    let mut h = open(413);
    assert!(shows(&h, "2 things to fix") && shows(&h, "Sunday has nobody late"));
    tap(&mut h, "Ben, Wednesday: late");
    assert!(shows(&h, "1 thing to fix"));
    tap(&mut h, "Tomas, Sunday: off");
    tap(&mut h, "Tomas, Sunday: early");
    tap(&mut h, "Share the week");
    assert!(shows(&h, "The week is out"));
}

#[test]
fn each_step_is_painted_when_it_is_needed() {
    let mut h = open(414);
    assert!(shows(&h, "All three steps are done."));
    let painted = |h: &eayui_core::TestHarness<super::tests::One>, steps: u64| {
        let id = eayui_core::ImageId(0xB7_0000 + steps);
        h.arena().images.get(id).is_some()
    };
    assert!(painted(&h, 0) && painted(&h, 7) && !painted(&h, 6));
    h.arena_mut().auto_state_action(super::toggle(414, 1).id());
    h.advance(0.1);
    assert!(painted(&h, 6) && shows(&h, "2 of 3 steps are done."));
}

#[test]
fn a_streak_waits_for_today_and_breaks_on_a_gap() {
    let mut h = open(415);
    assert!(shows(&h, "4 of 7 this week, 13 days in a row"));
    tap(&mut h, "Read ten pages, Friday: not done");
    assert!(shows(&h, "5 of 7 this week, 14 days in a row"));
    tap(&mut h, "Read ten pages, Wednesday: done");
    assert!(shows(&h, "4 of 7 this week, 2 days in a row"));
    tap(&mut h, "Water the plants, Friday: not done");
    assert!(shows(&h, "It is Friday. 1 of 4 goals reached."));
}

#[test]
fn a_beat_is_written_and_runs_round() {
    let mut h = open(416);
    assert!(shows(&h, "14 hits in a bar"));
    tap(&mut h, "Nothing");
    h.advance(0.1);
    assert!(shows(&h, "Tap a step to begin."));
    tap(&mut h, "Clap, step 16");
    assert!(shows(&h, "1 hit in a bar"));
    tap(&mut h, "Play");
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..60 {
        h.advance(0.05);
        seen.extend(h.texts().into_iter().filter(|t| t.starts_with("Step ")));
    }
    assert_eq!(seen.len(), 16, "one bar is 2.3 seconds: {seen:?}");
}

#[test]
fn a_gift_needs_a_name_and_an_address() {
    let mut h = open(417);
    tap(&mut h, "€100");
    tap(&mut h, "Their name");
    h.type_text("Nora");
    h.advance(0.1);
    assert!(shows(&h, "For Nora") && shows(&h, "Where should it go?"));
    tap(&mut h, "Their mail");
    h.type_text("nora@example.com");
    h.advance(0.1);
    tap(&mut h, "Buy for €100");
    assert!(shows(&h, "€100 for Nora"));
}

#[test]
fn your_votes_are_the_ones_that_were_missing() {
    let mut h = open(418);
    assert!(shows(&h, "500 more votes until it counts"));
    tap(&mut h, "Vote");
    assert!(shows(&h, "62,650") && shows(&h, "Enough people have voted. It counts."));
    tap(&mut h, "My answer: Against");
    tap(&mut h, "Change my vote");
    assert!(shows(&h, "61,400") && shows(&h, "37,450"));
    tap(&mut h, "Take it back");
    assert!(shows(&h, "500 more votes until it counts"));
}

#[test]
fn the_best_evening_follows_your_answer() {
    let mut h = open(419);
    assert!(
        shows(&h, "Fix Wednesday, 6 May"),
        "the earlier of two as good"
    );
    tap(&mut h, "Friday, 8 May");
    tap(&mut h, "Fix Friday, 8 May");
    assert!(shows(&h, "Dinner on Friday, 8 May") && shows(&h, "Cannot come: Ben."));
}

#[test]
fn the_fan_turns_by_itself_until_somebody_chooses() {
    let mut h = open(344);
    let front = |arena: &eayui_core::UiArena| {
        let mut about = arena.nodes.iter().filter_map(|n| n.accessible.as_ref());
        let front = about.find(|a| a.selected == Some(true)).unwrap();
        front.label.to_string()
    };
    let mut seen = vec![front(h.arena())];
    for _ in 0..160 {
        h.advance(0.1);
        let now = front(h.arena());
        if seen.last() != Some(&now) {
            seen.push(now);
        }
    }
    let there_and_back = [
        "Salt flats at dusk",
        "Lagoon by kayak",
        "Dune camp",
        "Lagoon by kayak",
        "Salt flats at dusk",
        "Tea hills by train",
    ];
    assert_eq!(seen, there_and_back);
    tap(&mut h, "Fjord cabins");
    for _ in 0..80 {
        h.advance(0.1);
    }
    assert_eq!(front(h.arena()), "Fjord cabins", "a choice stays");
}

#[test]
fn a_warung_ticket_adds_up_in_rupiah() {
    let mut h = open(428);
    assert!(shows(&h, "Warung Pagi") && shows(&h, "Nothing on the ticket yet"));
    tap(&mut h, "Increment");
    assert!(shows(&h, "1 × Nasi uduk") && shows(&h, "Rp18.000"));
    tap(&mut h, "Pay the ticket");
    assert!(begins(&h, "Paid Rp18.000"));
}

#[test]
fn a_late_mudik_bus_keeps_its_stops() {
    let mut h = open(429);
    assert!(shows(&h, "Buses from Gambir"));
    tap(&mut h, "YOGYAKARTA, 25 min late");
    assert!(shows(&h, "Purwokerto") && shows(&h, "25 minutes late"));
    tap(&mut h, "Late");
    assert!(h.find_by_label("YOGYAKARTA, 25 min late").is_some());
    assert!(h.find_by_label("BANDUNG, On time").is_none());
}

#[test]
fn the_loket_calls_the_next_number() {
    let mut h = open(430);
    assert!(shows(&h, "Now serving A-12") && shows(&h, "8 waiting"));
    tap(&mut h, "Call next");
    assert!(shows(&h, "Now serving A-13") && shows(&h, "7 waiting"));
    tap(&mut h, "Take a number");
    assert!(shows(&h, "8 waiting") && shows(&h, "A-17"));
}
