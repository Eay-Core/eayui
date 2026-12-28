//! Parser for the Flutter-style widget tree accepted by `ui!`.

use syn::parse::{Parse, ParseStream};
use syn::{
    Expr, Ident, Local, Pat, Path, Result, Stmt, Token, braced, bracketed, parenthesized, token,
};

/// `core_path; arena, theme => Item`, used by umbrella crate wrappers (`eayui::ui!`).
pub struct ScopedUiInput {
    pub core: Path,
    pub inner: UiInput,
}

impl Parse for ScopedUiInput {
    fn parse(input: ParseStream) -> Result<Self> {
        let core = input.parse()?;
        let _: Token![;] = input.parse()?;
        let inner = input.parse()?;
        Ok(Self { core, inner })
    }
}

/// `arena, theme => Item`, or `arena => Item` for a tree without themed widgets (a root `if` / `match` must yield exactly one widget per branch).
pub struct UiInput {
    pub arena: Expr,
    pub theme: Option<Expr>,
    pub root: Item,
}

/// One tree position: a `Widget(...)` call or any Rust expression that is `UiMount`.
pub enum Node {
    Widget(Box<Widget>),
    Expr(Expr),
}

/// `Path(positional..., key: value, flag, child: Item, children: [Item...])`.
pub struct Widget {
    pub path: Path,
    pub positional: Vec<Arg>,
    pub props: Vec<Entry>,
    pub child: Option<Item>,
    pub children: Option<Vec<Item>>,
}

/// One entry of a widget's named part.
pub enum Entry {
    Prop(Prop),
    If(IfProps),
}

/// `if cond { props } else { props }`: props that depend on a condition.
pub struct IfProps {
    pub cond: Expr,
    pub then: Vec<Entry>,
    pub els: Vec<Entry>,
}

/// `key: value`, or a bare `key` flag (`value == None`).
pub struct Prop {
    pub key: Ident,
    pub value: Option<Arg>,
}

/// A positional argument or prop value. Widgets (and `[..]` lists containing a widget)
/// are mounted first and passed as `NodeId` / `[NodeId; N]`.
pub enum Arg {
    Expr(Expr),
    Widget(Box<Widget>),
    List(Vec<Node>),
}

/// One entry of a `children: [...]` list.
pub enum Item {
    Node(Node),
    /// `..nodes` — every node of an iterator of `NodeId`s.
    Spread(Box<Expr>),
    /// `let pat = expr;` — scoped to the rest of the enclosing list.
    Let(Box<Local>),
    If {
        cond: Box<Expr>,
        then: Vec<Item>,
        els: Option<Vec<Item>>,
    },
    For {
        pat: Box<Pat>,
        iter: Box<Expr>,
        /// Optional `key expr` clause: each item's body runs in `arena.scope(expr, ..)`.
        key: Option<Box<Expr>>,
        body: Vec<Item>,
    },
    Match {
        expr: Box<Expr>,
        arms: Vec<MatchArm>,
    },
}

/// `pat [if guard] => { items }` or `pat [if guard] => item,`
pub struct MatchArm {
    pub pat: Pat,
    pub guard: Option<Expr>,
    pub body: Vec<Item>,
}

const PRELUDE_VARIANTS: [&str; 3] = ["Some", "Ok", "Err"];

/// Layout shorthands without positional args.
const NAMED_ONLY: [&str; 3] = ["Expanded", "Center", "Spacer"];

/// Built-in `div()` shorthands; these take no positional args, so a bare ident is a flag.
pub const DIV_SHORTHANDS: [&str; 5] = ["Column", "Row", "Container", "SizedBox", "Grid"];

impl Parse for UiInput {
    fn parse(input: ParseStream) -> Result<Self> {
        let arena = input.parse()?;
        let theme = match input.parse::<Option<Token![,]>>()? {
            Some(_) => Some(input.parse()?),
            None => None,
        };
        input.parse::<Token![=>]>()?;
        let root = input.parse()?;
        input.parse::<Option<Token![,]>>()?;
        Ok(Self { arena, theme, root })
    }
}

impl Parse for Node {
    fn parse(input: ParseStream) -> Result<Self> {
        if looks_like_widget(input) {
            Ok(Self::Widget(Box::new(input.parse()?)))
        } else {
            Ok(Self::Expr(input.parse()?))
        }
    }
}

/// `UpperPath(...)` followed by `,` or end of input. Anything else (e.g. `Foo(x).bar()`,
/// `make_row(arena, theme)`, `{ expr }`) is treated as a plain expression, and so is
/// `Type::Variant(..)`: a path whose parent segment is capitalised names an enum
/// variant or associated function (`Msg::SelectRow(7)`), not a widget in a module.
fn looks_like_widget(input: ParseStream) -> bool {
    let fork = input.fork();
    let Ok(path) = fork.call(Path::parse_mod_style) else {
        return false;
    };
    let capitalised = |ident: &Ident| {
        ident
            .to_string()
            .starts_with(|c: char| c.is_ascii_uppercase())
    };
    if path
        .segments
        .iter()
        .rev()
        .nth(1)
        .is_some_and(|s| capitalised(&s.ident))
    {
        return false;
    }
    // Prelude tuple variants are values, never widgets.
    let upper = path.segments.last().is_some_and(|s| {
        let name = s.ident.to_string();
        name.starts_with(|c: char| c.is_ascii_uppercase()) && !PRELUDE_VARIANTS.contains(&&*name)
    });
    let paren = (|| -> Result<()> {
        let _content;
        parenthesized!(_content in fork);
        Ok(())
    })();
    upper && paren.is_ok() && (fork.is_empty() || fork.peek(Token![,]))
}

impl Parse for Widget {
    fn parse(input: ParseStream) -> Result<Self> {
        let path: Path = input.call(Path::parse_mod_style)?;
        let is_div = path
            .get_ident()
            .is_some_and(|i| DIV_SHORTHANDS.iter().chain(&NAMED_ONLY).any(|s| i == s));
        let is_text = path.get_ident().is_some_and(|i| i == "Text");
        let content;
        parenthesized!(content in input);
        let mut widget = Self {
            path,
            positional: Vec::new(),
            props: Vec::new(),
            child: None,
            children: None,
        };
        while !content.is_empty() {
            widget.parse_arg(&content, is_div, is_text)?;
            if content.is_empty() {
                break;
            }
            // `if cond { .. }` may leave out its comma, like a statement.
            if matches!(widget.props.last(), Some(Entry::If(_))) {
                content.parse::<Option<Token![,]>>()?;
            } else {
                content.parse::<Token![,]>()?;
            }
        }
        Ok(widget)
    }
}

impl Widget {
    fn parse_arg(&mut self, input: ParseStream, is_div: bool, is_text: bool) -> Result<()> {
        let named = input.peek(Ident) && input.peek2(Token![:]) && !input.peek2(Token![::]);
        if named {
            let key: Ident = input.parse()?;
            input.parse::<Token![:]>()?;
            if key == "child" {
                no_dup(&key, self.child.is_some())?;
                self.child = Some(input.parse()?);
            } else if key == "children" {
                no_dup(&key, self.children.is_some())?;
                let list;
                bracketed!(list in input);
                self.children = Some(parse_items(&list)?);
            } else {
                let value = input.parse()?;
                self.props.push(Entry::Prop(Prop {
                    key,
                    value: Some(value),
                }));
            }
        } else if input.peek(Token![if]) && !is_text && (is_div || !self.props.is_empty()) {
            // Before the first named prop of a component this is a positional argument.
            self.props.push(Entry::If(input.parse()?));
        } else if (is_div || !self.props.is_empty() || (is_text && !self.positional.is_empty()))
            && is_bare_ident(input)
        {
            // On a component a bare name before the first `key: value` is a positional argument.
            let key = input.parse()?;
            self.props.push(Entry::Prop(Prop { key, value: None }));
        } else {
            if !self.props.is_empty() || self.child.is_some() || self.children.is_some() {
                return Err(input.error("positional arguments must come before named ones"));
            }
            self.positional.push(input.parse()?);
        }
        Ok(())
    }
}

impl Parse for IfProps {
    fn parse(input: ParseStream) -> Result<Self> {
        input.parse::<Token![if]>()?;
        let cond = input.call(Expr::parse_without_eager_brace)?;
        let then = parse_prop_block(input)?;
        let els = if input.parse::<Option<Token![else]>>()?.is_none() {
            Vec::new()
        } else if input.peek(Token![if]) {
            vec![Entry::If(input.parse()?)]
        } else {
            parse_prop_block(input)?
        };
        Ok(Self { cond, then, els })
    }
}

/// `{ key: value, flag, if cond { .. } }`
fn parse_prop_block(input: ParseStream) -> Result<Vec<Entry>> {
    let body;
    braced!(body in input);
    let mut entries = Vec::new();
    while !body.is_empty() {
        if body.peek(Token![if]) {
            entries.push(Entry::If(body.parse()?));
            body.parse::<Option<Token![,]>>()?;
            continue;
        }
        let key: Ident = body.parse()?;
        if key == "child" || key == "children" {
            return Err(syn::Error::new(
                key.span(),
                format!(
                    "`{key}` cannot depend on a condition here; use `if` inside `children: [...]`"
                ),
            ));
        }
        let value = match body.parse::<Option<Token![:]>>()? {
            Some(_) => Some(body.parse()?),
            None => None,
        };
        entries.push(Entry::Prop(Prop { key, value }));
        if !body.is_empty() {
            body.parse::<Token![,]>()?;
        }
    }
    Ok(entries)
}

impl Parse for Arg {
    fn parse(input: ParseStream) -> Result<Self> {
        if looks_like_widget(input) {
            Ok(Self::Widget(Box::new(input.parse()?)))
        } else if list_has_widget(input) {
            let content;
            bracketed!(content in input);
            let nodes = content.parse_terminated(Node::parse, Token![,])?;
            Ok(Self::List(nodes.into_iter().collect()))
        } else {
            Ok(Self::Expr(input.parse()?))
        }
    }
}

/// `[..]` whose elements include at least one `Widget(..)`. Plain data arrays such as
/// `[SidebarItem::new(..)]` stay ordinary expressions.
fn list_has_widget(input: ParseStream) -> bool {
    let fork = input.fork();
    let scan = || -> Result<bool> {
        let content;
        bracketed!(content in fork);
        while !content.is_empty() {
            if looks_like_widget(&content) {
                return Ok(true);
            }
            content.parse::<Node>()?;
            if !content.is_empty() {
                content.parse::<Token![,]>()?;
            }
        }
        Ok(false)
    };
    scan().unwrap_or(false)
}

fn no_dup(key: &Ident, seen: bool) -> Result<()> {
    if seen {
        Err(syn::Error::new(key.span(), format!("duplicate `{key}`")))
    } else {
        Ok(())
    }
}

fn is_bare_ident(input: ParseStream) -> bool {
    let fork = input.fork();
    fork.parse::<Ident>().is_ok() && (fork.is_empty() || fork.peek(Token![,]))
}

fn parse_items(input: ParseStream) -> Result<Vec<Item>> {
    let mut items = Vec::new();
    while !input.is_empty() {
        let item: Item = input.parse()?;
        let is_block = !matches!(item, Item::Node(_) | Item::Spread(_));
        items.push(item);
        if input.is_empty() {
            break;
        }
        // `if`/`for`/`match` blocks may omit the trailing comma, like statements.
        if is_block {
            input.parse::<Option<Token![,]>>()?;
        } else {
            input.parse::<Token![,]>()?;
        }
    }
    Ok(items)
}

fn parse_block(input: ParseStream) -> Result<Vec<Item>> {
    let body;
    braced!(body in input);
    parse_items(&body)
}

impl Parse for Item {
    fn parse(input: ParseStream) -> Result<Self> {
        if input.peek(Token![let]) {
            match input.parse()? {
                Stmt::Local(local) => Ok(Self::Let(Box::new(local))),
                other => Err(syn::Error::new_spanned(other, "expected `let pat = expr;`")),
            }
        } else if input.peek(Token![..]) {
            input.parse::<Token![..]>()?;
            Ok(Self::Spread(Box::new(input.parse()?)))
        } else if input.peek(Token![if]) {
            input.parse::<Token![if]>()?;
            let cond = Box::new(input.call(Expr::parse_without_eager_brace)?);
            let then = parse_block(input)?;
            let els = if input.parse::<Option<Token![else]>>()?.is_some() {
                if input.peek(Token![if]) {
                    Some(vec![input.parse()?])
                } else {
                    Some(parse_block(input)?)
                }
            } else {
                None
            };
            Ok(Self::If { cond, then, els })
        } else if input.peek(Token![for]) {
            input.parse::<Token![for]>()?;
            let pat = Box::new(input.call(Pat::parse_multi_with_leading_vert)?);
            input.parse::<Token![in]>()?;
            let iter = Box::new(input.call(Expr::parse_without_eager_brace)?);
            let is_key = input.peek(syn::Ident) && input.fork().parse::<syn::Ident>()? == "key";
            let key = if is_key {
                input.parse::<syn::Ident>()?;
                Some(Box::new(input.call(Expr::parse_without_eager_brace)?))
            } else {
                None
            };
            let body = parse_block(input)?;
            Ok(Self::For {
                pat,
                iter,
                key,
                body,
            })
        } else if input.peek(Token![match]) {
            input.parse::<Token![match]>()?;
            let expr = Box::new(input.call(Expr::parse_without_eager_brace)?);
            let content;
            braced!(content in input);
            let mut arms = Vec::new();
            while !content.is_empty() {
                let pat = content.call(Pat::parse_multi_with_leading_vert)?;
                let guard = match content.parse::<Option<Token![if]>>()? {
                    Some(_) => Some(content.parse()?),
                    None => None,
                };
                content.parse::<Token![=>]>()?;
                let body = if content.peek(token::Brace) {
                    parse_block(&content)?
                } else {
                    vec![content.parse()?]
                };
                content.parse::<Option<Token![,]>>()?;
                arms.push(MatchArm { pat, guard, body });
            }
            Ok(Self::Match { expr, arms })
        } else {
            Ok(Self::Node(input.parse()?))
        }
    }
}
