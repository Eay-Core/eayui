// Browser test for the hidden accessibility tree of web builds (#190).
//
//   cargo xtask wasm-size && node scripts/a11y-web-test.mjs
//
// Runs `examples/minimal` in headless Chrome and uses only what a screen reader uses: the elements
// inside the canvas. Needs `wasm-bindgen` on PATH. Set CHROME to use another browser binary.
import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';

const root = path.resolve(import.meta.dirname, '..');
const target = process.env.CARGO_TARGET_DIR ?? path.join(root, 'target');
const wasm = process.argv[2] ?? path.join(target, 'wasm32-unknown-unknown/release/eayui-minimal.wasm');
const chrome =
  process.env.CHROME ??
  ['/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', '/usr/bin/google-chrome'].find(existsSync);
assert(chrome, 'Chrome not found; set CHROME');

const dir = mkdtempSync(path.join(os.tmpdir(), 'eayui-a11y-'));
const site = path.join(dir, 'site');
execFileSync('wasm-bindgen', ['--target', 'web', '--no-typescript', '--out-dir', site, '--out-name', 'app', wasm]);
const page = `<!doctype html><canvas id="eayui-canvas" tabindex="0" style="width:100vw;height:100vh"></canvas>
<script type="module">import init from './app.js'; init();</script>`;
const types = { '.js': 'text/javascript', '.wasm': 'application/wasm' };
const server = http.createServer((req, res) => {
  const file = path.join(site, path.normalize(req.url));
  if (req.url === '/') res.writeHead(200, { 'content-type': 'text/html' }).end(page);
  else if (!file.startsWith(site) || !existsSync(file)) res.writeHead(404).end();
  else res.writeHead(200, { 'content-type': types[path.extname(file)] ?? 'text/plain' }).end(readFileSync(file));
});
await new Promise((ready) => server.listen(0, '127.0.0.1', ready));

const browser = spawn(
  chrome,
  ['--headless=new', '--remote-debugging-port=0', `--user-data-dir=${path.join(dir, 'profile')}`, '--no-first-run',
    '--no-sandbox', '--enable-unsafe-swiftshader', '--window-size=1200,800', 'about:blank'],
  { stdio: ['ignore', 'ignore', 'pipe'] },
);
let ws;
try {
  const endpoint = await new Promise((found, failed) => {
    let log = '';
    browser.on('exit', () => failed(new Error(`Chrome exited:\n${log}`)));
    browser.stderr.on('data', (data) => {
      log += data;
      const match = log.match(/ws:\/\/\S+/);
      if (match) found(new URL(match[0]).host);
    });
  });
  const tabs = await (await fetch(`http://${endpoint}/json`)).json();
  ws = new WebSocket(tabs.find((tab) => tab.type === 'page').webSocketDebuggerUrl);
  await new Promise((open) => (ws.onopen = open));
  const pending = new Map();
  const problems = [];
  ws.onmessage = ({ data }) => {
    const message = JSON.parse(data);
    if (message.id) pending.get(message.id)(message);
    else if (message.method === 'Runtime.exceptionThrown') problems.push(message.params.exceptionDetails.text);
    else if (message.method === 'Runtime.consoleAPICalled' && message.params.type === 'error')
      problems.push(message.params.args.map((arg) => arg.value ?? arg.description).join(' '));
  };
  const send = (method, params = {}) =>
    new Promise((done) => {
      const id = pending.size + 1;
      pending.set(id, done);
      ws.send(JSON.stringify({ id, method, params }));
    });
  const evaluate = async (expression) => {
    const { result } = await send('Runtime.evaluate', { expression, returnByValue: true });
    assert(!result.exceptionDetails, result.exceptionDetails?.exception?.description);
    return result.result.value;
  };
  const press = async (key, text) => {
    await send('Input.dispatchKeyEvent', { type: 'keyDown', key, code: key, text });
    await send('Input.dispatchKeyEvent', { type: 'keyUp', key, code: key });
  };
  /** Waits until `expression` is true in the page; `find(role, name)` gives a mirrored control. */
  const until = async (what, expression) => {
    const find = `const all = [...document.querySelectorAll('#eayui-canvas [role]')];
      const find = (role, name) => all.find((e) => e.getAttribute('role') === role && e.getAttribute('aria-label') === name);`;
    for (let i = 0; i < 150; i++) {
      if (await evaluate(`(() => { ${find} return Boolean(${expression}); })()`)) return console.log(`ok - ${what}`);
      await new Promise((later) => setTimeout(later, 100));
    }
    const tree = await evaluate(`document.querySelector('#eayui-canvas')?.innerHTML`);
    assert.fail(`${what}\nproblems: ${problems.join('\n')}\ntree: ${tree}`);
  };

  await send('Runtime.enable');
  await send('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/` });
  await until('the tree has roles, names and state', `find('link', 'Dashboard')?.getAttribute('aria-current') === 'true'
    && find('link', 'Dashboard').parentElement === find('navigation', 'Sidebar navigation') && find('button', 'Light')`);
  await until('a button can be activated', `(find('button', 'Light').click(), true)`);
  await until('and its new name is written', `find('button', 'Dark') && !find('button', 'Light')`);

  await until('a link opens another page', `(find('link', 'Account').click(), true)`);
  await until('whose fields show their values', `find('textbox', 'Work email')?.textContent.includes('@')`);
  await until('except a hidden password', `find('textbox', 'Password').textContent === ''`);
  await until('controls that are gone are removed', `!find('button', 'Advance pipeline')`);
  await evaluate(`(window.link = document.querySelector('#eayui-canvas [aria-label="Account"]'), true)`);

  await until('assistive focus moves the focus of the app', `(find('switch', 'Show password').focus(), true)`);
  await press(' ', ' ');
  await until('so that keys reach the control', `find('switch', 'Show password').getAttribute('aria-checked') === 'true'`);
  await press('Tab');
  await until('and Tab moves DOM focus on', `document.activeElement === find('combobox', 'Deployment region')`);
  await until('an unchanged control keeps its element', `find('link', 'Account') === window.link`);

  await until('a text field can be focused', `(find('textbox', 'Work email').click(), true)`);
  await until('and has focus', `document.activeElement.getAttribute('aria-label') === 'Work email'`);
  await press('z', 'z');
  await until('typed text shows up in it', `find('textbox', 'Work email').textContent.endsWith('z')`);

  const box = `(() => { const r = document.querySelector('#eayui-canvas > div').getBoundingClientRect(); return r.width + r.height; })()`;
  assert.equal(await evaluate(box), 0, 'the tree takes no space on the page');
  assert.deepEqual(problems, [], 'no errors in the console');
  console.log('a11y web test passed');
} finally {
  ws?.close();
  browser.removeAllListeners('exit');
  const closed = new Promise((done) => browser.once('exit', done));
  browser.kill();
  await closed;
  server.close();
  rmSync(dir, { recursive: true, force: true, maxRetries: 5 });
}
