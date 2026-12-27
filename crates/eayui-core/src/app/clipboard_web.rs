//! The browser clipboard for apps (#274): text and PNG images.

use super::clipboard::{
    ClipboardContent, ClipboardData, ClipboardError, ClipboardFormat, Reply, png,
};
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;

const PNG: &str = "image/png";
const TEXT: &str = "text/plain";
const NO_FILES: ClipboardError = ClipboardError::Unsupported("web pages cannot use file paths");

fn failed(err: impl std::fmt::Display) -> ClipboardError {
    ClipboardError::Failed(err.to_string())
}

/// The browser's own words, such as "Read permission denied".
fn refused(err: JsValue) -> ClipboardError {
    let text = js_sys::Reflect::get(&err, &"message".into()).ok();
    failed(
        text.and_then(|text| text.as_string())
            .unwrap_or_else(|| format!("{err:?}")),
    )
}

pub(super) fn read(
    formats: &[ClipboardFormat],
    done: impl FnOnce(Reply<ClipboardContent>) + 'static,
) {
    let types: Vec<JsValue> = formats
        .iter()
        .filter_map(|format| match format {
            ClipboardFormat::Text => Some(TEXT.into()),
            ClipboardFormat::Image => Some(PNG.into()),
            ClipboardFormat::Files => None,
        })
        .collect();
    if types.is_empty() {
        done(Err(if formats.is_empty() {
            ClipboardError::Empty
        } else {
            NO_FILES
        }));
        return;
    }
    // Asked for right away and not in the task: browsers allow it only during a click or key.
    let answer = js::eayui_core_clipboard_get(types.into_iter().collect());
    wasm_bindgen_futures::spawn_local(async move {
        let found = JsFuture::from(answer).await.map_err(refused);
        done(found.and_then(content));
    });
}

/// `[type, bytes]`, or null when the clipboard holds none of the types or only empty ones.
fn content(found: JsValue) -> Reply<ClipboardContent> {
    if found.is_null() {
        return Err(ClipboardError::Empty);
    }
    let found = js_sys::Array::from(&found);
    let bytes = js_sys::Uint8Array::new(&found.get(1)).to_vec();
    let data = if found.get(0) == PNG {
        let image = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
            .map_err(failed)?
            .into_rgba8();
        ClipboardData::Image {
            width: image.width(),
            height: image.height(),
            rgba: image.into_raw(),
        }
    } else {
        ClipboardData::Text(String::from_utf8_lossy(&bytes).into_owned())
    };
    let secret = false;
    Ok(ClipboardContent { data, secret })
}

pub(super) fn write(data: ClipboardData, done: impl FnOnce(Reply<()>) + 'static) {
    let (kind, bytes) = match data {
        ClipboardData::Text(text) => (TEXT, text.into_bytes()),
        ClipboardData::Image {
            width,
            height,
            rgba,
        } => match png(width, height, &rgba) {
            Ok(bytes) => (PNG, bytes),
            Err(err) => return done(Err(err)),
        },
        ClipboardData::Files(_) => return done(Err(NO_FILES)),
    };
    let answer = js::eayui_core_clipboard_set(kind, &bytes);
    wasm_bindgen_futures::spawn_local(async move {
        done(JsFuture::from(answer).await.map(drop).map_err(refused));
    });
}

/// Hands the picture on the clipboard to `done`, as PNG. Nothing happens when there is none.
pub(super) fn read_png(done: impl FnOnce(Vec<u8>) + 'static) {
    let answer = js::eayui_core_clipboard_get([JsValue::from(PNG)].into_iter().collect());
    wasm_bindgen_futures::spawn_local(async move {
        if let Ok(found) = JsFuture::from(answer).await
            && !found.is_null()
        {
            done(js_sys::Uint8Array::new(&js_sys::Array::from(&found).get(1)).to_vec());
        }
    });
}

mod js {
    use wasm_bindgen::prelude::*;

    // `async` turns every failure into a rejected promise, also a missing clipboard.
    #[wasm_bindgen(inline_js = r#"
function clipboard() {
  if (typeof ClipboardItem === 'undefined' || !navigator.clipboard || !navigator.clipboard.read) {
    throw new Error('this page has no clipboard access; browsers need HTTPS or localhost');
  }
  return navigator.clipboard;
}
export async function eayui_core_clipboard_get(types) {
  const items = await clipboard().read();
  let error;
  for (const type of types) {
    for (const item of items) {
      if (!item.types.includes(type)) continue;
      try {
        const blob = await item.getType(type);
        const bytes = new Uint8Array(await blob.arrayBuffer());
        if (bytes.length) return [type, bytes];
      } catch (err) { error = error || err; }
    }
  }
  if (error) throw error;
  return null;
}
export async function eayui_core_clipboard_set(type, bytes) {
  const blob = new Blob([bytes.slice()], { type });
  await clipboard().write([new ClipboardItem({ [type]: blob })]);
}
"#)]
    extern "C" {
        pub(super) fn eayui_core_clipboard_get(types: js_sys::Array) -> js_sys::Promise;
        pub(super) fn eayui_core_clipboard_set(kind: &str, bytes: &[u8]) -> js_sys::Promise;
    }
}
