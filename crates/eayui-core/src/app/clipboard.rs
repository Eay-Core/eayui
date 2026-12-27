//! Clipboard access for apps: text, images and files, without blocking the window (#274).
//! Built-in text fields copy and paste on their own, see `runner_input.rs`.

use super::AppHandle;
use crate::element::Message;
use std::path::PathBuf;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::{OnceLock, mpsc};

/// A kind of clipboard content.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ClipboardFormat {
    /// Plain text.
    Text,
    /// A picture.
    Image,
    /// Paths of files and folders.
    Files,
}

/// Content to put on the clipboard, or read from it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ClipboardData {
    /// Plain text.
    Text(String),
    /// A picture.
    Image {
        /// Width in pixels.
        width: u32,
        /// Height in pixels.
        height: u32,
        /// RGBA8 pixels, row by row: `width * height * 4` bytes.
        rgba: Vec<u8>,
    },
    /// Paths of files and folders.
    Files(Vec<PathBuf>),
}

/// What [`AppHandle::read_clipboard`] found.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ClipboardContent {
    /// The content.
    pub data: ClipboardData,
    /// Whether the app that copied it marked it as secret, as password managers do. Do not store
    /// or show it then. Always `false` on the web and iOS, which do not tell.
    pub secret: bool,
}

/// Why a clipboard request gave nothing.
// `first_of` returns the greatest one, so the most useful answer comes last.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, thiserror::Error)]
#[non_exhaustive]
pub enum ClipboardError {
    /// This platform cannot do it.
    #[error("not supported here: {0}")]
    Unsupported(&'static str),
    /// The clipboard is empty or holds none of the requested formats.
    #[error("the clipboard holds none of the requested formats")]
    Empty,
    /// The system or the browser refused, or the content was unusable.
    #[error("clipboard failed: {0}")]
    Failed(String),
}

pub(super) type Reply<T> = std::result::Result<T, ClipboardError>;

impl AppHandle {
    /// Reads the first of `formats` that the clipboard holds and sends it to
    /// [`EayApp::update`](super::EayApp::update) through `map`. The window does not wait for it.
    ///
    /// | | macOS, Windows, Linux | Web | iOS | Android |
    /// |---|---|---|---|---|
    /// | Text | yes | yes | yes | yes |
    /// | Images | yes | PNG | no | no |
    /// | Files | yes | no | no | no |
    /// | [`ClipboardContent::secret`] | yes | no | no | yes |
    /// | [`Self::watch_clipboard`] | yes | no | no | no |
    ///
    /// Browsers ask the user first, and allow it only on HTTPS or localhost, during a click or a
    /// key press. Images are converted on the page's own thread there, so a large one pauses the
    /// page for a moment.
    ///
    /// ```
    /// use eayui_core::{AppHandle, ClipboardContent, ClipboardError, ClipboardFormat, Message};
    ///
    /// #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    /// enum Msg {
    ///     Pasted(Result<ClipboardContent, ClipboardError>),
    /// }
    /// impl Message for Msg {}
    ///
    /// fn paste(handle: &AppHandle) {
    ///     handle.read_clipboard(&[ClipboardFormat::Image, ClipboardFormat::Text], Msg::Pasted);
    /// }
    /// ```
    pub fn read_clipboard<M: Message + Send>(
        &self,
        formats: &[ClipboardFormat],
        map: impl FnOnce(std::result::Result<ClipboardContent, ClipboardError>) -> M + Send + 'static,
    ) {
        if let Some(host) = self.test_host() {
            self.dispatch(map(host.read(formats)));
            return;
        }
        let handle = self.clone();
        #[cfg(not(target_arch = "wasm32"))]
        {
            let formats = formats.to_vec();
            run(move || handle.dispatch(map(native::read(&formats))));
        }
        #[cfg(target_arch = "wasm32")]
        super::clipboard_web::read(formats, move |result| handle.dispatch(map(result)));
    }

    /// Replaces the clipboard with `data` and reports the outcome through `map`. The window does
    /// not wait for it. Requests run in the order they were made, except in browsers: wait for the
    /// answer before the next request there.
    ///
    /// When the user copies in a text field before the request had its turn, that text stays on
    /// the clipboard, and the answer is still `Ok`.
    ///
    /// The table at [`Self::read_clipboard`] says what each platform supports.
    pub fn write_clipboard<M: Message + Send>(
        &self,
        data: ClipboardData,
        map: impl FnOnce(std::result::Result<(), ClipboardError>) -> M + Send + 'static,
    ) {
        if let Err(err) = data.check() {
            self.dispatch(map(Err(err)));
            return;
        }
        if let Some(host) = self.test_host() {
            host.set(Some(ClipboardContent {
                data,
                secret: false,
            }));
            self.dispatch(map(Ok(())));
            return;
        }
        let handle = self.clone();
        #[cfg(not(target_arch = "wasm32"))]
        {
            let write = native::write(data);
            run(move || handle.dispatch(map(write())));
        }
        #[cfg(target_arch = "wasm32")]
        super::clipboard_web::write(data, move |result| handle.dispatch(map(result)));
    }

    /// Sends a message after every clipboard change, this app's own included, until the app
    /// exits. Call it once, for example in [`EayApp::on_start`](super::EayApp::on_start).
    ///
    /// Where changes cannot be watched it sends one `Err`. An app that clears the clipboard
    /// before it fills it can cause two messages, and then the first read finds nothing. macOS
    /// has no such event: eayui looks four times a second, so several copies within that time
    /// give one message.
    pub fn watch_clipboard<M: Message + Send>(
        &self,
        map: impl Fn(std::result::Result<(), ClipboardError>) -> M + Send + 'static,
    ) {
        let handle = self.clone();
        if let Some(host) = self.test_host() {
            host.watch(Box::new(move || Box::new(map(Ok(())))));
            return;
        }
        #[cfg(any(target_arch = "wasm32", target_os = "ios", target_os = "android"))]
        handle.dispatch(map(Err(ClipboardError::Unsupported("clipboard changes"))));
        #[cfg(not(any(target_arch = "wasm32", target_os = "ios", target_os = "android")))]
        run(move || {
            // Requests made after this one wait until watching has begun, so none is missed.
            let (ready, begun) = mpsc::channel::<()>();
            std::thread::spawn(move || {
                let changed = || handle.send_message(map(Ok(())));
                let ready = move || {
                    let _ = ready.send(());
                };
                if let Err(err) = native::watch(ready, changed) {
                    handle.dispatch(map(Err(err)));
                }
            });
            let _ = begun.recv_timeout(std::time::Duration::from_secs(2));
        });
    }
}

impl ClipboardData {
    /// The format of this content.
    #[must_use]
    pub const fn format(&self) -> ClipboardFormat {
        match self {
            Self::Text(_) => ClipboardFormat::Text,
            Self::Image { .. } => ClipboardFormat::Image,
            Self::Files(_) => ClipboardFormat::Files,
        }
    }

    /// Refuses what the system calls would read out of bounds or not at all.
    fn check(&self) -> Reply<()> {
        let problem = match self {
            Self::Image {
                width,
                height,
                rgba,
            } => {
                let bytes = (*width as usize)
                    .checked_mul(*height as usize)
                    .and_then(|pixels| pixels.checked_mul(4));
                (bytes != Some(rgba.len()) || rgba.is_empty())
                    .then_some("an image needs width * height * 4 bytes")
            }
            Self::Files(paths) => paths.is_empty().then_some("no files to copy"),
            Self::Text(_) => None,
        };
        problem.map_or(Ok(()), |text| Err(ClipboardError::Failed(text.into())))
    }
}

/// Compresses RGBA8 pixels.
pub(super) fn png(width: u32, height: u32, rgba: &[u8]) -> Reply<Vec<u8>> {
    use image::ImageEncoder;
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(rgba, width, height, image::ExtendedColorType::Rgba8)
        .map_err(|err| ClipboardError::Failed(err.to_string()))?;
    Ok(bytes)
}

/// The first format that `read` can give, or the most useful of the errors.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn first_of(
    formats: &[ClipboardFormat],
    mut read: impl FnMut(ClipboardFormat) -> Reply<ClipboardData>,
) -> Reply<ClipboardData> {
    let mut worst = None;
    for &format in formats {
        match read(format) {
            Ok(data) => return Ok(data),
            Err(err) => worst = worst.max(Some(err)),
        }
    }
    Err(worst.unwrap_or(ClipboardError::Empty))
}

#[cfg(not(target_arch = "wasm32"))]
type Job = Box<dyn FnOnce() + Send>;

/// The clipboard thread, started by the first request.
#[cfg(not(target_arch = "wasm32"))]
static QUEUE: OnceLock<mpsc::Sender<Job>> = OnceLock::new();

/// Runs `job` on the clipboard thread, after the jobs before it.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn run(job: impl FnOnce() + Send + 'static) {
    let queue = QUEUE.get_or_init(|| {
        let (queue, jobs) = mpsc::channel::<Job>();
        std::thread::spawn(move || {
            for job in jobs {
                // A panic in the app's `map` must not end the clipboard.
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    #[cfg(target_vendor = "apple")]
                    objc2::rc::autoreleasepool(|_| job());
                    #[cfg(not(target_vendor = "apple"))]
                    job();
                }));
            }
        });
        queue
    });
    let _ = queue.send(Box::new(job));
}

/// Finishes the requests made so far and lets go of the clipboard. On X11 this hands the copied
/// text to the clipboard manager, so it stays after the app is gone.
#[cfg(not(any(target_arch = "wasm32", target_os = "ios", target_os = "android")))]
pub(super) fn close() {
    if QUEUE.get().is_none() {
        native::release();
        return;
    }
    let (done, closed) = mpsc::channel();
    run(move || {
        native::release();
        let _ = done.send(());
    });
    // Another app that does not answer must not keep this one from closing.
    let _ = closed.recv_timeout(std::time::Duration::from_secs(2));
}

#[cfg(not(any(target_arch = "wasm32", target_os = "ios", target_os = "android")))]
use super::clipboard_desktop as native;

#[cfg(any(target_os = "ios", target_os = "android"))]
mod native {
    use super::super::mobile;
    use super::{ClipboardContent, ClipboardData, ClipboardError, ClipboardFormat, Reply};

    const TEXT_ONLY: ClipboardError = ClipboardError::Unsupported("phones copy text only");

    pub(super) fn read(formats: &[ClipboardFormat]) -> Reply<ClipboardContent> {
        let data = super::first_of(formats, |format| match format {
            ClipboardFormat::Text => mobile::read_clipboard()
                .filter(|text| !text.is_empty())
                .map(ClipboardData::Text)
                .ok_or(ClipboardError::Empty),
            _ => Err(TEXT_ONLY),
        })?;
        let secret = mobile::clipboard_is_secret();
        Ok(ClipboardContent { data, secret })
    }

    pub(super) fn write(data: ClipboardData) -> impl FnOnce() -> Reply<()> + Send {
        move || {
            let ClipboardData::Text(text) = data else {
                return Err(TEXT_ONLY);
            };
            mobile::write_clipboard(&text);
            Ok(())
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use ClipboardError::{Empty, Failed, Unsupported};
    use ClipboardFormat::{Files, Image, Text};

    fn image(width: u32, height: u32, bytes: usize) -> ClipboardData {
        ClipboardData::Image {
            width,
            height,
            rgba: vec![0; bytes],
        }
    }

    #[test]
    fn only_complete_content_is_written() {
        assert!(image(2, 3, 24).check().is_ok());
        for broken in [
            image(0, 0, 0),
            image(2, 3, 23),
            image(u32::MAX, u32::MAX, 4),
            ClipboardData::Files(vec![]),
        ] {
            assert!(matches!(broken.check(), Err(Failed(_))), "{broken:?}");
        }
    }

    #[test]
    fn the_first_format_wins_and_the_most_useful_error_stays() {
        let text = || Ok(ClipboardData::Text("hi".into()));
        let broken = || Err(Failed("broken".into()));
        let read = first_of(
            &[Image, Text],
            |f| if f == Text { text() } else { broken() },
        );
        assert_eq!(read, text(), "text after a broken image");
        let read = first_of(&[Files, Text], |f| {
            Err(if f == Text {
                Empty
            } else {
                Unsupported("files")
            })
        });
        assert_eq!(read, Err(Empty));
        let read = first_of(&[Files], |_| Err(Unsupported("files")));
        assert_eq!(read, Err(Unsupported("files")));
        assert_eq!(first_of(&[], |_| text()), Err(Empty));
    }

    #[test]
    fn requests_keep_their_order_and_survive_a_panic() {
        let (tx, rx) = mpsc::channel();
        for n in 0..3 {
            let tx = tx.clone();
            run(move || {
                tx.send(n).unwrap();
                assert_ne!(n, 1, "a panic in the app's own code");
            });
        }
        let next = || rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
        assert_eq!([next(), next(), next()], [0, 1, 2]);
    }
}
