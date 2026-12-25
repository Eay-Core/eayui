---
name: eayui
description: >
  Build native desktop and WebAssembly GPU-accelerated UIs in pure Rust with the eayui
  framework (`eayui` umbrella crate, or `eayui-core`, `eayui-components`, `eayui-macros`). Use whenever creating,
  styling, or modifying eayui apps, writing declarative `ui!(arena, theme => ...)` trees
  or Builder API widgets, applying CSS/Flutter-grade `BoxDecoration` (gradients, layered
  or inset shadows, per-corner radii, dashed/dotted borders, backdrop blur, background
  images, transforms), theming with `EayTheme`, or contributing to the eayui workspace.
---

# eayui — Pure Rust GPU UI Framework Skill

`eayui` is an immediate-mode, GPU-instanced Rust UI framework powered by `wgpu`, `taffy`
Flexbox, `cosmic-text`, and custom WGSL SDF shaders. It compiles identically to native
desktop (Metal / Vulkan / DX12) and WebAssembly (`wasm32-unknown-unknown` with WebGPU /
WebGL2 fallback) with **zero HTML or CSS rendering and zero WebView**: every pixel is drawn on the GPU.

## Reference Map (Load Only What You Need)

- **Declarative `ui!` macro & layout rules** → read `references/ui-macro.md`
- **`BoxDecoration`, gradients, shadows, glass blur, `DecorateNode`, `DecoratedBox`** → read `references/box-decoration.md`
- **All <!-- gen:components -->184<!-- /gen:components --> documented components (incl. <!-- gen:icons -->1,064<!-- /gen:icons --> rounded-line GPU icons across <!-- gen:icon_categories -->47<!-- /gen:icon_categories --> categories, attachments, authoring inputs, media preview, spatial tools, code editor, AI, visual effects) & 20 blocks** → read `references/components.md`
- **Responsive layouts: `Breakpoint`, `Responsive<T>`, `is_compact`, `fit_width`, which components adapt on phones** → read `references/responsive.md`
- **Adding a component (required pattern)** → read `references/component-cookbook.md`
- **Motion: easing, tweens, springs, `Presence`, `AnimatedSwitcher`, `AnimateLoop`, FLIP, ambient effects** → read `references/motion.md`
- **Workspace architecture, WGSL shader rules & CI guardrails** → read `references/contributing.md`

## Dependency

Use the umbrella crate: `eayui = "<!-- gen:version_pin -->0.27<!-- /gen:version_pin -->"` (features `components` + `macros` default, optional `theme-file`), then `use eayui::prelude::*;` — it brings `EayApp`, `UiArena`, `EayTheme`, `BoxDecoration`, `div`, `ui!`, and every component. Individual crates (`eayui-core`, `eayui-components`) still work.

---

## Core Mental Model

1. **Immediate-mode per-frame tree (`UiArena`):** Every frame, `EayApp::view(&self, arena, theme) -> NodeId` allocates nodes into a flat `UiArena` and returns the root `NodeId`.
2. **Typed message dispatch:** Omit the action (or pass `AUTO_ACTION`) and text fields, toggles, steppers, pagers, sliders, menus and trees run uncontrolled with arena-owned state; pass a message when the app must own the value. Interactive nodes attach `.on_click(Msg::Save)` or `.on_drag(Msg::Card(id))` and mutate app state inside `EayApp::update(&mut self, msg: Msg)`. For drag and drop, mark areas with `.drop_target(Msg::Column(i))` and handle `EayApp::on_drop(&mut self, drop: DropEvent<Msg>)` (`drop.source`, `drop.target`, `drop.session`); views read the live drag from `arena.active_drag()` / `arena.dragging(action)`, and `.escape_clip()` lets drag feedback paint outside clipped parents. Give list items a stable `.layout_key(id)` to animate reorders/insertions automatically (FLIP); `.press_scale(0.97)` / `.hover_lift(3.0)` add micro-interactions; set `arena.reduced_motion` in `view` (defaults to `arena.prefers_reduced_motion`) to honour reduce-motion. To ask about unsaved changes, return `false` from `EayApp::on_close_requested(&mut self, window) -> bool` and close later with `AppHandle::close_window(window)`; `EayApp::on_exit` is the last call before the app ends. `EayApp::on_phase_changed(&mut self, phase: AppPhase)` tells when the app is `Active`, `Inactive` or in the `Background`: pause media and polling there, and save there on phones. `EayApp::on_window_change(&mut self, window, change: WindowChange)` tells about each window that it opened, could not open (`OpenFailed(why)`), got the focus, or was resized or moved; views read `arena.window_focused` and `arena.viewport_width`. For work that takes longer than a frame use `AppHandle::run(|_| work(), |result| Msg::Done(..))` or `run_async` (futures, also `fetch` on the web): the result and a panic arrive as a message, the returned `Task` cancels, and `handle.replace("search", task)` cancels the older one with that key. On the web `run` blocks the page. Work that belongs to a page or dialog starts and stops with it: inside `arena.scope(("user", id), |arena| ..)` call `arena.on_appear(Msg::Open(id))` and `arena.on_disappear(Msg::Leave(id))` in every frame, and answer `Leave` with `handle.cancel(("user", id))`. A part is there as long as `view` builds it, seen or not; `arena.forget_on_disappear()` also drops its scroll position and other state. To continue at the next start, return a name from `EayApp::state_id`, the open page from `save_state` (read it back in `restore_state`), and call `arena.keep_state()` inside the scopes whose typed text, toggles, pane sizes and scroll offsets should stay; the main window comes back where it was. Not around menus and dialogs. Hand-built widgets can keep their own state the same way: `arena.auto_int(key, init, min, max)` / `auto_bool` / `auto_f32` / `auto_ratio` read it, `auto_set_action(key, v)` / `auto_toggle_action(key)` / `auto_drag_action(key)` change it on click or drag, and `set_auto_int` / `set_auto_f32` / `set_auto_ratio` write it from render code. Hover-driven widgets use `.track_bounds(key)` + `arena.pointer_in(key)` / `arena.tracked_bounds(key)` (last frame's layout).
3. **Token-driven styling (`EayTheme`):** Never hardcode raw greys/spacing when a theme token exists (`theme.colors.*`, `theme.space.*`, `theme.radius.*`, `theme.type_scale.*`).
4. **Responsive by breakpoint:** branch on `arena.is_compact()` / `arena.breakpoint()` and `Responsive::new(..).md(..).get(arena)`; dialogs, sheets, `AppShell`, `DockPanel`, `LayoutGrid` and `BentoGrid` already adapt (see `references/responsive.md`).
5. **Two ergonomic authoring styles (interchangeable):**
   - **`ui!` macro (preferred for layouts & screens):** Flutter/SwiftUI-style declarative tree (`use eayui_components::ui;`).
   - **Builder API:** Plain Rust method chaining (`Button::new("Save").variant(...).build(arena, theme)`).

---

## Complete Starter App

Runnable AppShell demo (sidebar routes, account form, password input, select scroll, theme toggle):

```bash
cargo run -p eayui-minimal
```

Source: [`examples/minimal/`](../../examples/minimal/) (`main.rs` + `pages.rs`) — `ui!`-first (Builder only for option lists / data).
Copy that crate for new products — keep `EayApp` + typed `Msg` + `ui!` + theme-token seams.
Tab / Shift+Tab cycles clickables; Enter activates (see `examples/README.md`).

---

## Essential Color & Theme Tokens (`EayTheme`)

Use the exact field names on `theme.colors` (`ColorTokens`):
- Surfaces: `canvas`, `surface`, `elevated`, `hover` (note: **there is no `surface_elevated`** — always use `c.elevated`)
- Borders: `border`, `border_strong`, `focus_ring`
- Typography: `text`, `text_secondary`, `text_muted`
- Brand & Semantics: `accent`, `accent_subtle`, `on_accent`, `success`, `warning`, `danger`, `info` (`BadgeTone::Info`, toast/dialog Info)
- Charts: `theme.colors.chart: [Rgba; 5]` — default series/slice colours for every chart; never pick `chart_dark_palette()` by `is_dark()`
- Scales: `theme.space.{xs, sm, md, lg, xl}`, `theme.radius.{sm, md, lg, full}`, `theme.type_scale.{caption, small, body, label, heading, title}`
- Elevation: `theme.shadow.{sm, md, lg}` (`BoxShadow`) → `div().box_shadow(theme.shadow.md)` (don't hardcode shadows)
- Motion: `theme.motion.{fast_ms, normal_ms, slow_ms, easing}` — `Animate` / `AnimateGroup` / `AnimatedSwitcher` default to `normal_ms` automatically; `.motion(theme.motion)` also applies the theme easing
- Presets: `EayTheme::from_base_color(BaseColor, ThemeMode)`, curated `EayTheme::named(NamedTheme::{Ocean, Forest, Sunset, Grape, Rose, Graphite}, mode)` (base + accent + radius + chart palette), and `.with_density(Density::{Compact, Default, Comfortable})` / `EayThemeBuilder::density` to scale every `theme.space` step
- Font: `theme.font.{ui_family, line_height, heading_weight}` — runners apply family/line height to all text; titles use `text_weighted(.., theme.font.heading_weight)`

Customize a theme via `EayTheme::dark().to_builder().accent_hex("#3B82F6").radius(RadiusScale::from_base(8.0)).chart_palette([..]).motion(..).font(..).shadow(..).build()?`, or load a `theme.toml` (`feature = "theme-file"`, sections `[colors]` incl. `info`/`chart_1..5`, `[space]`, `[radius]`, `[type_scale]`, `[shadow]`, `[motion]`, `[font]`). Follow the OS dark/light setting with `EayApp::on_system_theme(&mut self, dark: bool)`.

---

## Decorating Any Widget (Universal Rules)

All widgets support `BoxDecoration` via three complementary patterns (see `references/box-decoration.md`):
1. **Direct `.decoration(BoxDecoration)`** on `div()`, `Button`, `Card`, `Badge`, `StatTile`, `AlertBanner`, `Toast`, `Modal`, and `TextInput`.
2. **`DecorateNode` trait on any `NodeId`**: chain `.decorate(arena, deco)`, `.with_gradient(...)`, `.with_shadow(...)`, `.with_ring(...)`, `.with_backdrop_blur(...)`, `.with_rotate(...)`, `.with_scale(...)` on **any** built component.
3. **`DecoratedBox::new(child, deco)`**: Flutter-style wrapper container with padding, margin, sizing, `ClipRRect`, and 2D transforms.

---

## Common Pitfalls to Avoid

1. **Wrong enum for Toast vs Badge/AlertBanner:** `Badge` and `AlertBanner` take `BadgeTone`; `Toast` and `SonnerItem` take `ToastTone`.
2. **Inventing non-existent color tokens:** Use `c.elevated` (not `c.surface_elevated`), `c.text_muted` (not `c.muted_foreground`), `c.border_strong` (not `c.border_hover`).
3. **Non-`::new` constructors inside `ui!`:** `ui!` expands `Widget(args...)` to `Widget::new(args...)`. For alternate constructors like `Separator::horizontal()`, `LayoutGrid::responsive(...)`, `ListView::separated(...)`, or `Chart::multi_series(...)`, write the full path expression directly inside `children: [...]` (they implement `UiMount`).
4. **Animated overlays:** `Modal::build_animated`, `Drawer::build_animated`, `SplitDrawer::build_animated` return `Option<NodeId>` and should be called via Builder API inside `if let Some(node) = ...`.
5. **Scroll containers need a unique `ScrollId`:** Always pass a stable non-zero `ScrollId` to `.scroll_y(id)` / `.scroll_x(id)` and give the scroll box a constrained height (e.g., `.h(...)` or `.grow(1.0).min_h(0.0)`).
6. **`view()` is the per-frame hot path:** it rebuilds the whole tree every frame, so keep it to reading state. Do file IO, `path.is_dir()`-style syscalls, hashing, and network in `update` or on a background thread, and let `view()` read a cheap snapshot (e.g. an `Arc` clone or atomics for progress). Lists longer than a screen use `VirtualList` (fixed row height) so only visible rows are built.
7. **Layout surprises** (full-width buttons, cards taller than their content, panes that never scroll): see the Flexbox cheatsheet in `references/ui-macro.md`.
8. **Builder-only widgets:** almost every component implements `UiMount` and can be used directly inside `ui!`; only `ImageLightbox` and `AvatarDetailPopup` are still Builder-only (`.build(arena, theme)`, then pass the `NodeId`). Indexed controls take a message constructor (`.on_pick(Msg::EmojiPick)`) that receives the item index, so no `ActionId` range is reserved by hand (see `references/components.md`).
9. **Struct literals:** build `DockPane`, `KanbanCard` and other descriptors with `::new(..)` plus setters; their public field sets grow between releases, so `Type { .. }` literals break.
10. **Hand-rolled width checks:** use `arena.is_compact()` / `Breakpoint` instead of `viewport_width >= 768.0` so every screen flips at the same widths.
11. **File length & docs:** When editing the `eayui` repo itself, every `.rs` file must be `<= 600` lines and every `pub` item in `eayui-core` / `eayui-components` must have `///` doc comments (`#![deny(missing_docs)]`).
