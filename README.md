# `eayui`

**Pure Rust Custom GPU UI Engine, Design System, and 49-Component Library (Full shadcn/ui Parity) for the EAY Ecosystem.**

Built from scratch on top of `winit`, `wgpu`, `taffy`, `cosmic-text`, and `bytemuck`—zero webviews, zero HTML/CSS, 120 FPS instanced SDF rendering with soft drop-shadows, real-time spring/damping animations, 4 bundled **Inter** weights + **JetBrains Mono**, and WCAG AA monochrome design tokens across native desktop and WebAssembly.

## Workspace Architecture
- **`crates/eayui-core`**: Instanced `wgpu` SDF rounded-rect, hairline-border & soft drop-shadow pipeline, flat `UiArena`, `taffy` Flexbox layout solver (`align_items`, `justify_content`, `max_w`, `w_full`), smooth damped scroll & hover/spring animations, `cosmic-text` glyph atlas (`Inter` 400/500/600/700 + `JetBrains Mono`), and role-based `EayTheme` tokens.
- **`crates/eayui-components`**: **49 themed Builder API components** (+ geometric GPU `Icon`) covering full shadcn/ui parity:
  - **Form & Date (15)**: `Button`, `Checkbox`, `RadioGroup`, `Select`, `Slider`, `Stepper`, `Switch`, `TextInput`, `TextArea`, `Label`, `FormField`, `InputOtp`, `Combobox`, `Calendar`, `DatePicker`
  - **Navigation & Layout (12)**: `Accordion`, `AspectRatio`, `Breadcrumb`, `Collapsible`, `Menubar`, `NavigationMenu`, `Pagination`, `Resizable`, `ScrollArea`, `Separator`, `Sidebar`, `Tabs`
  - **Overlays & Feedback (11)**: `AlertBanner`, `AlertDialog`, `CommandPalette`, `ContextMenu`, `DropdownMenu`, `HoverCard`, `Modal`, `Popover`, `SplitDrawer`, `Toast`, `Tooltip`
  - **Data, Visuals & High-Throughput (11)**: `Avatar`, `Badge`, `Card`, `Carousel`, `Chart` (`Bar`, `Line`, `Sparkline`), `DataTable`, `ProgressBar`, `Skeleton` (live shimmer), `StatTile`, `TreemapCanvas`, `VirtualList` (1M+ rows)
- **`crates/eayui-docs`**: Interactive `v3.shadcn.com`-inspired documentation portal (`Home`, `Docs`, `Components`, `Blocks`, `Charts`, `Themes`) compiled natively for desktop and to `wasm32-unknown-unknown` for `landing/`.
- **`crates/eayui-showcase`**: Native Rust desktop Component Kitchen Sink (`cargo run -p eayui-showcase`).
- **`landing/`**: WebAssembly host auto-deployed via `.github/workflows/pages.yml`.

## Documentation
- [Architecture Blueprint](docs/ARCHITECTURE.md)
- [Design System & Tokens](docs/DESIGN_SYSTEM.md)
- [Component Catalog](docs/COMPONENTS.md)
- [GPU Shader & Rendering Pipeline](docs/GPU_PIPELINE.md)
- [Product Roadmap](docs/ROADMAP.md)

## Quick Start
```bash
# Run all workspace tests & strict clippy
cargo test --workspace --locked
cargo clippy --all-targets --all-features --locked -- -D warnings

# Run the interactive Pure Rust GPU documentation portal (desktop)
cargo run -p eayui-docs

# Build & serve the WebAssembly documentation portal locally
./scripts/build-wasm.sh
python3 -m http.server -d landing 4173
```
