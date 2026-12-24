//! The app-like blocks keep their state in the arena: what a click does to it.

use crate::{DocsApp, Msg};
use eayui_components::ui;
use eayui_core::{EayApp, EayTheme, NodeId, TestHarness, UiArena};

/// A page with one block.
struct Page(DocsApp, usize);

impl EayApp for Page {
    type Msg = Msg;

    fn theme(&self) -> &EayTheme {
        &self.0.theme
    }

    fn view(&self, arena: &mut UiArena, _: &EayTheme) -> NodeId {
        ui!(arena =>
            Container(
                w: 1100.0,
                child: self.0.render_block_by_index(arena, self.1, 1100.0, 0),
            )
        )
    }
}

fn block(index: usize) -> TestHarness<Page> {
    let mut h = TestHarness::with_size(Page(DocsApp::default(), index), 1200.0, 1600.0);
    h.advance(1.0);
    h
}

fn tap(h: &mut TestHarness<Page>, label: &str) {
    assert!(h.click(label), "nothing to click called {label}");
    h.advance(1.0);
}

/// How many texts contain `words`.
fn count(h: &TestHarness<Page>, words: &str) -> usize {
    h.texts().iter().filter(|t| t.contains(words)).count()
}

#[test]
fn a_new_way_to_sign_in_drops_the_message_and_a_password_is_made_once() {
    let mut h = block(2);
    tap(&mut h, "Sign In to Workspace");
    assert_eq!(count(&h, "Signed in as ada@eay.core"), 1);
    tap(&mut h, "Create Account");
    assert_eq!(count(&h, "Signed in as"), 0);
    tap(&mut h, "Sign In");
    tap(&mut h, "Show");
    assert_eq!(count(&h, "Wgpu#120fps!Rust"), 1);
    tap(&mut h, "Generate");
    assert_eq!(count(&h, "Wgpu#120fps!Rust"), 0);
    let made = h.texts();
    h.advance(1.0);
    assert_eq!(h.texts(), made, "it stays until the next click");
}

#[test]
fn a_thread_keeps_the_last_six_answers_until_it_is_reset() {
    let mut h = block(3);
    let mut seen = vec![];
    for _ in 0..8 {
        tap(&mut h, "Add tablet breakpoint");
        seen.push(count(&h, "Bound container width"));
    }
    assert_eq!(seen, [1, 2, 3, 4, 5, 6, 6, 6]);
    tap(&mut h, "WGSL SDF Drop Shadows");
    assert_eq!(count(&h, "Bound container width"), 0);
    tap(&mut h, "+ Reset Thread");
    tap(&mut h, "TextEngine Glyph Cache");
    tap(&mut h, "Generate Chart snippet");
    assert_eq!(count(&h, "Chart::multi_series"), 1);
    tap(&mut h, "+ Reset Thread");
    assert_eq!(count(&h, "Chart::multi_series"), 0);
}

#[test]
fn cards_are_added_and_moved() {
    let mut h = block(5);
    for _ in 0..9 {
        tap(&mut h, "+ New Task");
    }
    assert_eq!(count(&h, "Zero-copy WASM texture upload"), 2, "12 cards");
    assert_eq!(count(&h, "GPU instanced sparkline batch"), 2);
    assert_eq!(count(&h, "Theme preset hot-reload"), 1);
    let starts = count(&h, "Start");
    tap(&mut h, "Start");
    assert_eq!(count(&h, "Start"), starts - 1);
}

#[test]
fn another_date_needs_a_new_confirmation() {
    let mut h = block(7);
    tap(&mut h, "Confirm Meeting Slot");
    assert_eq!(count(&h, "Calendar Invite Sent"), 1);
    tap(&mut h, "17");
    assert_eq!(count(&h, "Calendar Invite Sent"), 0);
    tap(&mut h, "04:00 PM");
    assert_eq!(count(&h, "December 17, 2026 at 04:00 PM"), 1);
    let next = super::navbar::ask(7, 4, 1).id();
    assert!(h.arena_mut().auto_state_action(next));
    h.advance(1.0);
    assert_eq!(count(&h, "January 17, 2027 at 04:00 PM"), 1);
}

#[test]
fn mail_moves_and_comes_back() {
    let mut h = block(10);
    tap(&mut h, "Archived");
    assert_eq!(count(&h, "WebGPU Frame Budget"), 0);
    tap(&mut h, "Inbox");
    let archive = super::navbar::set(10, 3, 1).id();
    assert!(h.arena_mut().auto_state_action(archive));
    h.advance(1.0);
    assert_eq!(count(&h, "WebGPU Frame Budget"), 0);
    tap(&mut h, "Archived");
    assert_eq!(count(&h, "WebGPU Frame Budget"), 1);
}

#[test]
fn a_tag_is_added_once_and_tasks_trade_places() {
    let mut h = block(11);
    let second_step = super::navbar::set(11, 0, 1).id();
    assert!(h.arena_mut().auto_state_action(second_step));
    for _ in 0..3 {
        h.advance(1.0); // until the page has slid in
    }
    tap(&mut h, "wasm");
    tap(&mut h, "sdf");
    assert_eq!(count(&h, "4 / 6"), 1);
    let remove_first = super::navbar::ask(11, 4, 0).id();
    assert!(h.arena_mut().auto_state_action(remove_first));
    h.advance(1.0);
    assert_eq!(count(&h, "3 / 6"), 1);
    assert_eq!(count(&h, "rust"), 0);

    let mut h = block(12);
    let first = |h: &TestHarness<Page>| h.texts().into_iter().find(|t| t.contains(" · "));
    assert!(first(&h).unwrap().starts_with("P0"));
    let down = super::navbar::ask(12, 6, 1).id();
    assert!(h.arena_mut().auto_state_action(down));
    h.advance(1.0);
    assert!(first(&h).unwrap().starts_with("P1"));
}

#[test]
fn a_change_to_the_invoice_undoes_the_settlement() {
    let mut h = block(16);
    let before = h.texts();
    tap(&mut h, "Authorize & Settle Invoice");
    assert_ne!(h.texts(), before);
    tap(&mut h, "EUR €");
    assert_eq!(count(&h, "Authorize & Settle Invoice"), 1);
    assert!(count(&h, "EUR 199.00") > 0);
    tap(&mut h, "x2");
    assert!(count(&h, "EUR 398.00") > 0);
}

#[test]
fn copy_buttons_copy_what_is_shown() {
    let mut h = block(20);
    tap(&mut h, "Copy SQL");
    let sql = "plan = 'enterprise' AND mrr > 4000";
    assert!(h.clipboard().contains(sql), "{}", h.clipboard());
    tap(&mut h, "Combinator ALL (AND)");
    tap(&mut h, "Add rule");
    tap(&mut h, "Copy SQL");
    let sql = "plan = 'enterprise' OR mrr > 4000 OR status = 'active'";
    assert!(h.clipboard().contains(sql), "{}", h.clipboard());
    tap(&mut h, "Clear rules");
    assert_eq!(
        count(&h, "9 matches") + count(&h, "8 matches") + count(&h, "7 matches"),
        1
    );

    let mut h = block(21);
    tap(&mut h, "code_diff.rs");
    tap(&mut h, "Copy patch");
    assert!(h.clipboard().contains("+    lcs_lines(before, after)"));
    tap(&mut h, "Approve PR");
    tap(&mut h, "Copy JSON");
    assert!(h.clipboard().contains("\"approved\""), "{}", h.clipboard());
    tap(&mut h, "Collapse");
    assert_eq!(count(&h, "wasm_build:"), 0);

    let mut h = block(13);
    tap(&mut h, "Copy");
    assert!(h.clipboard().contains("fn render_metrics"));
}

/// The button of each block that says it copied, and what a visitor then pastes.
#[test]
fn what_says_copied_was_copied() {
    for (index, button, text) in [
        (32, "Copy", "cargo add eayui-components"),
        (34, "Copy Command", "cargo add eayui-components"),
        (223, "Copy", "FIRSTLIGHT"),
        (
            256,
            "Copy",
            "cargo add quillkv\nquill init --region eu-west",
        ),
        (275, "Copy", "cargo add eayui"),
        (305, "Copy link", "https://example.com/share/autumn-menu"),
        (
            363,
            "Send to a friend",
            "https://example.com/tickets/4711-2094-5538",
        ),
        (
            380,
            "Copy address",
            "0x71c4000000000000000000000000000000009e2b",
        ),
    ] {
        let mut h = block(index);
        assert_eq!(count(&h, "opied"), 0, "{index} has not copied yet");
        for _ in 0..2 {
            // Again copies again.
            h.set_clipboard(None);
            let names = [button, "Copied", "Command Copied!", "Link copied"];
            assert!(names.iter().any(|name| h.click(name)), "{index}");
            h.advance(1.0);
            assert_eq!(h.clipboard(), text, "{index}");
            assert_eq!(count(&h, "opied"), 1, "{index}");
        }
    }

    let mut h = block(34);
    tap(&mut h, "Copy Command");
    tap(&mut h, "WASM");
    assert_eq!(count(&h, "Copied"), 0, "another command");
    tap(&mut h, "Copy Command");
    assert!(h.clipboard().contains("wasm32-unknown-unknown"));
}

/// A value above the range the view reads is cut to it, and the button does what another one does.
#[test]
fn every_button_sets_a_value_its_block_knows() {
    let mut cut = vec![];
    for entry in super::catalog::BLOCKS.iter() {
        let mut h = block(entry.index);
        let mut highest = std::collections::BTreeMap::new();
        for action in h.arena().nodes.iter().filter_map(|n| n.on_click) {
            let (key, value) = ((action >> 16) & 0xFFFF_FFFF, action as u16);
            if action == eayui_core::auto_set_action(key, value) {
                let top = highest.entry(key).or_insert(value);
                *top = value.max(*top);
            }
        }
        for (key, value) in highest {
            let action = eayui_core::auto_set_action(key, value);
            assert!(h.arena_mut().auto_state_action(action));
            let now = h.arena_mut().auto_int(key, 0, 0, 65_535);
            if now != i64::from(value) {
                cut.push(format!(
                    "{} slot {}: {value} -> {now}",
                    entry.slug,
                    key & 31
                ));
            }
        }
    }
    assert!(cut.is_empty(), "{cut:#?}");
}
