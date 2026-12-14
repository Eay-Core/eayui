# Changelog

All notable changes to `eayui` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.15.0] - 2026-12-14

### Added
- Theme tokens: `colors.info`, `colors.chart` (5-stop palette used by every chart by default), `shadow.{sm,md,lg}`, `motion.{fast_ms,normal_ms,slow_ms,easing}`, and `font.{ui_family,line_height,heading_weight}`; builder setters, `theme.toml` sections, and `ColorRole::{Info, Chart1..Chart5}`. Component overlays now draw `theme.shadow.*`, titles use `font.heading_weight`, and `BadgeTone::Info` / Info toasts and dialogs use `colors.info`.
- `ColorField` HSV colour picker with `Panel`, `Compact`, `Sliders` and `Popover` variants (SV area, hue/alpha/RGB tracks, HEX/RGB/HSL readout, preset swatches), plus `HsvColor`, `ColorFormat` and the `ColorFieldState` helper.
- `EayApp::on_system_theme(dark)` — fired on window open and on OS/browser colour-scheme change.
- `Animate` / `AnimateGroup` / `AnimatedSwitcher::motion(theme.motion)`.
- Docs Theme Studio: System appearance, custom accent hex, `theme.toml` import, and chips for spacing, type, status colours, shadows, motion, font and chart palette (persisted).

### Changed
- **Breaking:** `ColorTokens` and `EayTheme` gained fields, so code that builds them as struct literals must add them (or start from a preset / the builder). Default pie and donut slices use `theme.colors.chart` instead of the blue palette. `Animate` / `AnimateGroup` / `AnimatedSwitcher` default to the theme's `motion.normal_ms` (300 ms; previously 320 / 280 ms). Slider thumbs use `theme.shadow.sm`; `Terminal` tone colours derive from the theme's status colours (lightened for its dark surface).
- Keyboard a11y: Tab/Shift+Tab focus cycle, Enter/Space activate (Space skipped while text capture), focus ring; `Modal` traps Tab and Esc dismisses.
- `decode_rgba8` + `AvatarImage::from_encoded` / `.texture(ImageId)` for real PNG/JPEG GPU avatars.
- `RangeSlider` dual-thumb min/max control (`on_change_low` / `on_change_high`).
- `draw_list_fingerprint` CPU visual-regression helper for `FrameDrawList`.
- Productivity pack (118 widgets): `RangeSlider`, `NumberInput`/`currency`, `TimePicker`, `Image`, `CircularProgress`, `StatusBar`, `LogViewer`, `DiffViewer`, `SplitButton`, `PropertyInspector`, `CopyButton`, `NotificationCenter`, plus `StatTile::sparkline`.
- Developer contract: pinned `rustfmt.toml` / `clippy.toml`, tighter workspace Clippy lints, and `cargo xtask check` (`--full` adds rustdoc + wasm32).
- Component cookbook (`skills/eayui/references/component-cookbook.md`) and `cargo xtask lint-tokens` for theme-token-first core UI.
- Git hooks: `cargo xtask install-hooks` → `.githooks/pre-commit` runs `cargo xtask pre-commit` (fmt + 600 LOC + tokens).
- Canonical starter: `examples/minimal` (`cargo run -p eayui-minimal`) — AppShell, multi-page form demo, theme toggle.
- Examples suite (`counter`, `styling`, `dashboard`, `financial-dashboard`, `chat`) — `ui!`-first.

## [0.14.0] - 2026-12-13

### Added
- `TextInput`: `.password(bool)` masks glyphs; `.read_only(bool)` shows value without focus/click.
- `BadgeVariant::{Solid, Soft, Outline}` on `Badge` (tone still picks the color role).
- `ProgressBar::indeterminate` slides a short fill segment with `arena.loop_phase`.
- `Select::invalid` (danger border); open menus cap at 240px and scroll.
- Motion system. `eayui-core` adds a `motion` module with `Easing` (7 named curves + CSS `CubicBezier`, `Easing::STANDARD`), `Spring` presets (`DEFAULT`, `GENTLE`, `SNAPPY`, `BOUNCY`, `WOBBLY`), and `Tween`. New `UiArena` methods: `animate_tween` / `animate_tween_from` (CSS-style transitions that retarget from the current value), `animate_spring_with`, `loop_phase`, `stagger_progress`, and `has_active_tweens`. Running tweens redraw at full refresh rate.
- `eayui-components`: `Presence` (spring enter **and** exit, unmounts when hidden), `AnimatedSwitcher` (re-animates when its content key changes), and `AnimateLoop` with `LoopPreset::{Pulse, Spin, Float, Wiggle, Breathe}`. `Animate` and `AnimateGroup` gain `.easing(...)`, plus a new `AnimatePreset::Scale` and `AnimatePreset::ALL`.
- `eayui-docs`: new `/motion` page (navbar + sidebar) with live demos for easing curves, tweens, springs, entrance presets, presence, switcher, and loops.
- Home bento gains a fourth row: Motion Lab, Notifications (animated dismiss + restore), and Pricing (tweened price, `Presence` badge). Existing cards now animate: Controls tabs swap panels and the stiffness slider drives a live spring, surface presets cross-fade, the audio disc spins with an equalizer, orders expand, chat lines slide in, and the chart header, task progress, and proof-bar numbers tween.
- `eayui-components::viz`: 30 new chart builders, all with `.size(w, h)`, `.colors(..)`, `.show_labels(..)` and `ui!` mounting. Cartesian: `ScatterChart`, `ComposedChart`, `HistogramChart`, `EcdfChart`, `WaterfallChart`. Comparison: `LollipopChart`, `DumbbellChart`, `SlopeChart`, `BumpChart`, `DivergingBarChart`, `ErrorBarChart`. Distribution: `BoxPlot`, `ViolinPlot`, `RidgelinePlot`, `BeeswarmChart`. Density: `HeatmapChart`, `HexbinChart`, `DensityChart`, `VectorFieldChart`. Business: `CandlestickChart`, `GanttChart`, `GaugeChart`, `FunnelChart`. Hierarchy: `SunburstChart`, `MarimekkoChart`, `WaffleChart`. Flow: `SankeyChart`, `StreamChart`, `TreeChart`, `NetworkChart`.
- Every `viz` chart now has an entrance animation (wipe, rise, or chart-specific: gauge sweep, sunburst unfold, waffle fill, funnel grow, heatmap fade) and a hover tooltip with a highlight band/ring, via `.id(u64)`, `.animate(bool)`, and `.show_tooltip(bool)` (defaults to `arena.chart_tooltips_enabled`).
- `/charts` opens on a new **Gallery** tab: 43 chart types as preview cards with a category filter, pagination, and a detail view (large chart + builder code).
- Gallery detail pages for Line, Area, Bar, Pie, Ring, Radar, Live line, Gauge, Heatmap, Funnel, Candlestick, and Sankey read as an article: prev/next chart, an on-this-page list that scrolls to each example, a live playground (prop toggles, Replay, legend, click-select), then one section per example with its chart and the matching code, and an API reference table.
- `CalendarHeatmap`: one cell per day, one column per week. The Heatmap article uses it for seven layouts (year, hatched levels, Monday with faded weekends, quarter gaps, linked legend, fixed cell size that pans, loading skeleton). Sideways scroll is a pan because the engine has no horizontal scroll.
- Bar gallery article: Rtl and Sparkline replace the striped/gradient fill examples, so every section is a different layout.
- Line and Area gallery articles drop near-duplicate curve/fill examples; Line adds Wave and Rtl, Area adds overlapping Multiple and Wave.
- Pie, Ring, and Radar gallery articles cull label/marker duplicates; Pie adds a three-slice layout, Ring keeps nested/KPI/interactive, Radar keeps circle/lines/multi.
- Gauge, Funnel, Sankey, and Live line gallery articles drop colour-only examples; Gauge uses empty/full needles, Funnel adds seven stages, Sankey adds a mesh topology, Live adds Wave.

### Fixed
- Pie/Donut `Chart` clicks with `on_select_base` now pick the slice under the pointer by angle; previously the overlapping slice boxes made the last slice win.
- `Separator::horizontal()` no longer grows vertically and turns into a thick block when its column is stretched taller than its content.

### Changed
- `AnimatePreset::Pop` now scales up with `EaseOutBack` overshoot, as its docs always described.
- `UiArena` animation methods moved to `element/arena_motion.rs`; the public API is unchanged.

## [0.13.1] - 2026-12-12

### Added
- `IconKind::Trash` and `IconKind::HardDrive` glyphs.

### Changed
- First crates.io release of `eayui-core`, `eayui-macros` and `eayui-components`: intra-workspace dependencies carry versions, `eayui-docs` and `eayui-showcase` are marked `publish = false`, and each crate ships the workspace README.
- CI fixes (rustfmt, clippy, 600-line guardrail).

## [0.13.0] - 2026-12-12

### Added
- Pro widgets in `eayui-components`, with expanded component docs, examples and previews.

### Changed
- Form fields and tabs components split into modules.
- Faster WASM loading, better error handling and a faster local dev server.
- Native runner caps redraws requested only by `wants_continuous_frame` (spinners, skeleton shimmer) at ~30 fps instead of the display refresh rate, so an idle spinner no longer pins a CPU core. Springs, scroll, and transitions stay vsync-paced; the web build is unchanged.

## [0.12.0] - 2026-12-11

### Added
- `ui!`: `match` blocks and `let` statements in `children: [...]`; `if` / `else` and `match` at the root and in `child:` (one widget per branch); widgets as positional arguments or prop values (`FormField("Email", TextInput(..))`, `header: Button(..)`, `left: [Text(..), Badge(..)]`); `Text(family:, no_wrap)` plus `weight: SemiBold` / `family: Mono` enum shorthands.

### Changed
- `.gitignore` now ignores Claude Code agent worktrees (`.claude/worktrees/`) and `/public/assets/aistudio`.
- All nine `eayui-docs` blocks (dashboard, sidebar, login, chat, settings, kanban, pricing, booking, footer) are now written with `ui!`, with node trees verified identical to the builder versions across every block state.

## [0.11.0] - 2026-12-10

### Added
- **`ui!` declarative widget macro** (new `eayui-macros` crate), re-exported from `eayui-components` behind the default `macros` feature. Supports named props, `child:` / `children: [...]`, `if` / `else` / `for` blocks, raw `NodeId` / builder embedding, and `Column` / `Row` / `Container` / `SizedBox` / `Text` shorthands.
- `UiMount` trait in `eayui-core`, implemented for `NodeId`, `DivBuilder`, and every `eayui-components` builder (except `AvatarDetailPopup`).
- Interactive chart hover tooltips (`chart/hover.rs`), backed by the new `PointerTracker` and `DivBuilder::track_bounds`.
- Rich `ContextMenu` (`ContextMenuItem`, `ContextMenuEntry`, side / align / RTL) with right-click dispatch via `DivBuilder::on_context_menu`.
- `Field`, `FieldLabel`, `FieldDescription`, and `FieldError` form building blocks, plus `LabelDirection`.
- RTL direction support for `Switch`, `Checkbox`, and `Combobox` (`SwitchDirection`, `CheckboxDirection`, `ComboboxDirection`), plus a reworked `Combobox` popup.
- Theme base colour families and modes (`BaseColor`, `ThemeMode`), and a Theme Studio / tokens reference page in `eayui-docs`.
- `text_no_wrap` and `DivBuilder::wrap()` (flex-wrap) layout helpers. Chips, badges, buttons, and breadcrumbs no longer wrap their labels.
- New `eayui-docs` blocks: dashboard, sidebar, workspace kanban, commerce/booking/pricing, footer, login, and settings.
- Release automation workflow (`.github/workflows/release.yml`), `LICENSE`, `CHANGELOG.md`, `CONTRIBUTING.md`, and `CLAUDE.md`.
- Workspace package metadata in `Cargo.toml` (`repository`, `homepage`, `keywords`, `categories`).

### Fixed
- Native desktop colours were washed out compared to the web build: the surface now prefers a non-sRGB format so sRGB theme colours are not encoded twice.
- Restored green CI (`fmt`, `clippy::type_complexity`, broken `ContextMenu` intra-doc link) and split oversized `eayui-docs` files to keep every `.rs` file `<= 600` LOC.

## [0.10.0] - 2026-12-10

### Added
- Reached **83 Pure Rust GPU components** and **28 geometric GPU `Icon` glyphs** (added `Calendar` and `Clock`).
- Expanded `Button` (`ButtonGroup`, `button_link`, `button_variants`, RTL) and modularized button styles.
- Enhanced `DataTable` (drag-and-drop row/column reordering, sticky headers, column visibility, natural sorting, RTL), `Calendar`/`DatePicker` (Gregorian & Persian calendars, natural-language date parsing, presets, time picker), `Skeleton` shapes, `Avatar`, `Tooltip`, `Carousel`, `Drawer`, `ModalDialog`, and `Resizable`.
- Modularized crate layout with Rust file-length guardrail (`<= 600` LOC per `.rs` file via `npm run lint`).
- Updated architecture, GPU pipeline, design system, component catalog, roadmap docs, and `README.md`.

### Fixed
- Resolved native target `GpuContext::scale_factor` visibility and unused import warnings in `eayui-core`.
- Fixed missing closing brace in `eayui-showcase`, test imports across modularized crates, `clippy -D warnings` lints, and `rustdoc -D warnings` broken intra-doc links.

## [0.9.0] - 2026-12-06

### Added
- Hierarchical GPU opacity and translate inheritance in `eayui-core`.
- `Animate` and `AnimateGroup` motion components (72 components total).

### Fixed
- Rust clippy CI compatibility fixes.

## [0.8.0] - 2026-12-06

### Added
- Reached 70 Pure Rust GPU components: `Toggle`, `Drawer`, `Sonner`, `Table`, AI Chat Suite (`ChatBubble`, `ChatMessage`, `ChatMarker`, `InputPrompt`, `Attachment`), action primitives (`Chips`, `Dropzone`, `MultiSelect`, `Status`, `Toolbar`), and `chat-01` / `footer-01` blocks.

## [0.7.0] - 2026-12-06

### Added
- Expanded `Button` variants, icon slots, and loading states.
- Added `Spinner`, `Empty`, `ToggleGroup`, `InputGroup`, `Kbd`, and scrollable documentation examples.

## [0.6.0] - 2026-12-06

### Added
- `TextEngine` shaping cache in `eayui-core`.
- 5-mode WGSL SDF shader powering `Chart` patterns, `Pie`, `Donut`, `Area`/wave fills, `Radar`, `Radial`, and spawn animations.
- Live Theme Customizer in `eayui-docs`.

## [0.5.0] - 2026-12-06

### Added
- `AppShell`, `Navbar`, `UserTile`, `LayoutGrid`, collapsible nested `Sidebar`, and upgraded `DataTable` & `Chart`.

## [0.4.0] - 2026-12-06

### Added
- `Blocks` and `Charts` pages in `eayui-docs` and GitHub Pages WASM deployment workflow.

## [0.3.0] - 2026-12-06

### Added
- Soft SDF drop-shadows, real frame-`dt` spring physics, geometric GPU `Icon`, line charts, clipboard copy, and modularized components.

## [0.2.0] - 2026-12-06

### Added
- Achieved initial shadcn/ui parity with 49 Pure Rust GPU components.

## [0.1.0] - 2026-12-06

### Added
- Initial `eayui` Cargo workspace (`eayui-core`, `eayui-components`, `eayui-docs`, `eayui-showcase`), flat `UiArena`, `taffy` Flexbox solver, WGSL SDF renderer, and first 15 components.

[Unreleased]: https://github.com/Eay-Core/eayui/compare/v0.15.0...HEAD
[0.15.0]: https://github.com/Eay-Core/eayui/compare/v0.14.0...v0.15.0
[0.14.0]: https://github.com/Eay-Core/eayui/compare/v0.13.1...v0.14.0
[0.13.1]: https://github.com/Eay-Core/eayui/compare/v0.13.0...v0.13.1
[0.13.0]: https://github.com/Eay-Core/eayui/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/Eay-Core/eayui/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/Eay-Core/eayui/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/Eay-Core/eayui/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/Eay-Core/eayui/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/Eay-Core/eayui/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/Eay-Core/eayui/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/Eay-Core/eayui/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/Eay-Core/eayui/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/Eay-Core/eayui/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/Eay-Core/eayui/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/Eay-Core/eayui/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/Eay-Core/eayui/releases/tag/v0.1.0
