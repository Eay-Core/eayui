
export function eayui_core_write_clipboard(text) {
  try {
    if (navigator && navigator.clipboard && typeof navigator.clipboard.writeText === 'function') {
      navigator.clipboard.writeText(text).catch(() => {});
    }
  } catch (_) {}
}
export function eayui_core_paste_text(ev) {
  try {
    if (ev && ev.clipboardData && typeof ev.clipboardData.getData === 'function') {
      return ev.clipboardData.getData('text/plain') || '';
    }
  } catch (_) {}
  return '';
}
