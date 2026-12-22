//! Fonts that arrive while the app is running, so a large face (colour emoji, CJK) does not
//! have to be embedded or delay the first frame (#188).

use super::{AppHandle, EayApp, UserEvent, runner::EayWindowRunner};
#[cfg(doc)]
use crate::text::FontRegistry;

impl AppHandle {
    /// Registers a font file while the app runs, then lays out and redraws every window with it.
    ///
    /// Same rules as [`FontRegistry::register`]: `family` must be the name stored in the file.
    /// Text drawn earlier used a fallback face or missing glyphs. Unusable data is reported on
    /// stderr (the browser console on web) and changes nothing.
    ///
    /// On web, register `"Noto Color Emoji"` to give a build without the `color-emoji` feature
    /// its emoji.
    pub fn load_font(&self, family: &'static str, data: impl Into<Vec<u8>>) {
        self.send(UserEvent::LoadFont(family, data.into()));
    }

    /// Downloads a font file and passes it to [`Self::load_font`] (WASM only).
    ///
    /// Call it from [`EayApp::on_start`] so the first frame does not wait for the download.
    /// A failed download is reported in the browser console and the app keeps its fonts.
    #[cfg(target_arch = "wasm32")]
    pub fn load_font_from_url(&self, family: &'static str, url: &str) {
        let (handle, url) = (self.clone(), url.to_owned());
        wasm_bindgen_futures::spawn_local(async move {
            match web::eayui_core_fetch_bytes(&url).await {
                Ok(bytes) => handle.load_font(family, js_sys::Uint8Array::new(&bytes).to_vec()),
                Err(err) => web_sys::console::error_2(
                    &format!("eayui: could not download font \"{family}\" from {url}:").into(),
                    &err,
                ),
            }
        });
    }
}

impl<A: EayApp> EayWindowRunner<A> {
    /// Applies [`AppHandle::load_font`] on the UI thread.
    pub(super) fn load_font(&mut self, family: &'static str, data: Vec<u8>) {
        match self.text_engine.register_font(family, data) {
            Ok(()) => {
                for win in self.windows.values() {
                    win.request_redraw();
                }
            }
            Err(err) => {
                let msg = format!("eayui: {err}");
                #[cfg(target_arch = "wasm32")]
                web_sys::console::error_1(&msg.into());
                #[cfg(not(target_arch = "wasm32"))]
                eprintln!("{msg}");
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(inline_js = r#"
export async function eayui_core_fetch_bytes(url) {
  const res = await fetch(url);
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return new Uint8Array(await res.arrayBuffer());
}
"#)]
    extern "C" {
        #[wasm_bindgen(catch)]
        pub(super) async fn eayui_core_fetch_bytes(url: &str) -> Result<JsValue, JsValue>;
    }
}
