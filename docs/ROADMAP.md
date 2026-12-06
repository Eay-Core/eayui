# `eayui` — Product Roadmap

## Phase 1: Core Engine, WGSL SDF Pipeline & Component Library (Completed in Starter)
- Cargo Workspace (`eayui-core`, `eayui-components`, `eayui-showcase`).
- Flat `UiArena` + declarative `div()` / `text()` builders + `taffy` Flexbox layout solver.
- Single-draw-call WGSL instanced SDF rounded-rect & hairline-border GPU pipeline.
- Interactive hover/focus/click hit-testing & keyboard shortcut handling (`Cmd+K`, `Esc`, text input).
- 11 reusable components in `eayui-components` + native desktop showcase + web landing page.

## Phase 2: Subpixel GPU Text Rasterization (`cosmic-text`)
- Integrate `cosmic-text` + `glyphon` / custom R8 texture atlas for crisp subpixel font shaping, ligatures, and monospace code blocks.
- Multi-line text wrapping inside Flexbox containers.

## Phase 3: Virtualized Lists & Custom Data Visualizations
- `VirtualList` component capable of scrolling 1,000,000+ file rows at 120 FPS (for `eay-sweep` & `eay-workspace`).
- `TreemapCanvas` GPU instanced visualizer for interactive disk space maps.

## Phase 4: Ecosystem Integration
- Publish `eayui` as a versioned workspace dependency for **`eay-sweep`** and **`eay-workspace`**.
