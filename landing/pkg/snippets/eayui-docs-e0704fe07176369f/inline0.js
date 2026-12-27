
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
