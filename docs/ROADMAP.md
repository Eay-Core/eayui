# `eayui` — Product Roadmap

## Phase 1: Core Engine, WGSL SDF Pipeline & Component Library (Completed — `v0.1.0`)
- Cargo Workspace (`eayui-core`, `eayui-components`, `eayui-docs`, `eayui-showcase`).
- Flat `UiArena` + declarative `div()` / `text()` builders + `taffy` Flexbox layout solver (`items_center`, `justify_between`, `max_w`, `w_full`).
- Single-draw-call WGSL instanced SDF rounded-rect & hairline-border GPU pipeline.
- Interactive hover/focus/press/click hit-testing & keyboard shortcuts (`Cmd+K`, `Esc`, text input).

## Phase 2: Typography, Full shadcn/ui Parity & Motion Engine (Completed — `v0.2.0` / `v0.3.0`)
- Bundled **Inter** (400/500/600/700) + **JetBrains Mono** via `cosmic-text` shelf-packed R8 glyph atlas.
- **49 Builder API components** + geometric GPU `Icon` achieving full `v3.shadcn.com` parity.
- Soft SDF drop-shadows (`shadow_md`, `shadow_lg`), real frame-`dt` spring physics, smooth damped scrolling, live `Skeleton` shimmer, and `EayTheme::lerp`.
- Interactive `eayui-docs` portal (`Home`, `Docs`, `Components`, `Blocks`, `Charts`, `Themes`) with GitHub Pages WASM deployment.

## Phase 3: Virtualized Lists & Custom Data Visualizations (Completed)
- `VirtualList` scrolling 1,000,000+ rows at 120 FPS with O(viewport) arena nodes.
- `TreemapCanvas` & `Chart` (`Bar`, `Line`, `Sparkline`) GPU instanced visualizers.

## Phase 4: Ecosystem Integration (Next)
- Integrate `eayui-core` & `eayui-components` into **`eay-sweep`** and future native EAY desktop applications.
