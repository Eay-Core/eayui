<p align="center"><img src="https://raw.githubusercontent.com/Eay-Core/eayui/main/assets/brand/eayui-256.png" width="128" height="128" alt="eayui logo"></p>

# `eayui`

[![CI](https://github.com/Eay-Core/eayui/actions/workflows/ci.yml/badge.svg)](https://github.com/Eay-Core/eayui/actions/workflows/ci.yml)
[![Deploy Docs](https://github.com/Eay-Core/eayui/actions/workflows/pages.yml/badge.svg)](https://eay-core.github.io/eayui/)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust 2024](https://img.shields.io/badge/rust-edition%202024-orange.svg)](Cargo.toml)

**Pure Rust Custom GPU UI Engine, Industrial Monochrome Design System, and 106-Component Library for Native Desktop & WebAssembly.**

Live Interactive WASM Demo: **[eay-core.github.io/eayui](https://eay-core.github.io/eayui/)**

Built from scratch on top of `winit`, `wgpu`, `taffy`, `cosmic-text`, and `bytemuck`—zero webviews, zero HTML/CSS, 120 FPS instanced 5-mode WGSL SDF rendering with soft drop-shadows, real-time spring/damping physics, hierarchical GPU opacity/translate animations, RTL support, bundled **Inter** (400/500/600/700) + **JetBrains Mono** with shaping cache, and WCAG AA monochrome design tokens across native desktop (Metal/Vulkan/DX12) and WebAssembly (WebGPU + WebGL2 fallback).

---

## Highlights

- **Zero-Webview GPU Engine (`eayui-core`):** Flat `Vec<UiNode>` arena (`UiArena`), `taffy` Flexbox solver, z-ordered scissor-batched draw passes (`FrameDrawList`), and a **5-mode WGSL SDF shader** (`RoundedBox`/shadow, `Pie/Donut/Radial Arc`, `Solid/Dashed Line`, `Vertical-Gradient Area`, `Filled Triangle`).
- **83 Themed Components + 28 GPU `Icon` Glyphs (`eayui-components`):** Pure Rust Builder API with deterministic `*Style` overrides, `ControlSize`/`ControlState`, and explicit `Ltr`/`Rtl` directionality across core controls, overlays, tables, charts, and calendars.
- **Motion & High-Throughput Primitives:** Frame-`dt` spring animations (`animate_spring`), smooth damped scrolling (`ScrollId`), `Animate` / `AnimateGroup` GPU transform inheritance, `VirtualList` (1,000,000+ rows in constant arena nodes), and `TreemapCanvas`.
- **Rich Data & Productivity Suites:** Drag-and-drop `DataTable` (sorting, pagination, sticky headers, column visibility), multi-mode GPU `Chart` (`Bar`, `Line`, `Area`, `Pie`, `Donut`, `Radar`, `Radial`, `Sparkline`), Gregorian & Persian `Calendar`/`DatePicker` with natural-language date parsing, `Typeset` Markdown prose, AI Chat Suite, and `AppShell`.

---

## Workspace Architecture

- **`crates/eayui-core`**: Instanced `wgpu` 5-mode SDF & glyph atlas pipelines, flat `UiArena`, `taffy` Flexbox layout solver, `TextEngine` shaping cache (`Inter` 400/500/600/700 + `JetBrains Mono`), spring/scroll physics, and WCAG-guarded `EayTheme` tokens (`builder`, `lerp`, optional TOML loader).
- **`crates/eayui-components`**: **83 themed Builder API components** + **28 geometric GPU `Icon` glyphs**:
  - **Primitives, Actions & Motion:** `Button`, `ButtonGroup`, `Badge`, `Icon`, `Label`, `Separator`, `Skeleton`, `Spinner`, `Kbd`, `Status`, `Chips`, `Toolbar`, `Empty`, `Avatar` (`AvatarGroup`, `AvatarDetailPopup`), `AspectRatio`, `Typeset`, `Animate`, `AnimateGroup`
  - **Forms & Inputs:** `TextInput`, `TextArea`, `InputGroup`, `InputOtp`, `Checkbox`, `RadioGroup`, `Switch`, `Toggle`, `ToggleGroup`, `Slider`, `Stepper`, `Select`, `MultiSelect`, `Combobox`, `Calendar`, `DatePicker`, `Dropzone`, `FormField`
  - **Feedback & Overlays:** `AlertBanner`, `Modal`, `ModalDialog`, `AlertDialog`, `Sheet`, `SplitDrawer`, `Drawer`, `Popover`, `HoverCard`, `Tooltip` (`TooltipProvider`), `Toast`, `Sonner`, `ProgressBar`
  - **Navigation, Menus & App Shell:** `AppShell`, `Navbar`, `Sidebar`, `UserTile`, `LayoutGrid`, `Tabs`, `InteractiveTabs`, `Breadcrumb`, `Pagination`, `DropdownMenu`, `ContextMenu`, `Menubar`, `NavigationMenu`, `CommandPalette`
  - **Layout & Disclosure:** `Card` (`CardHeader`/`CardContent`/`CardFooter`), `Accordion`, `Collapsible`, `Resizable`, `ScrollArea`, `Carousel`
  - **Data Display & Visualization:** `StatTile`, `Table`, `DataTable`, `VirtualList`, `Chart` (`ChartConfig`, `ChartTooltip`, `ChartLegend`), `TreemapCanvas`
  - **AI Chat Suite:** `ChatBubble`, `ChatMessage`, `ChatMarker`, `InputPrompt`, `Attachment`
  - **Workspace & Developer:** `CodeBlock`, `TreeView`, `Steps`, `Timeline`, `Rating`, `ColorPicker`, `Meter`
- **`crates/eayui-docs`**: Interactive documentation portal (`Home`, `Docs`, `Components`, `Blocks`, `Charts`, `Themes`) compiled natively for desktop and to `wasm32-unknown-unknown` for GitHub Pages (`landing/`).
- **`crates/eayui-showcase`**: Native Rust desktop component kitchen-sink (`cargo run -p eayui-showcase`).
- **`examples/minimal`**: Canonical starter app (`cargo run -p eayui-minimal`) — copy this crate for new products.
- **`landing/`**: WebAssembly host auto-deployed to GitHub Pages via `.github/workflows/pages.yml`.

---

## Documentation

- [Architecture Blueprint](docs/ARCHITECTURE.md)
- [Design System & Tokens](docs/DESIGN_SYSTEM.md)
- [Component Catalog (83 Components)](docs/COMPONENTS.md)
- [GPU Shader & Rendering Pipeline](docs/GPU_PIPELINE.md)
- [Product Roadmap](docs/ROADMAP.md)

---

## Quick Start

```bash
# Complete starter (AppShell + forms + theme) — copy examples/minimal
cargo run -p eayui-minimal

# Interactive Pure Rust GPU documentation portal (native desktop)
cargo run -p eayui-docs

# Native desktop component showcase
cargo run -p eayui-showcase

# Build & serve the WebAssembly documentation portal locally
./scripts/build-wasm.sh
npm run dev
```

### Verification & CI Checks

```bash
cargo xtask check          # fmt + clippy + tests + 600 LOC
cargo xtask check --full   # also rustdoc + wasm32 (CI parity)
```

---

## Customizing Themes

```rust
use eayui_core::{ColorRole, EayTheme};

let brand = EayTheme::dark()
    .to_builder()
    .accent_hex("#3E63DD")
    .color_hex(ColorRole::FocusRing, "#3E63DD")
    .build()?;
```

With `feature = "theme-file"`, themes can also be loaded directly from TOML via `EayTheme::from_toml_str` (see [examples/monochrome-slate.toml](examples/monochrome-slate.toml)).

---

## License

MIT © EAY Corp
