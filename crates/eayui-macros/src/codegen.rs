//! Lowers the parsed widget tree into plain `eayui` builder calls.

use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{Error, Expr, ExprLit, Ident, Lit, Result};

use crate::parse::{DIV_SHORTHANDS, Item, MatchArm, Node, Prop, UiInput, Widget};

/// Context shared by every node: the user's `arena` / `theme` expressions.
struct Ctx<'a> {
    arena: &'a Expr,
    theme: &'a Expr,
}

pub fn expand(input: &UiInput) -> Result<TokenStream> {
    let ctx = Ctx {
        arena: &input.arena,
        theme: &input.theme,
    };
    ctx.single(&input.root)
}

/// Unhygienic-to-the-user local for a widget's child list.
fn children_ident() -> Ident {
    Ident::new("__eay_children", Span::mixed_site())
}

impl Ctx<'_> {
    /// Expression evaluating to the node's `NodeId`.
    fn node(&self, node: &Node) -> Result<TokenStream> {
        let (arena, theme) = (self.arena, self.theme);
        match node {
            Node::Expr(e) => Ok(quote_spanned! {e.span()=>
                ::eayui_core::UiMount::mount(#e, #arena, #theme)
            }),
            Node::Widget(w) => self.widget(w),
        }
    }

    /// Expression for a position that holds exactly one widget (root or `child:`).
    /// `if` / `match` are allowed when every branch yields exactly one item.
    fn single(&self, item: &Item) -> Result<TokenStream> {
        let one = |items: &[Item], span: Span| match items {
            [item] => self.single(item),
            _ => Err(Error::new(
                span,
                "each branch must produce exactly one widget here; use `children: [...]` for more",
            )),
        };
        match item {
            Item::Node(n) => self.node(n),
            Item::If { cond, then, els } => {
                let Some(els) = els else {
                    return Err(Error::new(
                        cond.span(),
                        "`if` without `else` is only allowed inside `children: [...]`",
                    ));
                };
                let then = one(then, cond.span())?;
                let els = one(els, cond.span())?;
                Ok(quote!(if #cond { #then } else { #els }))
            }
            Item::Match { expr, arms } => {
                let arms = arms
                    .iter()
                    .map(|arm| {
                        let body = one(&arm.body, arm.pat.span())?;
                        Ok(arm_tokens(arm, body))
                    })
                    .collect::<Result<Vec<_>>>()?;
                Ok(quote!(match #expr { #(#arms)* }))
            }
            Item::For { pat, .. } => Err(Error::new(
                pat.span(),
                "`for` is only allowed inside `children: [...]`",
            )),
        }
    }

    fn widget(&self, w: &Widget) -> Result<TokenStream> {
        let name = w.path.segments.last().map(|s| s.ident.to_string());
        let name = name.as_deref().unwrap_or_default();
        let builtin = w.path.get_ident().is_some();
        if builtin && name == "Text" {
            return self.text(w);
        }
        let is_div = builtin && DIV_SHORTHANDS.contains(&name);
        let mut pre = TokenStream::new();
        let base = if is_div {
            if !w.positional.is_empty() {
                return Err(Error::new(
                    w.path.span(),
                    format!("`{name}` takes only named props"),
                ));
            }
            match name {
                "Column" => quote!(::eayui_core::div().col()),
                "Row" => quote!(::eayui_core::div().row()),
                _ => quote!(::eayui_core::div()),
            }
        } else {
            let path = &w.path;
            let new = Ident::new("new", path.span());
            let mut args = Vec::new();
            for (i, arg) in w.positional.iter().enumerate() {
                args.push(match arg {
                    Node::Expr(e) => quote!(#e),
                    Node::Widget(_) => {
                        let id = Ident::new(&format!("__eay_arg{i}"), Span::mixed_site());
                        let node = self.node(arg)?;
                        pre.extend(quote!(let #id = #node;));
                        quote!(#id)
                    }
                });
            }
            quote!(#path::#new(#(#args),*))
        };

        let mut chain: Vec<TokenStream> = w.props.iter().map(|p| prop_call(p, is_div)).collect();
        if let Some(child) = &w.child {
            let child = self.single(child)?;
            let id = Ident::new("__eay_child", Span::mixed_site());
            pre.extend(quote!(let #id = #child;));
            chain.push(quote!(.child(#id)));
        }
        if let Some(items) = &w.children {
            let list = children_ident();
            let pushes = self.items(items)?;
            pre.extend(quote! {
                #[allow(unused_mut)]
                let mut #list = ::std::vec::Vec::<::eayui_core::NodeId>::new();
                #pushes
            });
            chain.push(quote!(.children(#list)));
        }
        let (arena, theme) = (self.arena, self.theme);
        Ok(quote! {{
            #pre
            ::eayui_core::UiMount::mount(#base #(#chain)*, #arena, #theme)
        }})
    }

    /// `Text(content, color:, size:, weight:, family:)` with theme defaults for omitted props.
    fn text(&self, w: &Widget) -> Result<TokenStream> {
        let span = w.path.span();
        let [Node::Expr(content)] = w.positional.as_slice() else {
            return Err(Error::new(
                span,
                "`Text` takes exactly one positional (non-widget) argument",
            ));
        };
        if w.child.is_some() || w.children.is_some() {
            return Err(Error::new(span, "`Text` cannot have children"));
        }
        let theme = self.theme;
        let mut color = quote!((#theme).colors.text);
        let mut size = quote!((#theme).type_scale.body);
        let mut weight = quote!(::eayui_core::FontWeight::Regular);
        let mut family = quote!(::eayui_core::FontFamily::Sans);
        for Prop { key, value } in &w.props {
            let Some(value) = value else {
                return Err(Error::new(key.span(), "`Text` props need a value"));
            };
            let slot = match key.to_string().as_str() {
                "color" => &mut color,
                "size" => &mut size,
                "weight" => &mut weight,
                "family" => &mut family,
                _ => {
                    return Err(Error::new(
                        key.span(),
                        "unknown `Text` prop (expected `color`, `size`, `weight` or `family`)",
                    ));
                }
            };
            // `weight: SemiBold` / `family: Mono` → `FontWeight::SemiBold` / `FontFamily::Mono`.
            let enum_ty = match key.to_string().as_str() {
                "weight" => Some(quote!(FontWeight)),
                "family" => Some(quote!(FontFamily)),
                _ => None,
            };
            *slot = match (value, enum_ty) {
                (Expr::Path(p), Some(ty)) if p.path.get_ident().is_some_and(is_upper) => {
                    quote!(::eayui_core::#ty::#p)
                }
                _ => quote!(#value),
            };
        }
        let arena = self.arena;
        Ok(quote!(::eayui_core::text_with_family(
            #arena, #content, #color, #size, #weight, #family
        )))
    }

    /// Statements that push each item into the enclosing child list.
    fn items(&self, items: &[Item]) -> Result<TokenStream> {
        let list = children_ident();
        let mut out = TokenStream::new();
        for item in items {
            out.extend(match item {
                Item::Node(n) => {
                    let n = self.node(n)?;
                    quote!(#list.push(#n);)
                }
                Item::If { cond, then, els } => {
                    let then = self.items(then)?;
                    let els = match els {
                        Some(e) => {
                            let e = self.items(e)?;
                            quote!(else { #e })
                        }
                        None => TokenStream::new(),
                    };
                    quote!(if #cond { #then } #els)
                }
                Item::For { pat, iter, body } => {
                    let body = self.items(body)?;
                    quote!(for #pat in #iter { #body })
                }
                Item::Match { expr, arms } => {
                    let arms = arms
                        .iter()
                        .map(|arm| Ok(arm_tokens(arm, self.items(&arm.body)?)))
                        .collect::<Result<Vec<_>>>()?;
                    quote!(match #expr { #(#arms)* })
                }
            });
        }
        Ok(out)
    }
}

fn is_upper(ident: &Ident) -> bool {
    ident
        .to_string()
        .starts_with(|c: char| c.is_ascii_uppercase())
}

/// `pat [if guard] => { body }`
fn arm_tokens(arm: &MatchArm, body: TokenStream) -> TokenStream {
    let pat = &arm.pat;
    let guard = arm.guard.as_ref().map(|g| quote!(if #g));
    quote!(#pat #guard => { #body })
}

/// Bare `key` → `.key()`, `key: (a, b)` → `.key(a, b)`, `key: v` → `.key(v)`.
/// On div shorthands only, `key: true` → `.key()` and `key: false` → nothing.
fn prop_call(Prop { key, value }: &Prop, is_div: bool) -> TokenStream {
    match value {
        None => quote!(.#key()),
        Some(Expr::Lit(ExprLit {
            lit: Lit::Bool(b), ..
        })) if is_div => {
            if b.value {
                quote!(.#key())
            } else {
                TokenStream::new()
            }
        }
        Some(Expr::Tuple(t)) => {
            let elems = &t.elems;
            quote!(.#key(#elems))
        }
        Some(v) => quote!(.#key(#v)),
    }
}
