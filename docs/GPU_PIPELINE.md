# `eayui` — WGSL SDF GPU Rendering Pipeline

Instead of issuing thousands of separate draw calls per frame, `eayui-core` batches UI geometry (panels, buttons, cards, shadows, gradients, arcs, chart lines, and polygons) into an **instanced WGSL SDF pipeline**, interleaved across z-layers with an instanced **`R8` glyph atlas pipeline**, a **textured image pipeline**, and **backdrop blur / liquid glass** passes.

---

## 1. Shaders

All shaders live in `crates/eayui-core/src/`:

| File | Pipeline |
| :--- | :--- |
| `shader.wgsl` | Instanced SDF rects: full `BoxDecoration` plus five vector shape modes |
| `text_shader.wgsl` | Instanced glyph quads sampled from the `R8` atlas |
| `image_shader.wgsl` | Textured quads for `DecorationImage` / `Image` with rounded clipping |
| `blur_shader.wgsl` | Backdrop blur: halving downscale, two-pass Gaussian at the reduced size, and the masked draw-back of a frosted surface |
| `glass_shader.wgsl` | `LiquidGlass` refraction over the backdrop snapshot, with fused shapes and its own shadow |

**Uniform control flow rule:** never call `textureSample`, `dpdx`, `dpdy`, or `fwidth` inside a per-instance branch (`if (in.mode == ...)`). Sample unconditionally before branching, or use `textureSampleLevel(..., 0.0)`, so WebGPU validation (Naga/Tint) accepts the pipeline.

---

## 2. Per-Instance GPU Data (`RectInstance` & `GlobalsUniform`)

Each visible box or shape emits one 224-byte `#[repr(C)]` `RectInstance` (fourteen `[f32; 4]` fields) uploaded to a dynamic `wgpu::Buffer`:

| Field | Meaning |
| :--- | :--- |
| `rect` | Logical `[x, y, width, height]` (scaled by `globals.scale_factor` in the vertex shader) |
| `fill_color` | Solid fill RGBA, or gradient stop 0 |
| `border_color` | Border RGBA in mode 0; packed shape parameters in modes 1–4 |
| `params` | Mode 0: `[shadow_blur (+drop / −inset), dash_len (+dash / −dot), dash_gap, mode]`; `params.w` always selects the SDF mode |
| `radii` | Per-corner radii `[tl, tr, br, bl]` |
| `border_widths` | Per-side widths `[top, right, bottom, left]` |
| `transform` | `[pivot_x, pivot_y, scale, rotate_rad]` |
| `clip_rect`, `clip_radii` | Rounded clip bounds and radii (`w <= 0` disables) |
| `grad_color1` … `grad_color4` | Gradient stops 1–4 (up to five stops with `fill_color`) |
| `grad_params` | Gradient config `[kind, p1, p2, p3]`, or inset shadow `[ox, oy, spread, 0]` |

A shared 16-byte `GlobalsUniform` (`viewport_size: [f32; 2]`, `scale_factor: f32`, padding) drives HiDPI anti-aliasing across the rect, image, blur, and glyph shaders. On WebGL2 the device uses `Limits::downlevel_webgl2_defaults()` at the adapter's resolution, and `SurfaceError::Lost | Outdated` triggers surface reconfiguration.

Images use a separate `ImageInstance` (`rect`, `uv_rect`, `radii`, `tint`, `transform`, `clip_rect`, `clip_radii`).

---

## 3. Six-Mode Signed Distance Field Fragment Shader

Inside `shader.wgsl`, `fs_main` dispatches on `in.params.w`:

| Mode | Primitive | Used By |
| :--- | :--- | :--- |
| **0** | Full `BoxDecoration`: per-corner rounded box, solid or multi-stop linear/radial gradient fill, per-side solid/dashed/dotted border, drop and inset shadows | Every container and themed surface (`Button`, `Card`, `Modal`, `Badge`, …) |
| **1** | Pie, donut, or radial arc with optional rounded caps and slice gap | `Chart` (`Pie`, `Donut`, `Radial`), `CircularProgress`, `RotaryKnob`, icons |
| **2** | Line segment: solid, dashed, or gradient | `Chart` lines, `Sparkline`, radar grids, icons |
| **3** | Vertical-gradient area trapezoid | `Chart` area and stacked-area fills |
| **4** | Filled triangle, solid or gradient | Radar polygons, icon and chart accents |
| **5** | Hollow rounded-box stroke, solid or gradient (`params.x` = stroke width) | Icon outlines, rings |

Modes 1–5 are exposed to Rust as `GpuShape` variants on a node. There is no general path or polygon primitive; see item S4 in [`FOUNDATION_PLAN.md`](FOUNDATION_PLAN.md).

---

## 4. Z-Ordered Scissor-Batched Command Replay (`FrameDrawList`)

During `collect_instances`, arena nodes are traversed in z-index order while propagating inherited `opacity`, `translate`, and `clip_rect` scissor bounds:

1. Contiguous instances sharing the same `clip_rect` are merged into a single `ScissorRange`.
2. At each z-layer boundary, `FrameDrawList::flush_layer` emits the layer's `DrawCmd::Rects` batches followed by its `DrawCmd::Glyphs` batches.
3. The GPU pass replays `FrameDrawList::commands` in order, switching scissor rects only when `clip_rect` changes.

`DrawCmd` has four variants:

| Command | Effect |
| :--- | :--- |
| `Rects(ScissorRange)` | Draw a contiguous range of SDF rect instances |
| `Image(u32)` | Draw one textured image from `FrameDrawList::images` |
| `BackdropBlur(BackdropBlurCmd)` | Draw a frosted or `LiquidGlass` surface from a snapshot of the scene rendered so far |
| `Glyphs(ScissorRange)` | Draw a contiguous range of glyph quads |

Rects are flushed before glyphs within a layer, so high-`z_index` overlays (`Modal`, `Popover`, `Tooltip`, `CommandPalette`, `Drawer`, `Sheet`) occlude both background rectangles and background text. Offscreen targets are allocated only on frames that have a visible backdrop surface.

### Backdrop surfaces

`renderer_backdrop.rs::plan_backdrops` groups the frame's `BackdropBlur` commands. A surface joins the previous group when it asks for the same blur radius, nothing painted since that group's snapshot lies under it, and the group's box stays compact; otherwise it starts a new group. Surfaces outside the viewport or their clip are dropped.

`app/gpu_backdrop.rs` then takes one snapshot per group, between two slices of the main pass:

| Blur (sigma in physical px) | Snapshot |
| :--- | :--- |
| below `0.25` (clear glass) | Copy of the scene box into the scratch target |
| up to `4` | Two Gaussian passes at full size |
| larger | Halving downscales to `1 / 2^n` (n up to 5), then two Gaussian passes at that size |

The downscale level keeps sigma between 2 and 4 texels, which the 13-fetch kernel in `fs_gauss` covers to 2.5 sigma, so taps are always one texel apart. Downscaled targets are aligned to the screen grid, not to the surface, so a moving surface does not shimmer. A blur radius is `0.63` sigma per logical pixel, the softness of the kernel this replaced.

The surfaces themselves are ordinary draws inside the main pass (`fs_frost` or `fs_glass`) that read the group's snapshot, so a group costs one interruption of the main pass however many members it has. Uniform buffers and bind groups come from a pool that is reused across frames.

With `UiArena::reduced_transparency` no `BackdropBlur` command is emitted; the surface is an opaque rect, flushed like a backdrop so it still covers text painted before it.

---

## 5. Regression Coverage

`crates/eayui-core/src/snapshot.rs` provides `draw_list_fingerprint`, a stable hash of draw-list geometry compared against golden values in unit tests. It catches layout and paint-order regressions without a GPU. It does not cover shader output, blending, blur, or glass; GPU pixel tests are planned as item Q2 in [`FOUNDATION_PLAN.md`](FOUNDATION_PLAN.md).
