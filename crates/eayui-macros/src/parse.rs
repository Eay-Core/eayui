//! Parser for the Flutter-style widget tree accepted by `ui!`.

use syn::parse::{Parse, ParseStream};
use syn::{Expr, Ident, Pat, Path, Result, Token, braced, bracketed, parenthesized};

/// `arena, theme => Node`
pub struct UiInput {
    pub arena: Expr,
    pub theme: Expr,
    pub root: Node,
}

/// One tree position: a `Widget(...)` call or any Rust expression that is `UiMount`.
pub enum Node {
    Widget(Box<Widget>),
    Expr(Expr),
}

/// `Path(positional..., key: value, flag, child: Node, children: [Item...])`
pub struct Widget {
    pub path: Path,
    pub positional: Vec<Expr>,
    pub props: Vec<Prop>,
    pub child: Option<Node>,
    pub children: Option<Vec<Item>>,
}

/// `key: value`, or a bare `key` flag (`value == None`).
pub struct Prop {
    pub key: Ident,
    pub value: Option<Expr>,
}

/// One entry of a `children: [...]` list.
pub enum Item {
    Node(Node),
    If {
        cond: Box<Expr>,
        then: Vec<Item>,
        els: Option<Vec<Item>>,
    },
    For {
        pat: Box<Pat>,
        iter: Box<Expr>,
        body: Vec<Item>,
    },
}

/// Built-in `div()` shorthands; these take no positional args, so a bare ident is a flag.
pub const DIV_SHORTHANDS: [&str; 4] = ["Column", "Row", "Container", "SizedBox"];

impl Parse for UiInput {
    fn parse(input: ParseStream) -> Result<Self> {
        let arena = input.parse()?;
        input.parse::<Token![,]>()?;
        let theme = input.parse()?;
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
/// `make_row(arena, theme)`, `{ expr }`) is treated as a plain expression.
fn looks_like_widget(input: ParseStream) -> bool {
    let fork = input.fork();
    let Ok(path) = fork.call(Path::parse_mod_style) else {
        return false;
    };
    let upper = path.segments.last().is_some_and(|s| {
        s.ident
            .to_string()
            .starts_with(|c: char| c.is_ascii_uppercase())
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
            .is_some_and(|i| DIV_SHORTHANDS.iter().any(|s| i == s));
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
            widget.parse_arg(&content, is_div)?;
            if content.is_empty() {
                break;
            }
            content.parse::<Token![,]>()?;
        }
        Ok(widget)
    }
}

impl Widget {
    fn parse_arg(&mut self, input: ParseStream, is_div: bool) -> Result<()> {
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
                self.props.push(Prop {
                    key,
                    value: Some(value),
                });
            }
        } else if is_div && is_bare_ident(input) {
            let key = input.parse()?;
            self.props.push(Prop { key, value: None });
        } else {
            if !self.props.is_empty() || self.child.is_some() || self.children.is_some() {
                return Err(input.error("positional arguments must come before named ones"));
            }
            self.positional.push(input.parse()?);
        }
        Ok(())
    }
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
        let is_block = !matches!(item, Item::Node(_));
        items.push(item);
        if input.is_empty() {
            break;
        }
        // `if`/`for` blocks may omit the trailing comma, like statements.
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
        if input.peek(Token![if]) {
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
            let body = parse_block(input)?;
            Ok(Self::For { pat, iter, body })
        } else {
            Ok(Self::Node(input.parse()?))
        }
    }
}
