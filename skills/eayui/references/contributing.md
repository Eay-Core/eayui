# Contributing & Engine Guardrails Reference

Use this reference when modifying the `eayui` workspace itself (`eayui-core`, `eayui-components`, `eayui-macros`, `eayui-docs`).

## Workspace Crates
- `crates/eayui` — Umbrella crate re-exporting `eayui-core` + `eayui-components` + `ui!` with a `prelude` (features: `components`, `macros`, `theme-file`).
- `crates/eayui-core` — GPU UI engine: `UiArena`, `taffy` Flexbox solver, `TextEngine` (`cosmic-text` + `R8Unorm` shelf-packed atlas), WGSL pipelines (`shader.wgsl`, `text_shader.wgsl`, `image_shader.wgsl`, `blur_shader.wgsl`, `glass_shader.wgsl`), z-ordered scissor-batched `FrameDrawList`, spring/scroll physics, `BoxDecoration`, `DecorateNode`, `DecoratedBox`, `UiMount`, `EayTheme`.
- `crates/eayui-macros` — Proc-macro crate providing `ui!(arena, theme => ...)`.
- `crates/eayui-icons` — <!-- gen:icons -->1,064<!-- /gen:icons --> rounded-line GPU SDF icons (`IconKind`, `IconStyle::Duotone`, gradients) re-exported by `eayui-components`.
- `crates/eayui-components` — <!-- gen:components -->173<!-- /gen:components --> documented themed Builder + `ui!`-compatible components (`#![deny(missing_docs)]`). New `ui!`-mountable widgets must be added to `impl_ui_mount!` in `src/mount.rs`. Re-exports `ui!` behind the default `macros` feature and re-exports all `BoxDecoration` / `DecorateNode` / `DecoratedBox` primitives.
- `crates/eayui-docs` — Full interactive documentation portal (`Home`, `Docs`, `Components`, `Blocks`, `Charts`, `Icons`, `Typeset`, `Motion`, `Themes`, `AI`, `Skills`, `Changelog`, `Benchmarks`) compiled to `wasm32-unknown-unknown` and served from `landing/`.
- `crates/eayui-showcase` — Native desktop kitchen-sink demo.
- `examples/minimal` — Canonical `ui!`-first starter (`cargo run -p eayui-minimal`); Tab focus demo; copy for new products.

---

## Non-Negotiable Rules

1. **Max 600 LOC per `.rs` file:** Every `.rs` file under `crates/` must stay `<= 600` lines (enforced by `npm run lint` / `scripts/wasm-task.mjs lint`). Split large modules cleanly by concern.
2. **Strict Documentation (`#![deny(missing_docs)]`):** Every public type, field, variant, method, and re-export in `eayui`, `eayui-core`, `eayui-icons`, `eayui-components`, and `eayui-docs` must have `///` doc comments. Use `#[cfg(doc)] use ...;` for doc-only sibling links so `cargo doc` has zero broken intra-doc links and zero unused-import warnings.
3. **Dual-Target Parity (Native + WASM):** Gate platform-specific code with `#[cfg(target_arch = "wasm32")]` / `#[cfg(not(target_arch = "wasm32"))]`. Never rely on `std::time::Instant` without gating for WASM.
4. **Strict WebGPU WGSL Uniform Control Flow:**
   - Chrome's Tint/Naga WebGPU validator **rejects** `textureSample(...)` called after any non-uniform `discard` or non-uniform branch!
   - Always call `textureSample(...)` at the top of the fragment shader **before** any SDF/clip `if (...) { discard; }` check (or use `textureSampleLevel` / `textureLoad`).
5. **Edition 2024 & Strict Clippy:** Workspace uses Rust Edition 2024. Keep zero compiler/clippy warnings (`cargo clippy --all-targets --all-features --locked -- -D warnings`).
6. **WASM Cache Busting:** Before deploying a rebuilt `eayui-docs` WASM (`node scripts/wasm-task.mjs build`), bump `const VERSION = "..."` in `landing/index.html` so browsers never load a stale `.wasm` or `.js` binding. The local dev server (`npm run dev`) already sends `no-cache`.
7. **New docs component pages** touch: a `ComponentId` variant + `catalog/*.rs` entry (and the count in `catalog/mod.rs`), a distinct icon in `sidebar_icons.rs`, a preview builder in `previews/`, examples in `examples/`, and `impl_ui_mount!` in `eayui-components/src/mount.rs`.

---

## Verification Commands

### In WASM-focused environments (e.g., AI Studio / web preview):
```bash
node scripts/wasm-task.mjs build   # builds release wasm32 + wasm-bindgen into landing/pkg/
node scripts/wasm-task.mjs lint    # checks <= 600 LOC guardrail + cargo check wasm32
```

### Live docs while developing (web):
```bash
npm run dev                                                    # serves landing/ at http://localhost:3000
cargo watch -w crates -w assets -s 'bash scripts/build-wasm.sh' # rebuilds the release wasm on every change
```

### Full CI Parity (native + wasm):
```bash
cargo xtask check          # fmt + clippy + tests + 600 LOC + token lint
cargo xtask check --full   # also rustdoc + wasm32
cargo xtask lint-tokens    # theme-token hardcode scan alone
cargo xtask install-hooks  # enable .githooks/pre-commit once per clone
npm run lint               # WASM-focused lint (LOC + wasm check)
```

Pinned contracts: `rustfmt.toml`, `clippy.toml`, `[workspace.lints.clippy]`.
New widgets: follow `references/component-cookbook.md`.
Pre-commit (after `install-hooks`): fmt + 600 LOC + tokens only.
