//! Non-blocking live GitHub Releases & `crates.io` statistics sync (WASM `fetch`
//! with `sessionStorage` 5-minute TTL and safe offline/native fallback).

/// Parsed live metrics fetched from GitHub REST API and `crates.io`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct LiveRegistryStats {
    /// Repository stargazer count from GitHub.
    pub(crate) stars: Option<u64>,
    /// Repository fork count from GitHub.
    pub(crate) forks: Option<u64>,
    /// Latest GitHub release tag (e.g. `"v0.18.0"`).
    pub(crate) gh_latest_tag: Option<String>,
    /// Latest GitHub release publish date (`YYYY-MM-DD`).
    pub(crate) gh_published_at: Option<String>,
    /// Latest version published on `crates.io` (e.g. `"0.18.0"`).
    pub(crate) crates_io_version: Option<String>,
    /// All-time `eayui` crate downloads on `crates.io`.
    pub(crate) crates_io_downloads: Option<u64>,
    /// Recent 90-day `eayui` crate downloads on `crates.io`.
    pub(crate) crates_io_recent_downloads: Option<u64>,
    /// `true` while an in-flight browser fetch is running.
    pub(crate) loading: bool,
    /// `true` once at least one endpoint returned live data.
    pub(crate) loaded: bool,
}

/// Formats an integer metric compactly (`950` -> `"950"`, `1420` -> `"1.4k"`).
pub(crate) fn format_compact_count(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}k", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

/// Triggers an asynchronous browser `fetch()` for GitHub + `crates.io` stats.
/// Uses a 5-minute `sessionStorage` cache unless `force` is `true`.
pub(crate) fn request_live_stats(force: bool) {
    if cfg!(test) {
        return;
    }
    #[cfg(target_arch = "wasm32")]
    {
        wasm_stats::trigger_live_stats_fetch(force);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = force;
}

/// Reads the latest cached live stats snapshot (non-blocking, zero network I/O).
pub(crate) fn current_live_stats() -> LiveRegistryStats {
    if cfg!(test) {
        return LiveRegistryStats::default();
    }
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(raw) = wasm_stats::read_live_stats_payload() {
            return decode_payload(&raw);
        }
    }
    LiveRegistryStats::default()
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn decode_payload(raw: &str) -> LiveRegistryStats {
    let parts: Vec<&str> = raw.split('|').collect();
    if parts.len() < 9 {
        return LiveRegistryStats::default();
    }
    let opt_u64 = |s: &str| {
        if s.is_empty() {
            None
        } else {
            s.parse::<u64>().ok()
        }
    };
    let opt_str = |s: &str| {
        if s.is_empty() {
            None
        } else {
            Some(s.to_string())
        }
    };
    LiveRegistryStats {
        loading: parts[0] == "1",
        loaded: parts[1] == "1",
        stars: opt_u64(parts[2]),
        forks: opt_u64(parts[3]),
        gh_latest_tag: opt_str(parts[4]),
        gh_published_at: opt_str(parts[5]),
        crates_io_version: opt_str(parts[6]),
        crates_io_downloads: opt_u64(parts[7]),
        crates_io_recent_downloads: opt_u64(parts[8]),
    }
}

#[cfg(target_arch = "wasm32")]
mod wasm_stats {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(inline_js = r#"
const CACHE_KEY = 'eayui.live_stats.v1';
const TTL_MS = 5 * 60 * 1000;

function wakeCanvas() {
  try {
    const canvas = document.getElementById('eayui-canvas');
    if (canvas) {
      canvas.dispatchEvent(new KeyboardEvent('keydown', { key: 'F9', code: 'F9', bubbles: true }));
    }
  } catch (_) {}
}

function pack(st) {
  return [
    st.loading ? '1' : '0',
    st.loaded ? '1' : '0',
    st.stars ?? '',
    st.forks ?? '',
    (st.gh_tag ?? '').replace(/\|/g, ''),
    (st.gh_date ?? '').replace(/\|/g, ''),
    (st.crate_ver ?? '').replace(/\|/g, ''),
    st.downloads ?? '',
    st.recent ?? ''
  ].join('|');
}

export function read_live_stats_payload() {
  try {
    if (window && window.__eayuiLiveStats) {
      return pack(window.__eayuiLiveStats);
    }
  } catch (_) {}
  return undefined;
}

export function trigger_live_stats_fetch(force) {
  try {
    if (!window) return;
    if (!force) {
      if (window.__eayuiLiveStats && (window.__eayuiLiveStats.loading || window.__eayuiLiveStats.loaded)) {
        return;
      }
      try {
        const cached = window.sessionStorage && window.sessionStorage.getItem(CACHE_KEY);
        if (cached) {
          const parsed = JSON.parse(cached);
          if (parsed && parsed.ts && (Date.now() - parsed.ts) < TTL_MS) {
            window.__eayuiLiveStats = { ...parsed.data, loading: false, loaded: true };
            wakeCanvas();
            return;
          }
        }
      } catch (_) {}
    }

    const prev = window.__eayuiLiveStats || {};
    window.__eayuiLiveStats = { ...prev, loading: true };
    wakeCanvas();

    const ghHeaders = { 'Accept': 'application/vnd.github+json' };
    Promise.allSettled([
      fetch('https://api.github.com/repos/Eay-Core/eayui', { headers: ghHeaders }).then(r => r.ok ? r.json() : null),
      fetch('https://api.github.com/repos/Eay-Core/eayui/releases/latest', { headers: ghHeaders }).then(r => r.ok ? r.json() : null),
      fetch('https://crates.io/api/v1/crates/eayui').then(r => r.ok ? r.json() : null),
    ]).then(([repoRes, relRes, crateRes]) => {
      const next = { ...(window.__eayuiLiveStats || {}), loading: false };
      let anyOk = false;
      if (repoRes.status === 'fulfilled' && repoRes.value) {
        if (typeof repoRes.value.stargazers_count === 'number') {
          next.stars = repoRes.value.stargazers_count;
          anyOk = true;
        }
        if (typeof repoRes.value.forks_count === 'number') {
          next.forks = repoRes.value.forks_count;
        }
      }
      if (relRes.status === 'fulfilled' && relRes.value && relRes.value.tag_name) {
        next.gh_tag = String(relRes.value.tag_name);
        if (relRes.value.published_at) {
          next.gh_date = String(relRes.value.published_at).slice(0, 10);
        }
        anyOk = true;
      }
      if (crateRes.status === 'fulfilled' && crateRes.value && crateRes.value.crate) {
        const c = crateRes.value.crate;
        if (c.newest_version || c.max_version) {
          next.crate_ver = String(c.newest_version || c.max_version);
          anyOk = true;
        }
        if (typeof c.downloads === 'number') {
          next.downloads = c.downloads;
          anyOk = true;
        }
        if (typeof c.recent_downloads === 'number') {
          next.recent = c.recent_downloads;
        }
      }
      next.loaded = anyOk || !!prev.loaded;
      window.__eayuiLiveStats = next;
      if (anyOk) {
        try {
          window.sessionStorage && window.sessionStorage.setItem(CACHE_KEY, JSON.stringify({ ts: Date.now(), data: next }));
        } catch (_) {}
      }
      wakeCanvas();
    }).catch(() => {
      window.__eayuiLiveStats = { ...(window.__eayuiLiveStats || {}), loading: false };
      wakeCanvas();
    });
  } catch (_) {}
}
"#)]
    extern "C" {
        pub(super) fn trigger_live_stats_fetch(force: bool);
        pub(super) fn read_live_stats_payload() -> Option<String>;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_payload_parses_live_metrics_and_formats_compact() {
        let s = decode_payload("0|1|148|19|v0.18.0|2026-12-17|0.18.0|4820|1290");
        assert!(s.loaded && !s.loading);
        assert_eq!(s.stars, Some(148));
        assert_eq!(s.forks, Some(19));
        assert_eq!(s.gh_latest_tag.as_deref(), Some("v0.18.0"));
        assert_eq!(s.crates_io_version.as_deref(), Some("0.18.0"));
        assert_eq!(s.crates_io_downloads, Some(4820));
        assert_eq!(format_compact_count(4820), "4.8k");
        assert_eq!(format_compact_count(95), "95");
    }
}
