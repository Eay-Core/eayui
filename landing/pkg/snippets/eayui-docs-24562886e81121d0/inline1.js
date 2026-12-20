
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
