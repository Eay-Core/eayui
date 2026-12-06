# `eayui` — Custom UI Engine Architecture

`eayui` is a pure-Rust, GPU-accelerated UI engine and design system engineered to power native desktop applications across the EAY ecosystem (`eay-sweep`, `eay-workspace`, and future EAY tools).

---

## 1. Core Architectural Pillars

1. **Zero Widget Framework Lock-in:** `eayui` owns the entire frame lifecycle directly above OS/GPU hardware abstractions (`winit` + `wgpu` + `taffy`), eliminating webview memory overhead and third-party widget constraints.
2. **Data-Oriented Flat Arena Tree:** Every frame allocates lightweight `UiNode` structs inside a contiguous `Vec<UiNode>` (`UiArena`), referencing children by integer `NodeId(usize)` with zero `Rc<RefCell<T>>` pointer chasing.
3. **4-Phase Frame Pipeline (120 FPS & 0% Idle CPU):**
   - **Update:** Deterministic Elm/MVU state mutation triggered by `ActionId`, hover state changes, or keyboard input.
   - **Build:** Declarative Rust builders (`div()`, `text()`, `button()`) populate `UiArena`.
   - **Layout:** `taffy` computes Flexbox bounding boxes `(x, y, width, height)`.
   - **Paint & Hit-Test:** Emits batched `RectInstance` GPU buffers (rendered via custom WGSL SDF shaders) and resolves spatial hover/click hit-testing.
4. **Strict Engine vs. Design System Separation:** `eayui-core` provides geometry, layout, input focus, and GPU rendering; `eayui-components` implements the opinionated EAY visual language.

---

## 2. Frame Pipeline Diagram

```text
+-------------------------------------------------------------------+
|                        OS EVENT LOOP (winit)                      |
|      (Pointer Move/Click, Keyboard Input, Focus, DPI Resize)      |
+---------------------------------+---------------------------------+
                                  | Dispatches UiEvent / HitTest
                                  v
+-------------------------------------------------------------------+
|                     1. APPLICATION STATE (MVU)                    |
|              Pure Rust State Mutation (Zero Interior Mut)         |
+---------------------------------+---------------------------------+
                                  | Triggers View Rebuild
                                  v
+-------------------------------------------------------------------+
|                  2. DECLARATIVE ARENA BUILDER                     |
|     eayui-components -> UiArena (Flat Vec<UiNode>, NodeId idx)    |
+---------------------------------+---------------------------------+
                                  | Feeds Style Tree
                                  v
+-------------------------------------------------------------------+
|                    3. FLEXBOX SOLVER (taffy)                      |
|          Computes Absolute Rect { x, y, width, height }           |
+---------------------------------+---------------------------------+
                                  | Emits RectInstance[] & HitBoxes
                                  v
+-------------------------------------------------------------------+
|                  4. WGSL SDF GPU PIPELINE (wgpu)                  |
|      Single-Draw-Call Instanced Rounded Rects & Crisp Borders     |
+-------------------------------------------------------------------+
```
