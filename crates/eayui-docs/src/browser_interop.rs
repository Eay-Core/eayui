//! Browser integration bridge for WASM (and native fallbacks):
//! - Real Clipboard API (`navigator.clipboard.writeText` with `<textarea>` fallback)
//! - Persistent Theme preferences in `localStorage` (`eayui.theme.v1`)
//! - Browser Back/Forward (`hashchange`) synchronization without echoing programmatic hash updates.

/// Copies `text` to the system/browser clipboard.
pub(crate) fn copy_to_clipboard(text: &str) {
    // Tests click every Copy button; never touch the real clipboard from them.
    if cfg!(test) {
        return;
    }
    #[cfg(target_arch = "wasm32")]
    {
        wasm_bridge::copy_text(text);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::cell::RefCell;
        thread_local! {
            // X11 drops copied text once the last handle is gone, so keep one on the UI thread.
            static CLIPBOARD: RefCell<Option<arboard::Clipboard>> = const { RefCell::new(None) };
        }
        CLIPBOARD.with(|cell| {
            let mut slot = cell.borrow_mut();
            if slot.is_none() {
                *slot = arboard::Clipboard::new().ok();
            }
            if let Some(clipboard) = slot.as_mut() {
                let _ = clipboard.set_text(text);
            }
        });
    }
}

/// Opens an external HTTP(S) URL in a new browser tab (or OS default browser on native).
pub(crate) fn open_external_url(url: &str) {
    // Tests click every action; never launch a real browser from them.
    if cfg!(test) {
        return;
    }
    #[cfg(target_arch = "wasm32")]
    {
        wasm_bridge::open_url(url);
    }
    #[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
    #[cfg(all(
        not(target_arch = "wasm32"),
        not(target_os = "macos"),
        not(target_os = "linux")
    ))]
    let _ = url;
}

/// Starts or stops a gentle Web Audio API ambient arpeggio for the `AudioPlayer` demo.
pub(crate) fn set_demo_audio_playing(playing: bool, volume: f32, speed: f32) {
    #[cfg(target_arch = "wasm32")]
    {
        wasm_bridge::set_demo_audio(playing, volume, speed);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (playing, volume, speed);
}

/// Persisted theme studio preferences stored in browser `localStorage`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SavedThemePrefs {
    pub is_dark: bool,
    pub base_idx: usize,
    pub accent_idx: usize,
    pub radius_idx: usize,
    /// Encoded advanced studio tokens (see `themes::advanced::encode_adv`); empty = defaults.
    pub adv: String,
}

/// Encodes theme preferences into a compact string (`"dark:0:1:3"`).
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))] // only wasm + tests call it
pub(crate) fn encode_theme_prefs(prefs: SavedThemePrefs) -> String {
    let mut out = format!(
        "{}:{}:{}:{}",
        if prefs.is_dark { "dark" } else { "light" },
        prefs.base_idx,
        prefs.accent_idx,
        prefs.radius_idx
    );
    if !prefs.adv.is_empty() {
        out.push(':');
        out.push_str(&prefs.adv);
    }
    out
}

/// Decodes a compact theme preference string back into [`SavedThemePrefs`].
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(crate) fn decode_theme_prefs(raw: &str) -> Option<SavedThemePrefs> {
    let mut parts = raw.trim().split(':');
    let mode = parts.next()?;
    let is_dark = match mode {
        "dark" => true,
        "light" => false,
        _ => return None,
    };
    let base_idx = parts.next()?.parse::<usize>().ok()?;
    let accent_idx = parts.next()?.parse::<usize>().ok()?;
    let radius_idx = parts.next()?.parse::<usize>().ok()?;
    let adv = parts.collect::<Vec<_>>().join(":");
    Some(SavedThemePrefs {
        is_dark,
        base_idx,
        accent_idx,
        radius_idx,
        adv,
    })
}

/// Saves the user's active theme settings to browser `localStorage` (no-op on native).
pub(crate) fn save_theme_prefs(prefs: SavedThemePrefs) {
    #[cfg(target_arch = "wasm32")]
    {
        let encoded = encode_theme_prefs(prefs);
        wasm_bridge::storage_set("eayui.theme.v1", &encoded);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = prefs;
}

/// Loads previously saved theme settings from browser `localStorage` (`None` on native).
pub(crate) fn load_theme_prefs() -> Option<SavedThemePrefs> {
    #[cfg(target_arch = "wasm32")]
    {
        let raw = wasm_bridge::storage_get("eayui.theme.v1")?;
        decode_theme_prefs(&raw)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

/// Saves one small preference string to browser `localStorage` (no-op on native).
pub(crate) fn save_pref(key: &str, val: &str) {
    #[cfg(target_arch = "wasm32")]
    wasm_bridge::storage_set(key, val);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (key, val);
}

/// Loads a preference saved with [`save_pref`] (`None` on native).
pub(crate) fn load_pref(key: &str) -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        wasm_bridge::storage_get(key)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = key;
        None
    }
}

/// Updates the browser URL hash programmatically without triggering a Back/Forward echo.
pub(crate) fn push_browser_hash(hash: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        wasm_bridge::set_hash_silent(hash);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = hash;
}

/// Returns the current page origin + pathname without hash (e.g. `https://eayui.dev/`).
pub(crate) fn current_page_base_url() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(loc) = web_sys::window().map(|w| w.location()) {
            let origin = loc.origin().unwrap_or_default();
            let path = loc.pathname().unwrap_or_else(|_| "/".to_string());
            if !origin.is_empty() && origin != "null" {
                return format!("{origin}{path}");
            }
        }
        "https://eay-core.github.io/eayui/".to_string()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        "https://eay-core.github.io/eayui/".to_string()
    }
}

/// Registers the browser `hashchange` listener once so Back/Forward navigation wakes the app.
pub(crate) fn install_hashchange_listener() {
    #[cfg(target_arch = "wasm32")]
    {
        wasm_bridge::install_hash_listener();
    }
}

/// Takes any pending external URL hash produced by browser Back/Forward buttons.
pub(crate) fn take_external_hash() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        wasm_bridge::take_pending_hash()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

/// Returns a monotonic millisecond timestamp suitable for FPS and frame-time benchmarking.
pub(crate) fn now_ms() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|w| w.performance())
            .map(|p| p.now())
            .unwrap_or(0.0)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::sync::OnceLock;
        use std::time::Instant;
        static START: OnceLock<Instant> = OnceLock::new();
        let origin = START.get_or_init(Instant::now);
        origin.elapsed().as_secs_f64() * 1000.0
    }
}

#[cfg(target_arch = "wasm32")]
mod wasm_bridge {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(inline_js = r#"
export function copy_text(text) {
  try {
    if (navigator && navigator.clipboard && typeof navigator.clipboard.writeText === 'function') {
      navigator.clipboard.writeText(text).catch(() => fallback_copy(text));
      return;
    }
  } catch (_) {}
  fallback_copy(text);
}

function fallback_copy(text) {
  try {
    const ta = document.createElement('textarea');
    ta.value = text;
    ta.setAttribute('readonly', '');
    ta.style.position = 'fixed';
    ta.style.opacity = '0';
    ta.style.pointerEvents = 'none';
    document.body.appendChild(ta);
    ta.select();
    document.execCommand('copy');
    document.body.removeChild(ta);
  } catch (_) {}
}

export function storage_set(key, val) {
  try {
    if (window && window.localStorage) {
      window.localStorage.setItem(key, val);
    }
  } catch (_) {}
}

export function storage_get(key) {
  try {
    if (window && window.localStorage) {
      const v = window.localStorage.getItem(key);
      return v === null ? undefined : v;
    }
  } catch (_) {}
  return undefined;
}

export function set_hash_silent(hash) {
  try {
    if (!window || !window.location) return;
    if (window.location.hash === hash) return;
    window.__eayuiIgnoreHash = hash;
    window.location.hash = hash;
  } catch (_) {}
}

export function install_hash_listener() {
  try {
    if (!window || window.__eayuiHashListenerInstalled) return;
    window.__eayuiHashListenerInstalled = true;
    window.addEventListener('hashchange', () => {
      const next = window.location.hash || '#/';
      if (window.__eayuiIgnoreHash === next) {
        window.__eayuiIgnoreHash = null;
        return;
      }
      window.__eayuiPendingHash = next;
      const canvas = document.getElementById('eayui-canvas');
      if (canvas) {
        canvas.dispatchEvent(new KeyboardEvent('keydown', { key: 'F9', code: 'F9', bubbles: true }));
      }
    });
  } catch (_) {}
}

export function take_pending_hash() {
  try {
    if (!window || !window.__eayuiPendingHash) return undefined;
    const h = window.__eayuiPendingHash;
    window.__eayuiPendingHash = null;
    return h;
  } catch (_) {
    return undefined;
  }
}

export function open_url(url) {
  try {
    const a = document.createElement('a');
    a.href = url;
    a.target = '_blank';
    a.rel = 'noopener noreferrer';
    a.style.display = 'none';
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
  } catch (_) {}
}

export function set_demo_audio(playing, volume, speed) {
  try {
    const st = window.__eayuiAudio || (window.__eayuiAudio = { timer: null, ctx: null, step: 0 });
    if (st.timer) { clearInterval(st.timer); st.timer = null; }
    if (!playing || volume <= 0.01) return;
    const AC = window.AudioContext || window.webkitAudioContext;
    if (!AC) return;
    if (!st.ctx) st.ctx = new AC();
    if (st.ctx.state === 'suspended') st.ctx.resume().catch(() => {});
    const notes = [261.63, 329.63, 392.0, 493.88, 392.0, 329.63];
    const playNote = () => {
      try {
        const now = st.ctx.currentTime;
        const osc = st.ctx.createOscillator();
        const gain = st.ctx.createGain();
        osc.type = 'sine';
        osc.frequency.setValueAtTime(notes[st.step % notes.length], now);
        st.step++;
        const v = Math.min(0.14, Math.max(0.01, volume * 0.14));
        gain.gain.setValueAtTime(0.001, now);
        gain.gain.exponentialRampToValueAtTime(v, now + 0.04);
        gain.gain.exponentialRampToValueAtTime(0.0008, now + 0.36);
        osc.connect(gain);
        gain.connect(st.ctx.destination);
        osc.start(now);
        osc.stop(now + 0.38);
      } catch (_) {}
    };
    playNote();
    const interval = Math.max(140, Math.round(420 / Math.max(0.5, speed)));
    st.timer = setInterval(playNote, interval);
  } catch (_) {}
}
"#)]
    extern "C" {
        pub(super) fn copy_text(text: &str);
        pub(super) fn storage_set(key: &str, val: &str);
        pub(super) fn storage_get(key: &str) -> Option<String>;
        pub(super) fn set_hash_silent(hash: &str);
        pub(super) fn install_hash_listener();
        pub(super) fn take_pending_hash() -> Option<String>;
        pub(super) fn open_url(url: &str);
        pub(super) fn set_demo_audio(playing: bool, volume: f32, speed: f32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_prefs_roundtrip() {
        let p = SavedThemePrefs {
            is_dark: false,
            base_idx: 2,
            accent_idx: 4,
            radius_idx: 1,
            adv: String::new(),
        };
        let s = encode_theme_prefs(p.clone());
        assert_eq!(s, "light:2:4:1");
        assert_eq!(decode_theme_prefs(&s), Some(p.clone()));
        let with_adv = SavedThemePrefs {
            adv: "1:1.1.0:#3E63DD".into(),
            ..p
        };
        let s = encode_theme_prefs(with_adv.clone());
        assert_eq!(decode_theme_prefs(&s), Some(with_adv));
    }
}
