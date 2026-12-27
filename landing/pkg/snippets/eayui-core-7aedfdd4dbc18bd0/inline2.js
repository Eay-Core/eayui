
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
