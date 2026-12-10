# `eayui` — Product Roadmap

## Phase 1: Core Engine & WGSL SDF Pipeline (Completed — `v0.1.0`)
- Cargo workspace (`eayui-core`, `eayui-components`, `eayui-docs`, `eayui-showcase`).
- Flat `UiArena` + declarative `div()` / `text()` builders + `taffy` Flexbox layout solver (`items_center`, `justify_between`, `max_w`, `w_full`).
- Single-draw-call WGSL instanced SDF rounded-rect & hairline-border GPU pipeline.
- Interactive hover/focus/press/click hit-testing & keyboard shortcuts (`Cmd+K`, `Esc`, text input).

## Phase 2: Typography, shadcn/ui Parity & Motion Engine (Completed — `v0.2.0` – `v0.4.0`)
- Bundled **Inter** (400/500/600/700) + **JetBrains Mono** via `cosmic-text` shelf-packed R8 glyph atlas.
- Soft SDF drop-shadows, real frame-`dt` spring physics, smooth damped scrolling, live `Skeleton` shimmer, and `EayTheme::lerp`.
- Interactive `eayui-docs` portal (`Home`, `Docs`, `Components`, `Blocks`, `Charts`, `Themes`) with GitHub Pages WASM deployment.

## Phase 3: High-Throughput Visuals, App Shell & 5-Mode SDF Charts (Completed — `v0.5.0` – `v0.7.0`)
- `VirtualList` (1,000,000+ rows in constant arena nodes) and `TreemapCanvas`.
- `TextEngine` shaping cache and 5-mode WGSL SDF shader (`RoundedBox`, `Pie/Donut/Radial Arc`, `Line/Dashed`, `Gradient Area Trapezoid`, `Filled Triangle`) powering full `Chart` suite + `ChartConfig`, `ChartTooltip`, and `ChartLegend`.
- `AppShell`, `Navbar`, collapsible nested `Sidebar`, `UserTile`, `LayoutGrid`, and live Theme Customizer.
- `Spinner`, `Empty`, `ToggleGroup`, `InputGroup`, `Kbd`, and expanded `Button` variants/icons/loading.

## Phase 4: AI Chat, Motion Inheritance, RTL & Modularization (Completed — `v0.8.0` – `v0.9.0+`)
- Reached **83 Pure Rust GPU components** + **28 GPU `Icon` glyphs**:
  - AI Chat Suite (`ChatBubble`, `ChatMessage`, `ChatMarker`, `InputPrompt`, `Attachment`).
  - Action & Workspace primitives (`Chips`, `Dropzone`, `MultiSelect`, `Status`, `Toolbar`, `CodeBlock`, `TreeView`, `Steps`, `Timeline`, `Rating`, `ColorPicker`, `Meter`).
  - `Typeset` Markdown prose engine, `ButtonGroup`, and GPU opacity/translate inheritance (`Animate`, `AnimateGroup`).
- Deep upgrades to `DataTable` (drag-and-drop row/column reordering, sticky headers, column visibility), `Calendar` & `DatePicker` (Gregorian/Persian, natural-language date parsing, presets, time picker), `Card`, `Avatar`, `Tooltip`, `Carousel`, `Drawer`, `ModalDialog`, and `Resizable` with RTL support.
- Z-ordered interleaved rect/glyph draw passes, modularized crate layout, Rust file-length guardrail, and strict CI (`fmt`, `clippy -D warnings`, workspace tests, `rustdoc -D warnings`, `wasm32-unknown-unknown`).

## Phase 5: Ecosystem Integration (Next)
- Integrate `eayui-core` & `eayui-components` into **`eay-sweep`**, **`eay-workspace`**, and future native EAY desktop applications.
- Expand accessibility semantics (screen-reader tree / keyboard roving focus) and automated visual regression snapshots.
