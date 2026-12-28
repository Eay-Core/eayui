//! Lowers the parsed widget tree into plain `eayui` builder calls.

use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{Error, Expr, ExprLit, Ident, Lit, Path, Result};

use crate::parse::{Arg, DIV_SHORTHANDS, Entry, Item, MatchArm, Node, Prop, UiInput, Widget};

mod layout;

/// Context shared by every node: the user's `arena` / `theme` expressions and `eayui-core` path.
struct Ctx<'a> {
    core: &'a Path,
    arena: &'a Expr,
    theme: Option<&'a Expr>,
}

pub fn expand(input: &UiInput, core: &Path) -> Result<TokenStream> {
    let ctx = Ctx {
        core,
        arena: &input.arena,
        theme: input.theme.as_ref(),
    };
    let root = ctx.single(&input.root)?;
    Ok(match &input.theme {
        // Plain boxes do not read the theme; it still counts as used.
        Some(theme) => quote!({ let _ = &#theme; #root }),
        None => root,
    })
}

/// Unhygienic-to-the-user local for a widget's child list.
fn children_ident() -> Ident {
    Ident::new("__eay_children", Span::mixed_site())
}

impl Ctx<'_> {
    /// Expression evaluating to the node's `NodeId`.
    fn node(&self, node: &Node) -> Result<TokenStream> {
        let core = self.core;
        match node {
            Node::Expr(e) => {
                let arena = self.arena;
                Ok(match self.theme {
                    Some(theme) => quote_spanned! {e.span()=>
                        #core::UiMount::mount(#e, #arena, #theme)
                    },
                    None => quote_spanned! {e.span()=>
                        ::core::convert::identity::<#core::NodeId>(#e)
                    },
                })
            }
            Node::Widget(w) => self.widget(w),
        }
    }

    /// Mounts a `div()` chain, which needs no theme.
    fn mount_div(&self, div: TokenStream) -> TokenStream {
        let arena = self.arena;
        quote!((#div).build(#arena))
    }

    /// The theme expression, or an error that names what needs it.
    fn need_theme(&self, span: Span, what: &str) -> Result<&Expr> {
        self.theme.ok_or_else(|| {
            Error::new(
                span,
                format!("{what} needs a theme: write `ui!(arena, theme => ..)`"),
            )
        })
    }

    /// Expression for a position that holds exactly one widget (root or `child:`).
    /// `if` / `match` are allowed when every branch yields exactly one item, after any
    /// number of `let` statements.
    fn single(&self, item: &Item) -> Result<TokenStream> {
        let one = |items: &[Item], span: Span| match items {
            [item] => self.single(item),
            [lets @ .., item] if lets.iter().all(|i| matches!(i, Item::Let(_))) => {
                let lets = self.items(lets)?;
                let item = self.single(item)?;
                Ok(quote!(#lets #item))
            }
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
            Item::Let(local) => Err(Error::new(
                local.span(),
                "`let` is only allowed inside `children: [...]` and `if` / `match` branches",
            )),
            Item::Spread(nodes) => Err(Error::new(
                nodes.span(),
                "`..nodes` is only allowed inside `children: [...]`",
            )),
        }
    }

    fn widget(&self, w: &Widget) -> Result<TokenStream> {
        let node = self.lower_widget(w)?;
        Ok(if cfg!(feature = "devtools") {
            self.tagged(w, node)
        } else {
            node
        })
    }

    /// Names the node after its widget. `line!()` would give the line of the whole `ui!` call,
    /// so the widget's own line comes from its span.
    fn tagged(&self, w: &Widget, node: TokenStream) -> TokenStream {
        let (core, arena) = (self.core, self.arena);
        let name = w
            .path
            .segments
            .last()
            .map_or_else(String::new, |s| s.ident.to_string());
        let line = w.path.span().unwrap().line() as u32;
        quote! {{
            let __eay_tagged = #node;
            #core::debug_tag(#arena, __eay_tagged, #name, ::core::file!(), #line);
            __eay_tagged
        }}
    }

    fn lower_widget(&self, w: &Widget) -> Result<TokenStream> {
        let name = w.path.segments.last().map(|s| s.ident.to_string());
        let name = name.as_deref().unwrap_or_default();
        let builtin = w.path.get_ident().is_some();
        if builtin && name == "Text" {
            return self.text(w, false);
        }
        if builtin && name == "Rich" {
            return self.text(w, true);
        }
        if builtin && layout::LAYOUT_SHORTHANDS.contains(&name) {
            return self.layout_shorthand(w, name);
        }
        let core = self.core;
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
                "Column" => quote!(#core::div().col()),
                "Row" => quote!(#core::div().row()),
                _ => quote!(#core::div()),
            }
        } else {
            let path = &w.path;
            let new = Ident::new("new", path.span());
            let args = w
                .positional
                .iter()
                .enumerate()
                .map(|(i, arg)| self.arg(arg, &format!("__eay_arg{i}"), &mut pre))
                .collect::<Result<Vec<_>>>()?;
            quote!(#path::#new(#(#args),*))
        };

        let mut built = self.with_props(base, &w.props, is_div, &mut pre)?;
        if let Some(child) = &w.child {
            let child = self.single(child)?;
            let id = Ident::new("__eay_child", Span::mixed_site());
            pre.extend(quote!(let #id = #child;));
            built.extend(quote!(.child(#id)));
        }
        if let Some(items) = &w.children {
            let list = children_ident();
            let pushes = self.items(items)?;
            pre.extend(quote! {
                #[allow(unused_mut)]
                let mut #list = ::std::vec::Vec::<#core::NodeId>::new();
                #pushes
            });
            built.extend(quote!(.children(#list)));
        }
        let node = if is_div {
            self.mount_div(built)
        } else {
            let arena = self.arena;
            let theme = self.need_theme(w.path.span(), &format!("`{name}`"))?;
            quote!(#core::UiMount::mount(#built, #arena, #theme))
        };
        Ok(quote! {{ #pre #node }})
    }

    /// Lowers an argument / prop value; widgets and widget lists are mounted into `pre`
    /// bindings first so they are allocated before their parent.
    fn arg(&self, arg: &Arg, name: &str, pre: &mut TokenStream) -> Result<TokenStream> {
        let id = Ident::new(name, Span::mixed_site());
        let value = match arg {
            Arg::Expr(e) => return Ok(quote!(#e)),
            Arg::Widget(w) => self.widget(w)?,
            Arg::List(nodes) => {
                let nodes = nodes
                    .iter()
                    .map(|n| self.node(n))
                    .collect::<Result<Vec<_>>>()?;
                quote!([#(#nodes),*])
            }
        };
        pre.extend(quote!(let #id = #value;));
        Ok(quote!(#id))
    }

    /// `base` with every prop called on it. `if cond { props }` calls them in a branch.
    fn with_props<'a>(
        &self,
        base: TokenStream,
        entries: impl IntoIterator<Item = &'a Entry>,
        is_div: bool,
        pre: &mut TokenStream,
    ) -> Result<TokenStream> {
        let mut built = base;
        for entry in entries {
            match entry {
                Entry::Prop(prop) => built.extend(self.prop_call(prop, is_div, pre)?),
                Entry::If(props) => {
                    let id = Ident::new("__eay_built", Span::mixed_site());
                    let branch = |entries: &[Entry]| {
                        let mut pre = TokenStream::new();
                        let built = self.with_props(quote!(#id), entries, is_div, &mut pre)?;
                        Ok::<_, Error>(quote!({ #pre #built }))
                    };
                    let (then, els) = (branch(&props.then)?, branch(&props.els)?);
                    let cond = &props.cond;
                    built = quote!({ let #id = #built; if #cond #then else #els });
                }
            }
        }
        Ok(built)
    }

    /// Bare `key` → `.key()`, `key: (a, b)` → `.key(a, b)`, `key: v` → `.key(v)`.
    /// On div shorthands only, `key: true` → `.key()` and `key: false` → nothing.
    fn prop_call(&self, prop: &Prop, is_div: bool, pre: &mut TokenStream) -> Result<TokenStream> {
        let key = &prop.key;
        Ok(match &prop.value {
            None => quote!(.#key()),
            Some(Arg::Expr(Expr::Lit(ExprLit {
                lit: Lit::Bool(b), ..
            }))) if is_div => {
                if b.value {
                    quote!(.#key())
                } else {
                    TokenStream::new()
                }
            }
            Some(Arg::Expr(Expr::Tuple(t))) => {
                let elems = &t.elems;
                quote!(.#key(#elems))
            }
            Some(v) => {
                let v = self.arg(v, &format!("__eay_prop_{key}"), pre)?;
                quote!(.#key(#v))
            }
        })
    }

    /// `Text(content, ..)` or `Rich(spans, ..)` with theme defaults for omitted props.
    fn text(&self, w: &Widget, is_rich: bool) -> Result<TokenStream> {
        let label = if is_rich { "Rich" } else { "Text" };
        let span = w.path.span();
        let [Arg::Expr(content)] = w.positional.as_slice() else {
            return Err(Error::new(
                span,
                format!("`{label}` takes exactly one positional (non-widget) argument"),
            ));
        };
        if w.child.is_some() || w.children.is_some() {
            return Err(Error::new(span, format!("`{label}` cannot have children")));
        }
        let core = self.core;
        let mut color = None;
        let mut size = None;
        let mut weight = quote!(#core::FontWeight::Regular);
        let mut family = quote!(#core::FontFamily::Sans);
        let mut no_wrap = false;
        let mut align = None;
        let mut max_lines = None;
        let mut cut = None;
        let mut italic = None;
        let mut underline = None;
        let mut strikethrough = None;
        let mut letter_spacing = None;
        let mut selectable = None;
        for entry in &w.props {
            let Entry::Prop(Prop { key, value }) = entry else {
                return Err(Error::new(span, format!("`{label}` takes no `if` props")));
            };
            if key == "no_wrap" {
                no_wrap = match value {
                    None => true,
                    Some(Arg::Expr(Expr::Lit(ExprLit {
                        lit: Lit::Bool(b), ..
                    }))) => b.value,
                    _ => return Err(Error::new(key.span(), "`no_wrap` takes `true` / `false`")),
                };
                continue;
            }
            if matches!(
                key.to_string().as_str(),
                "italic" | "underline" | "strikethrough" | "selectable"
            ) {
                let flag = match value {
                    None => quote!(true),
                    Some(Arg::Expr(e)) => quote!(#e),
                    _ => {
                        return Err(Error::new(
                            key.span(),
                            format!("`{key}` takes a boolean expression"),
                        ));
                    }
                };
                match key.to_string().as_str() {
                    "italic" => italic = Some(flag),
                    "underline" => underline = Some(flag),
                    "strikethrough" => strikethrough = Some(flag),
                    _ => selectable = Some(flag),
                }
                continue;
            }
            let Some(Arg::Expr(value)) = value else {
                return Err(Error::new(
                    key.span(),
                    format!("`{label}` props need a plain value"),
                ));
            };
            if key == "align" {
                align = Some(enum_or_expr(core, value, "TextAlign"));
                continue;
            }
            if key == "cut" && !is_rich {
                cut = Some(enum_or_expr(core, value, "TextCut"));
                continue;
            }
            if key == "max_lines" {
                max_lines = Some(quote!(::core::option::Option::Some(#value)));
                continue;
            }
            if key == "letter_spacing" {
                letter_spacing = Some(quote!(#value));
                continue;
            }
            if key == "color" {
                color = Some(quote!(#value));
                continue;
            }
            if key == "size" {
                size = Some(quote!(#value));
                continue;
            }
            let slot = match (is_rich, key.to_string().as_str()) {
                (false, "weight") => &mut weight,
                (false, "family") => &mut family,
                _ => {
                    let own = if is_rich {
                        ""
                    } else {
                        "`weight`, `family`, `cut`, "
                    };
                    return Err(Error::new(
                        key.span(),
                        format!(
                            "unknown `{label}` prop (expected `color`, `size`, {own}`align`, `max_lines`, `italic`, `underline`, `strikethrough`, `letter_spacing`, `selectable` or `no_wrap`)"
                        ),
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
                    quote!(#core::#ty::#p)
                }
                _ => quote!(#value),
            };
        }
        let color = match color {
            Some(color) => color,
            None => {
                let theme = self.need_theme(span, &format!("`{label}` without `color:`"))?;
                quote!((#theme).colors.text)
            }
        };
        let size = match size {
            Some(size) => size,
            None => {
                let theme = self.need_theme(span, &format!("`{label}` without `size:`"))?;
                quote!((#theme).type_scale.body)
            }
        };
        let arena = self.arena;
        let text = if is_rich {
            quote!(#core::rich_text(#arena, #content, #color, #size))
        } else {
            quote!(#core::text_with_family(
                #arena, #content, #color, #size, #weight, #family
            ))
        };
        // Each step takes the previous node as a `NodeId`, so bind it first; passing `arena`
        // twice in one call would borrow it mutably twice.
        let mut stmts = quote!(let __eay_text = #text;);
        if no_wrap {
            stmts.extend(quote!(let __eay_text = #core::text_no_wrap(#arena, __eay_text);));
        }
        if align.is_some()
            || max_lines.is_some()
            || cut.is_some()
            || italic.is_some()
            || underline.is_some()
            || strikethrough.is_some()
            || letter_spacing.is_some()
        {
            let align = align.unwrap_or_else(|| quote!(#core::TextAlign::Start));
            // `cut` alone means one line.
            let max_lines = max_lines.unwrap_or_else(|| match cut {
                Some(_) => quote!(::core::option::Option::Some(1)),
                None => quote!(::core::option::Option::None),
            });
            let cut = cut.unwrap_or_else(|| quote!(#core::TextCut::End));
            let italic = italic.unwrap_or_else(|| quote!(false));
            let underline = underline.unwrap_or_else(|| quote!(false));
            let strikethrough = strikethrough.unwrap_or_else(|| quote!(false));
            let letter_spacing = letter_spacing.unwrap_or_else(|| quote!(0.0));
            stmts.extend(quote!(let __eay_text = #core::text_style(
                #arena,
                __eay_text,
                #core::TextLayout {
                    align: #align,
                    max_lines: #max_lines,
                    cut: #cut,
                    italic: #italic,
                    underline: #underline,
                    strikethrough: #strikethrough,
                    letter_spacing: #letter_spacing,
                }
            );));
        }
        if let Some(sel) = selectable {
            let theme = self.need_theme(span, "`selectable`")?;
            stmts.extend(quote!(
                let __eay_text = if #sel {
                    #core::text_selectable(
                        #arena,
                        __eay_text,
                        (#theme).colors.accent.with_alpha(0.28),
                    )
                } else {
                    __eay_text
                };
            ));
        }
        Ok(quote!({
            #stmts
            __eay_text
        }))
    }

    /// Statements that push each item into the enclosing child list.
    fn items(&self, items: &[Item]) -> Result<TokenStream> {
        let list = children_ident();
        let mut out = TokenStream::new();
        for item in items {
            out.extend(match item {
                Item::Let(local) => quote!(#local),
                Item::Node(n) => {
                    let n = self.node(n)?;
                    quote!(#list.push(#n);)
                }
                Item::Spread(nodes) => quote!(#list.extend(#nodes);),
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
                Item::For {
                    pat,
                    iter,
                    key: None,
                    body,
                } => {
                    let body = self.items(body)?;
                    quote!(for #pat in #iter { #body })
                }
                Item::For {
                    pat,
                    iter,
                    key: Some(key),
                    body,
                } => {
                    // The closure takes the arena as a parameter so the body never borrows
                    // the outer arena twice. A plain `arena` identifier keeps its name, so
                    // `let` statements in the body can use it too.
                    let arena = self.arena;
                    let param: Ident = match arena {
                        Expr::Path(p) if p.qself.is_none() => match p.path.get_ident() {
                            Some(ident) => ident.clone(),
                            None => Ident::new("__eay_scope_arena", Span::mixed_site()),
                        },
                        _ => Ident::new("__eay_scope_arena", Span::mixed_site()),
                    };
                    let scoped_arena: Expr = syn::parse_quote!(#param);
                    let core = self.core;
                    let inner = Ctx {
                        core,
                        arena: &scoped_arena,
                        theme: self.theme,
                    };
                    let body = inner.items(body)?;
                    quote!(for #pat in #iter {
                        (#arena).scope(#key, |#param: &mut #core::UiArena| {
                            #body
                        });
                    })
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

/// `Center` → `<core>::TextAlign::Center`; other expressions pass through unchanged.
fn enum_or_expr(core: &Path, value: &Expr, ty: &str) -> TokenStream {
    let ty = Ident::new(ty, Span::mixed_site());
    match value {
        Expr::Path(p) if p.path.get_ident().is_some_and(is_upper) => {
            quote!(#core::#ty::#p)
        }
        _ => quote!(#value),
    }
}

/// `pat [if guard] => { body }`
fn arm_tokens(arm: &MatchArm, body: TokenStream) -> TokenStream {
    let pat = &arm.pat;
    let guard = arm.guard.as_ref().map(|g| quote!(if #g));
    quote!(#pat #guard => { #body })
}
