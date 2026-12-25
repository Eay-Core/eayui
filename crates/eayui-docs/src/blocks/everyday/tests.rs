use super::*;
use crate::Msg;
use eayui_core::{EayApp, InputEvent, TestHarness};
use winit::keyboard::NamedKey;

/// One block on its own.
pub(super) struct One(DocsApp, usize);

impl EayApp for One {
    type Msg = Msg;

    fn theme(&self) -> &EayTheme {
        &self.0.theme
    }

    fn view(&self, arena: &mut UiArena, _: &EayTheme) -> NodeId {
        self.0.render_block_by_index(arena, self.1, 900.0, 0)
    }
}

pub(super) fn open(index: usize) -> TestHarness<One> {
    let mut h = TestHarness::with_size(One(DocsApp::default(), index), 1000.0, 1400.0);
    h.advance(0.5);
    h
}

pub(super) fn tap(h: &mut TestHarness<One>, label: &str) {
    assert!(h.click(label), "nothing to click called {label}");
    h.advance(0.1);
}

/// Whether a text starts with `words`.
pub(super) fn begins(h: &TestHarness<One>, words: &str) -> bool {
    h.texts().iter().any(|t| t.starts_with(words))
}

pub(super) fn shows(h: &TestHarness<One>, words: &str) -> bool {
    h.texts().iter().any(|t| t == words)
}

#[test]
fn enter_sends_a_message_and_the_next_field_takes_the_focus() {
    let mut h = open(336);
    tap(&mut h, "Write to #harbour");
    for words in ["I can help", "With the van"] {
        h.type_text(words);
        h.press_key(NamedKey::Enter);
        h.advance(0.1);
        assert!(shows(&h, words));
    }
    h.press_key(NamedKey::Enter);
    h.advance(0.1);
    let mine = h.texts().iter().filter(|t| *t == "You").count();
    assert_eq!(mine, 2, "an empty message is not sent");
    assert!(shows(&h, "Write to #harbour"));
}

#[test]
fn the_sign_up_opens_once_every_field_is_fine() {
    let mut h = open(340);
    assert!(shows(&h, "3 fields to go"));
    for (label, words) in [
        ("Your name", "Robin"),
        ("Email", ".com"),
        ("Name on the site", "-studio"),
    ] {
        tap(&mut h, label);
        h.press_key(NamedKey::End);
        h.type_text(words);
        h.advance(0.1);
    }
    tap(&mut h, "Create account");
    assert!(shows(&h, "Your account is ready"));
}

#[test]
fn a_new_password_has_to_be_typed_twice() {
    let mut h = open(326);
    tap(&mut h, "New password");
    h.type_text("Lamp-oil 77!");
    tap(&mut h, "Once more");
    h.type_text("Lamp-oil 77");
    h.advance(0.1);
    assert!(shows(&h, "The two are different"));
    h.type_text("!");
    h.advance(0.1);
    tap(&mut h, "Save password");
    assert!(shows(&h, "Your password is new"));
}

#[test]
fn a_voice_note_moves_only_while_it_plays() {
    let mut h = open(337);
    let at = |h: &TestHarness<One>| {
        let t = h.texts();
        t.iter().find(|t| t.ends_with("of 0:21")).cloned()
    };
    let start = at(&h);
    h.advance(3.0);
    assert_eq!(at(&h), start);
    tap(&mut h, "Play");
    for _ in 0..30 {
        h.advance(0.1);
    }
    tap(&mut h, "Pause");
    let paused = at(&h);
    assert_ne!(paused, start);
    h.advance(3.0);
    assert_eq!(at(&h), paused);
}

#[test]
fn six_digits_open_the_code_check() {
    let mut h = open(324);
    let k = key(324, 0);
    let id = h
        .find_by_label("One-time passcode")
        .expect("the code field");
    let b = h.node_bounds(id).expect("its place");
    h.send(InputEvent::PointerMove {
        x: b.x + 8.0,
        y: b.y + 8.0,
    });
    h.click_at(b.x + 8.0, b.y + 8.0);
    h.type_text("48a29131");
    h.advance(0.1);
    h.advance(0.1);
    assert_eq!(h.arena_mut().auto_field(k, "", None).0, "482913");
    tap(&mut h, "Confirm");
    assert!(shows(&h, "That is the right code"));
}

#[test]
fn a_story_moves_on_and_stops_at_the_last_picture() {
    let mut h = open(345);
    h.advance(6.0);
    assert!(shows(&h, "First light"), "nothing plays by itself");
    tap(&mut h, "Play");
    for _ in 0..45 {
        h.advance(0.1);
    }
    assert!(shows(&h, "The crossing"));
    tap(&mut h, "Next picture");
    assert!(shows(&h, "Lunch on deck"));
    for _ in 0..100 {
        h.advance(0.1);
    }
    assert!(shows(&h, "Home again"));
    assert!(h.click("Play"), "it stopped at the end");
}

#[test]
fn a_chosen_song_starts_from_its_beginning() {
    let mut h = open(347);
    tap(&mut h, "Play");
    for _ in 0..30 {
        h.advance(0.1);
    }
    tap(&mut h, "Night Bus 14");
    h.advance(0.1);
    assert!(shows(&h, "0:00 of 0:41"));
    for _ in 0..20 {
        h.advance(0.1);
    }
    assert!(!shows(&h, "0:00 of 0:41"), "it plays on its own");
}

#[test]
fn a_machine_taken_out_leaves_its_work_to_the_others() {
    let mut h = open(351);
    assert!(shows(&h, "Room to spare"));
    tap(&mut h, "Take out");
    assert!(shows(&h, "4200 requests a second on 7 machines"));
    assert!(shows(&h, "Warm"));
    for city in [
        "Oslo 1", "Oslo 2", "Lyon 2", "Turin 1", "Turin 2", "Porto 1",
    ] {
        tap(&mut h, city);
        tap(&mut h, "Take out");
    }
    tap(&mut h, "Porto 2");
    tap(&mut h, "Take out");
    assert!(
        shows(&h, "4200 requests a second on 1 machines"),
        "the last stays"
    );
}

#[test]
fn a_review_needs_stars_and_words() {
    let mut h = open(355);
    tap(&mut h, "Post review");
    tap(&mut h, "4 stars");
    assert!(shows(&h, "Really good"));
    tap(&mut h, "What do you like about it?");
    h.type_text("Warm light");
    h.advance(0.1);
    tap(&mut h, "Post review");
    assert!(shows(&h, "Thank you") && shows(&h, "Warm light"));
}

#[test]
fn the_shop_opens_after_four_steps() {
    let mut h = open(356);
    for _ in 0..3 {
        tap(&mut h, "Continue");
    }
    assert!(shows(&h, "My country") && shows(&h, "Card"));
    tap(&mut h, "Change: How do you get paid?");
    tap(&mut h, "Card");
    h.click("Continue");
    h.advance(0.1);
    assert!(!shows(&h, "Open the shop"), "nobody could pay");
    tap(&mut h, "Cash at the door");
    tap(&mut h, "Continue");
    tap(&mut h, "Open the shop");
    assert!(shows(&h, "Your shop is open"));
}

#[test]
fn the_order_is_followed_to_the_door() {
    let mut h = open(357);
    tap(&mut h, "Mark as delivered");
    assert!(shows(&h, "Delivered, Fri"));
    tap(&mut h, "Start over");
    assert!(shows(&h, "Ordered, Mon 9:12"));
}

#[test]
fn only_a_whole_address_is_invited() {
    let mut h = open(358);
    tap(&mut h, "name@company.com");
    h.type_text("tove@lantern");
    h.press_key(NamedKey::Enter);
    h.advance(0.1);
    assert!(shows(&h, "4 of 10 places used"));
    h.type_text(".shop");
    h.press_key(NamedKey::Enter);
    h.advance(0.1);
    assert!(shows(&h, "5 of 10 places used"));
    tap(&mut h, "Remove Sofia Conti");
    assert!(shows(&h, "4 of 10 places used"));
    tap(&mut h, "Undo");
    assert!(shows(&h, "5 of 10 places used"));
}

#[test]
fn enter_adds_a_line_to_today() {
    let mut h = open(360);
    tap(&mut h, "What else?");
    for line in ["Buy cork", "Sweep the floor"] {
        h.type_text(line);
        h.press_key(NamedKey::Enter);
        h.advance(0.1);
        h.advance(0.1);
        assert!(shows(&h, line));
    }
    assert!(shows(&h, "1/6"));
    tap(&mut h, "Hide done");
    assert!(!shows(&h, "Order more clay"));
}

#[test]
fn a_task_moves_to_the_corner_it_belongs_to() {
    let mut h = open(361);
    tap(&mut h, "Print labels");
    assert!(shows(&h, "Where does \"Print labels\" go?"));
    tap(&mut h, "Move it here");
    let threes = h.texts().iter().filter(|t| *t == "3").count();
    assert_eq!(threes, 1, "the first corner has one more");
}

#[test]
fn only_a_new_payment_throws_paper() {
    let mut h = open(362);
    tap(&mut h, "Pay again");
    let quiet = h.arena().nodes.len();
    tap(&mut h, "Pay €122.40");
    let flying = h.arena().nodes.len();
    h.advance(6.0);
    h.advance(0.1);
    assert!(flying > quiet + 20, "{quiet} nodes, then {flying}");
    assert!(h.arena().nodes.len() < flying - 20);
}

#[test]
fn an_edited_line_can_be_left_or_saved() {
    let mut h = open(364);
    tap(&mut h, "Edit email");
    tap(&mut h, "Email");
    h.press_key(NamedKey::End);
    h.type_text("x");
    h.advance(0.1);
    tap(&mut h, "Cancel");
    assert!(shows(&h, "greta@harbour.no"));
    tap(&mut h, "Edit email");
    tap(&mut h, "Email");
    h.press_key(NamedKey::End);
    h.type_text("rway");
    h.press_key(NamedKey::Enter);
    h.advance(0.1);
    assert!(shows(&h, "greta@harbour.norway") && shows(&h, "Saved"));
}

#[test]
fn an_account_closes_only_with_its_copy_and_name() {
    let mut h = open(365);
    tap(&mut h, "Type lantern-shop to go on");
    h.type_text("lantern-shop");
    h.advance(0.1);
    tap(&mut h, "Close account");
    assert!(!shows(&h, "Closing in 14 days"));
    tap(&mut h, "Download");
    tap(&mut h, "Close account");
    tap(&mut h, "Keep my account");
    assert!(shows(&h, "Close your account"));
}

#[test]
fn a_vote_can_move_and_be_taken_back() {
    let mut h = open(367);
    let votes =
        |h: &TestHarness<One>, n: u32| shows(h, &format!("{n} votes so far, open until Sunday"));
    assert!(votes(&h, 1268));
    tap(&mut h, "Vote for Tide Clock");
    assert!(votes(&h, 1269));
    tap(&mut h, "Vote for Paper Moon");
    assert!(votes(&h, 1269));
    tap(&mut h, "Vote for Paper Moon");
    assert!(votes(&h, 1268));
}

#[test]
fn the_checkout_total_follows_way_and_code() {
    let mut h = open(368);
    assert!(shows(&h, "€177.90"));
    tap(&mut h, "Discount code");
    h.type_text("lamp10");
    h.advance(0.1);
    assert!(shows(&h, "€160.60"));
    tap(&mut h, "Pick up");
    tap(&mut h, "Pay €155.70");
    assert!(shows(&h, "Your lamps are yours"));
}

#[test]
fn a_split_bill_adds_up() {
    let mut h = open(369);
    tap(&mut h, "0%");
    assert!(shows(&h, "€50.70"));
    for name in ["Nora Lind", "Tomas Reyes", "Aiko Sato"] {
        tap(&mut h, &format!("{name} had Two bottles of water"));
    }
    assert!(shows(&h, "€56.50") && shows(&h, "Every plate has somebody"));
}

#[test]
fn stock_is_added_deleted_and_brought_back() {
    let mut h = open(370);
    tap(&mut h, "Add");
    h.advance(0.1);
    h.type_text("Pebble");
    h.advance(0.1);
    tap(&mut h, "One more");
    tap(&mut h, "Done");
    assert!(shows(&h, "Pebble") && shows(&h, "2 left"));
    assert!(shows(&h, "6 things, 181 pieces"));
    tap(&mut h, "Delete Pebble");
    assert!(shows(&h, "5 things, 179 pieces"));
    tap(&mut h, "Undo");
    assert!(shows(&h, "6 things, 181 pieces"));
}

#[test]
fn only_shown_orders_are_moved_on() {
    let mut h = open(371);
    tap(&mut h, "Nora Lind");
    tap(&mut h, "Ella Quist");
    assert!(shows(&h, "2 selected"));
    tap(&mut h, "New 3");
    h.advance(0.1);
    assert!(shows(&h, "1 selected"), "the hidden one is let go");
    tap(&mut h, "Send");
    assert!(shows(&h, "New 2") && shows(&h, "Sent 3"));
}

#[test]
fn a_changed_recipe_has_not_been_tested() {
    let mut h = open(373);
    tap(&mut h, "Test it");
    for _ in 0..30 {
        h.advance(0.1);
    }
    assert!(shows(&h, "One mail to Nora"));
    tap(&mut h, "tell the team");
    h.advance(0.1);
    assert!(shows(&h, "Not tested yet") && !shows(&h, "One line in the room"));
}

#[test]
fn a_search_needs_every_word() {
    let mut h = open(376);
    assert!(shows(&h, "All 6"));
    tap(&mut h, "Search articles, people and orders");
    h.press_key(NamedKey::End);
    h.type_text(" night");
    h.advance(0.1);
    assert!(shows(&h, "All 2") && shows(&h, "Repair 118"));
    h.type_text("mare");
    h.advance(0.1);
    assert!(shows(&h, "Nothing found"));
    tap(&mut h, "glaze");
    h.advance(0.1);
    assert!(shows(&h, "All 2") && shows(&h, "Marek Dvorak"));
}

#[test]
fn an_empty_shelf_can_be_started_over() {
    let mut h = open(377);
    tap(&mut h, "Plum");
    assert!(shows(&h, "1 of 9 lamps"));
    tap(&mut h, "Sea");
    assert!(shows(&h, "3 of 9 lamps"));
    tap(&mut h, "Table");
    assert!(shows(&h, "No lamp is all of that"));
    tap(&mut h, "Start over");
    h.advance(0.1);
    assert!(shows(&h, "9 of 9 lamps"));
}

#[test]
fn a_page_in_parts_fills_from_the_top() {
    let mut h = open(379);
    h.advance(0.1);
    assert!(!shows(&h, "€1,284"));
    for _ in 0..12 {
        h.advance(0.1);
    }
    assert!(shows(&h, "€1,284") && !shows(&h, "Bell Lamp, clay"));
    for _ in 0..25 {
        h.advance(0.1);
    }
    assert!(shows(&h, "Bell Lamp, clay") && shows(&h, "Load again"));
}

#[test]
fn a_swap_turns_around_and_stops_at_what_is_owned() {
    let mut h = open(381);
    assert!(shows(&h, "675.3871"));
    tap(&mut h, "Give Sprout");
    h.advance(0.1);
    assert!(shows(&h, "You own 1250 SPR"));
    tap(&mut h, "You give");
    h.press_key(NamedKey::End);
    h.type_text("000");
    h.advance(0.1);
    assert!(shows(&h, "Not enough Sprout"));
    for _ in 0..3 {
        h.press_key(NamedKey::Backspace);
    }
    h.advance(0.1);
    tap(&mut h, "Swap now");
    for _ in 0..25 {
        h.advance(0.1);
    }
    tap(&mut h, "Swap again");
    h.advance(0.1);
    assert!(shows(&h, "You own 1250 SPR"));
}

#[test]
fn one_lamp_goes_on_on_every_screen() {
    let mut h = open(72);
    assert!(shows(&h, "3 of 6 lamps on, 44 watts"));
    tap(&mut h, "Good night");
    h.advance(0.1);
    assert!(shows(&h, "0 of 6 lamps on, 0 watts") && shows(&h, "on, 0 W"));
}

#[test]
fn a_folded_inbox_shows_the_list_or_the_message() {
    let mut h = open(383);
    assert!(shows(&h, "Photos from the workshop") && begins(&h, "I moved the glaze test"));
    tap(&mut h, "Fold");
    // The phone moves while it closes.
    for _ in 0..20 {
        h.advance(0.1);
    }
    assert!(!shows(&h, "Photos from the workshop") && begins(&h, "I moved the glaze test"));
    tap(&mut h, "Back to the inbox");
    h.advance(0.1);
    assert!(shows(&h, "Photos from the workshop") && !begins(&h, "I moved the glaze test"));
}

#[test]
fn a_remote_picks_and_plays_a_film() {
    let mut h = open(384);
    for key in ["Right", "Down", "Left", "Left"] {
        tap(&mut h, key);
        h.advance(0.1);
    }
    assert!(begins(&h, "Eighteen hours of fire"));
    tap(&mut h, "OK");
    h.advance(0.1);
    assert!(begins(&h, "0:0"));
    tap(&mut h, "Back");
    h.advance(0.1);
    assert!(begins(&h, "Eighteen hours of fire"));
}

#[test]
fn the_pad_of_a_handheld_moves_and_starts_over() {
    let mut h = open(385);
    // Up pushes the lamp above, once: then a wall is behind it.
    for _ in 0..3 {
        tap(&mut h, "Up");
        h.advance(0.1);
    }
    assert!(shows(&h, "Steps: 1"));
    tap(&mut h, "Main key");
    h.advance(0.1);
    assert!(shows(&h, "Steps: 0"));
}

#[test]
fn reset_puts_a_block_back() {
    let mut h = open(383);
    assert!(h.click("Fold"));
    h.advance(0.5);
    assert!(h.find_by_label("Unfold").is_some());
    h.app_mut().0.blocks.reset_block_view(383);
    h.render();
    assert!(h.find_by_label("Unfold").is_none());
}
