---
{"approved_at":1796530153.350206,"id":"theme-component-customization-decisions","kind":"fact","pinned":false,"source_hashes":[],"sources":[],"title":"Theme & component customization decisions"}
---
# Theme & component customization decisions

- Themes are monochrome: Dark (default) + Light presets. Accent = inverted text colour (Primary button = solid inverted block); colour only for success/warning/danger. No electric cyan.
- EayTheme uses role-based semantic tokens (ColorTokens/SpaceScale/RadiusScale/TypeScale); components must never read hue-named tokens or hardcode sizes. Foreground on accent = `on_accent`.
- Components use builder pattern; per-component style overrides always win over theme defaults. Old API kept as #[deprecated] aliases until EAYU-19 (contract).
- States must be visible without colour (2px focus ring, brightness shifts, position).
- Tickets EAYU-11..19 on board; EAYU-11 is the prefactor everything else depends on.
