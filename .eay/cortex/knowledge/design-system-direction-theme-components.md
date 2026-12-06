---
{"approved_at":1796530152.036967,"id":"design-system-direction-theme-components","kind":"fact","pinned":false,"source_hashes":[],"sources":[],"title":"Design System Direction (theme/components)"}
---
# Design System Direction (theme/components)

- User decision: drop the electric-cyan accent. The theme ships two **monochrome** presets: `EayTheme::dark()` (Default) and `EayTheme::light()`. Accent = ink (inverted text colour) and `on_accent` = canvas. Colour only for status (success/warning/danger). Brand accents are opt-in through the builder.
- Theme tokens are being moved to semantic roles (ColorTokens/SpaceScale/RadiusScale/TypeScale) in EAYU-11; components move to a builder + `Option`-based `*Style` override pattern (tracer ticket EAYU-13), using expand–contract (legacy free fns are removed in EAYU-19).
- State changes must be visible without hue (2px focus_ring, luminance steps, position). WCAG contrast tests guard every preset (EAYU-14).
- Gotcha: `target/` is tracked in git, so `git status` is very noisy. Consider untracking it.
