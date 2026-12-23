# `eayui` — Product Roadmap

Current release: **`v<!-- gen:version -->0.23.0<!-- /gen:version -->`**. Phases 1–4 are shipped. Phases 5–9 are planned; each item is specified in [`FOUNDATION_PLAN.md`](FOUNDATION_PLAN.md).

## Where the Framework Stands

| Area | Status |
| :--- | :--- |
| GPU renderer (SDF shapes, text, images, backdrop blur, liquid glass) | Shipped |
| Flexbox layout, scroll physics, springs, FLIP layout animation | Shipped |
| Native desktop + WebAssembly runners | Shipped |
| <!-- gen:components -->171<!-- /gen:components --> documented components, <!-- gen:icons -->1,064<!-- /gen:icons --> icons, `ui!` macro, theming | Shipped |
| Keyboard focus (Tab cycle, focus traps, roving groups) | Shipped, coverage not audited |
| Touch input | Pointer and scroll only |
| Clipboard | Works, through shell tools on native |
| IME / composition input | Missing |
| Async tasks and event-loop wake | Missing |
| Window configuration, multi-window, OS file drop | Missing |
| Custom and system fonts, colour emoji | Missing |
| Screen-reader accessibility | Missing |
| Composable component state | Partial (typed messages done; reusable stateful units not started) |
| Incremental layout | Missing (full rebuild per frame) |
| CSS Grid, custom paint, SVG | Missing |
| CI on macOS and Windows, GPU pixel tests, benchmarks | Missing |
| iOS | Runs in the simulator ([guide](IOS.md)); device test pending |
| Android | Runs in the emulator ([guide](ANDROID.md)); device tests pending |

---

## Shipped

### Phase 1: Core Engine & WGSL SDF Pipeline (`v0.1.0`)
- Cargo workspace, flat `UiArena`, `div()` / `text()` builders, `taffy` Flexbox layout.
- Instanced WGSL SDF rounded-rect and hairline-border pipeline.
- Hover, focus, press, and click hit-testing; keyboard shortcuts and text input.

### Phase 2: Typography, Motion & Docs Portal (`v0.2.0` – `v0.4.0`)
- Bundled Inter (400/500/600/700) and JetBrains Mono through `cosmic-text` with a shelf-packed `R8` glyph atlas.
- Soft SDF drop shadows, frame-`dt` springs, damped scrolling, `Skeleton` shimmer, `EayTheme::lerp`.
- `eayui-docs` portal deployed to GitHub Pages as WASM.

### Phase 3: High-Throughput Visuals, App Shell & Charts (`v0.5.0` – `v0.7.0`)
- `VirtualList` (1,000,000+ rows in constant arena nodes) and `TreemapCanvas`.
- `TextEngine` shaping cache and multi-mode SDF shader powering the `Chart` suite.
- `AppShell`, `Navbar`, `Sidebar`, `UserTile`, `LayoutGrid`, live theme customizer.

### Phase 4: AI Chat, Motion Inheritance, RTL & Modularization (`v0.8.0` – `v0.9.0`)
- 83 components: AI chat suite, workspace primitives, `Typeset` Markdown, `Animate` / `AnimateGroup`.
- `DataTable`, `Calendar` / `DatePicker`, `Drawer`, `ModalDialog`, `Resizable` upgrades with RTL.
- Z-ordered interleaved rect/glyph passes, 600-line file guardrail, strict CI.

### Phase 4b: Authoring Surface & Catalog Growth (`v0.10.0` – `v0.20.0`)
- `eayui` umbrella crate with `prelude`, and the `ui!` declarative macro (`eayui-macros`).
- Universal `BoxDecoration` (gradients, layered and inset shadows, per-corner radii, dashed borders, backdrop blur, images, transforms), `DecorateNode`, `DecoratedBox`.
- `eayui-icons`: <!-- gen:icons -->1,064<!-- /gen:icons --> rounded-line SDF icons across <!-- gen:icon_categories -->47<!-- /gen:icon_categories --> categories.
- Liquid glass, image pipeline, sixth SDF mode (rounded stroke).
- Arena-owned auto-state, drag and drop (`Draggable`, `DragTarget`, `on_drop`), responsive `Breakpoint` API, motion system (tweens, `Presence`, `AnimatedSwitcher`, keyframes).
- Catalog grown to the documented components listed in [`COMPONENTS.md`](COMPONENTS.md), the `viz` chart gallery, and blocks across 30 categories.
- Six runnable examples and the `cargo xtask` check pipeline.

---

## Planned

New components and blocks are paused until Phase 5 is complete.

### Phase 5: Application Foundations
Blocks real applications today.
- **F1** IME and composition input (CJK, dead keys).
- ~~**F2** Async tasks and a `Send` handle to wake the event loop.~~ Done.
- **F3** Window configuration, multi-window, OS file drop.
- **F4** Custom fonts, system fallback, colour emoji.
- ~~**F5** Clipboard through `arboard` instead of shell tools.~~ Done.

### Phase 6: Accessibility
- **A1** Accessibility tree through AccessKit.
- **A2** Roles and labels on every component.
- **A3** Keyboard navigation audit with per-component tests.

### Phase 7: Architecture at Scale
- **S1** Composable state and scoped actions (design RFC first).
- **S2** Incremental layout and build.
- **S3** CSS Grid on `DivBuilder` and in `ui!`.
- **S4** Custom paint node, paths, SVG.

### Phase 8: Quality and Trust
- **Q1** CI matrix on Linux, macOS, and Windows.
- **Q2** GPU pixel regression tests.
- **Q3** Benchmarks tracked in CI.
- **Q4** Doc counts and `COMPONENTS.md` generated from code.
- **Q5** API stability policy and 1.0 criteria.

### Phase 9: Reach
- **R1** Tests of the Android and iOS targets on devices.
- **R2** First real application on `eayui` (`eay-sweep` or `eay-workspace`).

### Suggested Order

1. F1, F2, F5, Q1 — independent and unblock the most.
2. F3, F4, Q3.
3. S1 design RFC in parallel with A1.
4. A2, A3, S3, Q2, Q4.
5. S2, S4, Q5.
6. R2 as soon as Phase 5 is done; R1 last.

## 1.0 Criteria

1.0 is cut when all of these hold. Until then, minor releases may break the API, and every break is listed under `### Breaking` in `CHANGELOG.md` (see [`CONTRIBUTING.md`](../CONTRIBUTING.md#api-stability)).

- Every Phase 5 item (F1–F5) is done, including manual IME checks on macOS and Windows.
- The accessibility items (A1–A3) are done, with a manual VoiceOver and NVDA pass.
- The API stability policy in `CONTRIBUTING.md` is in force, and `cargo semver-checks` runs in the release workflow.
- No stable surface listed in `CONTRIBUTING.md` has had a breaking change for one full minor cycle.
- One real application (R2) ships on `eayui`, and its workarounds are closed or folded back into this plan.
- CI passes on Linux, macOS, and Windows.
