//! Parts of the view that appear and disappear (#311).

use eayui_core::{EayApp, EayTheme, Message, NodeId, TestHarness, UiArena, WindowKey, div, text};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Msg {
    Came(u32),
    Left(u32),
}
impl Message for Msg {}
use Msg::{Came, Left};

const WINDOW: u32 = 0;
const SIDE: u32 = 100;
const FLOAT: u64 = 0xF10A7;
const SCROLL: u64 = 0x5C011;

#[derive(Default)]
struct App {
    theme: EayTheme,
    rows: Vec<u32>,
    forgets: bool,
    log: Vec<Msg>,
    ended: Vec<&'static str>,
}

impl EayApp for App {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        assert!(self.ended.is_empty(), "{msg:?} came after the end");
        self.log.push(msg);
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        arena.on_appear(Came(WINDOW));
        arena.on_disappear(Left(WINDOW));
        let mut list = div();
        for &row in &self.rows {
            let node = arena.scope(row, |arena| {
                if self.forgets {
                    arena.forget_on_disappear();
                }
                arena.on_appear(Came(row));
                arena.on_appear(Came(row));
                arena.on_disappear(Left(row));
                arena.auto_f32(FLOAT + u64::from(row), 1.0);
                let label = text(arena, format!("row {row}"), theme.colors.text, 14.0);
                div()
                    .h(10.0)
                    .scroll_y(SCROLL + u64::from(row))
                    .child(label)
                    .build(arena)
            });
            list = list.child(node);
        }
        list.build(arena)
    }

    fn view_for_window(&self, window: WindowKey, arena: &mut UiArena, t: &EayTheme) -> NodeId {
        if window.is_main() {
            return self.view(arena, t);
        }
        arena.on_appear(Came(SIDE));
        arena.on_disappear(Left(SIDE));
        text(arena, "side", t.colors.text, 14.0)
    }

    fn on_window_closed(&mut self, _: WindowKey) {
        assert_eq!(self.log.last(), Some(&Left(SIDE)));
    }

    fn on_exit(&mut self) {
        self.ended.push("exit");
    }
}

/// Shows `rows` and returns what the app heard.
fn show(h: &mut TestHarness<App>, rows: &[u32]) -> Vec<Msg> {
    h.app_mut().rows = rows.to_vec();
    h.render();
    std::mem::take(&mut h.app_mut().log)
}

#[test]
fn a_part_should_come_and_leave_once() {
    let mut h = TestHarness::new(App::default());
    assert_eq!(h.app().log, [], "`on_start` may still come");
    h.deliver_messages();
    assert_eq!(std::mem::take(&mut h.app_mut().log), [Came(WINDOW)]);

    assert_eq!(show(&mut h, &[1, 2, 3]), [Came(1), Came(2), Came(3)]);
    assert_eq!(show(&mut h, &[3, 1, 2]), [], "a new order moves nobody out");
    h.advance(1.0);
    assert_eq!(show(&mut h, &[3, 1, 2]), [], "later frames say nothing");
    // Another key is another part, and the old one leaves first.
    assert_eq!(show(&mut h, &[3, 1, 8]), [Left(2), Came(8)]);
    assert_eq!(show(&mut h, &[]), [Left(8), Left(1), Left(3)]);
    assert_eq!(show(&mut h, &[2]), [Came(2)], "and it can come back");
}

#[test]
fn a_closed_window_should_take_its_parts_with_it() {
    let mut h = TestHarness::new(App::default());
    show(&mut h, &[1]);
    let side = h.open_window();
    assert_eq!(std::mem::take(&mut h.app_mut().log), [Came(SIDE)]);
    h.close_window(side);
    assert_eq!(std::mem::take(&mut h.app_mut().log), [Left(SIDE)]);

    assert!(h.request_close(WindowKey::MAIN));
    assert_eq!(h.app().log, [Left(1), Left(WINDOW)]);
    assert_eq!(h.app().ended, ["exit"]);
    h.render();
    assert_eq!(h.app().log.len(), 2, "nothing comes after the end");
}

#[test]
fn a_part_should_drop_its_state_only_when_asked() {
    for forgets in [false, true] {
        let mut h = TestHarness::new(App {
            forgets,
            ..App::default()
        });
        show(&mut h, &[1, 2]);
        for row in [1, 2] {
            h.arena_mut().set_auto_f32(FLOAT + row, 5.0);
            h.arena_mut().scroll_offsets.insert(SCROLL + row, 3.0);
        }
        show(&mut h, &[2]);
        let kept = |row: u64| {
            let float = h.arena().peek_auto_f32(FLOAT + row);
            let scroll = h.arena().scroll_offsets.contains_key(&(SCROLL + row));
            (float, scroll)
        };
        assert_eq!(
            kept(1),
            if forgets {
                (None, false)
            } else {
                (Some(5.0), true)
            }
        );
        assert_eq!(
            kept(2),
            (Some(5.0), true),
            "the row that stays keeps its state"
        );
    }
}
