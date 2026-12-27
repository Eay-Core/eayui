//! The app clipboard in `TestHarness` (#274).

use eayui_core::{
    Action, AppHandle, AutoSet, ClipboardContent, ClipboardData, ClipboardError, ClipboardFormat,
    DroppedFile, EayApp, EayTheme, Message, NodeId, TestHarness, UiArena, auto_field_action,
    auto_toggle_action, div, indexed, text,
};
use winit::keyboard::ModifiersState;

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Msg {
    Copy,
    Paste(Vec<ClipboardFormat>),
    Copied(Result<(), ClipboardError>),
    Pasted(Result<ClipboardContent, ClipboardError>),
    Changed(Result<(), ClipboardError>),
}
impl Message for Msg {}

struct App {
    theme: EayTheme,
    handle: Option<AppHandle>,
    copies: ClipboardData,
    selected: Option<String>,
    got: Vec<Msg>,
    typed: Vec<String>,
    field: String,
    takes_files: bool,
    files: Vec<DroppedFile>,
}

impl EayApp for App {
    type Msg = Msg;

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn on_start(&mut self, handle: AppHandle) {
        self.handle = Some(handle);
    }

    fn update(&mut self, msg: Msg) {
        let handle = self.handle.as_ref().unwrap();
        match msg {
            Msg::Copy => handle.write_clipboard(self.copies.clone(), Msg::Copied),
            Msg::Paste(formats) => handle.read_clipboard(&formats, Msg::Pasted),
            answer => self.got.push(answer),
        }
    }

    fn on_copy(&mut self) -> Option<String> {
        self.selected.clone()
    }

    fn on_field_change(&mut self, _field: u64, text: &str) {
        self.field = text.into();
    }

    fn on_paste(&mut self, text: &str) {
        self.typed.push(text.into());
    }

    fn on_paste_files(&mut self, files: Vec<DroppedFile>) -> bool {
        self.files.extend(files);
        self.takes_files
    }

    fn on_file_drop(&mut self, _file: DroppedFile, _pos: (f32, f32)) {
        let handle = self.handle.as_ref().unwrap();
        handle.write_clipboard(ClipboardData::Text("dropped".into()), Msg::Copied);
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let label = text(arena, "Copy", theme.colors.text, 14.0);
        let copy = div().w(80.0).h(30.0).on_click(Msg::Copy).child(label);
        let copy = copy.build(arena);
        let (value, _) = arena.text_field(1, &self.field, None);
        let field = text(arena, value, theme.colors.text, 14.0);
        let field = div()
            .on_click(Action::from_id(auto_field_action(1)))
            .child(field)
            .build(arena);
        div().w_full().child(copy).child(field).build(arena)
    }
}

fn harness() -> TestHarness<App> {
    let mut harness = TestHarness::new(App {
        theme: EayTheme::dark(),
        handle: None,
        copies: ClipboardData::Text("from the app".into()),
        selected: None,
        got: vec![],
        typed: vec![],
        field: String::new(),
        takes_files: false,
        files: vec![],
    });
    let handle = harness.handle();
    harness.app_mut().on_start(handle);
    harness
}

fn content(data: ClipboardData) -> ClipboardContent {
    ClipboardContent {
        data,
        secret: false,
    }
}

fn text_content(text: &str) -> ClipboardContent {
    content(ClipboardData::Text(text.into()))
}

fn paste(harness: &mut TestHarness<App>, formats: &[ClipboardFormat]) -> Msg {
    harness.handle().dispatch(Msg::Paste(formats.to_vec()));
    harness.deliver_messages();
    harness.app_mut().got.pop().unwrap()
}

fn primary(harness: &mut TestHarness<App>, key: &str) {
    let modifiers = if cfg!(target_os = "macos") {
        ModifiersState::SUPER
    } else {
        ModifiersState::CONTROL
    };
    harness.press_shortcut(key, modifiers);
}

#[test]
fn an_app_copies_with_one_click() {
    let mut harness = harness();
    assert!(harness.click("Copy"));
    assert_eq!(harness.app().got, [Msg::Copied(Ok(()))]);
    assert_eq!(harness.clipboard(), "from the app");
    primary(&mut harness, "v");
    assert_eq!(harness.app().typed, ["from the app"], "and fields paste it");

    harness.app_mut().copies = ClipboardData::Files(vec![]);
    harness.click("Copy");
    assert!(matches!(
        harness.app().got[..],
        [_, Msg::Copied(Err(ClipboardError::Failed(_)))]
    ));
    assert_eq!(harness.clipboard(), "from the app");
}

#[test]
fn an_app_reads_every_format_and_the_secret_mark() {
    use ClipboardFormat::{Files, Image, Text};
    let mut harness = harness();
    let image = ClipboardData::Image {
        width: 1,
        height: 1,
        rgba: vec![1, 2, 3, 4],
    };
    let files = ClipboardData::Files(vec!["/tmp/a.txt".into()]);
    for data in [image, files, ClipboardData::Text("hi".into())] {
        let put = ClipboardContent { data, secret: true };
        harness.set_clipboard(Some(put.clone()));
        let read = paste(&mut harness, &[Files, Image, Text]);
        assert_eq!(read, Msg::Pasted(Ok(put)));
    }
    assert_eq!(
        paste(&mut harness, &[Image]),
        Msg::Pasted(Err(ClipboardError::Empty))
    );
    harness.set_clipboard(None);
    assert_eq!(
        paste(&mut harness, &[Text]),
        Msg::Pasted(Err(ClipboardError::Empty))
    );
}

#[test]
fn changes_are_told_only_to_an_app_that_asked() {
    let mut harness = harness();
    harness.set_clipboard(Some(text_content("before")));
    assert!(harness.app().got.is_empty());
    harness.handle().watch_clipboard(Msg::Changed);
    harness.set_clipboard(None);
    harness.set_clipboard(Some(text_content("after")));
    let changed = Msg::Changed(Ok(()));
    assert_eq!(harness.app().got, [changed.clone(), changed]);
}

#[test]
fn copying_by_keyboard_replaces_the_content_but_copying_nothing_does_not() {
    let mut harness = harness();
    let secret = ClipboardContent {
        secret: true,
        ..text_content("same")
    };
    harness.handle().watch_clipboard(Msg::Changed);
    harness.set_clipboard(Some(secret.clone()));
    primary(&mut harness, "c");
    assert_eq!(harness.clipboard_content(), Some(secret.clone()));

    harness.app_mut().selected = Some("same".into());
    primary(&mut harness, "c");
    assert_eq!(harness.clipboard_content(), Some(text_content("same")));
    assert_eq!(harness.app().got.len(), 2, "a change with the same text");

    harness.set_clipboard(Some(secret.clone()));
    harness.arena_mut().focus_auto_field(1);
    harness.render();
    primary(&mut harness, "c");
    assert_eq!(harness.clipboard_content(), Some(secret), "an empty field");
}

#[test]
fn messages_arrive_from_other_threads_and_from_file_drops() {
    let mut harness = harness();
    let handle = harness.handle();
    std::thread::spawn(move || handle.dispatch(Msg::Changed(Ok(()))))
        .join()
        .unwrap();
    assert!(harness.app().got.is_empty());
    harness.deliver_messages();
    assert_eq!(harness.app().got, [Msg::Changed(Ok(()))]);
    harness.drop_file(DroppedFile::from_bytes_raw("a.txt", vec![]), 5.0, 5.0);
    assert_eq!(harness.app().got.len(), 2);
    assert_eq!(harness.clipboard(), "dropped");
}

#[test]
fn a_paste_uses_what_is_there_now_and_only_text() {
    let mut harness = harness();
    let put = |harness: &TestHarness<App>, data| {
        harness.handle().write_clipboard(data, Msg::Copied);
    };
    put(&harness, ClipboardData::Text("new".into()));
    primary(&mut harness, "v");
    assert_eq!(harness.app().typed, ["new"]);

    harness.arena_mut().focus_auto_field(1);
    harness.render();
    harness.type_text("kept");
    primary(&mut harness, "a");
    put(&harness, ClipboardData::Files(vec!["/tmp/a.txt".into()]));
    primary(&mut harness, "v");
    assert_eq!(harness.app().typed, ["new"]);
    assert_eq!(harness.app().field, "kept", "the selection stays");
}

/// Lines with a "Copy" button, and no messages of its own.
struct Lines(EayTheme);

impl EayApp for Lines {
    type Msg = ();

    fn theme(&self) -> &EayTheme {
        &self.0
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let line = arena.auto_int(1, 0, 0, 2) as usize;
        let mut root = div().w_full();
        let pick = indexed(|i| AutoSet { key: 1, value: i });
        for (i, name) in ["one", "two", "three"].into_iter().enumerate() {
            let label = text(arena, name, theme.colors.text, 14.0);
            let action = Action::from_id(pick + i as u64);
            root = root.child(div().on_click(action).child(label).build(arena));
        }
        let copied = arena.auto_bool(2, false);
        let copy = auto_toggle_action(2);
        arena.copy_on_action(copy, ["1", "2", "3"][line]);
        let label = if copied { "Copied" } else { "Copy" };
        let label = text(arena, label, theme.colors.text, 14.0);
        let copy = div().on_click(Action::from_id(copy)).child(label);
        root.child(copy.build(arena)).build(arena)
    }
}

#[test]
fn a_view_picks_and_copies_without_app_code() {
    let mut harness = TestHarness::new(Lines(EayTheme::dark()));
    assert!(harness.click("three"));
    assert_eq!(harness.clipboard(), "", "only the copy action copies");
    assert!(harness.click("Copy"));
    assert_eq!(harness.clipboard(), "3");
    assert!(harness.click("Copied"), "the action itself runs as well");
}

#[test]
fn files_and_pictures_are_pasted_with_and_without_a_focused_field() {
    let mut harness = harness();
    harness.app_mut().takes_files = true;
    let paths = ["/tmp/a.txt", "/tmp/b.pdf"];
    let files = ClipboardData::Files(paths.iter().map(Into::into).collect());
    let image = ClipboardData::Image {
        width: 2,
        height: 1,
        rgba: vec![255, 0, 0, 255, 0, 0, 255, 128],
    };
    for focused in [false, true] {
        if focused {
            harness.arena_mut().focus_auto_field(1);
            harness.render();
            harness.type_text("kept");
        }
        harness.set_clipboard(Some(content(files.clone())));
        primary(&mut harness, "v");
        let got = std::mem::take(&mut harness.app_mut().files);
        let got: Vec<_> = got.iter().map(|f| f.path().unwrap().to_owned()).collect();
        assert_eq!(got, paths.map(std::path::PathBuf::from));

        harness.set_clipboard(Some(content(image.clone())));
        primary(&mut harness, "v");
        let got = std::mem::take(&mut harness.app_mut().files);
        assert_eq!((got.len(), got[0].name()), (1, "image.png"));
        let pixels = image::load_from_memory(&got[0].read_bytes().unwrap()).unwrap();
        assert_eq!(
            pixels.into_rgba8().into_raw(),
            [255, 0, 0, 255, 0, 0, 255, 128]
        );
    }
    assert_eq!(harness.app().field, "kept");

    harness.set_clipboard(Some(text_content("!")));
    primary(&mut harness, "v");
    assert_eq!(harness.app().field, "kept!", "text goes to the field");
    assert!(harness.app().files.is_empty());
}
