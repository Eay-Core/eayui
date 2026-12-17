# Responsive Layout Reference

`eayui` has no media queries: `view()` runs every frame, so branch on the viewport
width you already have. Use the breakpoint API instead of hand-written
`arena.viewport_width >= 768.0` checks so every screen switches at the same widths.

## Breakpoints

| `Breakpoint` | Min width (logical px) | Typical device |
| --- | --- | --- |
| `Xs` | 0 | phones |
| `Sm` | 640 | large phones |
| `Md` | 768 | tablets |
| `Lg` | 1024 | laptops |
| `Xl` | 1280 | desktops |

```rust
use eayui_core::{Breakpoint, Responsive};

let bp = arena.breakpoint();               // Breakpoint for arena.viewport_width
let phone = arena.is_compact();            // < 768 (Md) — the usual "mobile layout" switch
let roomy = arena.at_least(Breakpoint::Lg);

// Mobile-first value per breakpoint: each override applies from its width upward.
let cols = Responsive::new(1).md(2).xl(4).get(arena);
let pad = Responsive::new(theme.space.md).lg(theme.space.xl).get(arena);

// Keep a fixed-width panel inside small screens (16px free on each side).
let w = arena.fit_width(480.0, 16.0);
```

`Responsive<T>` also has `.sm()`, `.lg()`, `.at(bp, v)` and `.resolve(bp)`, and
`From<T>` so APIs taking `impl Into<Responsive<T>>` accept a plain value.

## Components that already adapt

| Component | Behaviour below 768px (`is_compact`) |
| --- | --- |
| `Modal`, `ModalDialog`, `AlertDialog` | width shrinks to viewport − 32px |
| `Sheet` | side sheets shrink to viewport − 48px |
| `Navbar` | drops the `center` slot |
| `AppShell` | sidebar leaves the row; `.compact_drawer(open, on_dismiss)` shows it as a slide-over drawer with a scrim |
| `DockPanel` | left/right panes become slide-over drawers (scrim closes them), top-bar toggles become icons |
| `LayoutGrid` | `.breakpoints(Responsive::new(1).md(2).xl(4))` picks the column count |
| `BentoGrid` | column count is a `Responsive<usize>`; tile spans clamp to it |

```rust
let shell = AppShell::new(sidebar, navbar, content)
    .compact_drawer(self.nav_open, ACT_CLOSE_NAV) // Navbar::on_toggle_sidebar opens it
    .build(arena, theme);

let grid = BentoGrid::new(Responsive::new(1).md(2).lg(4))
    .item(BentoItem::new(hero).span(2).height(220.0))
    .item(BentoItem::new(stat))
    .build(arena, theme);
```

## Device previews

To render a phone/tablet frame inside a desktop window (docs blocks, design tools),
build the framed subtree with a temporary viewport width so breakpoint-aware
components lay out for the frame instead of the real window:

```rust
let preview = arena.with_viewport_width(390.0, |arena| build_screen(arena, theme));
```

## Rules

- Branch on `arena.is_compact()` / `arena.breakpoint()`, not raw pixel numbers.
- Fixed-pixel widgets (`ProgressBar::new(width, ..)`, `TreemapCanvas`, chart `.size(w, h)`)
  still need a width: derive it from `arena.viewport_width` minus your chrome, or
  from a `Responsive` value.
- Hide secondary chrome on phones (`if !arena.is_compact() { ... }`) rather than
  squeezing it; move navigation into a drawer or menu.
