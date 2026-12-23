//! The source side of XDND, <https://freedesktop.org/wiki/Specifications/XDND>.
//!
//! winit owns the mouse grab that began with the press, so this cannot grab the pointer. It has a
//! connection and a thread of its own instead, and asks where the pointer is.

use super::preview::Picture;
use crate::element::{DragOut, DragOutcome};
use std::time::{Duration, Instant};
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::shape::SK;
use x11rb::protocol::xfixes::ConnectionExt as _;
use x11rb::protocol::xproto::{
    AtomEnum, ClientMessageEvent, ConfigureWindowAux, ConnectionExt as _, CreateGCAux,
    CreateWindowAux, EventMask, ImageFormat, KeyButMask, PropMode, SELECTION_NOTIFY_EVENT, Screen,
    SelectionNotifyEvent, SelectionRequestEvent, WindowClass,
};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

x11rb::atom_manager! {
    Atoms: AtomsCookie {
        XdndAware, XdndSelection, XdndEnter, XdndPosition, XdndStatus, XdndLeave, XdndDrop,
        XdndFinished, XdndActionCopy, TARGETS,
    }
}

/// How often to look where the pointer is.
const STEP: Duration = Duration::from_millis(8);
/// How long an app may take to answer after the user let go.
const PATIENCE: Duration = Duration::from_secs(5);
/// XDND version.
const VERSION: u32 = 5;
const ESCAPE: u32 = 0xff1b;
/// Distance of the label from the pointer.
const OFFSET: i32 = 12;

struct Target {
    window: u32,
    version: u32,
    accepts: bool,
    /// A position was sent and not answered yet.
    waiting: bool,
    /// The last position sent.
    at: Option<(i16, i16)>,
}

struct Drag {
    x11: RustConnection,
    root: u32,
    atoms: Atoms,
    window: u32,
    formats: Vec<(u32, Vec<u8>)>,
    /// Server time when the drag started, for the messages that need one.
    time: u32,
    started: Instant,
    target: Option<Target>,
    /// Whether an app took the data, and what it said when it was done.
    sent: bool,
    finished: Option<bool>,
}

type Fallible<T> = Result<T, Box<dyn std::error::Error>>;

/// Follows the pointer until the button is up and the app under it took the data.
pub(super) fn run(content: &DragOut, picture: &Picture) -> Fallible<DragOutcome> {
    let (x11, screen) = x11rb::connect(None)?;
    let screen = x11.setup().roots[screen].clone();
    let mut drag = Drag::new(x11, &screen, content)?;
    let label = drag.label(&screen, picture)?;
    let escape = drag.escape_key()?;
    loop {
        let pointer = drag.x11.query_pointer(drag.root)?.reply()?;
        let at = (pointer.root_x, pointer.root_y);
        if let Some(label) = label {
            let place = ConfigureWindowAux::new()
                .x(i32::from(at.0) + OFFSET)
                .y(i32::from(at.1) + OFFSET);
            drag.x11.configure_window(label, &place)?;
        }
        let keys = drag.x11.query_keymap()?.reply()?.keys;
        if escape.is_some_and(|key| keys[usize::from(key / 8)] & (1 << (key % 8)) != 0) {
            drag.leave()?;
            return Ok(DragOutcome::Cancelled);
        }
        drag.answer()?;
        drag.hover(at)?;
        if !pointer.mask.contains(KeyButMask::BUTTON1) {
            break;
        }
        std::thread::sleep(STEP);
    }
    if let Some(label) = label {
        drag.x11.unmap_window(label)?;
    }
    drag.drop()
}

impl Drag {
    fn new(x11: RustConnection, screen: &Screen, content: &DragOut) -> Fallible<Self> {
        let atoms = Atoms::new(&x11)?.reply()?;
        let mut formats = Vec::new();
        for (name, data) in super::formats(content) {
            let atom = x11.intern_atom(false, name.as_bytes())?.reply()?.atom;
            formats.push((atom, data));
        }
        let window = x11.generate_id()?;
        let events = CreateWindowAux::new().event_mask(EventMask::PROPERTY_CHANGE);
        x11.create_window(
            x11rb::COPY_DEPTH_FROM_PARENT,
            window,
            screen.root,
            -1,
            -1,
            1,
            1,
            0,
            WindowClass::INPUT_OUTPUT,
            x11rb::COPY_FROM_PARENT,
            &events,
        )?;
        // Changing a property is how a client learns the server's time.
        let name = AtomEnum::WM_NAME;
        x11.change_property8(PropMode::REPLACE, window, name, AtomEnum::STRING, b"drag")?;
        x11.flush()?;
        let time = loop {
            if let Event::PropertyNotify(event) = x11.wait_for_event()? {
                break event.time;
            }
        };
        x11.set_selection_owner(window, atoms.XdndSelection, time)?;
        Ok(Self {
            x11,
            root: screen.root,
            atoms,
            window,
            formats,
            time,
            started: Instant::now(),
            target: None,
            sent: false,
            finished: None,
        })
    }

    fn now(&self) -> u32 {
        let passed = self.started.elapsed().as_millis() as u32;
        self.time.wrapping_add(passed)
    }

    /// A window that shows `picture` and lets the mouse through. `None` on a screen with a colour
    /// depth that the picture does not fit.
    fn label(&self, screen: &Screen, picture: &Picture) -> Fallible<Option<u32>> {
        if screen.root_depth != 24 {
            return Ok(None);
        }
        let (x11, window) = (&self.x11, self.x11.generate_id()?);
        x11.create_window(
            screen.root_depth,
            window,
            screen.root,
            -i16::try_from(picture.width)?,
            0,
            picture.width,
            picture.height,
            0,
            WindowClass::INPUT_OUTPUT,
            screen.root_visual,
            &CreateWindowAux::new().override_redirect(1),
        )?;
        x11.xfixes_query_version(5, 0)?.reply()?;
        let nothing = x11.generate_id()?;
        x11.xfixes_create_region(nothing, &[])?;
        x11.xfixes_set_window_shape_region(window, SK::INPUT, 0, 0, nothing)?;
        // The server shows the background again by itself whenever the window is uncovered.
        let (pixmap, gc) = (x11.generate_id()?, x11.generate_id()?);
        let (width, height) = (picture.width, picture.height);
        x11.create_pixmap(24, pixmap, window, width, height)?;
        x11.create_gc(gc, pixmap, &CreateGCAux::new())?;
        let format = ImageFormat::Z_PIXMAP;
        x11.put_image(
            format,
            pixmap,
            gc,
            width,
            height,
            0,
            0,
            0,
            24,
            &picture.bgra,
        )?;
        let look = x11rb::protocol::xproto::ChangeWindowAttributesAux::new();
        x11.change_window_attributes(window, &look.background_pixmap(pixmap))?;
        x11.map_window(window)?;
        x11.flush()?;
        Ok(Some(window))
    }

    fn escape_key(&self) -> Fallible<Option<u8>> {
        let setup = self.x11.setup();
        let (first, last) = (setup.min_keycode, setup.max_keycode);
        let map = self
            .x11
            .get_keyboard_mapping(first, last - first + 1)?
            .reply()?;
        let per_key = usize::from(map.keysyms_per_keycode).max(1);
        let found = map.keysyms.iter().position(|&key| key == ESCAPE);
        Ok(found.map(|at| first + (at / per_key) as u8))
    }

    /// The topmost window at `at` that takes drops, and its version.
    fn target_at(&self, at: (i16, i16)) -> Fallible<Option<(u32, u32)>> {
        let mut window = self.root;
        loop {
            let aware = self.atoms.XdndAware;
            // A window can go away at any moment. Then nothing is there.
            let Ok(aware) = self
                .x11
                .get_property(false, window, aware, AtomEnum::ATOM, 0, 1)?
                .reply()
            else {
                return Ok(None);
            };
            if let Some(version) = aware.value32().and_then(|mut values| values.next()) {
                return Ok((version >= 3).then_some((window, version.min(VERSION))));
            }
            let Ok(place) = self
                .x11
                .translate_coordinates(self.root, window, at.0, at.1)?
                .reply()
            else {
                return Ok(None);
            };
            if place.child == x11rb::NONE {
                return Ok(None);
            }
            window = place.child;
        }
    }

    /// Tells the window at `at` about the drag.
    fn hover(&mut self, at: (i16, i16)) -> Fallible<()> {
        let found = self.target_at(at)?;
        if found.map(|f| f.0) != self.target.as_ref().map(|t| t.window) {
            self.leave()?;
            if let Some((window, version)) = found {
                let mut data = [self.window, version << 24, 0, 0, 0];
                for (slot, (atom, _)) in data[2..].iter_mut().zip(&self.formats) {
                    *slot = *atom;
                }
                self.tell(window, self.atoms.XdndEnter, data)?;
                self.target = Some(Target {
                    window,
                    version,
                    accepts: false,
                    waiting: false,
                    at: None,
                });
            }
        }
        let (time, copy) = (self.now(), self.atoms.XdndActionCopy);
        if let Some(target) = &mut self.target
            && !target.waiting
            && target.at != Some(at)
        {
            target.waiting = true;
            target.at = Some(at);
            let window = target.window;
            let place = (u32::from(at.0 as u16) << 16) | u32::from(at.1 as u16);
            let data = [self.window, 0, place, time, copy];
            self.tell(window, self.atoms.XdndPosition, data)?;
        }
        self.x11.flush()?;
        Ok(())
    }

    /// The pointer left the target, or the drag is over.
    fn leave(&mut self) -> Fallible<()> {
        if let Some(target) = self.target.take() {
            let data = [self.window, 0, 0, 0, 0];
            self.tell(target.window, self.atoms.XdndLeave, data)?;
            self.x11.flush()?;
        }
        Ok(())
    }

    /// The user let go: hands over the data and waits until the app has it.
    fn drop(&mut self) -> Fallible<DragOutcome> {
        let end = Instant::now() + PATIENCE;
        while self.target.as_ref().is_some_and(|target| target.waiting) && Instant::now() < end {
            std::thread::sleep(STEP);
            self.answer()?;
        }
        let Some(target) = self.target.as_ref().filter(|target| target.accepts) else {
            self.leave()?;
            return Ok(DragOutcome::Cancelled);
        };
        let version = target.version;
        let data = [self.window, 0, self.now(), 0, 0];
        self.tell(target.window, self.atoms.XdndDrop, data)?;
        self.x11.flush()?;
        while self.finished.is_none() && Instant::now() < end {
            std::thread::sleep(STEP);
            self.answer()?;
        }
        // Only version 5 says whether it worked.
        let dropped = match self.finished {
            Some(accepted) => accepted || version < 5,
            None => self.sent,
        };
        Ok(if dropped {
            DragOutcome::Dropped
        } else {
            DragOutcome::Cancelled
        })
    }

    /// Handles what other apps sent.
    fn answer(&mut self) -> Fallible<()> {
        while let Some(event) = self.x11.poll_for_event()? {
            match event {
                Event::ClientMessage(event) => {
                    let data = event.data.as_data32();
                    let Some(target) = &mut self.target else {
                        continue;
                    };
                    if data[0] != target.window {
                        continue;
                    }
                    if event.type_ == self.atoms.XdndStatus {
                        target.waiting = false;
                        target.accepts = data[1] & 1 != 0;
                    } else if event.type_ == self.atoms.XdndFinished {
                        self.finished = Some(data[1] & 1 != 0);
                    }
                }
                Event::SelectionRequest(event) => self.hand_over(&event)?,
                _ => {}
            }
        }
        Ok(())
    }

    fn hand_over(&mut self, request: &SelectionRequestEvent) -> Fallible<()> {
        let (window, wanted) = (request.requestor, request.target);
        let property = match request.property {
            x11rb::NONE => wanted,
            property => property,
        };
        let replace = PropMode::REPLACE;
        let known = if wanted == self.atoms.TARGETS {
            let list: Vec<u32> = self.formats.iter().map(|(atom, _)| *atom).collect();
            self.x11
                .change_property32(replace, window, property, AtomEnum::ATOM, &list)?;
            true
        } else if let Some((_, data)) = self.formats.iter().find(|(atom, _)| *atom == wanted) {
            self.x11
                .change_property8(replace, window, property, wanted, data)?;
            self.sent = true;
            true
        } else {
            false
        };
        let reply = SelectionNotifyEvent {
            response_type: SELECTION_NOTIFY_EVENT,
            sequence: 0,
            time: request.time,
            requestor: window,
            selection: request.selection,
            target: wanted,
            property: if known { property } else { x11rb::NONE },
        };
        self.x11
            .send_event(false, window, EventMask::NO_EVENT, reply)?;
        self.x11.flush()?;
        Ok(())
    }

    fn tell(&self, window: u32, kind: u32, data: [u32; 5]) -> Fallible<()> {
        let message = ClientMessageEvent::new(32, window, kind, data);
        self.x11
            .send_event(false, window, EventMask::NO_EVENT, message)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use x11rb::protocol::xproto::{BUTTON_PRESS_EVENT, BUTTON_RELEASE_EVENT, MOTION_NOTIFY_EVENT};
    use x11rb::protocol::xtest::ConnectionExt as _;

    /// Another app that takes files, and the hand on the mouse.
    struct Other {
        x11: RustConnection,
        root: u32,
        window: u32,
        atoms: Atoms,
    }

    impl Other {
        fn open() -> Fallible<Self> {
            let (x11, screen) = x11rb::connect(None)?;
            let root = x11.setup().roots[screen].root;
            let atoms = Atoms::new(&x11)?.reply()?;
            let window = x11.generate_id()?;
            x11.create_window(
                x11rb::COPY_DEPTH_FROM_PARENT,
                window,
                root,
                100,
                100,
                200,
                200,
                0,
                WindowClass::INPUT_OUTPUT,
                x11rb::COPY_FROM_PARENT,
                &CreateWindowAux::new().override_redirect(1),
            )?;
            let (aware, kind) = (atoms.XdndAware, AtomEnum::ATOM);
            x11.change_property32(PropMode::REPLACE, window, aware, kind, &[VERSION])?;
            x11.map_window(window)?;
            x11.sync()?;
            Ok(Self {
                x11,
                root,
                window,
                atoms,
            })
        }

        fn mouse(&self, event: u8, (x, y): (i16, i16)) -> Fallible<()> {
            let button = u8::from(event != MOTION_NOTIFY_EVENT);
            self.x11
                .xtest_fake_input(event, button, 0, self.root, x, y, 0)?;
            self.x11.sync()?;
            Ok(())
        }

        fn tell(&self, source: u32, kind: u32, data: [u32; 5]) -> Fallible<()> {
            let message = ClientMessageEvent::new(32, source, kind, data);
            self.x11
                .send_event(false, source, EventMask::NO_EVENT, message)?;
            self.x11.flush()?;
            Ok(())
        }

        /// Takes what is dropped and returns the file list.
        fn receive(&self) -> Fallible<String> {
            let list = self.x11.intern_atom(false, b"text/uri-list")?.reply()?.atom;
            let atoms = &self.atoms;
            let (mut source, mut let_go) = (0, false);
            loop {
                match self.x11.wait_for_event()? {
                    Event::ClientMessage(event) => {
                        let data = event.data.as_data32();
                        source = data[0];
                        if event.type_ == atoms.XdndEnter {
                            assert_eq!(data[2], list);
                        } else if event.type_ == atoms.XdndPosition {
                            let answer = [self.window, 1, 0, 0, atoms.XdndActionCopy];
                            self.tell(source, atoms.XdndStatus, answer)?;
                            if !std::mem::replace(&mut let_go, true) {
                                self.mouse(BUTTON_RELEASE_EVENT, (0, 0))?;
                            }
                        } else if event.type_ == atoms.XdndDrop {
                            let (selection, time) = (atoms.XdndSelection, data[2]);
                            self.x11
                                .convert_selection(self.window, selection, list, list, time)?;
                            self.x11.flush()?;
                        }
                    }
                    Event::SelectionNotify(event) => {
                        assert_eq!(event.property, list);
                        let value = self
                            .x11
                            .get_property(true, self.window, list, AtomEnum::ANY, 0, 1024)?
                            .reply()?
                            .value;
                        let answer = [self.window, 1, atoms.XdndActionCopy, 0, 0];
                        self.tell(source, atoms.XdndFinished, answer)?;
                        return Ok(String::from_utf8(value)?);
                    }
                    _ => {}
                }
            }
        }
    }

    fn drag() -> std::thread::JoinHandle<DragOutcome> {
        std::thread::spawn(|| {
            let content = DragOut::files(["/tmp/a b.txt", "/tmp/c.png"]);
            let picture = Picture {
                width: 40,
                height: 20,
                bgra: vec![255; 40 * 20 * 4],
            };
            run(&content, &picture).unwrap()
        })
    }

    #[test]
    #[ignore = "needs an X server and moves its mouse"]
    fn the_real_drag_and_drop() {
        let other = Other::open().unwrap();
        other.mouse(MOTION_NOTIFY_EVENT, (20, 20)).unwrap();
        other.mouse(BUTTON_PRESS_EVENT, (0, 0)).unwrap();
        let over_nothing = drag();
        std::thread::sleep(Duration::from_millis(200));
        other.mouse(BUTTON_RELEASE_EVENT, (0, 0)).unwrap();
        assert_eq!(over_nothing.join().unwrap(), DragOutcome::Cancelled);

        other.mouse(BUTTON_PRESS_EVENT, (0, 0)).unwrap();
        let over_app = drag();
        std::thread::sleep(Duration::from_millis(200));
        other.mouse(MOTION_NOTIFY_EVENT, (150, 150)).unwrap();
        let files = other.receive().unwrap();
        assert_eq!(over_app.join().unwrap(), DragOutcome::Dropped);
        assert_eq!(files, "file:///tmp/a%20b.txt\r\nfile:///tmp/c.png\r\n");
    }
}
