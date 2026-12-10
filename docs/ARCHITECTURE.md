# `eayui` — Custom UI Engine Architecture

`eayui` is a pure-Rust, GPU-accelerated UI engine and design system engineered to power native desktop and WebAssembly applications across the EAY ecosystem (`eay-sweep`, `eay-workspace`, and future EAY tools).

---

## 1. Core Architectural Pillars

1. **Zero Widget Framework Lock-in:** `eayui` owns the entire frame lifecycle directly above OS/GPU hardware abstractions (`winit` + `wgpu` + `taffy` + `cosmic-text`), eliminating webview memory overhead and third-party widget constraints.
2. **Dual-Target Native & WebAssembly:** The exact same Rust UI code compiles natively (Metal, Vulkan, DX12) and to `wasm32-unknown-unknown` (WebGPU with automatic WebGL2 downlevel fallback) without HTML/CSS or DOM bridges.
3. **Data-Oriented Flat Arena Tree:** Every frame allocates lightweight `UiNode` structs inside a contiguous `Vec<UiNode>` (`UiArena`), referencing children by integer `NodeId(usize)` with zero `Rc<RefCell<T>>` pointer chasing.
4. **4-Phase Frame Pipeline (120 FPS & 0% Idle CPU):**
   - **Update:** Deterministic Elm/MVU state mutation triggered by `ActionId`, hover/focus state changes, pointer drag (`on_drag` / `on_drag_end`), scroll wheel input, or keyboard events.
   - **Build:** Declarative Rust builders (`div()`, `text()`, and 83 themed `eayui-components` builders) populate `UiArena`, including hierarchical GPU opacity/translate transforms and spring/damped animations.
   - **Layout:** `taffy` computes Flexbox bounding boxes `(x, y, width, height)` with clipping, sticky/absolute positioning, and `ScrollId` viewport offsets.
   - **Paint & Hit-Test:** Emits z-ordered, scissor-batched `RectInstance` and `GlyphInstance` draw commands (`FrameDrawList`) rendered via custom WGSL SDF shaders and a shelf-packed R8 glyph atlas, alongside spatial hit-testing.
5. **Strict Engine vs. Design System Separation:** `eayui-core` provides geometry, layout, text shaping, animation physics, input focus, and GPU rendering; `eayui-components` implements the opinionated EAY visual language.

---

## 2. Workspace Structure

| Crate | Purpose |
| :--- | :--- |
| `crates/eayui-core` | Flat `UiArena`, `taffy` Flexbox solver, `TextEngine` with shaping cache (Inter 400/500/600/700 + JetBrains Mono), spring/scroll animation engine, `EayTheme` tokens, `winit`/`wgpu` native + WASM runner, and 5-mode WGSL SDF pipeline. |
| `crates/eayui-components` | **83 themed Builder API components** + **28 geometric GPU `Icon` glyphs**, modularized by domain (`button`, `chart`, `data_display`, `data_table`, `display`, `form_controls`, `forms_extended`, `overlays`, `widgets`, `workspace_primitives`, `chat`, `typeset`, `animate`, etc.) with `#![deny(missing_docs)]`. |
| `crates/eayui-docs` | Interactive documentation portal (`Home`, `Docs`, `Components`, `Blocks`, `Charts`, `Themes`) compiled natively and to `wasm32-unknown-unknown` for GitHub Pages (`landing/`). |
| `crates/eayui-showcase` | Native desktop component kitchen-sink binary (`cargo run -p eayui-showcase`). |

---

## 3. Frame Pipeline Diagram

```text
+-------------------------------------------------------------------+
|                   OS / BROWSER EVENT LOOP (winit)                 |
|  (Pointer Move/Click/Drag, Scroll, Keyboard, Focus, DPI Resize)   |
+---------------------------------+---------------------------------+
                                  | Dispatches ActionId / Drag / Key
                                  v
+-------------------------------------------------------------------+
|                     1. APPLICATION STATE (MVU)                    |
|              Pure Rust State Mutation (Zero Interior Mut)         |
+---------------------------------+---------------------------------+
                                  | Triggers View Rebuild
                                  v
+-------------------------------------------------------------------+
|                  2. DECLARATIVE ARENA BUILDER                     |
|   eayui-components -> UiArena (Flat Vec<UiNode>, Spring/Scroll)   |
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
|               4. WGSL SDF & GLYPH PIPELINE (wgpu)                 |
|   Interleaved Scissor-Batched SDF Shapes (Modes 0..4) & Glyphs    |
+-------------------------------------------------------------------+
```

---

## 4. Key Runtime Subsystems

- **Typography & Shaping Cache (`TextEngine`):** Bundles Inter (4 weights) and JetBrains Mono via `cosmic-text`, caching shaped text layouts across frames and packing rasterized alpha masks into a dynamic R8 GPU texture atlas (`GlyphAtlas`).
- **Motion & Scroll Physics:** Frame-`dt` spring animations (`animate_spring`), smooth damped scroll containers keyed by `ScrollId`, and hierarchical GPU `opacity` / `translate` inheritance (`Animate`, `AnimateGroup`) that request continuous frames only while active—returning to 0% idle CPU when settled.
- **Z-Layered Overlay Compositing:** `FrameDrawList` partitions rects and glyphs by z-layer and flushes `DrawCmd::Rects` followed by `DrawCmd::Glyphs` per layer, guaranteeing that modals, popovers, drawers, and tooltips always occlude underlying text and controls cleanly.
- **Quality & CI Guardrails:** Enforced via `.github/workflows/ci.yml` (`cargo fmt --check`, strict `cargo clippy --all-targets --all-features --locked -- -D warnings`, workspace unit & doc tests, `RUSTDOCFLAGS="-D warnings" cargo doc`, and `wasm32-unknown-unknown` target verification) plus a Rust file-length guardrail keeping modules focused and maintainable.
