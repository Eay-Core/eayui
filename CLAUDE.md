# CLAUDE.md — `eayui` Agent & Handoff Guide

> **AI Agent Skill Available:** For complete API usage, the `ui!` macro DSL, universal `BoxDecoration` styling, all <!-- gen:components -->189<!-- /gen:components --> documented components, and contributor guardrails, read [`skills/eayui/SKILL.md`](skills/eayui/SKILL.md) (and its progressive-disclosure files under `skills/eayui/references/`).

## Project Overview

`eayui` is a **Pure Rust GPU UI Framework & Design System** targeting both **native desktop** (Metal/Vulkan/DX12 via `winit` + `wgpu`) and **WebAssembly** (`wasm32-unknown-unknown` via WebGPU / WebGL2 fallback), with zero webviews and zero HTML/CSS.

### Workspace Crates
- `crates/eayui`: Umbrella crate (`eayui = "<!-- gen:version_pin -->0.30<!-- /gen:version_pin -->"`) re-exporting core + components + `ui!` with `eayui::prelude::*`.
- `crates/eayui-core`: GPU UI engine — flat `UiArena`, `taffy` Flexbox layout, `TextEngine` shaping cache (Geist 400/500/600/700 + JetBrains Mono), 5 WGSL shaders in `crates/eayui-core/src/` (`shader.wgsl` six-mode SDF, `text_shader.wgsl`, `image_shader.wgsl`, `blur_shader.wgsl`, `glass_shader.wgsl`), z-ordered scissor-batched `FrameDrawList`, spring/damped scroll physics, hierarchical GPU opacity/translate inheritance, universal `BoxDecoration` + `DecorateNode` trait on `NodeId` + `DecoratedBox` wrapper, `UiMount` trait, and `EayTheme` tokens.
- `crates/eayui-emoji-font`: Noto Color Emoji as a data-only crate, pulled in by the `color-emoji` feature on web builds. Publish it before `eayui-core`.
- `crates/eayui-macros`: Procedural macro crate providing the Flutter-style compile-time `ui!` DSL (`Column`, `Row`, `Container`, `SizedBox`, `Text`, named props `key: val`, `child:` / `children: [...]`, `if` / `for` / `match` / `let` control flow), re-exported behind the default-enabled `macros` feature in `eayui-components`.
- `crates/eayui-icons`: <!-- gen:icons -->1,064<!-- /gen:icons --> rounded-line GPU SDF icons across <!-- gen:icon_categories -->47<!-- /gen:icon_categories --> categories (`IconKind`), re-exported by `eayui-components`.
- `crates/eayui-components`: **<!-- gen:components -->189<!-- /gen:components --> documented Builder & `ui!` components** (form controls, authoring inputs, data display, attachments, media preview, spatial tools, code editor, AI, layout, navigation, overlays) (`#![deny(missing_docs)]`). Direct `.decoration(BoxDecoration)` support on key components (`Button`, `Card`, `Badge`, `StatTile`, `AlertBanner`, `Toast`, `Modal`, `TextInput`) plus universal `.decorate(arena, dec)` via `DecorateNode` on any `NodeId`.
- `crates/eayui-docs`: Interactive docs portal (`Home`, `Docs`, `Components`, `Blocks` [69 categories], `Charts`, `Icons`, `Typeset`, `Motion`, `Themes`, `AI`, `Skills`, `Changelog`, `Benchmarks`) whose Code tabs show the real source of each preview, listed by `crates/eayui-docs/build.rs`, deployed to GitHub Pages (`https://eay-core.github.io/eayui/`).
- `crates/eayui-showcase`: Native desktop component kitchen sink (`cargo run -p eayui-showcase`).
- `crates/cargo-eayui`: Project CLI (`cargo eayui new <name>`). `--wasm` also writes the web host files.
- `examples/minimal`: Canonical starter app (`cargo run -p eayui-minimal`) — copy for new products. Five more runnable apps live beside it (`counter`, `styling`, `dashboard`, `financial-dashboard`, `chat`).
- `xtask`: `cargo xtask check` pipeline (fmt, clippy, tests, 600 LOC, token lint).

---

## Non-Negotiable Rules & Guardrails

1. **File Length Guardrail (`<= 600` LOC):** Every `.rs` file under `crates/` must stay at or below 600 lines. Verified by `npm run lint` (`scripts/wasm-task.mjs`). Split large modules cleanly by responsibility.
2. **Strict Docs (`#![deny(missing_docs)]` & `RUSTDOCFLAGS="-D warnings"`):** Every public item in `eayui`, `eayui-core`, `eayui-icons`, `eayui-components`, and `eayui-docs` must be documented. When referencing sibling types in doc comments across submodules, add `#[cfg(doc)] use ...;` so `cargo doc` has zero broken intra-doc links without causing unused-import warnings in normal builds.
3. **Dual-Target Parity (Native + WASM):** Code in `eayui-core`, `eayui-components`, and `eayui-docs` must compile cleanly on **both** native desktop and `wasm32-unknown-unknown`. Gate platform-specific imports/code with `#[cfg(target_arch = "wasm32")]` / `#[cfg(not(target_arch = "wasm32"))]`.
4. **WGSL Uniform Control Flow (WebGPU Strictness):** In `crates/eayui-core/src/*.wgsl`, NEVER call `textureSample` or `dpdx`/`dpdy`/`fwidth` inside non-uniform branches (such as per-instance `if (in.mode == ...)` or `if (in.flags > ...)`). Always sample unconditionally or use `textureSampleLevel(..., 0.0)` so Naga/Tint WebGPU validation never rejects the shader pipeline.
5. **Builder + `*Style` + `ui!` Macro Pattern:** Components follow `Component::new(required...).prop(val).style(ComponentStyle { .. }).build(arena, theme) -> NodeId` with pure `resolve_*_style(&theme, ...)` helpers and seamless `ui!` macro mounting via `UiMount`.
6. **Edition 2024 & Strict Clippy:** Workspace uses Rust Edition 2024 (supports `if let ... && let ...` let-chains). CI enforces `cargo clippy --all-targets --all-features --locked -- -D warnings`.
7. **WASM Cache Busting:** Whenever rebuilding WASM for `eayui-docs`, bump `const VERSION = "...";` in `landing/index.html` so browsers load the fresh `.js` and `.wasm` bundle.

---

## Verification Commands

```bash
cargo xtask check          # fmt + clippy + tests + 600 LOC + token lint
cargo xtask check --full   # also rustdoc + wasm32
cargo xtask install-hooks  # once per clone → .githooks/pre-commit
npm run build
npm run lint
```

New components: follow `skills/eayui/references/component-cookbook.md`.

---

## Agent Skills & Reference Docs

- **Official AI Agent Skill:**
  - [`skills/eayui/SKILL.md`](skills/eayui/SKILL.md) — entry point & quickstart
  - [`skills/eayui/references/ui-macro.md`](skills/eayui/references/ui-macro.md) — `ui!` DSL grammar & layout guide
  - [`skills/eayui/references/box-decoration.md`](skills/eayui/references/box-decoration.md) — universal styling (`BoxDecoration`, `DecorateNode`, `DecoratedBox`)
  - [`skills/eayui/references/components.md`](skills/eayui/references/components.md) — full <!-- gen:components -->189<!-- /gen:components -->-component catalog & blocks
  - [`skills/eayui/references/contributing.md`](skills/eayui/references/contributing.md) — workspace architecture & guardrails
- **Architecture & Project Docs:** `docs/ARCHITECTURE.md`, `docs/GPU_PIPELINE.md`, `docs/DESIGN_SYSTEM.md`, `docs/COMPONENTS.md`, `docs/MACRO_DSL_PLAN.md`, `docs/ROADMAP.md`, `docs/FOUNDATION_PLAN.md` (planned engine work: IME, async, windows, fonts, accessibility, state model), `CHANGELOG.md`, `CONTRIBUTING.md`.
