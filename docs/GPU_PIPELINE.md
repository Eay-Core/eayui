# `eayui` — WGSL SDF GPU Rendering Pipeline

Instead of issuing thousands of separate draw calls per frame, `eayui-core` batches all UI geometry (panels, buttons, cards, shadows, arcs, chart lines, area gradients, and polygons) into a **single instanced WGSL SDF pipeline** interleaved with an instanced **R8 glyph atlas pipeline** across z-layers.

---

## 1. Per-Instance GPU Data (`RectInstance` & `GlobalsUniform`)

Each visible `UiNode` emits one 64-byte `#[repr(C)]` `RectInstance` uploaded to a dynamic `wgpu::Buffer`:

- `rect`: `[x, y, width, height]` in logical screen pixels (scaled by `globals.scale_factor` in the vertex shader).
- `fill_color`: `[r, g, b, a]` RGBA fill (or top gradient colour in Mode 3).
- `border_color`: `[r, g, b, a]` RGBA border colour (Mode 0) or packed shape coordinates/parameters (Modes 1–4).
- `params`: `[p0, p1, p2, mode]` where `params.w` selects the active SDF shader mode (`0.0`–`4.0`).

A shared 16-byte `GlobalsUniform` (`viewport_size: [f32; 2]`, `scale_factor: f32`) drives HiDPI pixel-accurate anti-aliasing across both the SDF and text pipelines. Surface dimensions are clamped against `device.limits().max_texture_dimension_2d` for WebGL2/browser safety, and `SurfaceError::Lost | Outdated` triggers automatic surface reconfiguration.

---

## 2. Five-Mode Signed Distance Field (SDF) Fragment Shader

Inside `crates/eayui-core/src/shader.wgsl`, `fs_main` dispatches on `in.params.w` (`mode`), producing crisp 1px resolution-independent anti-aliasing (`smoothstep(-0.75, 0.75, dist)`) for every primitive:

| Mode | Primitive | Parameters | Used By |
| :--- | :--- | :--- | :--- |
| **Mode 0** | Rounded Box, Hairline Border & Soft Drop Shadow | `params = [radius, border_w, shadow_blur, 0.0]` | Containers, `Button`, `Card`, `Modal`, `Popover`, `Badge`, `Skeleton`, `Icon` primitives. When `shadow_blur > 0.0`, evaluates an exponential falloff soft SDF shadow. |
| **Mode 1** | Pie / Donut / Radial Arc | `params = [inner_ratio, start_a, sweep, 1.0]`, `border_color.xy = [gap_px, rounded_caps]` | `Chart` (`Pie`, `Donut`, `Radial` gauge/stacked rings) with optional rounded end-caps and slice gap spacing. |
| **Mode 2** | Solid or Dashed Line Segment | `border_color = [x0, y0, x1, y1]` (normalized), `params = [thickness, dash, 0.0, 2.0]` | `Chart` (`Line`, `Sparkline`, `Radar` spokes/grid, dashed reference lines & crosshairs). |
| **Mode 3** | Vertical-Gradient Area Trapezoid | `params = [top_left_y, top_right_y, 0.0, 3.0]`, `fill_color` -> `border_color` | `Chart` (`Area`, stacked area, smooth wave fills) with linear vertical alpha/colour gradients. |
| **Mode 4** | Filled Triangle (`sd_triangle`) | `border_color = [p0.x, p0.y, p1.x, p1.y]`, `params.xy = [p2.x, p2.y]`, `params.w = 4.0` | `Chart` (`Radar` filled polygons) and custom geometric accents. |

---

## 3. Z-Ordered Scissor-Batched Command Replay (`FrameDrawList`)

During `collect_instances`, `UiArena` nodes are traversed in z-index order while propagating inherited `opacity`, `translate`, and `clip_rect` scissor bounds:

1. Contiguous instances sharing the same `clip_rect` are merged into a single `ScissorRange`.
2. At each z-layer boundary, `FrameDrawList::flush_layer` emits `DrawCmd::Rects(range)` followed by `DrawCmd::Glyphs(range)`.
3. The GPU pass replays `FrameDrawList::commands` in exact order, switching scissor rects only when `clip_rect` changes.

This guarantees that high-`z_index` overlays (`Modal`, `ModalDialog`, `Popover`, `Tooltip`, `CommandPalette`, `Drawer`, `Sheet`) cleanly occlude both background rectangles and background text without extra render targets.
