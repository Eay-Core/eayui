
export function eayui_core_install_paste(onPaste) {
  window.addEventListener('paste', (ev) => {
    const data = ev.clipboardData;
    if (!data) return;
    const text = data.getData('text/plain') || '';
    const files = Array.from(data.files || []);
    // Office apps add a picture of the copied text. Only they add HTML as well.
    if (!files.length || (text && Array.from(data.types).includes('text/html'))) {
      onPaste(text, []);
      return;
    }
    // A folder cannot be read, so it is left out.
    Promise.all(files.map((file) => file.arrayBuffer().then(
      (buf) => [file.name, new Uint8Array(buf)],
      () => null
    ))).then((read) => onPaste(text, read.filter(Boolean)));
  });
}
