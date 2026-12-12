# `ui!` Macro & Layout Reference

Enable the macro via the default `macros` feature on `eayui-components`:

```toml
eayui-components = { version = "0.13", features = ["macros"] }
```

```rust
use eayui_components::ui;
```

## Entry Syntax

```rust
let node: NodeId = ui!(arena, theme => <RootItem>);
```

- `arena`: `&mut UiArena`
- `theme`: `&EayTheme`
- Returns `NodeId` directly (every widget is mounted automatically via `eayui_core::UiMount`).

## Built-In Shorthands (`div()` Lowerings)

| Shorthand | Expands to | Notes |
|---|---|---|
| `Column(...)` | `div().col()...` | Vertical flex container |
| `Row(...)` | `div().row()...` | Horizontal flex container |
| `Container(...)` | `div()...` | Generic box container |
| `SizedBox(...)` | `div()...` | Fixed-size box (`w:`, `h:`) |
| `Text(content, ...)` | `text_with_family(...)` | Optional `color:`, `size:`, `weight: SemiBold`, `family: Mono`, `no_wrap` |

### Shorthand Flags & Props on `Column` / `Row` / `Container` / `SizedBox`

- **Bare flags (no value):** `w_full`, `h_full`, `wrap`, `items_center`, `items_start`, `items_end`, `justify_center`, `justify_between`, `justify_end`, `shrink_0`, `basis_0`, `clip`, `absolute`.
- **Conditional boolean flags:** `w_full: cond` emits `.w_full()` when `true` and omits it when `false` (on div shorthands only).
- **Single-argument props:** `gap: 12.0`, `p: 16.0`, `px: 12.0`, `py: 8.0`, `w: 320.0`, `h: 180.0`, `grow: 1.0`, `bg: c.surface`, `hover_bg: c.hover`, `rounded: t.radius.md`, `decoration: BoxDecoration::new()...`, `on_click: ACT_ID`.
- **Multi-argument props (tuple unpacking):** `border: (1.0, c.border)` → `.border(1.0, c.border)`, `translate: (0.0, 4.0)` → `.translate(0.0, 4.0)`.

## Component Nodes

Any capitalized identifier `Foo(pos1, pos2, key: val, multi: (a, b), child: ..., children: [...])` expands to:

```rust
Foo::new(pos1, pos2)
    .key(val)
    .multi(a, b)
    .child(__eay_child)
    .children(__eay_children)
```

and is mounted via `UiMount::mount(widget, arena, theme)`.

- Positional arguments **must** appear before named props.
- Nested widgets in positional args, named props (`action: Badge(...)`, `header: Button(...)`), or widget lists (`left: [Text("Home")]`) are automatically hoisted and mounted in order before their parent.
- Plain data arrays (e.g. `[SidebarItem::new(...)]`, `["A", "B"]`) remain ordinary Rust expressions.

## Control Flow Inside `children: [...]`

`children: [...]` supports native Rust control flow statements inline:

```rust
ui!(arena, theme =>
    Column(
        gap: 8.0,
        children: [
            let title = if active { "Active" } else { "Idle" };
            Text(title, weight: SemiBold),
            for (i, label) in ["Tab 1", "Tab 2", "Tab 3"].into_iter().enumerate() {
                Button(
                    label,
                    variant: if tab == i { ButtonVariant::Primary } else { ButtonVariant::Ghost },
                    size: ControlSize::Sm,
                    on_click: ACT_TAB_BASE + i as u64,
                )
            }
            if show_banner {
                AlertBanner("Synced", "All settings saved.", tone: BadgeTone::Success)
            }
            match mode {
                0 => Text("Overview"),
                1 => {
                    FormField("Email", TextInput(email, placeholder: "ada@eay.core")),
                    Button("Save", variant: ButtonVariant::Primary, on_click: ACT_SAVE),
                }
                _ => Badge("Read-only", tone: BadgeTone::Neutral),
            }
        ],
    )
)
```

- `if` without `else`, `for`, and `let` are valid inside `children: [...]`.
- Root position or `child:` allows `if/else` or `match` only when every branch produces a single widget.

## Mixing Plain Rust Expressions & Non-`::new` Constructors

Anything that is not `UpperIdent(...)` followed by `,` or end-of-input is treated as an expression implementing `UiMount` (both `NodeId` and component builders implement `UiMount`):

```rust
ui!(arena, theme =>
    Column(
        gap: 12.0,
        children: [
            Separator::horizontal(),
            LayoutGrid::responsive(viewport_w, 220.0, 3, cards).gap(theme.space.md),
            existing_node_id,
        ],
    )
)
```

## Flexbox Sizing Cheatsheet (Taffy)

- Scrollable panes inside flex columns **must** include `min_h: 0.0` alongside `grow: 1.0` so Taffy constrains the viewport instead of expanding infinitely.
- Prevent buttons/badges from squishing inside tight rows with `shrink_0` and `no_wrap` on text labels.
- Use `basis_0` with `grow: 1.0` for equal-width split columns regardless of intrinsic content width.
