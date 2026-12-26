# `eayui` — Product Roadmap

Current release: **`v<!-- gen:version -->0.28.0<!-- /gen:version -->`**. Phases 1–4 are shipped. Phases 5–9 are planned; each item is specified in [`FOUNDATION_PLAN.md`](FOUNDATION_PLAN.md).

## Where the Framework Stands

| Area | Status |
| :--- | :--- |
| GPU renderer (SDF shapes, text, images, backdrop blur, liquid glass) | Shipped |
| Flexbox layout, scroll physics, springs, FLIP layout animation | Shipped |
| Desktop and web runners | Shipped |
| <!-- gen:components -->184<!-- /gen:components --> documented components, <!-- gen:icons -->1,064<!-- /gen:icons --> icons, `ui!` macro, theming | Shipped |
| Keyboard focus (Tab cycle, focus traps, roving groups) | Shipped |
| Touch input | Pointer and scroll only |
| Clipboard | Text, images and files; no files on the web, text only on iOS and Android |
| IME / composition input | Shipped, manual pass pending |
| Async tasks and event-loop wake | Shipped |
| Window configuration, multi-window, OS file drop | Shipped |
| Custom and system fonts, colour emoji | Shipped |
| Screen-reader accessibility | Shipped, tried only with TalkBack in the emulator |
| Composable component state | Partial (typed messages done; reusable stateful units not started) |
| Incremental layout | Layout is kept between frames; `view()` still rebuilds the tree |
| CSS Grid, custom paint, SVG | Shipped |
| CI on macOS and Windows, GPU pixel tests, benchmarks | Shipped |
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
- Catalog grown to the documented components listed in [`COMPONENTS.md`](COMPONENTS.md), the `viz` chart gallery, and blocks across 69 categories.
- Six runnable examples and the `cargo xtask` check pipeline.

---

## Planned

New components and blocks are paused until Phase 5 is complete.

### Phase 5: Application Foundations
- ~~**F1** IME and composition input (CJK, dead keys).~~ Done, except a manual pass on macOS and Windows.
- ~~**F2** Async tasks and a `Send` handle to wake the event loop.~~ Done.
- ~~**F3** Window configuration, multi-window, OS file drop.~~ Done.
- ~~**F4** Custom fonts, system fallback, colour emoji.~~ Done.
- ~~**F5** Clipboard through `arboard` instead of shell tools.~~ Done.

### Phase 6: Accessibility
- **A1** Accessibility tree through AccessKit. Built; a pass with VoiceOver and NVDA is open.
- ~~**A2** Roles and labels on every component.~~ Done.
- ~~**A3** Keyboard navigation audit with per-component tests.~~ Done.

### Phase 7: Architecture at Scale
- **S1** Composable state and scoped actions (design RFC first).
- **S2** Incremental layout and build. Layout is done.
- ~~**S3** CSS Grid on `DivBuilder` and in `ui!`.~~ Done.
- ~~**S4** Custom paint node, paths, SVG.~~ Done.

### Phase 8: Quality and Trust
- ~~**Q1** CI matrix on Linux, macOS, and Windows.~~ Done.
- ~~**Q2** GPU pixel regression tests.~~ Done.
- ~~**Q3** Benchmarks tracked in CI.~~ Done.
- ~~**Q4** Doc counts and `COMPONENTS.md` generated from code.~~ Done.
- ~~**Q5** API stability policy and 1.0 criteria.~~ Done.

### Phase 9: Reach
- **R1** Tests of the Android and iOS targets on devices.
- **R2** First real application on `eayui`: `eay-notch` and `eay-sweep` ship on it.

### Suggested Order

1. Manual passes for F1 (IME) and A1 (screen readers).
2. R2, because a real application shows what is missing.
3. R1, once phones are at hand.
4. The rest of S1 and S2.

## 1.0 Criteria

1.0 is cut when all of these hold. Until then, minor releases may break the API, and every break is listed under `### Breaking` in `CHANGELOG.md` (see [`CONTRIBUTING.md`](../CONTRIBUTING.md#api-stability)).

- Every Phase 5 item (F1–F5) is done, including manual IME checks on macOS and Windows.
- The accessibility items (A1–A3) are done, with a manual VoiceOver and NVDA pass.
- The API stability policy in `CONTRIBUTING.md` is in force, and `cargo semver-checks` runs in the release workflow.
- No stable surface listed in `CONTRIBUTING.md` has had a breaking change for one full minor cycle.
- One real application (R2) ships on `eayui`, and its workarounds are closed or folded back into this plan.
- CI passes on Linux, macOS, and Windows.
