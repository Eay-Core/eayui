# Implementation Plan — Framework Foundations

> Status: **Planned** (audit of `v0.19.0`, 2026-12-19). Phase overview lives in [`ROADMAP.md`](ROADMAP.md).

## Goal

`eayui` already has its own engine, a native + WASM runner, and 163 documented components. What it lacks is the platform and architecture layer that lets someone outside this repo ship a real application on it. This plan lists every known gap, what the code does today, what to build, and how to tell it is done.

The widget catalog is not the bottleneck: `eayui-core` is about 16k lines against about 88k in `eayui-components` and 131k in `eayui-docs`. Until Phase 5 lands, new components and blocks should wait.

## Work Items at a Glance

| ID | Item | Phase | Size | Depends on |
| :--- | :--- | :--- | :--- | :--- |
| F1 | IME and composition input | 5 | M | — |
| F2 | Async tasks and event-loop wake | 5 | M | — |
| F3 | Window configuration, multi-window, file drop | 5 | L | F2 |
| F4 | Custom fonts, system fallback, colour emoji | 5 | L | — |
| F5 | Clipboard through a crate | 5 | S | — |
| A1 | Accessibility tree (AccessKit) | 6 | L | — |
| A2 | Roles and labels on every component | 6 | L | A1 |
| A3 | Keyboard navigation audit | 6 | M | — |
| S1 | Composable state and scoped actions | 7 | L | — |
| S2 | Incremental layout and build | 7 | L | Q3 |
| S3 | CSS Grid | 7 | S | — |
| S4 | Custom paint, paths, SVG | 7 | L | — |
| Q1 | CI on macOS and Windows | 8 | S | — |
| Q2 | GPU pixel regression tests | 8 | M | — |
| Q3 | Benchmarks | 8 | M | — |
| Q4 | Docs generated from code | 8 | S | — |
| Q5 | API stability policy | 8 | S | S1 |
| R1 | Android and iOS | 9 | L | F1, F3, F4 |
| R2 | First real application | 9 | L | Phase 5 |

Sizes are relative: S is a contained change in one or two files, M touches one subsystem, L changes a public contract or spans crates.

---

## Phase 5 — Application Foundations

These block real applications. Without them an app cannot accept Japanese text, show a network response when it arrives, or open a second window.

### F1. IME and composition input

- **Status:** native IME (`#94`) and web IME (`#96`) are implemented. Native uses `winit`'s `WindowEvent::Ime` + `set_ime_allowed`/`set_ime_cursor_area`; web uses a runner-owned hidden `<textarea>` (`app/web_ime.rs`, following `docs/ARCHITECTURE.md` §6) positioned at the caret. Real IME behaviour (Kana → Kanji, Pinyin, dead keys) on macOS, Windows, and browsers still needs a manual pass.
- **Today:** `crates/eayui-core/src/app/runner.rs` handles `KeyboardInput` only. There is no `WindowEvent::Ime` arm and `set_ime_allowed` is never called, so CJK input methods and dead-key sequences produce nothing. The WASM runner (`runner_wasm.rs`) has no composition handling either.
- **Build:**
  - Call `window.set_ime_allowed(true)` while a text field holds focus and `false` otherwise.
  - Handle `Ime::Preedit` (draw the composing string underlined at the caret without committing it) and `Ime::Commit` (route through the same path as `on_text_input`).
  - Report the caret rectangle with `set_ime_cursor_area` so the candidate window appears next to the caret.
  - Add preedit state to the built-in text field (`element/auto_field.rs`, `element/edit_buffer.rs`).
  - On WASM, listen for `compositionstart` / `compositionupdate` / `compositionend` on the canvas host. Browsers only fire these reliably on a focusable text element, so the runner focuses a hidden text element while an `eayui` text field is focused (allowed by [`ARCHITECTURE.md` section 6](ARCHITECTURE.md#6-web-dom-scope)).
- **Done when:** Japanese (Kana → Kanji), Pinyin, and `´` + `e` → `é` can be typed into `TextInput`, `TextArea`, and `CodeEditor` on macOS, Windows, and in Chrome.

### F2. Async tasks and event-loop wake

- **Status: Done.** Native and WASM both build `EventLoop::<UserEvent>::with_user_event()`. Apps receive a cloneable, `Send + Sync` `AppHandle` in `EayApp::on_start` with `request_redraw()` and `dispatch(msg)`, plus `spawn` (OS thread on native, `spawn_local` on WASM). Runnable example: `examples/async-loader`.

### F3. Window configuration, multi-window, file drop

- **Today:** one window, created at a hardcoded `1120 × 740` (`runner.rs`). Only `EayApp::title()` is configurable. `WindowId` is ignored in `window_event`. `DroppedFile` / `HoveredFile` are not handled, so `Dropzone` cannot receive OS files.
- **Status:** done (`#99`, `#100`, `#101`, `#102`) — `EayApp::window`, `EayApp::on_file_drop`, `UiArena::files_hovering`, browser drop listeners, per-window `WindowState`, `WindowKey`, `AppHandle::open_window`/`close_window`, `EayApp::view_for_window`, and `examples/multi-window`.
- **Build:**
  - Multi-window: key the per-window state now held in `EayWindowRunner` (`gpu`, `arena`, `draw_list`, pointer and drag state) by `WindowId`; add `AppHandle::open_window(WindowConfig) -> WindowKey` and pass the key into `view`. Native only; WASM stays single-canvas.
- **Done when:** an example opens a settings window from the main window, each with its own size constraints, and a file dragged from the OS file manager lands in a `Dropzone`.

### F4. Custom fonts, system fallback, colour emoji

- **Today:** `text/mod.rs` builds its font database from six bundled files (Geist ×4, JetBrains Mono, Noto Sans Arabic). There is no public API to add a font and system fonts are not loaded, so CJK text and emoji render as missing glyphs. The glyph atlas is single-channel `R8`, which cannot hold colour glyphs.
- **Status:** custom fonts (`#103`), native system-font fallback for CJK (`#104`), and colour emoji (`#105`) are done. System fonts load by default on native through the `system-fonts` feature (793 faces on macOS: 13–16 ms with a warm disk cache, 252 ms on the first load; bundled fonts alone take under 1 ms), and CI checks Japanese, Chinese and Korean on macOS, Windows and Linux; WASM needs CJK fonts registered with `FontRegistry`. Colour emoji use a colour (RGBA) glyph atlas on both targets. WASM bundles Noto Color Emoji (11 MB, CBDT bitmaps) and routes emoji runs to it; native uses the system emoji face. Decision (`#188`): the `color-emoji` and `arabic-font` features stay on by default so text works without setup, and size-sensitive apps opt out and load fonts later with `AppHandle::load_font`.
- **Build:**
  - `TextEngine::load_font_data(bytes)` and a way to reach it before the first frame (`EayApp::fonts()` or through `AppHandle`).
  - Native: optional system-font fallback behind a feature flag, since scanning system fonts costs startup time. WASM: fonts must be supplied as bytes.
  - Done (`#105`): a second RGBA atlas, a per-glyph `color_glyph` flag, and a text shader that samples both atlases unconditionally (WGSL uniform-control-flow rule).
  - Let `FontTokens::ui_family` name a loaded custom family.
- **Done when:** a brand font can be registered and used as the UI family, and `"日本語 👋"` renders correctly on native (system fallback) and on WASM (supplied font).

### F5. Clipboard through a crate

- **Status: Done.** Text fields copy and paste through `arboard`, with the Wayland data-control feature on Linux. No child process. Apps read, write and watch text, images and files through `AppHandle` (#274). Pasted files and pictures arrive in `EayApp::on_paste_files`, except on phones.

---

## Phase 6 — Accessibility

### A1. Accessibility tree

- **Today:** no accessibility integration. A few builders store an `aria_label` (`ButtonGroup`, `Attachment`), but nothing sends it to the OS.
- **Build:**
  - Add semantic fields to `UiNode`: role, label, value, and state flags (checked, expanded, disabled, selected).
  - After layout, build an `accesskit::TreeUpdate` from the arena and push it through `accesskit_winit`. Handle incoming action requests (focus, click, set value) by mapping them to the existing focus and `ActionId` paths.
  - Stable node identity: the arena is rebuilt every frame, so accessibility ids must come from `ActionId` / `layout_key`, not from `NodeId`.
  - WASM: AccessKit has no web backend, so the runner mirrors the same role/label/value/state into a hidden DOM tree (allowed by [`ARCHITECTURE.md` section 6](ARCHITECTURE.md#6-web-dom-scope)). Done (`#190`): `web_access.rs`, tested in Chrome by `scripts/a11y-web-test.mjs`; a pass with NVDA and VoiceOver is still open.
- **Done when:** VoiceOver and NVDA can read and operate the `examples/minimal` account form.

### A2. Roles and labels on every component

- **Build:** set role/label/state inside each builder, starting with form controls, then overlays (dialog role, focus trap already exists in `arena_focus.rs`), navigation, and data display. Add an `.a11y_label(..)` builder method where visible text is absent (icon buttons).
- **Done when:** a unit test walks every catalog preview and fails on any clickable node without a role and a label.

### A3. Keyboard navigation audit

- **Today:** Tab / Shift+Tab, Enter, focus traps, and roving focus groups exist (`element/arena_focus.rs`), but coverage per component is not tracked.
- **Build:** a per-component table of expected keys (arrows in menus, Home/End in lists, Esc in overlays, Space on toggles) with a test for each, and fixes where behaviour is missing.
- **Done when:** every interactive component in the catalog is operable without a pointer.

---

## Phase 7 — Architecture at Scale

### S1. Composable state and scoped actions

- **Was:** every event arrived at one `EayApp::on_action(ActionId)` with `ActionId = u64`. Apps reserved numeric ranges by hand (`on_*_base(base)` emitted `base + index`). Arena-owned auto-state (`auto_int`, `auto_bool`, …) covers simple widgets, but there is no way to package state, view, and update as a reusable unit.
- **Decided 2026-12-19:** typed messages, replacing the numeric API. The three candidates, the prototype, the engine design, and the six migration steps are in [`RFC_STATE_MODEL.md`](RFC_STATE_MODEL.md).
- **Build:** the migration steps in the RFC, in order. The numeric API keeps working until the last step and is then removed.
- **Done when:** a non-trivial widget (for example `DataTable` with sort, filter, and paging state) can be dropped into an app twice with no manual id-range bookkeeping.

### S2. Incremental layout and build

- **Today:** each redraw clears the arena, runs `view()`, and builds a fresh `TaffyTree` (`layout.rs`). Idle cost is zero because the loop waits, but any animation frame pays for the whole tree.
- **Build:** measure before changing anything (needs Q3). Then, in order of cost:
  1. Keep the `TaffyTree` across frames and reuse nodes whose style and children are unchanged, so Taffy's own layout cache applies.
  2. Skip `view()` when only animation values changed and re-emit the draw list from the retained arena.
  3. Memoized subtrees keyed by caller-supplied hash.
- **Done when:** a 10k-node screen with one running spring stays within frame budget, proven by a benchmark.

### S3. CSS Grid

- **Today:** `layout.rs` maps nodes to Flexbox styles only. `LayoutGrid`, `BentoGrid`, and `MasonryGrid` emulate grids with nested flex rows. Taffy already implements CSS Grid.
- **Build:** expose `grid_template_columns` / `rows`, `gap`, `grid_column` / `grid_row` span and placement on `DivBuilder` and in `ui!`; then reimplement `BentoGrid` on it as proof.
- **Done when:** a spanning dashboard grid is expressed without nested flex wrappers.

### S4. Custom paint, paths, SVG

- **Today:** drawing is limited to the six SDF modes in `shader.wgsl` (rounded box, arc, line, area trapezoid, triangle, stroke) plus images and glyphs. There is no public path, polygon, or canvas API, and no SVG loading.
- **Build:**
  - A `Canvas` node with a paint callback that emits the existing `GpuShape` primitives in local coordinates. This is cheap and covers charts and diagrams.
  - Arbitrary paths: tessellate with `lyon` into a triangle pipeline, or rasterise to a cached texture. Decide after the `Canvas` node ships.
  - SVG: rasterise with `resvg` into the existing image pipeline as a first step.
- **Done when:** an app can draw a custom gauge and display an SVG logo without touching `eayui-core`.

---

## Phase 8 — Quality and Trust

### Q1. CI on macOS and Windows

- **Today:** `.github/workflows/ci.yml` runs on `ubuntu-latest` only. The Metal and DX12 claims are never exercised automatically.
- **Build:** a matrix over `ubuntu-latest`, `macos-latest`, `windows-latest` for clippy and tests; keep rustdoc and the wasm32 check on Linux only.
- **Done when:** all three are required checks on `main`.

### Q2. GPU pixel regression tests

- **Status: Done (#121).** `eayui_core::headless::HeadlessRenderer` renders offscreen through the real `GpuContext` WGSL pipelines and reads back RGBA8. `crates/eayui-components/tests/pixel_regression.rs` compares 20 scenes against committed PNGs under a small tolerance, `cargo xtask pixel-refs` regenerates them, and CI uploads `target/pixel-diffs/` on failure (using Mesa lavapipe on Linux).
- **Build:** render to an offscreen texture, read it back, and compare with committed PNGs under a small tolerance. Use a software adapter in CI (lavapipe on Linux, WARP on Windows). Start with about 20 scenes: one per SDF mode, text, image, backdrop blur, liquid glass, and a few full components in both themes.
- **Done when:** changing a shader constant fails CI with a diff image attached.

### Q3. Benchmarks

- **Today:** the docs portal has a `Benchmarks` page, but there are no repeatable benchmarks in the repo and none in CI.
- **Build:** `criterion` benches for `view` + layout + draw-list emission at 1k / 10k / 100k nodes, text shaping cold and warm, and `VirtualList` scroll. Track results per commit.
- **Done when:** a layout slowdown over a set threshold fails or warns in CI. This is a prerequisite for S2.

### Q4. Docs generated from code

- **Today:** component counts, the crate version, and module lists are typed by hand in a dozen Markdown files and in strings inside `eayui-docs`, and they drift on every release.
- **Build:** `cargo xtask doc-stats` that reads `COMPONENTS.len()`, the workspace version, and the icon count, then rewrites marked regions in the Markdown files and regenerates `docs/COMPONENTS.md`; run it with `--check` in `cargo xtask check`. Replace hardcoded counts in `eayui-docs` strings with `COMPONENTS.len()`.
- **Done when:** adding a catalog entry without updating docs fails `cargo xtask check`.

### Q5. API stability policy

- **Build:** write down what is stable (`EayApp`, `UiArena` builders, `EayTheme`, `ui!` grammar) and what is not, adopt `cargo-semver-checks` in the release workflow, and state the criteria for 1.0. Mark growing descriptor structs `#[non_exhaustive]`.
- **Done when:** the policy is in `CONTRIBUTING.md` and the release workflow enforces it.

---

## Phase 9 — Reach

### R1. Android and iOS

- **Status:** iOS runs in the simulator with the soft keyboard, composition, safe area and backgrounding (`app/ios.rs`, [guide](IOS.md)). Android runs in the emulator with the same features, composition untested (`app/android.rs`, [guide](ANDROID.md)). Tests on devices are open.
- **Before:** no phone target. Touch is mapped to pointer and scroll in `runner.rs`, and components already adapt to narrow breakpoints.
- **Build:** `winit` supports both; the work is the soft keyboard (needs F1), safe-area insets exposed on the arena, surface loss and resume handling, and packaging examples (`cargo-apk` / Xcode project).
- **Done when:** `examples/minimal` runs on an Android device and an iPhone with working text input.

### R2. First real application

- **Status:** `eay-notch` and `eay-sweep` ship on `eayui`. The release after `v0.26` makes these workarounds of theirs unnecessary: a window that kept its memory (`#316`), a frame that did not say its window (`UiArena::window`), timers made of sleeping threads (`#309`), toasts that drew 60 frames a second (`#309`), a scrollbar that could not be thin (`UiArena::thin_scrollbars`) and a `Sidebar` that cut its menu off. Still theirs: native glass behind a moving shape, global shortcuts and the clipboard history.
- **Build:** port one real EAY application once Phase 5 is complete, and treat every workaround it needs as a bug in `eayui`.
- **Done when:** that application ships on `eayui` and its issue list has been folded back into this plan.

---

## Open Decisions

1. ~~**WASM accessibility and IME**~~ **Decided 2026-12-19:** the pillar means "no DOM rendering". Invisible helper elements are allowed for text composition and assistive technology only. See [`ARCHITECTURE.md` section 6](ARCHITECTURE.md#6-web-dom-scope).
2. ~~**State model (S1)**~~ **Decided 2026-12-19:** typed messages. See [`RFC_STATE_MODEL.md`](RFC_STATE_MODEL.md).
3. ~~**Path rendering (S4)**~~ **Decided 2026-12-21:** cached rasterisation via `tiny-skia` into `ImageRegistry`. See [`ARCHITECTURE.md` section 7](ARCHITECTURE.md#7-vector-path-rendering).
4. **System fonts (F4):** on by default or behind a feature.
