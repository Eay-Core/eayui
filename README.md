<p align="center"><img src="https://raw.githubusercontent.com/Eay-Core/eayui/main/assets/brand/eayui-256.png" width="128" height="128" alt="eayui logo"></p>

# `eayui`

[![CI](https://github.com/Eay-Core/eayui/actions/workflows/ci.yml/badge.svg)](https://github.com/Eay-Core/eayui/actions/workflows/ci.yml)
[![Deploy Docs](https://github.com/Eay-Core/eayui/actions/workflows/pages.yml/badge.svg)](https://eay-core.github.io/eayui/)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust 2024](https://img.shields.io/badge/rust-edition%202024-orange.svg)](Cargo.toml)

**Pure Rust GPU UI framework and design system for native desktop and WebAssembly: a custom `wgpu` engine, <!-- gen:components -->188<!-- /gen:components --> documented components, <!-- gen:icons -->1,064<!-- /gen:icons --> icons, and a declarative `ui!` macro.**

Live Interactive WASM Demo: **[eay-core.github.io/eayui](https://eay-core.github.io/eayui/)**

Built on `winit`, `wgpu`, `taffy`, `cosmic-text`, and `bytemuck` with zero webviews and zero HTML/CSS rendering: every pixel is drawn on the GPU. Instanced six-mode WGSL SDF rendering, spring and tween motion, universal `BoxDecoration` styling, RTL support, bundled **Geist** (400/500/600/700) + **JetBrains Mono**, and contrast-guarded design tokens across native desktop (Metal/Vulkan/DX12) and WebAssembly (WebGPU + WebGL2 fallback).

```toml
[dependencies]
eayui = "<!-- gen:version_pin -->0.30<!-- /gen:version_pin -->"
```

```rust
use eayui::prelude::*;
```

> **Status:** `v<!-- gen:version -->0.30.0<!-- /gen:version -->`, pre-1.0. The renderer, layout, component catalog, IME input, async tasks, multiple windows, custom fonts, and the accessibility tree are in place. iOS and Android run in the simulator and emulator but are new and not tested on a device yet, and screen readers still need a manual test pass; see the [Roadmap](docs/ROADMAP.md) before building a production app.

---

## Highlights

- **Zero-Webview GPU Engine (`eayui-core`):** Flat `Vec<UiNode>` arena (`UiArena`), `taffy` Flexbox solver, z-ordered scissor-batched draw passes (`FrameDrawList`), a **six-mode WGSL SDF shader** (full `BoxDecoration` box, arc, line, gradient area, triangle, rounded stroke), plus image, backdrop-blur, and liquid-glass pipelines.
- **Declarative `ui!` Macro (`eayui-macros`):** Flutter-style compile-time DSL (`Column`, `Row`, `Container`, named props, `if` / `for` / `match` / `let`) that desugars to the Builder API with no runtime cost.
- **<!-- gen:components -->188<!-- /gen:components --> Documented Components + <!-- gen:icons -->1,064<!-- /gen:icons --> Icons (`eayui-components`, `eayui-icons`):** Builder API with `*Style` overrides, `ControlSize` / `ControlState`, and explicit `Ltr` / `Rtl` direction across form controls, overlays, navigation, tables, charts, media preview, spatial tools, and AI chat.
- **Universal Styling:** `BoxDecoration` (multi-stop gradients, layered and inset shadows, per-corner radii, dashed borders, outline rings, images, backdrop blur, liquid glass, transforms) on any node through `.decoration(..)`, `.decorate(arena, deco)`, or `DecoratedBox`.
- **Motion & High-Throughput Primitives:** Springs, tweens, `Animate` / `AnimateGroup`, `Presence`, FLIP layout animation, damped scrolling, and `VirtualList` (1,000,000+ rows in constant arena nodes).
- **Theming:** `EayTheme` tokens for colour, spacing, radius, type, shadow, motion, and font; base-colour and named presets, density scaling, live cross-fade, and TOML theme files.

---

## Workspace Architecture

- **`crates/eayui`**: Umbrella crate re-exporting everything through `eayui::prelude::*` (features `components`, `macros`, `theme-file`).
- **`crates/eayui-core`**: Engine — `UiArena`, `taffy` layout, `TextEngine` shaping cache, motion and scroll physics, focus management, `BoxDecoration`, `EayTheme`, the native + WASM runner, and five WGSL shaders.
- **`crates/eayui-macros`**: The `ui!` procedural macro.
- **`crates/eayui-icons`**: <!-- gen:icons -->1,064<!-- /gen:icons --> rounded-line GPU SDF icons across <!-- gen:icon_categories -->47<!-- /gen:icon_categories --> categories.
- **`crates/eayui-components`**: <!-- gen:components -->188<!-- /gen:components --> documented components in seven categories (full list in [docs/COMPONENTS.md](docs/COMPONENTS.md)):
  - **Form Controls (48):** `Button`, `TextInput`, `Select`, `Combobox`, `DatePicker`, `Slider`, `ColorPicker`, `PasswordInput`, `RichTextEditor`, …
  - **Layout & Views (21):** `AppShell`, `DockPanel`, `LayoutGrid`, `Resizable`, `VirtualList`, `ListView`, `MasonryGrid`, …
  - **Navigation (20):** `Navbar`, `Sidebar`, `Tabs`, `NavigationMenu`, `TreeView`, `Breadcrumb`, `Pagination`, …
  - **Overlays & Feedback (21):** `Modal`, `Drawer`, `Sheet`, `Popover`, `Tooltip`, `Toast`, `CommandPalette`, …
  - **Data & Display (45):** `DataTable`, `Chart`, `Card`, `CodeBlock`, `Typeset`, `KanbanBoard`, `FlowEditor`, `ChatMessage`, …
  - **Effects & Motion (19):** `GlassPanel`, `GlowCard`, `BorderBeam`, `AnimatedIcon`, `BentoGrid`, …
  - **Tactile (10):** `HardwareKnob`, `HardwareFader`, `Keycap`, `VuMeter`, `VinylRecord`, `CassetteTape`, `BankCard`, `DeviceMockup`, …
- **`crates/eayui-docs`**: Interactive documentation portal (`Home`, `Docs`, `Components`, `Blocks`, `Charts`, `Icons`, `Typeset`, `Motion`, `Themes`, `AI`, `Skills`, `Changelog`, `Benchmarks`) compiled natively and to `wasm32-unknown-unknown` for GitHub Pages (`landing/`).
- **`crates/eayui-showcase`**: Native desktop component kitchen-sink (`cargo run -p eayui-showcase`).
- **`examples/`**: Six runnable apps — `minimal` (canonical starter), `counter`, `styling`, `dashboard`, `financial-dashboard`, `chat`. See [examples/README.md](examples/README.md).
- **`landing/`**: WebAssembly host deployed to GitHub Pages by `.github/workflows/pages.yml`.

---

## Documentation

- [Architecture Blueprint](docs/ARCHITECTURE.md)
- [Design System & Tokens](docs/DESIGN_SYSTEM.md)
- [Component Catalog (<!-- gen:components -->188<!-- /gen:components --> Components)](docs/COMPONENTS.md)
- [GPU Shader & Rendering Pipeline](docs/GPU_PIPELINE.md)
- [`ui!` Macro DSL](docs/MACRO_DSL_PLAN.md)
- [Product Roadmap](docs/ROADMAP.md) and [Foundation Plan](docs/FOUNDATION_PLAN.md)
- [Running on iOS](docs/IOS.md) and [on Android](docs/ANDROID.md)
- [Hot reload study](docs/HOT_RELOAD.md)
- [Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md) · [AI Agent Skill](skills/eayui/SKILL.md)

---

## Quick Start

```bash
# New app
cargo install cargo-eayui
cargo eayui new my-app
cd my-app
cargo run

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
cargo xtask check          # fmt + clippy + tests + 600 LOC + token lint
cargo xtask check --full   # also rustdoc + wasm32 (CI parity)
cargo xtask wasm-size      # minimal web example stays under its 10 MB .wasm limit
node scripts/a11y-web-test.mjs   # its screen-reader tree in headless Chrome (after wasm-size)
```

### Smaller Web Builds

The web build embeds its fonts. On desktop, text the bundled fonts lack (Chinese, Japanese, Korean, emoji) uses the installed fonts through the `system-fonts` feature, which is on by default and has no effect on the web: register a font there. Colour emoji (about 11 MB, web only) and Arabic (about 0.5 MB) are feature flags on `eayui` and `eayui-core`, and both are on by default. For the smallest build, turn them off and add back the ones your app needs:

```toml
eayui = { version = "0.22", default-features = false, features = ["components", "macros", "system-fonts"] }
# eayui = { ..., features = ["components", "macros", "system-fonts", "arabic-font"] }
```

`examples/minimal` opts out, and its release `.wasm` is about 10 MB (about 2.5 MB gzip) against 20 MB with the defaults.

An app that shows emoji can still leave the font out of the download and load it after the first frame. Host the file next to your `.wasm` and start the download in `on_start`; emoji appear when it arrives:

```rust
fn on_start(&mut self, handle: AppHandle) {
    #[cfg(target_arch = "wasm32")]
    handle.load_font_from_url("Noto Color Emoji", "NotoColorEmoji.ttf");
}
```

`AppHandle::load_font(family, bytes)` does the same with bytes you already have, on every target. The emoji font is `crates/eayui-emoji-font/src/NotoColorEmoji.ttf`.

### Developer Tools

Turn on the `devtools` feature while developing, and leave it out of release builds:

```toml
eayui = { version = "0.22", features = ["devtools"] }
```

Press `F12` or `Cmd/Ctrl+Shift+I` in the running app, on desktop or web. A badge shows the frame rate, where the frame time goes, and how much was drawn.

- **Pick** highlights the widget under the pointer: margin (yellow), padding (green), content (blue), with its name, source line and size. Click to keep it highlighted; `Esc` clears it. A dashed frame shows what clips a partly hidden widget.
- **Outlines** draws a frame around every node.
- **Tree** opens a panel with every node and the properties of the selected one. Picking a widget selects it there, and pointing at a row highlights it in the app. Search by name, file, text or node number. Drag the panel's left edge to resize it.
- **Events** lists the last actions with their time, message and widget: clicks, drags and focus changes. It marks an action that no handler took, so you can see why a button does nothing.
- **Window** moves the tree and properties to a window of their own, so they do not cover a small app. Desktop only. Close that window, or click **Window** again to dock the panel.

Widgets built with `ui!` are named automatically. To try it: `cargo run -p eayui-showcase --features devtools`. In builder code, use `div().debug_label("Sidebar")`. To read the data yourself, use `arena.inspect_snapshot()`.

### Continuing Where the User Left Off

Give the state a name, and the app finds itself as it was at the next start:

```rust
fn state_id(&self) -> Option<&str> { Some("com.acme.notes") }
fn save_state(&self) -> Option<String> { Some(self.page.clone()) }
fn restore_state(&mut self, state: &str) { self.page = state.into(); }
```

The main window comes back with its size and position. Typed text, toggles, pane sizes and scroll offsets come back in the scopes that ask for it:

```rust
arena.scope("new message", |arena| {
    arena.keep_state();
    // Build the form.
});
```

It is saved when the app ends or goes to the background, so a crash loses what came since. Password fields are never saved, and a broken file never stops the app from starting.

### Keeping State While You Edit

The same two methods also carry your state through restarts during development, without a name:

```rust
fn save_state(&self) -> Option<String> { Some(self.count.to_string()) }
fn restore_state(&mut self, state: &str) { self.count = state.parse().unwrap_or(self.count); }
```

- **In this repository:** `cargo xtask dev eayui-counter` runs the app, rebuilds when a file changes, and restarts it with its state once the build succeeds.
- **In your own project:** build with the `dev-state` feature and set `EAYUI_STATE_FILE` to a file path. Any tool that rebuilds and restarts will do, for example `cargo watch -x "run --features eayui/dev-state"`.
- **On the web:** with `dev-state`, reloading the page keeps the state for that tab.

Only what `save_state` returns is kept this way. Leave the feature out of release builds.

### Testing an App

Drive any `EayApp` in plain `cargo test` (no window or GPU needed) with `eayui_core::TestHarness`:

```rust
use eayui_core::{AccessRole, TestHarness};

let mut h = TestHarness::new(MyApp::default());
assert!(h.click("Save"));
h.type_text("hello");
h.advance(0.5);
assert!(h.find_by_role_and_label(AccessRole::Status, "Saved").is_some());
```

An app that keeps the `AppHandle` from `on_start` gets one from the harness, with a clipboard in memory:

```rust
let handle = h.handle();
h.app_mut().on_start(handle);
h.set_clipboard(Some(ClipboardContent { data: ClipboardData::Text("hi".into()), secret: false }));
```

`h.advance(60.0)` also delivers the messages of `AppHandle::dispatch_after` and `dispatch_every`, without waiting a minute. Work started with `AppHandle::run` or `run_async` is done by `h.deliver_messages()`, so a test can look at the loading state first. Messages of `UiArena::on_appear` and `on_disappear` arrive with the frame, except those of the first one: they wait for `h.deliver_messages()`, so that `on_start` can come before.

`TestHarness` runs real Flexbox layout, hit-testing, press/release matching, touch gestures, keyboard shortcuts, multi-window dirty tracking (`open_window` / `window_dirty`), closing (`request_close` / `exited`), other window events (`change_window`), going to the background (`set_phase`), and the next start (`saved_state` / `restored`).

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
