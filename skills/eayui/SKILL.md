---
name: eayui
description: >
  Build native desktop and WebAssembly GPU-accelerated UIs in pure Rust with the eayui
  framework (`eayui-core`, `eayui-components`, `eayui-macros`). Use whenever creating,
  styling, or modifying eayui apps, writing declarative `ui!(arena, theme => ...)` trees
  or Builder API widgets, applying CSS/Flutter-grade `BoxDecoration` (gradients, layered
  or inset shadows, per-corner radii, dashed/dotted borders, backdrop blur, background
  images, transforms), theming with `EayTheme`, or contributing to the eayui workspace.
---

# eayui — Pure Rust GPU UI Framework Skill

`eayui` is an immediate-mode, GPU-instanced Rust UI framework powered by `wgpu`, `taffy`
Flexbox, `cosmic-text`, and custom WGSL SDF shaders. It compiles identically to native
desktop (Metal / Vulkan / DX12) and WebAssembly (`wasm32-unknown-unknown` with WebGPU /
WebGL2 fallback) with **zero HTML, zero CSS, and zero WebView**.

## Reference Map (Load Only What You Need)

- **Declarative `ui!` macro & layout rules** → read `references/ui-macro.md`
- **`BoxDecoration`, gradients, shadows, glass blur, `DecorateNode`, `DecoratedBox`** → read `references/box-decoration.md`
- **All 106 components & 13 blocks directory** → read `references/components.md`
- **Motion: easing, tweens, springs, `Presence`, `AnimatedSwitcher`, `AnimateLoop`** → read `references/motion.md`
- **Workspace architecture, WGSL shader rules & CI guardrails** → read `references/contributing.md`

---

## Core Mental Model

1. **Immediate-mode per-frame tree (`UiArena`):** Every frame, `EayApp::view(&self, arena, theme) -> NodeId` allocates nodes into a flat `UiArena` and returns the root `NodeId`.
2. **Action-ID event dispatch (`ActionId = u64`):** Interactive nodes attach `.on_click(ACT_ID)` or `.on_drag(ACT_ID)` and mutate app state inside `EayApp::on_action(&mut self, action_id)`.
3. **Token-driven styling (`EayTheme`):** Never hardcode raw greys/spacing when a theme token exists (`theme.colors.*`, `theme.space.*`, `theme.radius.*`, `theme.type_scale.*`).
4. **Two ergonomic authoring styles (interchangeable):**
   - **`ui!` macro (preferred for layouts & screens):** Flutter/SwiftUI-style declarative tree (`use eayui_components::ui;`).
   - **Builder API:** Plain Rust method chaining (`Button::new("Save").variant(...).build(arena, theme)`).

---

## Minimal Complete App (`ui!` Macro)

```rust
use eayui_components::{
    Badge, BadgeTone, BoxDecoration, BoxShadow, Button, ButtonVariant, Card, ControlSize,
    Gradient, ui,
};
use eayui_core::{ActionId, EayApp, EayTheme, NodeId, Rgba, UiArena, run_app};

const ACT_INCREMENT: ActionId = 1;
const ACT_TOGGLE_THEME: ActionId = 2;

struct CounterApp {
    count: i32,
    dark: bool,
    theme: EayTheme,
}

impl EayApp for CounterApp {
    fn title(&self) -> &str { "eayui Counter" }
    fn theme(&self) -> &EayTheme { &self.theme }

    fn on_action(&mut self, action_id: ActionId) {
        match action_id {
            ACT_INCREMENT => self.count += 1,
            ACT_TOGGLE_THEME => {
                self.dark = !self.dark;
                self.theme = if self.dark { EayTheme::dark() } else { EayTheme::light() };
            }
            _ => {}
        }
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        ui!(arena, theme =>
            Column(
                w_full,
                h_full,
                items_center,
                justify_center,
                p: 24.0,
                bg: c.canvas,
                children: [
                    Card(
                        "GPU Counter",
                        subtitle: "120 FPS pure Rust SDF rendering",
                        action: Badge(format!("Count: {}", self.count), tone: BadgeTone::Accent),
                        width: 360.0,
                        children: [
                            Row(
                                gap: 8.0,
                                items_center,
                                children: [
                                    Button(
                                        "Increment",
                                        variant: ButtonVariant::Primary,
                                        decoration: BoxDecoration::new()
                                            .gradient(Gradient::linear(
                                                125.0,
                                                Rgba::rgba8(14, 165, 233, 255),
                                                Rgba::rgba8(99, 102, 241, 255),
                                            ))
                                            .shadow(BoxShadow::new(0.0, 8.0, 20.0, -4.0, Rgba::rgba8(99, 102, 241, 110))),
                                        on_click: ACT_INCREMENT,
                                    ),
                                    Button(
                                        if self.dark { "Light" } else { "Dark" },
                                        variant: ButtonVariant::Outline,
                                        size: ControlSize::Md,
                                        on_click: ACT_TOGGLE_THEME,
                                    ),
                                ],
                            ),
                        ],
                    ),
                ],
            )
        )
    }
}

fn main() -> eayui_core::Result<()> {
    run_app(CounterApp { count: 0, dark: true, theme: EayTheme::dark() })
}
```

---

## Essential Color & Theme Tokens (`EayTheme`)

Use the exact field names on `theme.colors` (`ColorTokens`):
- Surfaces: `canvas`, `surface`, `elevated`, `hover` (note: **there is no `surface_elevated`** — always use `c.elevated`)
- Borders: `border`, `border_strong`, `focus_ring`
- Typography: `text`, `text_secondary`, `text_muted`
- Brand & Semantics: `accent`, `accent_subtle`, `on_accent`, `success`, `warning`, `danger`
- Scales: `theme.space.{xs, sm, md, lg, xl}`, `theme.radius.{sm, md, lg, full}`, `theme.type_scale.{caption, small, body, label, heading, title}`

Customize a theme via `EayTheme::dark().to_builder().accent_hex("#3B82F6").radius(RadiusScale::from_base(8.0)).build()?`.

---

## Decorating Any Widget (Universal Rules)

All 106+ widgets support `BoxDecoration` via three complementary patterns (see `references/box-decoration.md`):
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
6. **`view()` is the per-frame hot path:** it rebuilds the whole tree every frame, so keep it to reading state. Do file IO, `path.is_dir()`-style syscalls, hashing, and network in `on_action` or on a background thread, and let `view()` read a cheap snapshot (e.g. an `Arc` clone or atomics for progress). Lists longer than a screen use `VirtualList` (fixed row height) so only visible rows are built.
7. **Layout surprises** (full-width buttons, cards taller than their content, panes that never scroll): see the Flexbox cheatsheet in `references/ui-macro.md`.
8. **File length & docs:** When editing the `eayui` repo itself, every `.rs` file must be `<= 600` lines and every `pub` item in `eayui-core` / `eayui-components` must have `///` doc comments (`#![deny(missing_docs)]`).
