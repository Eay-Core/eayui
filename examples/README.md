# `eayui` Examples

Standalone, runnable pure-Rust GPU desktop apps demonstrating `eayui-core`, `eayui-components`, `ui!` macro DSL, `BoxDecoration`, theming, data visualization, and chat workflows.

**Convention:** page/shell trees use `ui!(arena, theme => ...)`. Keep the Builder API for chart/table option lists, attachment chips, and other non-widget data. Starters are `ui!`-first — copy [`minimal`](minimal/) for new apps.

**Keyboard focus:** Tab / Shift+Tab cycles clickable controls; Enter activates the focused node (focus ring from `theme.colors.focus_ring`). Try it in [`minimal`](minimal/src/pages.rs) on Account / Dashboard.

## Quick Run

| Example | Package | Run Command | What It Demonstrates |
| :--- | :--- | :--- | :--- |
| **[counter](counter/src/main.rs)** | `eayui-counter` | `cargo run -p eayui-counter` | Minimal single-file starter (~145 LOC): `ui!` macro, `ActionId` state updates, `BoxDecoration` gradient CTA + shadow, Dark/Light toggle. |
| **[minimal](minimal/src/main.rs)** | `eayui-minimal` | `cargo run -p eayui-minimal` | Canonical multi-page starter: `AppShell`, `Sidebar`, `Navbar`, `TextInput` (including password & read-only), scrollable `Select`, `Switch`, `ProgressBar` (determinate + indeterminate), Tab focus cycle. |
| **[styling](styling/src/main.rs)** | `eayui-styling` | `cargo run -p eayui-styling` | `BoxDecoration` & Theming Studio: 3-stop linear & radial `Gradient`, `BoxShadow`, `BorderSides::dashed`, per-corner `BorderRadius`, `Outline` rings, `DecoratedBox`, `DecorateNode` (`with_backdrop_blur`, `with_transform`), `EayTheme::to_builder()`, and TOML loading via [`monochrome-slate.toml`](monochrome-slate.toml). Layout chrome is `ui!`; decoration demos stay Builder. |
| **[dashboard](dashboard/src/main.rs)** | `eayui-dashboard` | `cargo run -p eayui-dashboard` | Analytics & telemetry app: `AppShell`, `StatTile` KPIs, interactive GPU `Chart` (`Bar`, `Line`, `Donut` switcher), searchable/sortable/paginated `DataTable`, and 26-week `CalendarHeatmap`. |
| **[financial-dashboard](financial-dashboard/src/main.rs)** | `eayui-financial-dashboard` | `cargo run -p eayui-financial-dashboard` | Full treasury & finance app: gradient balance hero, period switcher (`7D`/`30D`/`90D`/`YTD`), multi-series Revenue vs. Expenses `Chart` (`Bar`/`Area`), asset allocation `Donut`, budget `ProgressBar`s, currency-sorted ledger `DataTable`, and interactive Quick Transfer `Modal`. |
| **[chat](chat/src/main.rs)** | `eayui-chat` | `cargo run -p eayui-chat` | AI chat workspace: `Sidebar` thread switcher, scrollable message viewport (`scroll_y` + `grow: 1.0, min_h: 0.0, clip`), `ChatMessage`, `ChatMarker`, `Attachment` chips, `Typeset` Markdown rendering, and live `InputPrompt` composer. |
| **[glass-window](glass-window/src/main.rs)** | `eayui-glass-window` | `cargo run -p eayui-glass-window -- acrylic` | A transparent window that shows the desktop, clear or through `SystemGlass` (`acrylic`, `mica`). |

## Theme Files

- **[`monochrome-slate.toml`](monochrome-slate.toml)** — Example external TOML theme file loaded with `eayui-core`'s `theme-file` feature (`EayTheme::from_toml_str`). See [`styling`](styling/src/main.rs) for a live demo.
