# Contributing & Engine Guardrails Reference

Use this reference when modifying the `eayui` workspace itself (`eayui-core`, `eayui-components`, `eayui-macros`, `eayui-docs`).

## Workspace Crates
- `crates/eayui-core` — GPU UI engine: `UiArena`, `taffy` Flexbox solver, `TextEngine` (`cosmic-text` + `R8Unorm` shelf-packed atlas), WGSL pipelines (`shader.wgsl`, `text_shader.wgsl`, `image_shader.wgsl`, `blur_shader.wgsl`), z-ordered scissor-batched `FrameDrawList`, spring/scroll physics, `BoxDecoration`, `DecorateNode`, `DecoratedBox`, `UiMount`, `EayTheme`.
- `crates/eayui-macros` — Proc-macro crate providing `ui!(arena, theme => ...)`.
- `crates/eayui-components` — 106 themed Builder + `ui!`-compatible components and 28+ geometric GPU icons (`#![deny(missing_docs)]`). Re-exports `ui!` behind the default `macros` feature and re-exports all `BoxDecoration` / `DecorateNode` / `DecoratedBox` primitives.
- `crates/eayui-docs` — Full interactive documentation portal (`Home`, `Docs`, `Components`, `Blocks`, `Charts`, `Typeset`, `Themes`, `Benchmarks`) compiled to `wasm32-unknown-unknown` and served from `landing/`.
- `crates/eayui-showcase` — Native desktop kitchen-sink demo.

---

## Non-Negotiable Rules

1. **Max 600 LOC per `.rs` file:** Every `.rs` file under `crates/` must stay `<= 600` lines (enforced by `npm run lint` / `scripts/wasm-task.mjs lint`). Split large modules cleanly by concern.
2. **Strict Documentation (`#![deny(missing_docs)]`):** Every public type, field, variant, method, and re-export in `eayui-core` and `eayui-components` must have `///` doc comments. Use `#[cfg(doc)] use ...;` for doc-only sibling links so `cargo doc` has zero broken intra-doc links and zero unused-import warnings.
3. **Dual-Target Parity (Native + WASM):** Gate platform-specific code with `#[cfg(target_arch = "wasm32")]` / `#[cfg(not(target_arch = "wasm32"))]`. Never rely on `std::time::Instant` without gating for WASM.
4. **Strict WebGPU WGSL Uniform Control Flow:**
   - Chrome's Tint/Naga WebGPU validator **rejects** `textureSample(...)` called after any non-uniform `discard` or non-uniform branch!
   - Always call `textureSample(...)` at the top of the fragment shader **before** any SDF/clip `if (...) { discard; }` check (or use `textureSampleLevel` / `textureLoad`).
5. **Edition 2024 & Strict Clippy:** Workspace uses Rust Edition 2024. Keep zero compiler/clippy warnings (`cargo clippy --all-targets --all-features --locked -- -D warnings`).
6. **WASM Cache Busting:** After rebuilding `eayui-docs` WASM (`node scripts/wasm-task.mjs build`), bump `const VERSION = "..."` in `landing/index.html` so browsers never load a stale `.wasm` or `.js` binding.

---

## Verification Commands

### In WASM-focused environments (e.g., AI Studio / web preview):
```bash
node scripts/wasm-task.mjs build   # builds release wasm32 + wasm-bindgen into landing/pkg/
node scripts/wasm-task.mjs lint    # checks <= 600 LOC guardrail + cargo check wasm32
```

### Full CI Parity (native + wasm):
```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps --locked
cargo check -p eayui-docs --target wasm32-unknown-unknown --locked
npm run lint
```
