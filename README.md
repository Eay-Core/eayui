# `eayui`

**Pure Rust Custom GPU UI Engine, Design System, and Component Library for the EAY Ecosystem.**

Built from scratch on top of `winit`, `wgpu`, `taffy`, and `bytemuck`—zero webviews, zero third-party widget frameworks, 100% customizable monochrome + electric cyan design tokens powering **`eay-sweep`**, **`eay-workspace`**, and future EAY desktop apps.

## Workspace Architecture
- **`crates/eayui-core`**: Real `wgpu` SDF rounded-rect & hairline-border instanced GPU pipeline, flat `UiArena`, `taffy` Flexbox solver, hover/focus/click hit-testing, and `EayTheme` tokens.
- **`crates/eayui-components`**: Complete component library (`Button`, `Badge`, `Card`, `StatTile`, `ProgressBar`, `TextInput`, `Switch`, `Tabs`, `AlertBanner`, `SplitDrawer`, `CommandPalette`).
- **`crates/eayui-showcase`**: Native Rust desktop Component Kitchen Sink (`cargo run -p eayui-showcase`).
- **`landing/`**: Interactive web showcase & documentation portal (`landing/index.html`).
- **`assets/logos/`**: Official EAY hexagonal neural-routing SVG brand assets.

## Documentation
- [Architecture Blueprint](docs/ARCHITECTURE.md)
- [Design System & Tokens](docs/DESIGN_SYSTEM.md)
- [Component Catalog](docs/COMPONENTS.md)
- [GPU Shader & Rendering Pipeline](docs/GPU_PIPELINE.md)
- [Product Roadmap](docs/ROADMAP.md)

## Quick Start
```bash
# Verify compilation across the entire workspace
cargo check --workspace

# Run the native GPU-rendered Rust Component Showcase
cargo run -p eayui-showcase
```
