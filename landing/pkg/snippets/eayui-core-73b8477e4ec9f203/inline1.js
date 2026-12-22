
export function eayui_core_schedule_timeout(ms, cb) {
  try {
    setTimeout(() => cb(), ms);
  } catch (_) {}
}
