//! Layout shorthands `Expanded`, `Center`, `Padding` and `Spacer` (#227). Each one lowers to
//! plain `div()` calls, so no layout engine code is involved.

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::spanned::Spanned;
use syn::{Error, Ident, Result};

use super::Ctx;
use crate::parse::{Arg, Prop, Widget};

/// Bare-identifier widget names lowered by [`Ctx::layout_shorthand`].
pub const LAYOUT_SHORTHANDS: [&str; 4] = ["Expanded", "Center", "Padding", "Spacer"];

impl Ctx<'_> {
    /// Lowers one layout shorthand. `flex:` (on `Expanded` / `Spacer`, default `1.0`) sets the
    /// grow factor; every other prop is a normal `div()` prop.
    pub(super) fn layout_shorthand(&self, w: &Widget, name: &str) -> Result<TokenStream> {
        let span = w.path.span();
        let flexible = matches!(name, "Expanded" | "Spacer");
        let mut flex = None;
        let mut props: Vec<&Prop> = Vec::new();
        for prop in &w.props {
            if flexible && prop.key == "flex" {
                flex = Some(prop);
            } else {
                props.push(prop);
            }
        }
        let flex = match flex {
            None => quote!(1.0),
            Some(Prop {
                value: Some(Arg::Expr(e)),
                ..
            }) => quote!(#e),
            Some(prop) => {
                return Err(Error::new(
                    prop.key.span(),
                    "`flex` takes a plain number, e.g. `flex: 2.0`",
                ));
            }
        };

        let base = match (name, w.positional.as_slice()) {
            ("Padding", [Arg::Expr(insets)]) => quote! {
                ::eayui_core::div().padding(::eayui_core::EdgeInsets::from(#insets))
            },
            ("Padding", _) => {
                return Err(Error::new(
                    span,
                    "`Padding` takes one positional value: a number or `EdgeInsets`",
                ));
            }
            (_, []) => match name {
                // Grows along the parent and shrinks to zero, so long `no_wrap` text cannot
                // push its siblings out.
                "Expanded" => quote! {
                    ::eayui_core::div().col().items_stretch()
                        .grow(#flex).basis_0().min_w(0.0).min_h(0.0)
                },
                "Spacer" => quote! {
                    ::eayui_core::div().grow(#flex).basis_0().min_w(0.0).min_h(0.0)
                },
                _ => quote!(
                    ::eayui_core::div()
                        .w_full()
                        .h_full()
                        .items_center()
                        .justify_center()
                ),
            },
            _ => {
                return Err(Error::new(span, format!("`{name}` takes only named props")));
            }
        };

        if w.children.is_some() {
            return Err(Error::new(
                span,
                format!("`{name}` takes `child:`, not `children:`"),
            ));
        }

        let (arena, theme) = (self.arena, self.theme);
        let mut pre = TokenStream::new();
        let mut chain = Vec::new();
        for prop in props {
            chain.push(self.prop_call(prop, true, &mut pre)?);
        }
        if let Some(child) = &w.child {
            if name == "Spacer" {
                return Err(Error::new(span, "`Spacer` takes no child"));
            }
            let child = self.single(child)?;
            let id = Ident::new("__eay_child", Span::mixed_site());
            pre.extend(quote!(let #id = #child;));
            if name == "Expanded" {
                // The fill node grows down the `Expanded` column and stretches across it, so
                // `child:` covers both axes of the box.
                pre.extend(quote! {
                    let #id = ::eayui_core::UiMount::mount(
                        ::eayui_core::div().col().items_stretch()
                            .grow(1.0).basis_0().min_w(0.0).min_h(0.0).child(#id),
                        #arena,
                        #theme,
                    );
                });
            }
            chain.push(quote!(.child(#id)));
        }

        Ok(quote! {{
            #pre
            ::eayui_core::UiMount::mount(#base #(#chain)*, #arena, #theme)
        }})
    }
}
