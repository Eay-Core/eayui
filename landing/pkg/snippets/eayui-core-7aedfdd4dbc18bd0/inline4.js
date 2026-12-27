
export function eayui_core_install_file_drop(onHover, onLanded, onDrop) {
  let depth = 0;
  let drops = 0;
  const hasFiles = (ev) =>
    !!(ev.dataTransfer && ev.dataTransfer.types &&
       Array.prototype.indexOf.call(ev.dataTransfer.types, 'Files') !== -1);
  const canvasOffset = () => {
    const el = document.getElementById('eayui-canvas');
    const r = el ? el.getBoundingClientRect() : { left: 0, top: 0 };
    return [r.left, r.top];
  };
  const hover = (ev) => {
    const [left, top] = canvasOffset();
    onHover(true, ev.clientX - left, ev.clientY - top);
  };
  window.addEventListener('dragenter', (ev) => {
    if (!hasFiles(ev)) return;
    ev.preventDefault();
    depth += 1;
    hover(ev);
  });
  window.addEventListener('dragover', (ev) => {
    if (!hasFiles(ev)) return;
    ev.preventDefault();
    ev.dataTransfer.dropEffect = 'copy';
    hover(ev);
  });
  window.addEventListener('dragleave', (ev) => {
    if (!hasFiles(ev)) return;
    depth = Math.max(0, depth - 1);
    if (depth === 0) onHover(false, 0, 0);
  });
  window.addEventListener('drop', (ev) => {
    if (!hasFiles(ev)) return;
    ev.preventDefault();
    depth = 0;
    const [left, top] = canvasOffset();
    const x = ev.clientX - left;
    const y = ev.clientY - top;
    const drop = drops++;
    onLanded(drop, x, y);
    for (const file of Array.from(ev.dataTransfer.files)) {
      file.arrayBuffer().then(
        (buf) => onDrop(drop, file.name, new Uint8Array(buf), x, y),
        () => {}
      );
    }
  });
}
