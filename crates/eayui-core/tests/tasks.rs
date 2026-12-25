//! Background work that can be cancelled (#310).

use eayui_core::{AppHandle, EayApp, EayTheme, Message, NodeId, Panicked, TestHarness, UiArena};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Msg {
    Got(Result<u32, Panicked>),
}
impl Message for Msg {}

#[derive(Default)]
struct App {
    theme: EayTheme,
    got: Vec<Result<u32, Panicked>>,
}

impl EayApp for App {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        let Msg::Got(result) = msg;
        self.got.push(result);
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        eayui_core::text(arena, "work", theme.colors.text, 14.0)
    }
}

fn start() -> (TestHarness<App>, AppHandle) {
    let harness = TestHarness::new(App::default());
    let handle = harness.handle();
    (harness, handle)
}

#[test]
fn a_result_and_a_panic_should_both_arrive() {
    let (mut h, handle) = start();
    handle.run(|_| 1, Msg::Got);
    handle.run_async(|| async { 2 }, Msg::Got);
    let empty: Vec<u32> = Vec::new();
    handle.run(move |_| *empty.first().expect("no number"), Msg::Got);
    handle.run_async(|| async { panic!("line {}", 4) }, Msg::Got);
    assert!(h.app().got.is_empty(), "a loading state can be tested");
    h.deliver_messages();

    let panicked = |message: &str| {
        Err(Panicked {
            message: message.into(),
        })
    };
    let expected = [Ok(1), Ok(2), panicked("no number"), panicked("line 4")];
    assert_eq!(h.app().got, expected);
}

#[test]
fn cancelled_work_should_deliver_nothing() {
    let (mut h, handle) = start();
    handle.run(|_| 1, Msg::Got).cancel();
    handle
        .run_async(std::future::pending::<u32>, Msg::Got)
        .cancel();
    // Cancelled while it runs, so its answer is already made.
    handle.run(
        |task| {
            task.cancel();
            u32::from(task.is_cancelled())
        },
        Msg::Got,
    );
    h.advance(1.0);
    assert_eq!(h.app().got, []);
}

#[test]
fn a_newer_request_should_replace_the_older_one_with_its_key() {
    let (mut h, handle) = start();
    for n in 1..=3 {
        handle.replace("search", handle.run(move |_| n, Msg::Got));
    }
    handle.replace(("row", 7), handle.run(|_| 10, Msg::Got));
    // Another handle to the same app knows the keys as well.
    h.handle()
        .replace("search", handle.run_async(|| async { 4 }, Msg::Got));
    h.deliver_messages();
    assert_eq!(h.app().got, [Ok(10), Ok(4)]);

    // One that is over cannot be replaced any more.
    handle.replace("search", handle.run(|_| 5, Msg::Got));
    h.deliver_messages();
    assert_eq!(h.app().got, [Ok(10), Ok(4), Ok(5)]);
}
