# `eayui` — Component Catalog

All components in `eayui-components` are pure functions accepting `(&mut UiArena, &EayTheme, ...)` and returning a `NodeId`.

| Component | Description |
| :--- | :--- |
| `button` | Interactive button (`Primary`, `Secondary`, `Ghost`, `Danger`) with automatic hover state styling. |
| `badge` | Compact status pill (`Neutral`, `Cyan`, `Success`, `Warning`, `Danger`). |
| `card` | Bento panel container with title, optional subtitle, and 1px hairline border. |
| `stat_tile` | Telemetry KPI card displaying uppercase label, tabular metric, and optional status badge. |
| `progress_bar` | Determinate progress bar with smooth track/fill styling. |
| `switch_toggle` | Interactive boolean toggle switch with cyan active state. |
| `tabs` | Horizontal segmented tab bar with active cyan indicator bar. |
| `text_input` | Focusable input field with active focus ring and placeholder rendering. |
| `alert_banner` | Contextual callout banner (`Info`, `Success`, `Warning`, `Danger`) for dry-run & safety notices. |
| `split_drawer` | Right-aligned overlay inspection drawer (ideal for `eay-sweep` AI `ActionPlan` diffs). |
| `command_palette` | Centered `Cmd+K` floating command modal with filtered action rows. |
