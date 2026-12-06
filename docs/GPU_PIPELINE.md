# `eayui` — WGSL SDF GPU Rendering Pipeline

Instead of issuing thousands of separate draw calls per frame, `eayui-core` batches all UI panels, buttons, cards, badges, and progress bars into a **single instanced GPU draw call**.

## 1. Per-Instance GPU Data (`RectInstance`)
Each visible `UiNode` with a background or border emits one 64-byte `#[repr(C)]` `RectInstance` struct uploaded to a dynamic `wgpu::Buffer`:
- `rect`: `[x, y, width, height]` in logical screen pixels
- `fill_color`: `[r, g, b, a]` linear RGBA fill
- `border_color`: `[r, g, b, a]` linear RGBA border
- `corner_radius`: `f32` SDF corner rounding radius
- `border_width`: `f32` crisp 1px hairline border thickness

## 2. Signed Distance Field (SDF) Fragment Shader
Inside `shader.wgsl`, the fragment shader evaluates an exact rounded-box Signed Distance Function (`sd_rounded_box`) per pixel:
- Smooth 1px anti-aliased outer edge via `smoothstep(-0.75, 0.75, dist)`.
- Crisp inner hairline border blending when `border_width > 0.0`.
- Alpha-blended compositing directly over `EayTheme::bg_canvas`.
