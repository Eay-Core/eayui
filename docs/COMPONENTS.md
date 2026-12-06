# `eayui` — Component Catalog

All components in `eayui-components` use the **builder + `Style` override** pattern: construct a component with `Component::new(...)`, configure props/states (`variant`, `size`, `focused`, `disabled`, `tone`, `style(...)`), and emit into an arena via `.build(arena, theme) -> NodeId`.

| Component | Style Override | Description |
| :--- | :--- | :--- |
| `Button` | `ButtonStyle` | Interactive button (`Primary`, `Secondary`, `Ghost`, `Danger`), `ControlSize` (`Sm`, `Md`, `Lg`), `ControlState` (`focused`, `disabled`). |
| `Badge` | `BadgeStyle` | Compact status pill (`Neutral`, `Accent`, `Success`, `Warning`, `Danger`). |
| `Card` | `CardStyle` | Bordered surface container with title, optional subtitle, and children. |
| `StatTile` | `StatTileStyle` | Telemetry KPI card displaying label, metric value, and optional `Badge`. |
| `ProgressBar` | `ProgressBarStyle` | Determinate horizontal progress bar (`0.0..=1.0`). |
| `Switch` | `SwitchStyle` | Interactive boolean toggle switch with `ControlSize` and `ControlState`. |
| `Tabs` | `TabsStyle` | Horizontal segmented tab strip with `ControlSize` and active indicator. |
| `TextInput` | `TextInputStyle` | Focusable single-line input field with label, hint, invalid state, and 2px focus ring. |
| `AlertBanner` | `AlertBannerStyle` | Contextual callout banner (`Neutral`, `Accent`, `Success`, `Warning`, `Danger`). |
| `SplitDrawer` | — | Slide-over overlay inspection drawer with backdrop scrim and z-layer hit-testing. |
| `CommandPalette` | — | Centered `Cmd+K` floating command modal with live case-insensitive filtering. |
| `VirtualList` | — | Viewport-windowed scrollable list supporting 1,000,000+ rows in constant arena nodes. |
| `TreemapCanvas` | — | GPU-instanced slice-and-dice treemap visualizer with hover and click selection. |
