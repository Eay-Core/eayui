use super::*;
use eayui_core::{EayTheme, UiArena, div};

#[test]
fn parse_markdown_should_parse_headings_lists_code_quotes_and_tables() {
    let md = "\
# Typeset

A prose paragraph with **bold** and `inline`.

---

## Features

- **First.** Fits its container.
- **Second.** Uses theme tokens.

> Rhythm comes from three controls.

```rust
let cfg = TypesetConfig::docs();
```

| Feature | Typeset |
| --- | --- |
| Sizing | Relative |
| Streaming | Append-stable |
";
    let blocks = parse_markdown(md);
    assert!(matches!(blocks[0], TypesetBlock::Heading { level: 1, .. }));
    assert!(matches!(blocks[1], TypesetBlock::Paragraph(_)));
    assert!(matches!(blocks[2], TypesetBlock::Rule));
    assert!(matches!(blocks[3], TypesetBlock::Heading { level: 2, .. }));
    assert!(matches!(blocks[4], TypesetBlock::UnorderedList(ref v) if v.len() == 2));
    assert!(matches!(blocks[5], TypesetBlock::Blockquote(_)));
    assert!(
        matches!(blocks[6], TypesetBlock::CodeBlock { ref lang, .. } if lang.as_deref() == Some("rust"))
    );
    assert!(
        matches!(blocks[7], TypesetBlock::Table { ref headers, ref rows } if headers.len() == 2 && rows.len() == 2)
    );
}

#[test]
fn typeset_config_should_derive_heading_scale_and_rhythm_from_three_controls() {
    let docs = TypesetConfig::docs();
    let large = TypesetConfig::large();
    assert!(docs.heading_size(1) > docs.heading_size(2));
    assert!(docs.heading_size(2) > docs.heading_size(3));
    assert!(large.block_gap() > docs.block_gap());
    assert!(
        docs.rust_preset_code("typeset_docs")
            .contains("TypesetConfig::docs()")
    );
}

#[test]
fn typeset_should_preserve_not_typeset_escape_hatch_node() {
    let mut arena = UiArena::default();
    let theme = EayTheme::dark();
    let custom = div().w(120.0).h(40.0).build(&mut arena);
    let root = Typeset::markdown("Hello world.")
        .not_typeset(custom)
        .build(&mut arena, &theme);
    assert!(arena.nodes[root].children.contains(&custom));
}
