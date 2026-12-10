# Implementation Plan — Flutter-Style Macro DSL (`ui!`) for `eayui`

> Status: **Implemented** (`crates/eayui-macros`, tests in `crates/eayui-components/tests/ui_macro.rs`)

## Goal

Provide a **zero-runtime-overhead, Flutter-inspired declarative widget DSL** (`ui!`) on top of `eayui`'s existing Builder API so developers can write nested, named-parameter UI trees without manually threading `arena` / `theme` or calling `.build(arena, theme)` on every widget.

All existing 83 components, tests, and Builder APIs remain 100% intact and interoperable—`ui!` simply desugars at compile time into standard `eayui` builder calls.

---

## Target Syntax (Flutter-Inspired)

```rust
ui!(arena, theme =>
    Column(
        gap: theme.space.lg,
        p: theme.space.xl,
        bg: theme.colors.canvas,
        children: [
            Row(
                gap: theme.space.md,
                items_center: true,
                children: [
                    Text("Account Settings", size: theme.type_scale.heading),
                    Badge("PRO", tone: BadgeTone::Accent),
                ],
            ),
            Card(
                "Billing",
                subtitle: "Manage your workspace plan",
                children: [
                    TextInput(
                        &self.email,
                        placeholder: "you@eay.dev",
                        focused: self.input_focused,
                        on_click: ACT_FOCUS_EMAIL,
                    ),
                    if self.show_warning {
                        AlertBanner("Trial Ending", "3 days left", tone: BadgeTone::Warning)
                    },
                    Row(
                        gap: theme.space.sm,
                        children: [
                            for (idx, label) in self.plans.iter().enumerate() {
                                Button(
                                    *label,
                                    variant: if idx == self.active { ButtonVariant::Primary } else { ButtonVariant::Secondary },
                                    on_click: ACT_PLAN_BASE + idx as u64,
                                )
                            },
                        ],
                    ),
                ],
            ),
        ],
    )
)
```

---

## Architecture & Proposed Changes

### 1. Unified Mount Trait (`crates/eayui-core`)

Currently, `DivBuilder` uses `.build(arena)` (1 arg), `eayui-components` use `.build(arena, theme)` (2 args), and `NodeId` is already mounted. A tiny trait unifies them for macro expansion:

- `crates/eayui-core/src/element/mod.rs` (re-exported from `eayui-core`):
  ```rust
  pub trait UiMount {
      fn mount(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId;
  }
  ```
  - Implement `UiMount` for `NodeId` (pass-through `self`) and `DivBuilder` (`self.build(arena)`).
- `crates/eayui-components`:
  - Implement `UiMount` for all `eayui-components` builders via an internal `impl_ui_mount!` helper macro.
  - Any user-defined custom widget implementing `UiMount` automatically works inside `ui!(...)`.

---

### 2. New Proc-Macro Crate (`crates/eayui-macros`)

- `crates/eayui-macros/Cargo.toml` (`proc-macro = true`; dependencies: `proc-macro2`, `quote`, `syn` with `full`)
- `crates/eayui-macros/src/lib.rs` — exports `pub fn ui(input: TokenStream) -> TokenStream`
- `crates/eayui-macros/src/parse.rs` — AST parser for Flutter-style widget syntax
- `crates/eayui-macros/src/codegen.rs` — Span-preserving Rust code generator

#### Desugaring Rules

| DSL Construct | Expanded Rust Code |
| :--- | :--- |
| `Widget(pos1, pos2, key: val)` | `Widget::new(pos1, pos2).key(val).mount(arena, theme)` |
| `Widget(key: val)` (no positional args) | `Widget::new().key(val).mount(arena, theme)` |
| `child: SubWidget(...)` | Evaluates `SubWidget(...)` to `NodeId` first, then `.child(__node)` |
| `children: [ A(...), B(...) ]` | Evaluates each child in order into `Vec<NodeId>`, then `.children(__children)` |
| `if cond { Widget(...) }` (inside `children: [...]`) | `if cond { __children.push(...); }` (optional `else { ... }`) |
| `for pat in iter { Widget(...) }` (inside `children: [...]`) | `for pat in iter { __children.push(...); }` |
| `expr` (arbitrary Rust expression returning `NodeId`) | `__children.push(UiMount::mount(expr, arena, theme))` |

#### Built-in Flutter Layout Shorthands

| Shorthand | Desugars To |
| :--- | :--- |
| `Column(gap: 12.0, children: [...])` | `div().col().gap(12.0).children(...)` |
| `Row(gap: 8.0, children: [...])` | `div().row().gap(8.0).children(...)` |
| `Container(p: 16.0, bg: ..., child: ...)` | `div().p(16.0).bg(...).child(...)` |
| `SizedBox(w: 16.0, h: 16.0)` | `div().w(16.0).h(16.0)` |
| `Text("Hello", color: ..., size: ...)` | `eayui_core::text(arena, "Hello", color, size)` (defaults to `theme.colors.text` and `theme.type_scale.body` when omitted) |

---

### 3. Workspace & Re-export Integration

- Add `"crates/eayui-macros"` to `[workspace] members` in `Cargo.toml`.
- Re-export `pub use eayui_macros::ui;` from `eayui-components` behind a default-enabled `macros` feature (so users can opt out with `default-features = false`).

---

### 4. Pilot Adoption & Verification

- Add `crates/eayui-components/tests/ui_macro.rs` (lives there to avoid a dev-dependency cycle) covering nested layouts, real `eayui-components`, `if`/`for` control flow, raw `NodeId` embedding, and `*Style` overrides.
- Dogfood `ui!(...)` in a section of `crates/eayui-showcase/src/main.rs`.
- Verify all 5 CI checks pass (`cargo fmt --check`, `cargo clippy --all-targets --all-features --locked -- -D warnings`, `cargo test --workspace --all-features --locked`, `RUSTDOCFLAGS="-D warnings" cargo doc`, and `wasm32-unknown-unknown` check).

---

## Future Formatter Roadmap (`eayui-fmt`)

Follow the same pattern as `dx fmt` (Dioxus) and `leptosfmt` (Leptos):
- Parse `.rs` files with `syn`, locate `ui!(...)` invocations, format the Flutter-style widget tree with consistent 4-space indentation and trailing commas, and delegate all surrounding Rust code to `rustfmt`.

---

## Decisions (confirmed)

1. **Macro Name:** `ui!(arena, theme => ...)`.
2. **Feature Flag:** `macros` enabled by default in `eayui-components`.
3. **Boolean Layout Flags:** both `items_center: true` and bare `items_center` on `Column`/`Row`/`Container`/`SizedBox` (`false` skips the call). Other widgets pass `key: true` through as `.key(true)`.

Extra rule: `key: (a, b)` spreads to `.key(a, b)` (for `border`, `shadow`, `translate`, ...).
