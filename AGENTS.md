# AGENTS.md — AI Coding Agent Instructions for `eayui`

`eayui` is a pure Rust, GPU-instanced UI framework (`wgpu` + `taffy` + `cosmic-text`) targeting native desktop and WebAssembly with zero HTML/CSS.

## Primary Skill Package (Read First)

Before writing or modifying `eayui` code, load the official Agent Skill in [`skills/eayui/SKILL.md`](skills/eayui/SKILL.md).

Progressive-disclosure reference files (read on demand):
- [`skills/eayui/references/ui-macro.md`](skills/eayui/references/ui-macro.md) — `ui!` Flutter-style macro DSL grammar, shorthands, control flow, and Flexbox layout rules.
- [`skills/eayui/references/box-decoration.md`](skills/eayui/references/box-decoration.md) — universal GPU styling via `BoxDecoration`, `DecorateNode` (`.decorate(arena, dec)`), `DecoratedBox`, and direct `.decoration(...)`.
- [`skills/eayui/references/components.md`](skills/eayui/references/components.md) — full catalog of all <!-- gen:components -->171<!-- /gen:components --> documented `eayui-components` widgets across 6 categories and the `/blocks` templates.
- [`skills/eayui/references/contributing.md`](skills/eayui/references/contributing.md) — workspace architecture, shader rules, and contributor guardrails.

## Core Conventions

- **Prefer `ui!` Macro DSL** for composable UI trees (`use eayui_components::ui;`) and use the Builder API when programmatically composing or testing individual widgets.
- **Universal Styling**: Style any widget or layout container with `BoxDecoration` (linear/radial gradients, multi-shadows, per-corner radii, per-side borders, outline rings, `EdgeInsets`, `DecorationImage`, `backdrop_blur`) via `.decoration(...)`, `.decorate(arena, dec)`, or `DecoratedBox::new(child)`.
- **Theme Tokens First**: Pull colors, radii, spacing, and typography from `theme: &EayTheme` (`theme.colors.*`, `theme.radius.*`, `theme.space.*`, `theme.type_scale.*`) instead of hardcoding colors.
- **No HTML/CSS/DOM**: Everything renders on the GPU `UiArena`.

## Hard Repository Guardrails

1. **Max 600 LOC per `.rs` file** under `crates/` (enforced by `npm run lint`).
2. **`#![deny(missing_docs)]`** in `eayui`, `eayui-core`, `eayui-icons`, `eayui-components`, and `eayui-docs` — document every public item.
3. **Native + WASM Dual-Target Parity** — gate browser-only APIs with `#[cfg(target_arch = "wasm32")]`.
4. **Strict WGSL Uniform Control Flow** — never call `textureSample` or derivatives (`dpdx`/`dpdy`/`fwidth`) inside non-uniform per-instance branches; use `textureSampleLevel(..., 0.0)`.
5. **WASM Cache Busting** — bump `VERSION` in `landing/index.html` after rebuilding `eayui-docs` WASM.

## Verification

```bash
cargo xtask check          # fmt + clippy + tests + 600 LOC + token lint
cargo xtask check --full   # also rustdoc + wasm32
npm run build              # Release WASM build (eayui-docs)
npm run lint               # <= 600 LOC + WASM check
```
