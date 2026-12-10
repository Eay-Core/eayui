# CLAUDE.md — `eayui` Agent & Handoff Guide

## Project Overview

`eayui` is a **Pure Rust GPU UI Framework & Design System** targeting both **native desktop** (Metal/Vulkan/DX12 via `winit` + `wgpu`) and **WebAssembly** (`wasm32-unknown-unknown` via WebGPU / WebGL2 fallback), with zero webviews and zero HTML/CSS.

### Workspace Crates
- `crates/eayui-core`: GPU UI engine — flat `UiArena`, `taffy` Flexbox layout, `TextEngine` shaping cache (Inter 400/500/600/700 + JetBrains Mono), 5-mode WGSL SDF shader (`shader.wgsl`), z-ordered scissor-batched `FrameDrawList`, spring/damped scroll physics, hierarchical GPU opacity/translate inheritance, and `EayTheme` tokens.
- `crates/eayui-components`: **83 themed Builder API components** + **28 geometric GPU `Icon` glyphs** (`#![deny(missing_docs)]`).
- `crates/eayui-docs`: Interactive docs portal (`Home`, `Docs`, `Components`, `Blocks`, `Charts`, `Themes`) deployed to GitHub Pages (`https://eay-core.github.io/eayui/`).
- `crates/eayui-showcase`: Native desktop component kitchen sink (`cargo run -p eayui-showcase`).

---

## Non-Negotiable Rules & Guardrails

1. **File Length Guardrail (`<= 600` LOC):** Every `.rs` file under `crates/` must stay at or below 600 lines. Verified by `npm run lint` (`scripts/wasm-task.mjs`). Split large modules cleanly by responsibility.
2. **Strict Docs (`#![deny(missing_docs)]` & `RUSTDOCFLAGS="-D warnings"`):** Every public item in `eayui-components` must be documented. When referencing sibling types in doc comments across submodules, add `#[cfg(doc)] use ...;` so `cargo doc` has zero broken intra-doc links without causing unused-import warnings in normal builds.
3. **Dual-Target Parity (Native + WASM):** Code in `eayui-core`, `eayui-components`, and `eayui-docs` must compile cleanly on **both** native desktop and `wasm32-unknown-unknown`. Gate platform-specific imports/code with `#[cfg(target_arch = "wasm32")]` / `#[cfg(not(target_arch = "wasm32"))]`.
4. **Builder + `*Style` Pattern:** Components follow `Component::new(required...).prop(val).style(ComponentStyle { .. }).build(arena, theme) -> NodeId` with pure `resolve_*_style(&theme, ...)` helpers for deterministic unit testing.
5. **Edition 2024 & Strict Clippy:** Workspace uses Rust Edition 2024 (supports `if let ... && let ...` let-chains). CI enforces `cargo clippy --all-targets --all-features --locked -- -D warnings`.

---

## Verification Commands (Must All Pass Before Commit/Push)

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps --locked
cargo check -p eayui-docs --target wasm32-unknown-unknown --locked
npm run lint
```

---

## Active Roadmap & Handoff Context

- **Current Version:** `0.10.0` (all 5 CI checks + GitHub Pages deployment are green on `main`).
- **Next Planned Feature (Saved RFC):** Flutter-style compile-time Macro DSL (`ui!`) on top of the existing Builder API — see [`docs/MACRO_DSL_PLAN.md`](docs/MACRO_DSL_PLAN.md) before starting implementation.
  - Core pieces: `UiMount` trait in `eayui-core`, new proc-macro crate `crates/eayui-macros` (`Column`, `Row`, `Container`, `SizedBox`, `Text`, named props `key: val`, `child:` / `children: [...]`, `if` / `for` control flow), re-exported behind a default-enabled `macros` feature in `eayui-components`.
  - Confirm the 3 open decisions in `docs/MACRO_DSL_PLAN.md` with the user before coding.
- **Reference Docs:** `docs/ARCHITECTURE.md`, `docs/GPU_PIPELINE.md`, `docs/DESIGN_SYSTEM.md`, `docs/COMPONENTS.md`, `docs/ROADMAP.md`, `CHANGELOG.md`, `CONTRIBUTING.md`.
