# Component Cookbook (required pattern)

Use this when adding or reshaping a widget in `eayui-components`. PRs that skip the pattern get bounced.

## Shape

```text
FooStyle { ... Option overrides ... }     // Copy + Default
ResolvedFooStyle { ... concrete values } // Copy
resolve_foo_style(theme, ..., overrides) -> ResolvedFooStyle  // pure, no arena
Foo::new(...).prop(...).style(...).build(arena, theme) -> NodeId
impl UiMount for Foo  // via mount.rs `impl_ui_mount!(themed: ...)`
```

1. **Tokens first** — colours/spacing/radius/type from `theme.*`. No `Rgba::hex` / `rgba8` in production component code (tests OK). Chart/viz/color-picker dirs are exempt.
2. **Pure resolve** — all theme math lives in `resolve_*_style`. `build` only allocates nodes.
3. **Builder chain** — `new` + `#[must_use]` setters + optional `.style` / `.decoration` + `build`.
4. **Docs** — every public item has `///` (`#![deny(missing_docs)]`).
5. **File size** — stay `<= 600` LOC; split (`foo.rs` + `foo_parts.rs`) before growing past the guardrail.
6. **`ui!`** — add the type to `mount.rs` `impl_ui_mount!(themed: ...)` (or `plain:` if theme-free).
7. **Tests (minimum)** — one resolve/style assert + one `build` smoke (click/disabled/focus as relevant).
8. **Docs demo** — one frame in `eayui-docs` examples (dual `ui!` / Builder if the page has a switcher).
9. **Catalog** — one-liner in `skills/eayui/references/components.md`.

## Skeleton

```rust
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FooStyle {
    pub bg: Option<Rgba>,
    pub fg: Option<Rgba>,
    pub radius: Option<f32>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedFooStyle {
    pub bg: Rgba,
    pub fg: Rgba,
    pub radius: f32,
}

#[must_use]
pub fn resolve_foo_style(theme: &EayTheme, overrides: FooStyle) -> ResolvedFooStyle {
    ResolvedFooStyle {
        bg: overrides.bg.unwrap_or(theme.colors.elevated),
        fg: overrides.fg.unwrap_or(theme.colors.text),
        radius: overrides.radius.unwrap_or(theme.radius.md),
    }
}

pub struct Foo<'a> {
    label: Cow<'a, str>,
    style: FooStyle,
}

impl<'a> Foo<'a> {
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>) -> Self { /* ... */ }

    #[must_use]
    pub fn style(mut self, style: FooStyle) -> Self {
        self.style = style;
        self
    }

    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_foo_style(theme, self.style);
        // allocate with div()/text() using s.* only
        todo!()
    }
}
```

## Checklist (paste into PR)

- [ ] `resolve_*_style` is pure and covered by a unit test
- [ ] Builder builds without panic; interactive props tested if any
- [ ] `UiMount` registered in `mount.rs`
- [ ] Docs example + `components.md` one-liner
- [ ] `cargo xtask check` green (includes token lint on core UI dirs)
