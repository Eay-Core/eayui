use eayui_core::{EayTheme, FontWeight, NodeId, Rgba, UiArena, div, text_mono, text_with_family};

use super::inline::render_inline_prose;
use super::{TypesetBlock, TypesetConfig, TypesetPreset, parse_markdown};
use crate::BORDER_W;
use crate::icons::{Icon, IconKind};

/// Per-instance style overrides for [`Typeset`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TypesetStyle {
    /// Override heading foreground colour.
    pub heading_fg: Option<Rgba>,
    /// Override body paragraph foreground colour.
    pub body_fg: Option<Rgba>,
    /// Override muted text colour (captions, blockquotes, table headers).
    pub muted_fg: Option<Rgba>,
    /// Override fenced code block surface fill.
    pub code_bg: Option<Rgba>,
    /// Override blockquote left accent bar colour.
    pub quote_border: Option<Rgba>,
    /// Override divider and table rule colour.
    pub border: Option<Rgba>,
}

/// Resolved visual tokens for [`Typeset`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedTypesetStyle {
    /// Heading text colour.
    pub heading_fg: Rgba,
    /// Body prose text colour.
    pub body_fg: Rgba,
    /// Muted prose text colour.
    pub muted_fg: Rgba,
    /// Code block background surface.
    pub code_bg: Rgba,
    /// Blockquote accent rail colour.
    pub quote_border: Rgba,
    /// Rule and table hairline colour.
    pub border: Rgba,
}

/// Resolves [`TypesetStyle`] overrides against the active [`EayTheme`].
#[must_use]
pub fn resolve_typeset_style(theme: &EayTheme, overrides: TypesetStyle) -> ResolvedTypesetStyle {
    let c = &theme.colors;
    ResolvedTypesetStyle {
        heading_fg: overrides.heading_fg.unwrap_or(c.text),
        body_fg: overrides.body_fg.unwrap_or(c.text_secondary),
        muted_fg: overrides.muted_fg.unwrap_or(c.text_muted),
        code_bg: overrides.code_bg.unwrap_or(c.surface),
        quote_border: overrides.quote_border.unwrap_or(c.border_strong),
        border: overrides.border.unwrap_or(c.border),
    }
}

/// Pure Rust typographic container styling Markdown or structured [`TypesetBlock`]s
/// from three rhythm controls (`size`, `leading`, `flow`) and your active [`EayTheme`].
#[derive(Debug, Clone)]
pub struct Typeset {
    blocks: Vec<TypesetBlock>,
    config: TypesetConfig,
    style: TypesetStyle,
}

impl Typeset {
    /// Creates a [`Typeset`] container from raw Markdown source.
    #[must_use]
    pub fn markdown(src: &str) -> Self {
        Self {
            blocks: parse_markdown(src),
            config: TypesetConfig::docs(),
            style: TypesetStyle::default(),
        }
    }

    /// Creates a [`Typeset`] container from pre-built [`TypesetBlock`] items.
    #[must_use]
    pub fn blocks(blocks: impl IntoIterator<Item = TypesetBlock>) -> Self {
        Self {
            blocks: blocks.into_iter().collect(),
            config: TypesetConfig::docs(),
            style: TypesetStyle::default(),
        }
    }

    /// Applies a named [`TypesetPreset`] (`Docs`, `Chat`, `Reading`, `Compact`, `Large`).
    #[must_use]
    pub fn preset(mut self, preset: TypesetPreset) -> Self {
        self.config = preset.config();
        self
    }

    /// Applies a custom [`TypesetConfig`].
    #[must_use]
    pub fn config(mut self, config: TypesetConfig) -> Self {
        self.config = config;
        self
    }

    /// Overrides the base font `size` in logical pixels.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.config = self.config.with_size(size);
        self
    }

    /// Overrides the `leading` rhythm multiplier.
    #[must_use]
    pub fn leading(mut self, leading: f32) -> Self {
        self.config = self.config.with_leading(leading);
        self
    }

    /// Overrides the `flow` vertical spacing in `em`.
    #[must_use]
    pub fn flow(mut self, flow: f32) -> Self {
        self.config = self.config.with_flow(flow);
        self
    }

    /// Sets an optional maximum reading measure (`max_w`) in logical pixels.
    #[must_use]
    pub fn measure(mut self, measure: Option<f32>) -> Self {
        self.config = self.config.with_measure(measure);
        self
    }

    /// Appends an untouched [`NodeId`] using the `not-typeset` opt-out escape hatch.
    #[must_use]
    pub fn not_typeset(mut self, node: NodeId) -> Self {
        self.blocks.push(TypesetBlock::NotTypeset(node));
        self
    }

    /// Appends an additional [`TypesetBlock`].
    #[must_use]
    pub fn push_block(mut self, block: TypesetBlock) -> Self {
        self.blocks.push(block);
        self
    }

    /// Applies per-instance colour overrides.
    #[must_use]
    pub fn style(mut self, style: TypesetStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the append-stable typographic node tree into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_typeset_style(theme, self.style);
        let cfg = self.config;
        let base_size = cfg.size.clamp(11.0, 26.0);
        let lead_pad = cfg.leading_pad();
        let mut children = Vec::with_capacity(self.blocks.len() * 2);
        let mut prev_was_heading = false;

        for (idx, block) in self.blocks.into_iter().enumerate() {
            // Unidirectional top-only rhythm spacer: appending a new block NEVER mutates
            // the margin, border, or layout of any block rendered before it.
            if idx > 0 {
                let top_space = match &block {
                    TypesetBlock::Heading { level, .. } => cfg.heading_gap_before(*level),
                    TypesetBlock::Rule => cfg.block_gap() * 1.25,
                    _ if prev_was_heading => cfg.gap_after_heading(),
                    _ => cfg.block_gap(),
                };
                children.push(div().w_full().h(top_space).build(arena));
            }

            let is_heading = matches!(block, TypesetBlock::Heading { .. });
            let node = match block {
                TypesetBlock::Heading {
                    level,
                    text: content,
                } => {
                    let h_size = cfg.heading_size(level);
                    let weight = match level {
                        1 => FontWeight::Bold,
                        2 => FontWeight::SemiBold,
                        _ => FontWeight::Medium,
                    };
                    let txt = text_with_family(
                        arena,
                        content,
                        s.heading_fg,
                        h_size,
                        weight,
                        cfg.heading_family,
                    );
                    if level == 1 || level == 2 {
                        let underline = div()
                            .w_full()
                            .h(BORDER_W)
                            .bg(if level == 1 {
                                s.border.with_alpha(0.9)
                            } else {
                                s.border.with_alpha(0.65)
                            })
                            .build(arena);
                        div()
                            .col()
                            .w_full()
                            .gap((base_size * 0.42).max(6.0))
                            .children([txt, underline])
                            .build(arena)
                    } else {
                        div().col().w_full().child(txt).build(arena)
                    }
                }
                TypesetBlock::Paragraph(content) => {
                    let body = render_inline_prose(
                        arena,
                        theme,
                        s,
                        &content,
                        s.body_fg,
                        base_size,
                        cfg.body_family,
                        false,
                    );
                    div().col().w_full().py(lead_pad).child(body).build(arena)
                }
                TypesetBlock::CodeBlock { lang, code } => {
                    let mut block = crate::CodeBlock::new(code).line_numbers(true);
                    if let Some(lang_tag) = lang {
                        block = block.language(lang_tag);
                    }
                    block
                        .style(crate::CodeBlockStyle {
                            bg: Some(s.code_bg),
                            border: Some(s.border),
                            ..Default::default()
                        })
                        .build(arena, theme)
                }
                TypesetBlock::UnorderedList(items) => {
                    let indent = cfg.list_indent();
                    let item_gap = (cfg.block_gap() * 0.45 + lead_pad).max(5.0);
                    let rows: Vec<NodeId> = items
                        .into_iter()
                        .map(|raw| {
                            let task_state = if let Some(rest) = raw
                                .strip_prefix("[x] ")
                                .or_else(|| raw.strip_prefix("[X] "))
                            {
                                Some((true, rest))
                            } else {
                                raw.strip_prefix("[ ] ").map(|rest| (false, rest))
                            };

                            if let Some((checked, task_text)) = task_state {
                                let box_sz = (base_size * 1.05).clamp(14.0, 18.0);
                                let chk = if checked {
                                    div()
                                        .row()
                                        .w(box_sz)
                                        .h(box_sz)
                                        .shrink_0()
                                        .items_center()
                                        .justify_center()
                                        .rounded(4.0)
                                        .bg(theme.colors.accent)
                                        .child(
                                            Icon::new(IconKind::Check)
                                                .size((box_sz - 4.0).max(10.0))
                                                .color(theme.colors.on_accent)
                                                .build(arena, theme),
                                        )
                                        .build(arena)
                                } else {
                                    div()
                                        .w(box_sz)
                                        .h(box_sz)
                                        .shrink_0()
                                        .rounded(4.0)
                                        .bg(theme.colors.canvas)
                                        .border(1.2, theme.colors.border_strong)
                                        .build(arena)
                                };
                                let marker = div()
                                    .row()
                                    .w((indent + 4.0).max(22.0))
                                    .shrink_0()
                                    .pt(2.0)
                                    .items_center()
                                    .child(chk)
                                    .build(arena);
                                let body = render_inline_prose(
                                    arena,
                                    theme,
                                    s,
                                    task_text,
                                    if checked { s.muted_fg } else { s.body_fg },
                                    base_size,
                                    cfg.body_family,
                                    checked,
                                );
                                let content_node =
                                    div().col().grow(1.0).min_w(0.0).child(body).build(arena);
                                return div()
                                    .row()
                                    .w_full()
                                    .items_start()
                                    .children([marker, content_node])
                                    .build(arena);
                            }

                            let bullet = div()
                                .row()
                                .w(indent)
                                .shrink_0()
                                .items_center()
                                .child(text_with_family(
                                    arena,
                                    "•",
                                    theme.colors.accent,
                                    base_size,
                                    FontWeight::Bold,
                                    cfg.body_family,
                                ))
                                .build(arena);
                            let body = render_inline_prose(
                                arena,
                                theme,
                                s,
                                &raw,
                                s.body_fg,
                                base_size,
                                cfg.body_family,
                                false,
                            );
                            let content_node =
                                div().col().grow(1.0).min_w(0.0).child(body).build(arena);
                            div()
                                .row()
                                .w_full()
                                .items_start()
                                .children([bullet, content_node])
                                .build(arena)
                        })
                        .collect();
                    div()
                        .col()
                        .w_full()
                        .gap(item_gap)
                        .children(rows)
                        .build(arena)
                }
                TypesetBlock::OrderedList(items) => {
                    let indent = (cfg.list_indent() + 6.0).max(22.0);
                    let item_gap = (cfg.block_gap() * 0.45 + lead_pad).max(5.0);
                    let rows: Vec<NodeId> = items
                        .into_iter()
                        .enumerate()
                        .map(|(n, raw)| {
                            let num = div()
                                .row()
                                .w(indent)
                                .shrink_0()
                                .child(text_mono(
                                    arena,
                                    format!("{}.", n + 1),
                                    s.muted_fg,
                                    (base_size * 0.9).max(11.0),
                                ))
                                .build(arena);
                            let inner = render_inline_prose(
                                arena,
                                theme,
                                s,
                                &raw,
                                s.body_fg,
                                base_size,
                                cfg.body_family,
                                false,
                            );
                            let body = div().col().grow(1.0).min_w(0.0).child(inner).build(arena);
                            div()
                                .row()
                                .w_full()
                                .items_start()
                                .children([num, body])
                                .build(arena)
                        })
                        .collect();
                    div()
                        .col()
                        .w_full()
                        .gap(item_gap)
                        .children(rows)
                        .build(arena)
                }
                TypesetBlock::Blockquote(content) => {
                    let rail = div()
                        .w(3.0)
                        .shrink_0()
                        .bg(theme.colors.accent)
                        .rounded(2.0)
                        .build(arena);
                    let body = render_inline_prose(
                        arena,
                        theme,
                        s,
                        &content,
                        s.body_fg,
                        base_size,
                        cfg.body_family,
                        false,
                    );
                    let txt = div()
                        .col()
                        .grow(1.0)
                        .min_w(0.0)
                        .py(lead_pad.max(2.0))
                        .child(body)
                        .build(arena);
                    div()
                        .row()
                        .w_full()
                        .gap(theme.space.md)
                        .px(theme.space.sm)
                        .py(6.0)
                        .bg(theme.colors.elevated.with_alpha(0.55))
                        .rounded(theme.radius.sm)
                        .children([rail, txt])
                        .build(arena)
                }
                TypesetBlock::Rule => div().w_full().h(BORDER_W).bg(s.border).build(arena),
                TypesetBlock::Table { headers, rows } => {
                    let cell_size = (base_size * 0.9).clamp(11.0, 18.0);
                    let cell_py = (6.0 + lead_pad * 0.5).round();
                    // Each row is its own flex row, so all must share these widths to line up.
                    let widths: Vec<f32> = (0..headers.len())
                        .map(|i| {
                            let cells = rows.iter().filter_map(|r| r.get(i)).chain(headers.get(i));
                            let longest = cells.map(|c| c.chars().count()).max().unwrap_or(0);
                            longest.clamp(8, 40) as f32 + 4.0
                        })
                        .collect();
                    let header_cells: Vec<NodeId> = headers
                        .into_iter()
                        .enumerate()
                        .map(|(col_idx, h)| {
                            div()
                                .col()
                                .grow(widths[col_idx])
                                .basis_0()
                                .min_w(0.0)
                                .px(theme.space.sm)
                                .py(cell_py)
                                .child(text_with_family(
                                    arena,
                                    h,
                                    s.heading_fg,
                                    cell_size,
                                    FontWeight::SemiBold,
                                    cfg.body_family,
                                ))
                                .build(arena)
                        })
                        .collect();
                    let hdr_row = div()
                        .row()
                        .w_full()
                        .bg(theme.colors.elevated)
                        .children(header_cells)
                        .build(arena);

                    let mut table_rows = vec![hdr_row];
                    // Append-stable: each newly added row brings its own top hairline divider
                    // so earlier rows never restyle when rows stream in.
                    for row in rows {
                        table_rows.push(div().w_full().h(BORDER_W).bg(s.border).build(arena));
                        let cells: Vec<NodeId> = row
                            .into_iter()
                            .enumerate()
                            .map(|(col_idx, val)| {
                                let weight = if col_idx == 0 {
                                    FontWeight::Medium
                                } else {
                                    FontWeight::Regular
                                };
                                let fg = if col_idx == 0 {
                                    s.heading_fg
                                } else {
                                    s.body_fg
                                };
                                let cell_body = render_inline_prose(
                                    arena,
                                    theme,
                                    s,
                                    &val,
                                    fg,
                                    cell_size,
                                    cfg.body_family,
                                    false,
                                );
                                let _ = weight;
                                div()
                                    .col()
                                    .grow(widths.get(col_idx).copied().unwrap_or(12.0))
                                    .basis_0()
                                    .min_w(0.0)
                                    .px(theme.space.sm)
                                    .py(cell_py)
                                    .child(cell_body)
                                    .build(arena)
                            })
                            .collect();
                        table_rows.push(div().row().w_full().children(cells).build(arena));
                    }

                    div()
                        .col()
                        .w_full()
                        .bg(s.code_bg)
                        .border(BORDER_W, s.border)
                        .rounded(theme.radius.md)
                        .clip()
                        .children(table_rows)
                        .build(arena)
                }
                TypesetBlock::NotTypeset(node_id) => node_id,
            };

            children.push(node);
            prev_was_heading = is_heading;
        }

        let mut container = div().col().w_full().children(children);
        if let Some(max_w) = cfg.measure {
            container = container.max_w(max_w);
        }
        container.build(arena)
    }
}
