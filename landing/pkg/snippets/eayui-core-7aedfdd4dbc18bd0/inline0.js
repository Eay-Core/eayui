
export function eayui_core_open_file_input(multiple, accept, onPicked, onCancel) {
  const input = document.createElement('input');
  input.type = 'file';
  input.multiple = !!multiple;
  if (accept) input.accept = accept;
  input.style.display = 'none';
  document.body.appendChild(input);
  let settled = false;
  const cleanup = () => { if (input.parentNode) input.parentNode.removeChild(input); };
  input.addEventListener('change', () => {
    settled = true;
    const files = Array.from(input.files || []);
    cleanup();
    if (!files.length) { onCancel(); return; }
    Promise.all(files.map((f) => f.arrayBuffer().then((b) => [f.name, new Uint8Array(b)])))
      .then((pairs) => {
        const names = pairs.map((p) => p[0]);
        const blobs = pairs.map((p) => p[1]);
        onPicked(names, blobs);
      }, () => onCancel());
  });
  input.addEventListener('cancel', () => {
    if (!settled) { settled = true; cleanup(); onCancel(); }
  });
  input.click();
}
export function eayui_core_download_blob(name, bytes) {
  const blob = new Blob([bytes]);
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = name;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}
