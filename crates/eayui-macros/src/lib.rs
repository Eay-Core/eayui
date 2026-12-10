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
///   A bare `key` calls `.key()`; `key: (a, b)` calls `.key(a, b)`.
/// - `child: Node` → `.child(..)`, `children: [..]` → `.children(..)`. Children may use
///   `if` / `else` and `for` blocks.
/// - Any other expression in a node position (e.g. a `NodeId`, a `div()`, or a builder
///   you made yourself) is mounted with `UiMount::mount`. Wrap it in `{ .. }` if it
///   looks like `Upper(..)`, such as `{ Some(x).unwrap() }`.
/// - Built-ins: `Column` / `Row` / `Container` / `SizedBox` are `div()` (+ `.col()` /
///   `.row()`); on these, `flag: true` calls `.flag()` and `flag: false` skips it.
///   `Text(content, color:, size:, weight:)` defaults to `theme.colors.text`,
///   `theme.type_scale.body` and `FontWeight::Regular`.
/// - Expansion refers to `::eayui_core`, so the calling crate must depend on `eayui-core`.
#[proc_macro]
pub fn ui(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as parse::UiInput);
    codegen::expand(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
