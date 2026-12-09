import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const rootDir = path.resolve(__dirname, '..');
const cargoBin = path.join(os.homedir(), '.cargo', 'bin');
const env = {
  ...process.env,
  CARGO_TARGET_DIR: process.env.CARGO_TARGET_DIR || '/tmp/eayui-target',
  PATH: `${cargoBin}:${process.env.PATH || ''}`,
};

const mode = process.argv[2] || 'build';

function hasCmd(cmd) {
  const res = spawnSync('which', [cmd], { env, stdio: 'ignore' });
  return res.status === 0;
}

function run(cmd, args) {
  const res = spawnSync(cmd, args, {
    cwd: rootDir,
    env,
    stdio: 'inherit',
  });
  if (res.status !== 0) {
    process.exit(res.status ?? 1);
  }
}

const wasmJs = path.join(rootDir, 'landing', 'pkg', 'eayui_docs.js');
const wasmBin = path.join(rootDir, 'landing', 'pkg', 'eayui_docs_bg.wasm');

if (mode === 'lint') {
  run('node', ['--check', 'server.mjs']);
  if (hasCmd('cargo')) {
    run('cargo', ['check', '-p', 'eayui-docs', '--target', 'wasm32-unknown-unknown']);
  } else if (!fs.existsSync(wasmJs) || !fs.existsSync(wasmBin)) {
    console.error('Missing landing/pkg WASM bundle and cargo is not installed.');
    process.exit(1);
  }
  console.log('eayui Rust WASM lint check passed.');
  process.exit(0);
}

if (hasCmd('cargo') && hasCmd('wasm-bindgen')) {
  run('bash', ['scripts/build-wasm.sh']);
}

if (!fs.existsSync(wasmJs) || !fs.existsSync(wasmBin)) {
  console.error('Expected compiled Rust WASM artifacts in landing/pkg/.');
  process.exit(1);
}

const sizeKb = (fs.statSync(wasmBin).size / 1024).toFixed(1);
console.log(`eayui-docs Rust WASM ready (${sizeKb} KB).`);
