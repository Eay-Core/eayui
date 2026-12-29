# `eayui` — Custom UI Engine Architecture

`eayui` is a pure-Rust, GPU-accelerated UI engine and design system for desktop, web, iOS, and Android applications across the EAY ecosystem (`eay-sweep`, `eay-workspace`, and future EAY tools).

---

## 1. Core Architectural Pillars

1. **Zero Widget Framework Lock-in:** `eayui` owns the entire frame lifecycle directly above OS/GPU hardware abstractions (`winit` + `wgpu` + `taffy` + `cosmic-text`), with no webview and no third-party widget layer.
2. **One Codebase for Desktop, Web & Phones:** The same Rust UI code compiles natively (Metal, Vulkan, DX12, OpenGL ES) and to `wasm32-unknown-unknown` (WebGPU with WebGL2 downlevel fallback) with every pixel drawn on the GPU canvas and no HTML/CSS or DOM rendering. On web, invisible helper elements are allowed for text composition and assistive technology only (see [section 6](#6-web-dom-scope)).
3. **Data-Oriented Flat Arena Tree:** Every frame allocates lightweight `UiNode` structs inside a contiguous `Vec<UiNode>` (`UiArena`), referencing children by integer `NodeId` with no `Rc<RefCell<T>>` pointer chasing.
4. **4-Phase Frame Pipeline (0% Idle CPU):**
   - **Update:** State mutation in `EayApp` callbacks, triggered by `ActionId` clicks, drags and drops, text and key input, scroll, or theme changes. Simple widgets can instead keep arena-owned auto-state (`arena.auto_int`, `auto_bool`, …).
   - **Build:** `EayApp::view` populates the cleared `UiArena` through `div()` / `text()` builders, the `ui!` macro, and `eayui-components` builders.
   - **Layout:** `taffy` computes Flexbox bounding boxes with clipping, absolute positioning, and `ScrollId` viewport offsets.
   - **Paint & Hit-Test:** Emits a z-ordered, scissor-batched `FrameDrawList` (SDF rects, images, backdrop blurs, glyphs) rendered by the WGSL pipelines, alongside spatial hit-testing.

   The event loop runs under `ControlFlow::Wait`: frames are produced only on input or while an animation is active.
5. **Strict Engine vs. Design System Separation:** `eayui-core` provides geometry, layout, text shaping, animation physics, input focus, and GPU rendering; `eayui-components` implements the opinionated EAY visual language.

---

## 2. Workspace Structure

| Crate | Purpose |
| :--- | :--- |
| `crates/eayui` | Umbrella crate. Re-exports core, components, and `ui!` through `eayui::prelude::*` (features `components`, `macros`, `theme-file`). |
| `crates/eayui-core` | Engine: `UiArena`, `taffy` Flexbox solver, `TextEngine` shaping cache, spring/scroll/tween motion, focus management, `BoxDecoration` / `DecorateNode` / `DecoratedBox`, `UiMount`, `EayTheme` tokens, the `winit`/`wgpu` native + WASM runner, and five WGSL shaders. |
| `crates/eayui-macros` | Proc-macro crate providing the compile-time `ui!(arena, theme => ...)` DSL. |
| `crates/eayui-icons` | <!-- gen:icons -->1,064<!-- /gen:icons --> rounded-line GPU SDF icons across <!-- gen:icon_categories -->47<!-- /gen:icon_categories --> categories (`IconKind`), re-exported by `eayui-components`. |
| `crates/eayui-components` | <!-- gen:components -->188<!-- /gen:components --> documented Builder + `ui!` components, the `viz` chart gallery, and motion helpers, with `#![deny(missing_docs)]`. |
| `crates/eayui-emoji-font` | The colour emoji font as data, for web builds and tests. Its own crate, because crates.io limits the size of one. |
| `crates/eayui-docs` | Interactive documentation portal (`Home`, `Docs`, `Components`, `Blocks`, `Charts`, `Icons`, `Typeset`, `Motion`, `Themes`, `AI`, `Skills`, `Changelog`, `Benchmarks`) compiled natively and to WASM for GitHub Pages (`landing/`). |
| `crates/cargo-eayui` | Project CLI. `cargo eayui new <name>` scaffolds a starter app; `--wasm` adds the web host files. |
| `crates/eayui-showcase` | Native desktop component kitchen-sink binary. |
| `examples/*` | Six runnable apps: `minimal` (canonical starter), `counter`, `styling`, `dashboard`, `financial-dashboard`, `chat`. |
| `xtask` | `cargo xtask check` pipeline: fmt, clippy, tests, 600-line guardrail, token lint, and optionally rustdoc + wasm32. |

### Platforms

There is no wrapper around native widgets. Every platform runs the same app code, components, and engine, and draws the same pixels. Only a thin layer in `crates/eayui-core/src/app/` differs, for what the OS has to do itself:

```text
your app (EayApp)            same everywhere
eayui-components             same everywhere
eayui-core                   same everywhere: layout, text, motion, focus, drawing
platform layer               differs: app/ios.rs, app/android.rs, app/runner_wasm.rs, ...
winit + wgpu                 windows, input, and GPU for all platforms
```

| Platform | Starts with | What its layer adds |
| :--- | :--- | :--- |
| macOS, Windows, Linux | `run_app` | Clipboard, file dialogs and drops, extra windows |
| Web | `run_app` | Hidden elements for text input and screen readers ([section 6](#6-web-dom-scope)) |
| iOS ([guide](IOS.md)) | `run_app` | Soft keyboard, safe area, clipboard, pause in the background |
| Android ([guide](ANDROID.md)) | `run_android_app` | The same as iOS, plus Back and the end of the activity |

The price is that nothing looks or behaves like the OS by itself. Each OS service an app needs has to be connected here once.

---

## 3. Frame Pipeline Diagram

```text
+-------------------------------------------------------------------+
|                   OS / BROWSER EVENT LOOP (winit)                 |
|  (Pointer Move/Click/Drag, Scroll, Touch, Keyboard, DPI Resize)   |
+---------------------------------+---------------------------------+
                                  | Dispatches ActionId / Drag / Key
                                  v
+-------------------------------------------------------------------+
|                     1. APPLICATION STATE (EayApp)                 |
|       update / on_drop / on_field_change / on_key_named ...    |
+---------------------------------+---------------------------------+
                                  | Requests Redraw
                                  v
+-------------------------------------------------------------------+
|                  2. DECLARATIVE ARENA BUILDER                     |
|   view(): ui! + eayui-components -> UiArena (flat Vec<UiNode>)    |
+---------------------------------+---------------------------------+
                                  | Feeds Style Tree + Text Shaping
                                  v
+-------------------------------------------------------------------+
|                3. FLEXBOX & TEXT LAYOUT (taffy)                   |
|    Computes Rect { x, y, w, h }, Clipping & Cached Glyph Runs     |
+---------------------------------+---------------------------------+
                                  | Emits Z-Ordered FrameDrawList
                                  v
+-------------------------------------------------------------------+
|               4. WGSL SDF, IMAGE & GLYPH PIPELINES (wgpu)         |
|   Scissor-Batched SDF Shapes (Modes 0..5), Images, Blur, Glyphs   |
+-------------------------------------------------------------------+
```

---

## 4. Key Runtime Subsystems

- **Application contract (`EayApp`):** `theme()`, `view()`, and the `Msg` associated type are required; `update(msg)` handles messages. Optional callbacks cover drag and drop (`on_drag`, `on_drag_end`, `on_drop`, and `on_drag_out` for nodes marked with `UiArena::drag_out`), text and keys (`on_text_input`, `on_key_named`), clipboard and undo (`on_copy`, `on_cut`, `on_paste`, `on_paste_files`, `on_undo`, `on_select_all`), built-in text fields (`on_field_change`, `on_field_submit`, `on_field_focus`), and theming (`on_system_theme`, `theme_transition_secs`, `on_frame`).
- **Typography & Shaping Cache (`TextEngine`):** Bundles Geist (4 weights), JetBrains Mono, and Noto Sans Arabic through `cosmic-text`, caches shaped layouts across frames, and packs rasterized alpha masks into a dynamic `R8` GPU atlas.
- **Motion & Scroll Physics:** Frame-`dt` springs, tweens with easing, damped scroll containers keyed by `ScrollId`, hierarchical GPU `opacity` / `translate` inheritance, FLIP layout animation through `.layout_key(id)`, and a frame pacer that smooths timer jitter. Animations request frames only while active.
- **Focus & Keyboard:** Tab / Shift+Tab order, focus traps for modals, roving focus groups, and focus-visible tracking (`element/arena_focus.rs`).
- **Decoration:** `BoxDecoration` (gradients, layered and inset shadows, per-corner radii, per-side dashed/dotted borders, outline rings, images, backdrop blur, liquid glass, 2D transforms) applies to any node.
- **Z-Layered Overlay Compositing:** `FrameDrawList` partitions rects and glyphs by z-layer so modals, popovers, drawers, and tooltips occlude underlying text and controls. Details in [`GPU_PIPELINE.md`](GPU_PIPELINE.md).
- **Responsive:** `Breakpoint`, `Responsive<T>`, and `arena.is_compact()` drive layout changes from the viewport width.
- **Quality & CI Guardrails:** `.github/workflows/ci.yml` runs `cargo fmt --check`, `cargo clippy --all-targets --all-features --locked -- -D warnings`, and workspace tests with GPU pixel tests on Linux, macOS, and Windows. Linux also builds the docs with `RUSTDOCFLAGS="-D warnings"` and checks the web, iOS, and Android targets. Benchmarks run in their own job. `cargo xtask check` adds the 600-line file guardrail.

---

## 5. Known Limits

The engine does not yet provide the following. Each is specified in [`FOUNDATION_PLAN.md`](FOUNDATION_PLAN.md).

| Limit | Plan item |
| :--- | :--- |
| `view()` runs again for every frame that is not animation-only. Layout is kept between frames | S2 |
| Reusable units that package state, view, and update together are not designed yet (see [`RFC_STATE_MODEL.md`](RFC_STATE_MODEL.md)) | S1 |
| The clipboard carries only text on iOS and Android, and no files on the web | F5 |
| IME input still needs a manual pass on macOS, Windows, and browsers | F1 |
| iOS and Android run in the simulator and emulator, but are not tested on a device | R1 |

### Accessibility limits (A1, A2, #109)

- **Cost.** Native builds make the tree only while an assistive technology is listening. The web cannot detect one, so it always keeps the hidden tree.
- **Positions.** Native controls publish where they are on screen. A control that is scrolled away, or that has another control on top of it, publishes none, so touching the screen does not find it. The web publishes no positions (see [section 6](#6-web-dom-scope)).
- **Barely tried with real screen readers.** The tree is checked by unit tests and the catalog gate. TalkBack was tried briefly in the Android emulator; VoiceOver, NVDA, and Orca were not.
- **Full rebuild per frame** while an assistive technology is active. There is no diffing yet.
- **Actions.** Assistive technology can focus and click controls, set the value of text fields, and step sliders and number fields.
- **Disabled and read-only** controls publish their state. Disabled controls do not expose a Click action.
- **Modals.** Only the topmost attached modal dialog is published; background content is hidden from assistive technology. Non-modal overlays stay visible.
- **Charts** expose a text summary of their first 12 values (or series names). Hover tooltips are not announced.
- **Catalog gate.** `catalog_previews_label_every_clickable_node` (in `eayui-docs`) checks every catalog preview. It excludes the docs portal's own chrome (sidebar, navbar, table of contents), which is shared by all pages and is not yet labelled.
- **Keyboard operation.** Per-component key coverage (`Tab`, `Shift+Tab`, `Enter`, `Space`, `Arrow*`, `Home`, `End`, `Escape`), focus traps, and focus visibility are documented in [`docs/KEYBOARD_NAVIGATION.md`](KEYBOARD_NAVIGATION.md) and tested in `crates/eayui-components/tests/a11y_keyboard_audit.rs`.

---

## 6. Web DOM Scope

**Decision (2026-12-19):** the "no HTML" pillar means **no DOM rendering**. It does not mean no DOM elements at all. The web build may create invisible helper elements for two purposes, and no others.

| Purpose | Helper | Why the canvas cannot do it |
| :--- | :--- | :--- |
| Text composition (IME, dead keys) | One hidden text element that takes focus while an `eayui` text field is focused | Browsers fire `compositionstart` / `compositionupdate` / `compositionend` reliably only on a focusable text element. |
| Assistive technology | A hidden tree of elements carrying role, label, value, and state, mirrored from the arena | Screen readers read the DOM. A canvas is a single opaque image to them, and AccessKit has no web backend. |

**Rules for helper elements**

1. They are never visible and never take part in layout, painting, or hit-testing. Everything the user sees is drawn by the WGSL pipelines.
2. They are created and owned by the `eayui-core` WASM runner. Applications and components do not create DOM elements, and no public API exposes them.
3. They carry no styling beyond what is needed to keep them invisible and positioned at the caret (the IME candidate window follows the element's position).
4. Native builds are unaffected; all of this is gated with `#[cfg(target_arch = "wasm32")]`.

**Reasoning**

- What the pillar protects is rendering: one renderer, identical pixels on native and web, no CSS. A hidden input changes none of that.
- The alternative is a web build where Japanese, Chinese, and Korean text cannot be typed and screen readers see nothing. That rules `eayui` out for most real products.
- Other canvas-rendered toolkits reach the same conclusion: a hidden text element for input and a hidden semantic tree for accessibility.

**Rejected:** "no DOM at all", with web builds documented as lacking IME and screen-reader support.

**Built:** `web_ime.rs` is the hidden text element. `web_access.rs` is the hidden tree: fallback content inside the `<canvas>`, which browsers expose to assistive technology and never draw or hit-test. Both platforms build the same AccessKit tree (`access_tree.rs`); native windows hand it to `accesskit_winit`, and the web writes the differences to the DOM (`access_dom.rs`). Element ids come from actions, so a control keeps its element between frames. While a built-in text field is focused, the text element carries that field's name and value.

**Limit:** fallback content has no position on screen. Moving through controls one by one works, but exploring by touch does not find a control by where it is drawn.

---

## 7. Vector Path Rendering

**Decision (2026-12-21):** arbitrary vector paths on `Canvas` (`VectorPath`, `PathBuilder`, `CanvasPainter::fill_path`, `fill_path_with`, `stroke_path`) use **cached CPU rasterisation via `tiny-skia`** uploaded to `ImageRegistry` and drawn through the existing `ImageInstance` / `image_shader.wgsl` pipeline.

**Reasoning**

- **Anti-aliasing at all scale factors without MSAA.** The `wgpu` surface runs at `1x` sample count (no multisample resolve pass, which keeps backdrop blur and WebGL2 downlevel paths simple). Plain triangle tessellation (`lyon`) produces jagged edges without either 4× MSAA or analytic fringe quads. `tiny-skia` computes exact 8-bit analytic coverage anti-aliasing at any `UiArena::scale_factor`, with in-place demultiplication into straight RGBA8 so `image_shader.wgsl` blends edges without dark fringes.
- **Zero pipeline or dependency cost.** `tiny-skia 0.11` is already in `Cargo.lock` (via `cosmic-text`) and compiles identically on native and `wasm32-unknown-unknown`. Reusing `ImageInstance` gives clipping (scissor and rounded), inherited opacity, 2D transforms, and exact z-order interleaving with SDF primitives for free.
- **Contiguous run batching & bounded LRU cache.** Consecutive path ops inside a `Canvas` rasterise into one tight-bounded, pixel-snapped texture keyed by a hash of geometry, paint style, and quantized `scale_factor`. A bounded LRU cache (`256` entries / `64 MiB`) evicts unused textures from both `ImageRegistry` and `GpuEffects`. On `cargo bench -p eayui-core --bench vector_paths` (300 mixed paths on 800×600), steady-state cached frames take ~0.08 ms (1× and 2×) and cold re-rasterisation of all 300 mutated paths takes ~8.8 ms (1×) / ~20.2 ms (2×).

**Rejected (for now):** GPU triangle tessellation (`lyon` + new triangle pipeline). Revisit only if a real application needs hundreds of *per-frame mutating* paths at 2×+ DPI inside the 16 ms budget.

