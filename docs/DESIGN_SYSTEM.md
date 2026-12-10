# `eayui` — EAY Design System & Tokens

`eayui` ships an **industrial monochrome** default (`EayTheme::dark()` and `EayTheme::light()`), with a single semantic **`accent`** role (`on_accent` auto-derived for WCAG AA contrast) so any app can re-theme via `EayTheme::builder()`, live theme interpolation (`EayTheme::lerp`), or a TOML file (`feature = "theme-file"`).

---

## 1. Color Roles (`theme.colors`)

| Token | Dark Hex | Light Hex | Role |
| :--- | :--- | :--- | :--- |
| `canvas` | `#09090B` | `#FAFAFA` | Lowest application background |
| `surface` | `#111114` | `#FFFFFF` | Cards, panels, and grouped regions |
| `elevated` | `#18181B` | `#F4F4F5` | Raised controls, inputs, floating overlays |
| `hover` | `#222226` | `#E4E4E7` | Interactive hover surface fill |
| `border` | `#27272A` | `#E4E4E7` | 1px hairline structural dividers and card borders |
| `border_strong` | `#3F3F46` | `#A1A1AA` | Emphasized outlines and active separators |
| `focus_ring` | `#FAFAFA` | `#18181B` | 2px keyboard focus ring (`FOCUS_RING_W`) |
| `text` | `#FAFAFA` | `#09090B` | Primary headings and active labels |
| `text_secondary` | `#A1A1AA` | `#52525B` | Descriptions, metadata, secondary copy |
| `text_muted` | `#71717A` | `#71717A` | Placeholders, timestamps, subtle hints |
| `accent` | `#F4F4F5` | `#18181B` | Primary CTAs, active indicators, focal highlights |
| `accent_hover` | Derived | Derived | Hovered accent fill |
| `accent_subtle` | Derived | Derived | Tinted accent wash for badges & banners |
| `on_accent` | `#09090B` | `#FAFAFA` | Foreground text/icons over `accent` (WCAG contrast-guarded) |
| `success` | `#10B981` | `#059669` | Safe operations, verified hashes |
| `warning` | `#F59E0B` | `#B45309` | Caution-level actions |
| `danger` | `#EF4444` | `#DC2626` | Protected paths and destructive actions |

---

## 2. Spacing, Radius, & Type Scales

- **`theme.space` (`4px` grid):** `xs` (`4.0`), `sm` (`8.0`), `md` (`12.0`), `lg` (`16.0`), `xl` (`24.0`), `xxl` (`32.0`).
- **`theme.radius`:** `sm` (`4.0`), `md` (`8.0`), `lg` (`12.0`), `full` (`9999.0`).
- **`theme.type_scale`:** `caption` (`11.0`), `small` (`12.0`), `body` (`13.0`), `label` (`14.0`), `heading` (`18.0`), `title` (`22.0`).
- **Bundled Typography:** Inter (`400`, `500`, `600`, `700`) for UI prose/headings and JetBrains Mono for `CodeBlock`, `Kbd`, and tabular/monospace readouts.

---

## 3. Shared Component Conventions

- **Sizes & States:** Interactive controls standardize on `ControlSize` (`Sm`, `Md`, `Lg`), `ControlState` (`hovered`, `pressed`, `focused`, `disabled`), and semantic `BadgeTone` (`Neutral`, `Accent`, `Success`, `Warning`, `Danger`).
- **Style Override Pattern:** Every themed component accepts a `*Style` struct (all `Option<T>` fields) resolved via a pure `resolve_*_style(&theme, ...)` helper, keeping visual defaults deterministic and unit-testable.
- **RTL & Directionality:** Key layout, form, overlay, and visualization components (`Button`, `ButtonGroup`, `Card`, `Avatar`, `Calendar`, `DataTable`, `Tooltip`, `Carousel`, `Chart`, `ModalDialog`) expose explicit `Ltr` / `Rtl` direction controls.
- **Chart Palettes:** `eayui-components` provides curated 5-stop token palettes (`chart_light_palette`, `chart_dark_palette`, `chart_blue_palette`) paired with `ChartConfig` for consistent multi-series legends and tooltips.

---

## 4. Custom Themes (Builder, Lerp & TOML)

```rust
use eayui_core::{ColorRole, EayTheme};

let brand = EayTheme::dark()
    .to_builder()
    .accent_hex("#3E63DD")
    .color_hex(ColorRole::FocusRing, "#3E63DD")
    .build()?;
```

- **Smooth Transitions:** Call `EayTheme::lerp(&from, &to, t)` to cross-fade every colour token across frames when toggling dark/light or brand presets.
- **TOML Themes (`feature = "theme-file"`):** Load external theme definitions via `EayTheme::from_toml_str(toml_str)` (see [examples/monochrome-slate.toml](../examples/monochrome-slate.toml)).
