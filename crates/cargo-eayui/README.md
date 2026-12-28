# `cargo-eayui`

Project CLI for [eayui](https://github.com/Eay-Core/eayui).

```bash
cargo install cargo-eayui
cargo eayui new my-app
cd my-app
cargo eayui dev
```

## Commands

- `cargo eayui new <name> [--wasm] [--template <minimal|dashboard|chat>]` — scaffold a desktop or desktop + WebAssembly starter app.
- `cargo eayui dev [--bin <name>] [--features <list>] [--release] [-- <app args>]` — watch `src/` and `Cargo.toml`, rebuild, and restart the app while keeping `dev-state`.
- `cargo eayui build --wasm [--debug|--release] [--out-dir <dir>]` — build for `wasm32-unknown-unknown`, run `wasm-bindgen`, and run `wasm-opt -Os` when installed.
- `cargo eayui serve [--port <port>] [--open] [--debug|--release]` — build WebAssembly, serve over local HTTP, and rebuild automatically on save.
- `cargo eayui doctor` — verify Rust 2024, `wasm32-unknown-unknown`, `wasm-bindgen`, and `wasm-opt`.
