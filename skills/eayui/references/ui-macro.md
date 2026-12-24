# `ui!` Macro & Layout Reference

Enable the macro via the default `macros` feature on `eayui-components`:

```toml
eayui-components = { version = "0.17", features = ["macros"] }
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
- Leave the theme out, `ui!(arena => <RootItem>)`, in helpers that have none. Such a tree holds layout boxes, `NodeId`s and `Text` with both `color:` and `size:`; a component in it is a compile error.
- Returns `NodeId` directly (every widget is mounted automatically via `eayui_core::UiMount`).

## Built-In Shorthands (`div()` Lowerings)

| Shorthand | Expands to | Notes |
|---|---|---|
| `Column(...)` | `div().col()...` | Vertical flex container |
| `Row(...)` | `div().row()...` | Horizontal flex container |
| `Container(...)` | `div()...` | Generic box container |
| `Grid(...)` | `div()...` | CSS Grid container (set `grid_cols`, `grid_columns`, or `grid_rows`) |
| `SizedBox(...)` | `div()...` | Fixed-size box (`w:`, `h:`) |
| `Text(content, ...)` | `text_with_family(...)` | Optional `color:`, `size:`, `weight: SemiBold`, `family: Mono`, `align: Center`, `max_lines: 2`, `cut: Middle`, `italic`, `underline`, `strikethrough`, `letter_spacing: 0.5`, `selectable`, `no_wrap` |
| `Rich(spans, ...)` | `rich_text(...)` | Mixed-style `TextSpan` paragraph with optional per-span colour, weight, family, size, italic, underline, strikethrough, and `on_click` links |

### Text Alignment, Decorations, Rich Spans & Selectable Text (#189, #253, #254, #255)

`Text(.., align:, max_lines:, cut:, italic, underline, strikethrough, letter_spacing:, selectable)` lowers to `text_style` and `text_selectable`. `Rich([TextSpan::new(..), TextSpan::link(..)], ..)` lowers to `rich_text`.

- `align:` takes `Start` (default), `Center`, `End` or `Justify`. `Start` and `End` follow the paragraph direction, so Arabic `Start` sits on the right. `Justify` stretches every wrapped line except the last. Alignment needs a box width: a text node in a `Column` stretches to its width, but a text node in a `Row` shrinks to its content, so it has nothing to align within.
- `max_lines: n` cuts the text (or rich spans) to `n` lines at the box width and ends the last visible line with `…`. The node's height is the cut height.
- `cut: Middle` keeps one line and both ends, with the file extension (`meeting-rec…final.mp4`); `cut: Start` keeps the end. Add `max_lines` for more lines. Not for `Rich`.
- `italic` uses a registered italic face, or falls back to a synthetic 14° slant when none is registered.
- `underline` and `strikethrough` draw per-line horizontal bars matching the text (or span) colour.
- `letter_spacing: px` adds extra logical spacing between consecutive glyphs and updates measured widths.
- `selectable` makes static text selectable with drag, double-click word selection, `Cmd/Ctrl+A`, and `Cmd/Ctrl+C` copy, without allowing edits or showing a caret.
- `Rich([TextSpan::new("Read "), TextSpan::link("docs", theme.colors.accent, Msg::OpenDocs)])` supports mixed styles and clickable link spans across wrapped lines.

### Layout Shorthands (#227)

| Shorthand | Expands to | Notes |
|---|---|---|
| `Expanded(child: ..., flex: 2.0)` | `div().col().items_stretch().grow(flex).basis_0().min_w(0.0).min_h(0.0)` | `flex` defaults to `1.0`. The child fills the box on both axes. Long `no_wrap` text does not push siblings out. |
| `Center(child: ...)` | `div().w_full().h_full().items_center().justify_center()` | Fills the parent and centres its child |
| `Padding(16.0, child: ...)` | `div().padding(EdgeInsets::from(..))` | Accepts a number (all sides) or an `EdgeInsets` |
| `Spacer(flex: 2.0)` | `div().grow(flex).basis_0().min_w(0.0).min_h(0.0)` | Empty box that takes the free space. `flex` defaults to `1.0`. |

```rust
Row(children: [
    Expanded(child: Text("Title", no_wrap)),
    Spacer(),
    Container(w: 80.0, h: 32.0),
])
```

These names are recognised only as bare identifiers. To use your own type with one of them, refer to it through a path, e.g. `my_ui::Padding(..)`, or import it under another name. `Expanded` and `Spacer` take `flex:`. None of the four accepts `children:`; use `child:`.

### Shorthand Flags & Props on `Column` / `Row` / `Container` / `SizedBox`

- **Bare flags (no value):** `w_full`, `h_full`, `wrap`, `items_center`, `items_start`, `items_end`, `justify_center`, `justify_between`, `justify_end`, `shrink_0`, `basis_0`, `clip`, `absolute`.
- **Conditional boolean flags:** `w_full: cond` emits `.w_full()` when `true` and omits it when `false` (on div shorthands only).
- **Props that depend on a condition:** `if on { bg: c.surface, border: (1.0, c.border), shadow_sm }`, with `else` and `if let` where needed. Works on div shorthands, and on components after a named prop. `child:` and `children:` stay outside; use `if` inside `children: [...]`.
- **Single-argument props:** `gap: 12.0`, `p: 16.0`, `px: 12.0`, `py: 8.0`, `w: 320.0`, `h: 180.0`, `grow: 1.0`, `bg: c.surface`, `hover_bg: c.hover`, `rounded: t.radius.md`, `decoration: BoxDecoration::new()...`, `on_click: ACT_ID`.
- **Multi-argument props (tuple unpacking):** `border: (1.0, c.border)` → `.border(1.0, c.border)`, `translate: (0.0, 4.0)` → `.translate(0.0, 4.0)`.

- **CSS Grid:** `grid_cols: n` (equal `1fr` columns), `grid_columns: [GridTrack::px(240.0), GridTrack::fr(1.0), GridTrack::auto()]`, `grid_rows: [...]`, `column_gap: x`, `row_gap: y`, `col_span: n`, `row_span: n`, `grid_column: GridPlacement::line_span(2, 2)`, `grid_row: GridPlacement::line(2)`.
- **Canvas (custom paint):** `Canvas(width, height, paint: |p| { ... })` where `p: &mut CanvasPainter` draws in local coordinates (origin top-left of the canvas). Primitives: `arc(center, radius, inner_radius, start_rad, sweep_rad, color)`, `line(from, to, thickness, color)`, `dashed_line(from, to, thickness, dash, color)`, `triangle(a, b, c, color)`, `fill_rounded_rect([x, y, w, h], radius, color)`, `stroke_rounded_rect([x, y, w, h], radius, stroke, color)`. Arbitrary vector paths: build with `VectorPath::build(|b| b.move_to(..).line_to(..).quad_to(..).cubic_to(..).arc(..).arc_to(..).close())` (or `PathBuilder`) and draw with `fill_path(&path, color)`, `fill_path_with(&path, color, FillRule::EvenOdd)`, or `stroke_path(&path, &StrokeStyle::new(w).cap(..).join(..).dash(..), color)`. The canvas clips its content, anti-aliases at all scale factors, and inherits opacity, transforms, and z-order. Builder form: `Canvas::new(w, h).paint(|p| ...).build(arena)`.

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
- A method without arguments is a bare flag after a named prop: `Switch(title, on, on_click: act, compact)`. Before the first named prop a bare name is a positional argument.
- Nested widgets in positional args, named props (`action: Badge(...)`, `header: Button(...)`), or widget lists (`left: [Text("Home")]`) are automatically hoisted and mounted in order before their parent.
- Plain data arrays (e.g. `[SidebarItem::new(...)]`, `["A", "B"]`) remain ordinary Rust expressions.
- Tuple splatting needs a **literal** tuple: `tag: (label, tone)` becomes `.tag(label, tone)`, but `tag: some_tuple` or `tag: if x { (a, b) } else { (c, d) }` is passed as one argument and fails to compile. Bind the parts first: `let (label, tone) = if x { .. } else { .. };` then `tag: (label, tone)`.
- Widget-list props (`left: [...]`, `right: [...]`) take widgets and expressions only; `if` / `for` / `let` live in `children: [...]`. Build a conditional node beforehand (`let action = if busy { ui!(..) } else { ui!(..) };`) and pass the `NodeId`.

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
- `..nodes` adds every node of a `Vec<NodeId>` or other iterator, like Flutter's `...nodes`: `children: [header, ..rows, footer]`.
- Give a list row its own identity with `for item in items key item.id { .. }`. Each row's body runs inside `arena.scope(item.id, ..)`, so uncontrolled state (toggles, steppers, text fields) follows the row through reorder and removal. Without `key`, state follows the row's position.
- Root position or `child:` allows `if/else` or `match` only when every branch produces a single widget, optionally after `let` statements.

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

- **Scrolling page body:** `Column(grow: 1.0, min_h: 0.0, clip, scroll_y: SCROLL_ID, children: [...])`. Without `min_h: 0.0` the pane grows to its content and never scrolls; without `clip` content paints past it.
- **Full-height sidebar:** a `Sidebar` sizes to its content; wrap it as `Row(h_full, items_stretch, child: sidebar)` beside the main column.
- **Children stretch across a `Column`** (default cross-axis stretch): a lone `Button` becomes full width. Wrap it in `Row(children: [button])` or give the column `items_start`.
- **Shrinkable text in a row:** a `grow: 1.0` child holding `no_wrap` text needs `min_w: 0.0` (plus `clip`) to shrink and truncate instead of pushing siblings out.
- **Too-tall auto-width boxes:** an auto-width container of wrapping text placed beside a sibling can be measured at its min-content width and end up far taller than its content (a `Card` header subtitle does this). Give it a definite width: `Card(.., width: w)` or `Container(w: w, child: Text(..))`.
- **Responsive layouts:** branch on `arena.is_compact()` / `arena.breakpoint()` and pick values with `Responsive::new(1).md(2).xl(4).get(arena)`; full guide in `references/responsive.md`.
- **Fixed-pixel widgets** (`ProgressBar::new(width, ratio)`, `TreemapCanvas::new(items, w, h)`, `VirtualList` height) need widths you compute from `arena.viewport_width` minus the surrounding chrome. `Card` insets its content by 16 px (`CardSize::Default`; 12 for `CardSize::Sm`).
- Prevent buttons/badges from squishing inside tight rows with `shrink_0` and `no_wrap` on text labels.
- Use `basis_0` with `grow: 1.0` for equal-width split columns regardless of intrinsic content width; add `min_w:` to make them wrap (with `wrap` on the row) instead of crushing.
