//! The desktop clipboard through `arboard`, plus what it does not offer: the marks that password
//! managers set, and news about changes (#274).

use super::clipboard::{
    ClipboardContent, ClipboardData, ClipboardError, ClipboardFormat, Reply, first_of, run,
};
use arboard::Clipboard;
use std::sync::{Mutex, MutexGuard, PoisonError, TryLockError};

/// One handle for the whole app, kept open: X11 drops copied content once the last one is gone.
static CLIPBOARD: Mutex<Option<Clipboard>> = Mutex::new(None);

/// What text fields copied. They do not queue, so an older request must not overwrite them.
#[derive(Default)]
struct Copied {
    count: u64,
    /// The newest text, while it waits for a request to finish.
    waiting: Option<String>,
}

static COPIED: Mutex<Copied> = Mutex::new(Copied {
    count: 0,
    waiting: None,
});

fn lock() -> MutexGuard<'static, Option<Clipboard>> {
    CLIPBOARD.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Never held while waiting for [`lock`].
fn copied() -> MutexGuard<'static, Copied> {
    COPIED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether the handle itself may be the problem, and not the content.
fn is_broken<T>(result: &Result<T, arboard::Error>) -> bool {
    use arboard::Error::{ContentNotAvailable, ConversionFailure};
    !matches!(result, Ok(_) | Err(ContentNotAvailable | ConversionFailure))
}

/// Runs `op` on the kept handle, opening it first if needed. After a failure the next call opens
/// a new one, for example because the display server restarted.
fn on<T>(
    slot: &mut Option<Clipboard>,
    op: impl FnOnce(&mut Clipboard) -> Result<T, arboard::Error>,
) -> Result<T, arboard::Error> {
    let handle = match slot {
        Some(handle) => handle,
        None => slot.insert(Clipboard::new()?),
    };
    let result = op(handle);
    // Closing for any other reason would lose what this app copied.
    if is_broken(&result) {
        *slot = None;
    }
    result
}

/// Runs `op` for a request on the clipboard thread.
fn with<T>(op: impl FnOnce(&mut Clipboard) -> Result<T, arboard::Error>) -> Reply<T> {
    let mut slot = lock();
    // Windows does not allow two at a time, and macOS has no gain from it.
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    let result = on(&mut slot, op);
    // On Linux another app can take seconds to answer. Text fields must not wait for that, so
    // this uses a second handle and leaves the kept one free.
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let result = {
        let opened = on(&mut slot, |_| Clipboard::new());
        drop(slot);
        let result = opened.and_then(|mut handle| op(&mut handle));
        if is_broken(&result) {
            *lock() = None;
        }
        result
    };
    result.map_err(|err| match err {
        arboard::Error::ContentNotAvailable => ClipboardError::Empty,
        err => ClipboardError::Failed(err.to_string()),
    })
}

/// Copies text from a text field.
pub(super) fn write_text(text: &str) {
    let number = {
        let mut copied = copied();
        copied.count += 1;
        copied.waiting = None;
        copied.count
    };
    let written = match CLIPBOARD.try_lock() {
        Ok(mut slot) => on(&mut slot, |handle| handle.set_text(text)),
        Err(TryLockError::Poisoned(slot)) => {
            on(&mut slot.into_inner(), |handle| handle.set_text(text))
        }
        // A request is reading, which can take a while.
        Err(TryLockError::WouldBlock) => {
            copied().waiting = Some(text.to_owned());
            let write = write(ClipboardData::Text(text.to_owned()));
            run(move || {
                let _ = write();
                let mut copied = copied();
                if copied.count == number {
                    copied.waiting = None;
                }
            });
            Ok(())
        }
    };
    // The caller keeps the text as well and pastes that when there is no system clipboard.
    let _ = written;
}

/// The text to paste into a text field: `Some("")` when the clipboard holds none, `None` when
/// there is no clipboard.
pub(super) fn read_text() -> Option<String> {
    let waiting = copied().waiting.clone();
    if waiting.is_some() {
        return waiting;
    }
    match on(&mut lock(), Clipboard::get_text) {
        Ok(text) => Some(text),
        Err(arboard::Error::ContentNotAvailable) => Some(String::new()),
        Err(_) => None,
    }
}

/// The files to paste, none while a text field's copy still waits to be written.
pub(super) fn read_files() -> Vec<std::path::PathBuf> {
    if copied().waiting.is_some() {
        return Vec::new();
    }
    on(&mut lock(), |handle| handle.get().file_list()).unwrap_or_default()
}

pub(super) fn read(formats: &[ClipboardFormat]) -> Reply<ClipboardContent> {
    // Looked at twice, because the mark can arrive after the content.
    let before = is_secret();
    let data = first_of(formats, |format| match format {
        ClipboardFormat::Text => with(Clipboard::get_text)
            .and_then(|text| some_or_empty(!text.is_empty(), ClipboardData::Text(text))),
        ClipboardFormat::Files => with(|handle| handle.get().file_list())
            .and_then(|paths| some_or_empty(!paths.is_empty(), ClipboardData::Files(paths))),
        ClipboardFormat::Image => {
            let image = with(Clipboard::get_image)?;
            let size = u32::try_from(image.width)
                .ok()
                .zip(u32::try_from(image.height).ok());
            let (width, height) =
                size.ok_or_else(|| ClipboardError::Failed("the image is too large".into()))?;
            Ok(ClipboardData::Image {
                width,
                height,
                rgba: image.bytes.into_owned(),
            })
        }
    })?;
    let secret = before || is_secret();
    Ok(ClipboardContent { data, secret })
}

fn some_or_empty(some: bool, data: ClipboardData) -> Reply<ClipboardData> {
    if some {
        Ok(data)
    } else {
        Err(ClipboardError::Empty)
    }
}

/// The request to write `data`. It does nothing if a text field copied something since it was
/// made.
pub(super) fn write(data: ClipboardData) -> impl FnOnce() -> Reply<()> + Send {
    let number = copied().count;
    move || put(data, || copied().count == number)
}

fn put(data: ClipboardData, is_newest: impl Fn() -> bool) -> Reply<()> {
    let with = |op: &mut dyn FnMut(&mut Clipboard) -> Result<(), arboard::Error>| {
        with(|handle| if is_newest() { op(handle) } else { Ok(()) })
    };
    match data {
        ClipboardData::Text(text) => with(&mut |handle| handle.set_text(text.as_str())),
        ClipboardData::Image {
            width,
            height,
            rgba,
        } => with(&mut |handle| {
            handle.set_image(arboard::ImageData {
                width: width as usize,
                height: height as usize,
                bytes: rgba.as_slice().into(),
            })
        }),
        ClipboardData::Files(paths) => {
            // arboard leaves out what it cannot find, without a word.
            for path in &paths {
                path.canonicalize()
                    .map_err(|err| ClipboardError::Failed(format!("{}: {err}", path.display())))?;
            }
            with(&mut |handle| {
                // arboard would leave older text beside the files on Windows.
                #[cfg(target_os = "windows")]
                handle.clear()?;
                handle.set().file_list(&paths)
            })
        }
    }
}

/// Lets go of the clipboard, see [`super::clipboard::close`].
pub(super) fn release() {
    *lock() = None;
}

/// Calls [`release`] also when this thread ends by a panic or `std::process::exit`, so that X11
/// keeps the copied text then as well.
#[cfg(target_os = "linux")]
pub(super) fn release_at_exit() {
    struct AtExit;
    impl Drop for AtExit {
        fn drop(&mut self) {
            release();
        }
    }
    thread_local!(static AT_EXIT: AtExit = const { AtExit });
    AT_EXIT.with(|_| ());
}

#[cfg(target_os = "linux")]
pub(super) use super::clipboard_linux::{is_secret, watch};
#[cfg(target_os = "macos")]
use macos::is_secret;
#[cfg(target_os = "macos")]
pub(super) use macos::watch;
#[cfg(target_os = "windows")]
use windows::is_secret;
#[cfg(target_os = "windows")]
pub(super) use windows::watch;

#[cfg(target_os = "macos")]
mod macos {
    use super::{Reply, lock};
    use objc2::rc::{Retained, autoreleasepool};
    use objc2::runtime::NSObject;
    use objc2::{class, msg_send, msg_send_id};
    use objc2_foundation::NSString;
    use std::time::Duration;

    /// Number of the change, number of types and whether the content is marked as secret. An app
    /// can add content after the number went up, so the number alone is not enough.
    type State = (isize, usize, bool);

    fn state() -> State {
        let _one_at_a_time = lock();
        // SAFETY: `NSPasteboard` may be used from any thread, and the lock keeps `arboard` out.
        autoreleasepool(|_| unsafe {
            let board: Option<Retained<NSObject>> =
                msg_send_id![class!(NSPasteboard), generalPasteboard];
            let Some(board) = board else {
                return State::default();
            };
            let number: isize = msg_send![&board, changeCount];
            let types: Option<Retained<NSObject>> = msg_send_id![&board, types];
            let Some(types) = types else {
                return (number, 0, false);
            };
            let count: usize = msg_send![&types, count];
            // The second one is the older name, see nspasteboard.org.
            let secret = [
                "org.nspasteboard.ConcealedType",
                "com.agilebits.onepassword",
            ]
            .iter()
            .any(|name| msg_send![&types, containsObject: &*NSString::from_str(name)]);
            (number, count, secret)
        })
    }

    pub(super) fn is_secret() -> bool {
        state().2
    }

    /// macOS does not tell about changes, so this looks. It waits until the content stays the
    /// same for one look, because an app fills the clipboard in several steps.
    pub(in super::super) fn watch(ready: impl FnOnce(), changed: impl Fn() -> bool) -> Reply<()> {
        let (mut last, mut moved) = (state(), false);
        ready();
        loop {
            std::thread::sleep(Duration::from_millis(250));
            if settled(&mut last, &mut moved, state()) && !changed() {
                return Ok(());
            }
        }
    }

    fn settled(last: &mut State, moved: &mut bool, now: State) -> bool {
        if *last != now {
            *last = now;
            *moved = true;
            return false;
        }
        std::mem::take(moved)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// How many messages these looks at the clipboard give.
        fn messages(looks: &[State]) -> usize {
            let (mut last, mut moved) = (looks[0], false);
            looks[1..]
                .iter()
                .filter(|&&now| settled(&mut last, &mut moved, now))
                .count()
        }

        #[test]
        fn a_change_is_told_once_it_is_complete() {
            let old = (1, 2, false);
            assert_eq!(messages(&[old, old, old]), 0);
            let full = (2, 3, false);
            assert_eq!(messages(&[old, full, full, full]), 1);
            let empty = (2, 0, false);
            assert_eq!(messages(&[old, empty, full, full]), 1);
            assert_eq!(messages(&[old, empty, empty, full, full]), 2);
            let marked = (2, 4, true);
            assert_eq!(messages(&[old, full, full, marked, marked]), 2);
        }
    }
}

#[cfg(target_os = "windows")]
mod windows {
    use super::{ClipboardError, Reply, lock};
    use windows_sys::Win32::System::DataExchange::AddClipboardFormatListener;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, GetMessageW, HWND_MESSAGE, MSG, WM_CLIPBOARDUPDATE,
    };

    /// The two marks that keep content out of the Windows clipboard history.
    pub(super) fn is_secret() -> bool {
        let _one_at_a_time = lock();
        let available = |name| {
            let format = clipboard_win::register_format(name)?.get();
            clipboard_win::is_format_avail(format).then_some(format)
        };
        if available("ExcludeClipboardContentFromMonitorProcessing").is_some() {
            return true;
        }
        let Some(history) = available("CanIncludeInClipboardHistory") else {
            return false;
        };
        // One means yes, zero means no. Without an answer it is safer to assume no.
        let Ok(_open) = clipboard_win::Clipboard::new_attempts(5) else {
            return true;
        };
        let mut answer = [0u8; 4];
        let _ = clipboard_win::raw::get(history, &mut answer);
        u32::from_ne_bytes(answer) == 0
    }

    pub(in super::super) fn watch(ready: impl FnOnce(), changed: impl Fn() -> bool) -> Reply<()> {
        let failed = |what: &str| {
            let err = std::io::Error::last_os_error();
            Err(ClipboardError::Failed(format!("{what}: {err}")))
        };
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        // SAFETY: a window without a screen presence, made and used on this thread only. The
        // class name ends in zero, and every other pointer may be null.
        unsafe {
            let window = CreateWindowExW(
                0,
                class.as_ptr(),
                std::ptr::null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                0,
                0,
                std::ptr::null(),
            );
            if window == 0 {
                return failed("no window for clipboard changes");
            }
            if AddClipboardFormatListener(window) == 0 {
                return failed("no clipboard changes");
            }
            ready();
            let mut message: MSG = std::mem::zeroed();
            // The notice is posted, so it needs no window procedure.
            while GetMessageW(&raw mut message, window, 0, 0) > 0 {
                if message.message == WM_CLIPBOARDUPDATE && !changed() {
                    break;
                }
            }
            DestroyWindow(window);
        }
        Ok(())
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
fn is_secret() -> bool {
    false
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
pub(super) fn watch(_ready: impl FnOnce(), _changed: impl Fn() -> bool) -> Reply<()> {
    Err(ClipboardError::Unsupported("clipboard changes"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    /// CI runs this on every desktop. By hand it replaces what is on your clipboard:
    /// `cargo test -p eayui-core --lib -- --ignored the_real_clipboard`.
    #[test]
    #[ignore = "replaces the content of the real clipboard"]
    fn the_real_clipboard_keeps_formats_marks_and_changes() {
        let (told, changes) = mpsc::channel();
        let (ready, begun) = mpsc::channel();
        std::thread::spawn(move || {
            let ready = move || ready.send(()).unwrap();
            watch(ready, || told.send(()).is_ok()).unwrap();
        });
        let soon = Duration::from_secs(10);
        begun.recv_timeout(soon).expect("watching begins");

        let file = std::env::temp_dir().join("eayui clipboard test.txt");
        std::fs::write(&file, "x").unwrap();
        for data in [
            ClipboardData::Text("héllo".into()),
            ClipboardData::Image {
                width: 2,
                height: 1,
                rgba: vec![255, 0, 0, 255, 0, 0, 255, 255],
            },
            ClipboardData::Files(vec![file.clone()]),
        ] {
            while changes.try_recv().is_ok() {}
            write(data.clone())().unwrap();
            changes.recv_timeout(soon).expect("a change is told");
            let content = read(&[data.format()]).unwrap();
            assert!(!content.secret, "{data:?}");
            match (content.data, &data) {
                // The system may write the same path in another way.
                (ClipboardData::Files(paths), ClipboardData::Files(_)) => {
                    assert_eq!(read_files(), paths);
                    assert_eq!(paths.len(), 1);
                    let same = paths[0].canonicalize().unwrap() == file.canonicalize().unwrap();
                    assert!(same, "{paths:?}");
                }
                (read, written) => assert_eq!(read, *written),
            }
        }
        #[cfg(target_os = "windows")]
        assert_eq!(read(&[ClipboardFormat::Text]), Err(ClipboardError::Empty));
        std::fs::remove_file(file).unwrap();

        // As a password manager does it.
        #[cfg(target_os = "macos")]
        use arboard::SetExtApple as _;
        #[cfg(target_os = "linux")]
        use arboard::SetExtLinux as _;
        #[cfg(target_os = "windows")]
        use arboard::SetExtWindows as _;
        with(|handle| handle.set().exclude_from_history().text("hunter2")).unwrap();
        let content = read(&[ClipboardFormat::Files, ClipboardFormat::Text]).unwrap();
        assert_eq!(content.data, ClipboardData::Text("hunter2".into()));
        assert!(content.secret);
        assert_eq!(read_text().as_deref(), Some("hunter2"));
        assert!(read_files().is_empty());
        // A field copies while a request waits, and pastes at once.
        let older = write(ClipboardData::Text("older".into()));
        write_text("over");
        assert_eq!(older(), Ok(()));
        assert_eq!(read_text().as_deref(), Some("over"));
        let busy = lock();
        write_text("later");
        assert_eq!(read_text().as_deref(), Some("later"));
        drop(busy);
        let (done, finished) = mpsc::channel();
        run(move || done.send(()).unwrap());
        finished.recv_timeout(soon).unwrap();
        assert!(copied().waiting.is_none());
        assert_eq!(read_text().as_deref(), Some("later"));
        assert!(!read(&[ClipboardFormat::Text]).unwrap().secret);
        release();
    }
}
