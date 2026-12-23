# `eayui` — EAY Design System & Tokens

`eayui` ships an **industrial monochrome** default (`EayTheme::dark()` and `EayTheme::light()`) with a single semantic **`accent`** role. Apps re-theme through base-colour and named presets, `EayTheme::to_builder()`, live interpolation (`EayTheme::lerp`), or a TOML file (`feature = "theme-file"`).

An `EayTheme` carries seven token groups: `colors`, `space`, `radius`, `type_scale`, `shadow`, `motion`, and `font`.

---

## 1. Color Roles (`theme.colors`)

Values below are the defaults in `crates/eayui-core/src/theme.rs`.

| Token | Dark | Light | Role |
| :--- | :--- | :--- | :--- |
| `canvas` | `#09090B` | `#FAFAFA` | Lowest application background |
| `surface` | `#111114` | `#F4F4F5` | Cards, panels, and grouped regions |
| `elevated` | `#18181B` | `#FFFFFF` | Raised controls, inputs, floating overlays |
| `hover` | `#222226` | `#E4E4E7` | Interactive hover surface fill |
| `border` | `#27272A` | `#D4D4D8` | 1px hairline dividers and card borders |
| `border_strong` | `#3F3F46` | `#A1A1AA` | Emphasized outlines and active separators |
| `focus_ring` | `#A1A1AA` | `#52525B` | 2px keyboard focus ring |
| `text` | `#FAFAFA` | `#09090B` | Primary headings and active labels |
| `text_secondary` | `#B4B4BD` | `#3F3F46` | Descriptions, metadata, secondary copy |
| `text_muted` | `#8E8E98` | `#52525B` | Placeholders, timestamps, subtle hints |
| `accent` | `#FAFAFA` | `#181818` | Primary CTAs, active indicators, focal highlights |
| `accent_hover` | `#E4E4E7` | `#272727` | Hovered accent fill |
| `accent_subtle` | `accent` at 12% | `accent` at 8% | Tinted accent wash for badges and banners |
| `on_accent` | `#09090B` | `#FAFAFA` | Foreground over `accent` (contrast-guarded) |
| `success` | `#10B981` | `#047857` | Safe operations, confirmations |
| `warning` | `#F59E0B` | `#B45309` | Caution-level actions |
| `danger` | `#EF4444` | `#DC2626` | Destructive actions and errors |
| `info` | `#3B82F6` | `#2563EB` | Informational badges, toasts, dialogs |
| `chart` | `[Rgba; 5]` | `[Rgba; 5]` | Default series colours for every chart |

Token names that do not exist and are commonly guessed: `surface_elevated` (use `elevated`), `muted_foreground` (use `text_muted`), `border_hover` (use `border_strong`).

---

## 2. Scales

- **`theme.space` (4px grid):** `xs` 4, `sm` 8, `md` 12, `lg` 16, `xl` 24, `xxl` 32. `Density::{Compact, Default, Comfortable}` scales every step (`.with_density(..)`).
- **`theme.radius`:** `sm` 4, `md` 8, `lg` 12, `full` 9999. `RadiusScale::from_base(px)` derives the set from one value.
- **`theme.type_scale`:** `caption` 11, `small` 12, `body` 13, `label` 15, `heading` 18, `title` 22.
- **`theme.shadow`:** `sm`, `md`, `lg` as `BoxShadow`, with separate dark and light sets. Use `div().box_shadow(theme.shadow.md)` instead of hardcoding shadows.
- **`theme.motion`:** `fast_ms` 150, `normal_ms` 300, `slow_ms` 450, `easing` `EaseOut`. `Animate`, `AnimateGroup`, and `AnimatedSwitcher` default to `normal_ms`.
- **`theme.font`:** `ui_family` `Sans` (Inter), `line_height` 1.35, `heading_weight` `SemiBold`.
- **Bundled typography:** Inter (400, 500, 600, 700) for UI text, JetBrains Mono for code and tabular readouts, and Noto Sans Arabic as the RTL fallback. Custom and system fonts are not yet loadable; see item F4 in [`FOUNDATION_PLAN.md`](FOUNDATION_PLAN.md).

---

## 3. Shared Component Conventions

- **Sizes & States:** Interactive controls standardize on `ControlSize` (`Sm`, `Md`, `Lg`), `ControlState` (`hovered`, `pressed`, `focused`, `disabled`), and semantic `BadgeTone` (`Neutral`, `Accent`, `Success`, `Warning`, `Danger`, `Info`). `Toast` and `SonnerItem` take `ToastTone` instead.
- **Style Override Pattern:** Themed components accept a `*Style` struct (all `Option<T>` fields) resolved through a pure `resolve_*_style(&theme, ...)` helper, keeping visual defaults deterministic and unit-testable.
- **Universal Decoration:** Any node accepts a `BoxDecoration` through `.decoration(..)`, `.decorate(arena, deco)` (`DecorateNode` on `NodeId`), or `DecoratedBox::new(child, deco)`. See [`skills/eayui/references/box-decoration.md`](../skills/eayui/references/box-decoration.md).
- **RTL & Directionality:** Key layout, form, overlay, and visualization components (`Button`, `ButtonGroup`, `Card`, `Avatar`, `Calendar`, `DataTable`, `Tooltip`, `Carousel`, `Chart`, `ModalDialog`) expose explicit `Ltr` / `Rtl` direction controls.
- **Responsive:** Branch on `arena.is_compact()` / `arena.breakpoint()` or `Responsive::new(..).md(..).get(arena)` rather than comparing viewport widths by hand. See [`skills/eayui/references/responsive.md`](../skills/eayui/references/responsive.md).
- **Reduced Motion:** Ambient effects and entrance animations honour `arena.reduced_motion`. It follows the system setting on every platform. Loading indicators and text carets keep moving.
- **Reduced Transparency:** Frosted (`backdrop_blur`) and `LiquidGlass` surfaces become opaque fills under `arena.reduced_transparency`.
- **Chart Palettes:** Charts read `theme.colors.chart` by default. `chart_light_palette`, `chart_dark_palette`, and `chart_blue_palette` remain available for explicit overrides through `ChartConfig`.
- **Theme Tokens First:** No `Rgba::hex` / `rgba8` in component production code; `cargo xtask lint-tokens` enforces it.

---

## 4. Custom Themes

```rust
use eayui_core::{ColorRole, EayTheme};

let brand = EayTheme::dark()
    .to_builder()
    .accent_hex("#3E63DD")
    .color_hex(ColorRole::FocusRing, "#3E63DD")
    .build()?;
```

- **Base-colour presets:** `EayTheme::from_base_color(BaseColor, ThemeMode)`.
- **Named recipes:** `EayTheme::named(NamedTheme::{Ocean, Forest, Sunset, Grape, Rose, Graphite}, mode)` sets base, accent, radius, and chart palette together.
- **Builder:** `.accent_hex(..)`, `.color_hex(role, ..)`, `.radius(..)`, `.chart_palette([..])`, `.motion(..)`, `.font(..)`, `.shadow(..)`, `.density(..)`.
- **Smooth transitions:** the runner cross-fades between themes using `EayTheme::lerp`; `EayApp::theme_transition_secs` sets the duration (default `0.26`).
- **System theme:** implement `EayApp::on_system_theme(&mut self, dark: bool)` to follow the OS or browser colour scheme.
- **TOML themes (`feature = "theme-file"`):** `EayTheme::from_toml_str(toml_str)` with sections `[colors]`, `[space]`, `[radius]`, `[type_scale]`, `[shadow]`, `[motion]`, `[font]`. See [examples/monochrome-slate.toml](../examples/monochrome-slate.toml).
