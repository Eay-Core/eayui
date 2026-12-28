//! Flutter-style declarative widget macro for `eayui`.
//!
//! `ui!` desugars at compile time into ordinary `eayui` builder calls, so it has no
//! runtime cost and mixes freely with hand-written builders. It is re-exported as
//! `eayui_components::ui` (default `macros` feature).

mod codegen;
mod parse;

use proc_macro::TokenStream;

/// Builds a widget tree and returns its root `NodeId`.
///
/// ```ignore
/// use eayui_components::{ui, Badge, BadgeTone, Button};
///
/// let root = ui!(arena, theme =>
///     Column(
///         gap: theme.space.lg,
///         items_center,
///         children: [
///             Text("Account", size: theme.type_scale.heading),
///             Badge("PRO", tone: BadgeTone::Accent),
///             if show_warning { Text("Trial ending") },
///             for label in plans { Button(*label, on_click: 7) },
///             my_custom_node,
///         ],
///     )
/// );
/// ```
///
/// Rules:
/// - `Widget(a, b, key: v)` → `Widget::new(a, b).key(v)`, then mounted via `UiMount`.
///   A bare `key` calls `.key()`; `key: (a, b)` calls `.key(a, b)`. On a component a bare
///   `key` must follow a `key: value`, since before that a name is a positional argument.
/// - `if cond { key: v, flag } else { .. }` among the props calls them only in that case
///   (`else` is optional). On a component it must follow a `key: value`, too.
/// - A positional argument or prop value that is itself a widget is mounted first and
///   passed as its `NodeId` (`FormField("Email", TextInput(..))`, `header: Button(..)`);
///   a `[..]` list containing a widget becomes `[NodeId; N]` (`left: [Text(..), Badge(..)]`).
///   Arguments of a plain expression call such as `LayoutGrid::responsive(..)` are not
///   processed.
/// - `child: Node` → `.child(..)`, `children: [..]` → `.children(..)`. Children may use
///   `if` / `if let` / `else if` / `else`, `match` (arms: `pat => item,` or
///   `pat => { items }`), `for` blocks, `let pat = expr;` statements and `..nodes`, which
///   adds every node of an iterator of `NodeId`s.
/// - `for item in items key item.id { .. }` runs each item's body inside
///   `arena.scope(item.id, ..)`, so uncontrolled state inside a row follows that row
///   through reorder and removal (see `UiArena::scope`). Keep the arena as a plain
///   identifier when a body needs `let` statements that use it.
/// - The root and `child:` may also be an `if` / `else` or `match` whose every branch
///   yields exactly one widget, e.g. `child: if open { A() } else { B() }`. `let`
///   statements may come before that widget.
/// - `ui!(arena => ..)` leaves the theme out, for a tree of layout boxes, `NodeId`s and
///   `Text` with both `color:` and `size:`.
/// - Any other expression in a node position (e.g. a `NodeId`, a `div()`, or a builder
///   you made yourself) is mounted with `UiMount::mount`. `Upper(..)` is read as a
///   widget (except `Some` / `Ok` / `Err`); wrap other tuple-struct values in `{ .. }`.
/// - Built-ins: `Column` / `Row` / `Container` / `SizedBox` are `div()` (+ `.col()` /
///   `.row()`); on these, `flag: true` calls `.flag()` and `flag: false` skips it.
/// - Layout shorthands: `Expanded(child:, flex:)` grows and shrinks to zero, `Center(child:)`
///   centres its child, `Padding(insets, child:)` takes a number or `EdgeInsets`, and
///   `Spacer(flex:)` is an empty growing box. They are recognised only as bare names, so a
///   type with the same name still works through a path, e.g. `my_ui::Padding(..)`.
///   `Text(content, color:, size:, weight:, family:, align:, max_lines:, italic, underline, strikethrough, letter_spacing:, selectable, no_wrap)` defaults to
///   `theme.colors.text`, `theme.type_scale.body`, `FontWeight::Regular` and
///   `FontFamily::Sans`; `weight: SemiBold` / `family: Mono` are short for
///   `FontWeight::SemiBold` / `FontFamily::Mono`. `Rich(spans, ..)` takes an iterator of
///   `TextSpan`s for mixed per-span styles and clickable links.
/// - When imported through `eayui::prelude::*` (`eayui::ui!`), no direct `eayui-core`
///   dependency is needed. When imported directly from `eayui_components::ui`, expansion
///   refers to `::eayui_core`, so the calling crate must depend on `eayui-core`.
#[proc_macro]
pub fn ui(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as parse::UiInput);
    let core: syn::Path = syn::parse_quote!(::eayui_core);
    codegen::expand(&input, &core)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Internal entry point used by umbrella re-exports (such as `eayui::ui!`) to supply the
/// path to `eayui-core` (for example `$crate::core`).
#[doc(hidden)]
#[proc_macro]
pub fn __ui_in(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as parse::ScopedUiInput);
    codegen::expand(&input.inner, &input.core)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
