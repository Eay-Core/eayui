//! Password manager marks and clipboard changes on Linux (#274). `arboard` talks to Wayland's
//! data-control protocol when the compositor has it, and to X11 otherwise. So does this.

use super::clipboard::{ClipboardError, Reply};
use std::io::Read;
use std::time::{Duration, Instant};
use wl_clipboard_rs::{paste, utils, watch as wayland};
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xfixes::{ConnectionExt as _, SelectionEventMask};
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, CreateWindowAux, WindowClass};
use x11rb::rust_connection::RustConnection;

/// Password managers offer this type with the content `secret`.
const HINT: &str = "x-kde-passwordManagerHint";

/// The same test as in `arboard`.
fn on_wayland() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some() && utils::is_primary_selection_supported().is_ok()
}

pub(super) fn is_secret() -> bool {
    let hint = if on_wayland() {
        wayland_hint()
    } else {
        x11_hint()
    };
    hint.is_some_and(|hint| hint == b"secret")
}

fn wayland_hint() -> Option<Vec<u8>> {
    let mime = paste::MimeType::Specific(HINT);
    let (pipe, _) = paste::get_contents(
        paste::ClipboardType::Regular,
        paste::Seat::Unspecified,
        mime,
    )
    .ok()?;
    let mut hint = Vec::new();
    pipe.take(64).read_to_end(&mut hint).ok()?;
    Some(hint)
}

fn x11_hint() -> Option<Vec<u8>> {
    let (x11, window) = x11_window()?;
    let atom = |name: &str| {
        Some(
            x11.intern_atom(false, name.as_bytes())
                .ok()?
                .reply()
                .ok()?
                .atom,
        )
    };
    let (clipboard, hint) = (atom("CLIPBOARD")?, atom(HINT)?);
    x11.convert_selection(window, clipboard, hint, hint, x11rb::CURRENT_TIME)
        .ok()?;
    x11.flush().ok()?;
    let give_up = Instant::now() + Duration::from_secs(1);
    loop {
        match x11.poll_for_event().ok()? {
            Some(Event::SelectionNotify(reply)) if reply.property == x11rb::NONE => return None,
            Some(Event::SelectionNotify(_)) => break,
            Some(_) => {}
            None if Instant::now() > give_up => return None,
            None => std::thread::sleep(Duration::from_millis(5)),
        }
    }
    let value = x11
        .get_property(false, window, hint, AtomEnum::ANY, 0, 16)
        .ok()?
        .reply()
        .ok()?;
    Some(value.value)
}

/// A connection of its own with an invisible window that can receive events.
fn x11_window() -> Option<(RustConnection, u32)> {
    let (x11, screen) = x11rb::connect(None).ok()?;
    let root = x11.setup().roots.get(screen)?.root;
    let window = x11.generate_id().ok()?;
    let (class, options) = (WindowClass::INPUT_ONLY, CreateWindowAux::new());
    x11.create_window(0, window, root, 0, 0, 1, 1, 0, class, 0, &options)
        .ok()?
        .check()
        .ok()?;
    Some((x11, window))
}

pub(super) fn watch(ready: impl FnOnce(), changed: impl Fn() -> bool) -> Reply<()> {
    if on_wayland() {
        watch_wayland(ready, changed).map_err(|err| ClipboardError::Failed(err.to_string()))
    } else {
        watch_x11(ready, changed)
            .ok_or_else(|| ClipboardError::Failed("the X server does not tell".into()))
    }
}

fn watch_wayland(ready: impl FnOnce(), changed: impl Fn() -> bool) -> Result<(), paste::Error> {
    let regular = wayland::ClipboardType::Regular;
    let mut watcher = wayland::Watcher::new(regular, paste::Seat::Unspecified)?;
    // The first event is what the clipboard holds already.
    watcher.next_event()?;
    ready();
    while watcher.next_event()?.is_some() {
        if !changed() {
            break;
        }
    }
    Ok(())
}

fn watch_x11(ready: impl FnOnce(), changed: impl Fn() -> bool) -> Option<()> {
    let (x11, window) = x11_window()?;
    let clipboard = x11
        .intern_atom(false, b"CLIPBOARD")
        .ok()?
        .reply()
        .ok()?
        .atom;
    x11.xfixes_query_version(5, 0).ok()?.reply().ok()?;
    let every = SelectionEventMask::SET_SELECTION_OWNER
        | SelectionEventMask::SELECTION_WINDOW_DESTROY
        | SelectionEventMask::SELECTION_CLIENT_CLOSE;
    x11.xfixes_select_selection_input(window, clipboard, every)
        .ok()?
        .check()
        .ok()?;
    ready();
    loop {
        if matches!(x11.wait_for_event().ok()?, Event::XfixesSelectionNotify(_)) && !changed() {
            return Some(());
        }
    }
}
