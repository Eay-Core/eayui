//! Pure Rust GPU typographic rhythm & Markdown rendering system inspired by `shadcn/typeset`.
//!
//! Distills document, article, and streaming chat typography into three rhythm
//! controls — `size`, `leading`, and `flow` — plus optional `measure` width and
//! theme-native token inheritance. Spacing flows strictly top-down so appending
//! new streaming blocks never restyles previously rendered blocks.

use eayui_core::{
    EayTheme, FontFamily, FontWeight, NodeId, Rgba, UiArena, div, text_mono, text_with_family,
};

use crate::BORDER_W;

/// Built-in typographic rhythm presets for common reading contexts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TypesetPreset {
    /// Balanced documentation rhythm (`15px`, `1.75` leading, `1.25em` flow).
    #[default]
    Docs,
    /// Tight, append-stable rhythm tailored for streaming chat bubbles.
    Chat,
    /// Roomy editorial rhythm for long-form articles and blog posts.
    Reading,
    /// Compact technical prose for dense dashboards and side panels.
    Compact,
    /// Accessibility-friendly large-print preset with generous vertical rhythm.
    Large,
}

impl TypesetPreset {
    /// All built-in presets in display order.
    pub const ALL: [Self; 5] = [
        Self::Docs,
        Self::Chat,
        Self::Reading,
        Self::Compact,
        Self::Large,
    ];

    /// Human-readable display label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Docs => "Docs",
            Self::Chat => "Chat",
            Self::Reading => "Reading",
            Self::Compact => "Compact",
            Self::Large => "Large",
        }
    }

    /// Preset identifier slug (e.g. `"docs"`, `"chat"`).
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Docs => "docs",
            Self::Chat => "chat",
            Self::Reading => "reading",
            Self::Compact => "compact",
            Self::Large => "large",
        }
    }

    /// Resolves this preset into a concrete [`TypesetConfig`].
    #[must_use]
    pub const fn config(self) -> TypesetConfig {
        match self {
            Self::Docs => TypesetConfig::docs(),
            Self::Chat => TypesetConfig::chat(),
            Self::Reading => TypesetConfig::reading(),
            Self::Compact => TypesetConfig::compact(),
            Self::Large => TypesetConfig::large(),
        }
    }
}

/// Core typographic rhythm configuration driven by three primary controls:
/// `size` (base font size), `leading` (line-height rhythm), and `flow` (block spacing in `em`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TypesetConfig {
    /// Base body font size in logical pixels (`11.0..=26.0`).
    pub size: f32,
    /// Line-height rhythm multiplier (`1.2..=2.4`).
    pub leading: f32,
    /// Space between blocks in `em` relative to `size` (`0.6..=2.5`).
    pub flow: f32,
    /// Font family for body paragraphs, lists, and tables.
    pub body_family: FontFamily,
    /// Font family for `H1`–`H4` headings.
    pub heading_family: FontFamily,
    /// Font family for fenced code blocks.
    pub mono_family: FontFamily,
    /// Optional reading measure (`max_w`) in logical pixels (`None` = fluid container width).
    pub measure: Option<f32>,
}

impl Default for TypesetConfig {
    fn default() -> Self {
        Self::docs()
    }
}

impl TypesetConfig {
    /// Balanced documentation preset (`15px` / `1.75` / `1.25em`).
    #[must_use]
    pub const fn docs() -> Self {
        Self {
            size: 15.0,
            leading: 1.75,
            flow: 1.25,
            body_family: FontFamily::Sans,
            heading_family: FontFamily::Sans,
            mono_family: FontFamily::Mono,
            measure: None,
        }
    }

    /// Compact streaming chat preset (`14px` / `1.60` / `0.95em`).
    #[must_use]
    pub const fn chat() -> Self {
        Self {
            size: 14.0,
            leading: 1.6,
            flow: 0.95,
            body_family: FontFamily::Sans,
            heading_family: FontFamily::Sans,
            mono_family: FontFamily::Mono,
            measure: None,
        }
    }

    /// Roomy editorial reading preset (`18px` / `1.90` / `1.75em`).
    #[must_use]
    pub const fn reading() -> Self {
        Self {
            size: 18.0,
            leading: 1.9,
            flow: 1.75,
            body_family: FontFamily::Sans,
            heading_family: FontFamily::Sans,
            mono_family: FontFamily::Mono,
            measure: Some(680.0),
        }
    }

    /// Dense technical UI prose preset (`13.5px` / `1.55` / `0.90em`).
    #[must_use]
    pub const fn compact() -> Self {
        Self {
            size: 13.5,
            leading: 1.55,
            flow: 0.9,
            body_family: FontFamily::Sans,
            heading_family: FontFamily::Sans,
            mono_family: FontFamily::Mono,
            measure: None,
        }
    }

    /// Accessibility large-print preset (`16.5px` / `2.00` / `1.85em`).
    #[must_use]
    pub const fn large() -> Self {
        Self {
            size: 16.5,
            leading: 2.0,
            flow: 1.85,
            body_family: FontFamily::Sans,
            heading_family: FontFamily::Sans,
            mono_family: FontFamily::Mono,
            measure: Some(740.0),
        }
    }

    /// Returns a copy with clamped `size`.
    #[must_use]
    pub fn with_size(mut self, size: f32) -> Self {
        self.size = size.clamp(11.0, 26.0);
        self
    }

    /// Returns a copy with clamped `leading`.
    #[must_use]
    pub fn with_leading(mut self, leading: f32) -> Self {
        self.leading = leading.clamp(1.2, 2.4);
        self
    }

    /// Returns a copy with clamped `flow`.
    #[must_use]
    pub fn with_flow(mut self, flow: f32) -> Self {
        self.flow = flow.clamp(0.6, 2.5);
        self
    }

    /// Returns a copy with optional maximum measure width in logical pixels.
    #[must_use]
    pub fn with_measure(mut self, measure: Option<f32>) -> Self {
        self.measure = measure.map(|m| m.clamp(280.0, 1200.0));
        self
    }

    /// Returns a copy overriding the body font family.
    #[must_use]
    pub fn with_body_family(mut self, family: FontFamily) -> Self {
        self.body_family = family;
        self
    }

    /// Returns a copy overriding the heading font family.
    #[must_use]
    pub fn with_heading_family(mut self, family: FontFamily) -> Self {
        self.heading_family = family;
        self
    }

    /// Derives heading font size for Markdown heading `level` (`1..=4`) from `size`.
    #[must_use]
    pub fn heading_size(&self, level: u8) -> f32 {
        let base = self.size.clamp(11.0, 26.0);
        match level {
            1 => (base * 1.92).round(),
            2 => (base * 1.42).round(),
            3 => (base * 1.18).round(),
            _ => (base * 1.04).round(),
        }
    }

    /// Derives vertical block rhythm spacing (`size * flow`) in logical pixels.
    #[must_use]
    pub fn block_gap(&self) -> f32 {
        (self.size.clamp(11.0, 26.0) * self.flow.clamp(0.6, 2.5)).max(4.0)
    }

    /// Derives top spacing placed before a heading of `level` (`1..=4`).
    #[must_use]
    pub fn heading_gap_before(&self, level: u8) -> f32 {
        let gap = self.block_gap();
        match level {
            1 => gap * 1.65,
            2 => gap * 1.5,
            3 => gap * 1.22,
            _ => gap,
        }
    }

    /// Derives tighter top spacing for the first block immediately following a heading.
    #[must_use]
    pub fn gap_after_heading(&self) -> f32 {
        (self.block_gap() * 0.45).max(4.0)
    }

    /// Derives vertical breathing padding inside paragraphs and list items from `leading`.
    #[must_use]
    pub fn leading_pad(&self) -> f32 {
        ((self.leading.clamp(1.2, 2.4) - 1.35).max(0.0) * self.size * 0.2).round()
    }

    /// Derives list indentation width in logical pixels from `size`.
    #[must_use]
    pub fn list_indent(&self) -> f32 {
        (self.size * 1.25).clamp(12.0, 28.0)
    }

    /// Formats a copy-ready Rust preset snippet reproducing this [`TypesetConfig`].
    #[must_use]
    pub fn rust_preset_code(&self, preset_fn: &str) -> String {
        let measure_line = match self.measure {
            Some(m) => format!("\n        .with_measure(Some({m:.0}.0))"),
            None => String::new(),
        };
        let family_lines = if self.body_family != FontFamily::Sans
            || self.heading_family != FontFamily::Sans
        {
            format!(
                "\n        .with_body_family(FontFamily::{:?})\n        .with_heading_family(FontFamily::{:?})",
                self.body_family, self.heading_family
            )
        } else {
            String::new()
        };
        format!(
            "use eayui_components::{{Typeset, TypesetConfig}};\n\npub fn {preset_fn}() -> TypesetConfig {{\n    TypesetConfig::docs()\n        .with_size({:.1})\n        .with_leading({:.2})\n        .with_flow({:.2}){family_lines}{measure_line}\n}}\n\n// Wrap rendered Markdown inside your GPU view:\nTypeset::markdown(content)\n    .config({preset_fn}())\n    .build(arena, theme)",
            self.size, self.leading, self.flow
        )
    }
}

/// Structured prose block rendered by [`Typeset`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypesetBlock {
    /// Section heading (`level` in `1..=4`).
    Heading {
        /// Heading level (`1` = title, `2` = section, `3` = subsection, `4` = minor).
        level: u8,
        /// Plain heading text.
        text: String,
    },
    /// Body paragraph.
    Paragraph(String),
    /// Fenced monospace code block with optional language tag.
    CodeBlock {
        /// Optional language label (e.g. `"rust"`, `"toml"`).
        lang: Option<String>,
        /// Raw source lines.
        code: String,
    },
    /// Bulleted unordered list items.
    UnorderedList(Vec<String>),
    /// Numbered ordered list items.
    OrderedList(Vec<String>),
    /// Styled left-accent blockquote.
    Blockquote(String),
    /// Hairline horizontal divider rule.
    Rule,
    /// Structured Markdown table with headers and body rows.
    Table {
        /// Column header labels.
        headers: Vec<String>,
        /// Row cells aligned to `headers`.
        rows: Vec<Vec<String>>,
    },
    /// Escape hatch (`not-typeset`): embeds an untouched [`NodeId`] subtree with zero prose styling.
    NotTypeset(NodeId),
}

/// Parses Markdown text into a streaming-safe list of [`TypesetBlock`]s in pure Rust.
///
/// Supports `#`–`####` headings, paragraphs, fenced code blocks (including in-progress
/// unclosed fences while streaming), unordered/ordered lists, blockquotes, horizontal rules,
/// and GFM pipe tables.
#[must_use]
pub fn parse_markdown(input: &str) -> Vec<TypesetBlock> {
    let lines: Vec<&str> = input.lines().collect();
    let mut blocks = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        let raw = lines[i];
        let trimmed = raw.trim();

        if trimmed.is_empty() {
            i += 1;
            continue;
        }

        // Fenced code block (```lang ... ```)
        if let Some(rest) = trimmed.strip_prefix("```") {
            let lang_str = rest.trim();
            let lang = (!lang_str.is_empty()).then(|| lang_str.to_string());
            i += 1;
            let mut code_lines = Vec::new();
            while i < lines.len() {
                if lines[i].trim().starts_with("```") {
                    i += 1;
                    break;
                }
                code_lines.push(lines[i]);
                i += 1;
            }
            blocks.push(TypesetBlock::CodeBlock {
                lang,
                code: code_lines.join("\n"),
            });
            continue;
        }

        // Horizontal rule (--- or ***)
        if is_horizontal_rule(trimmed) {
            blocks.push(TypesetBlock::Rule);
            i += 1;
            continue;
        }

        // Headings (# .. ####)
        if let Some((level, text)) = parse_heading(trimmed) {
            blocks.push(TypesetBlock::Heading {
                level,
                text: clean_inline_markdown(text),
            });
            i += 1;
            continue;
        }

        // Blockquote (> ...)
        if trimmed.starts_with('>') {
            let mut quote_lines = Vec::new();
            while i < lines.len() {
                let t = lines[i].trim();
                if let Some(rest) = t.strip_prefix('>') {
                    quote_lines.push(clean_inline_markdown(rest.trim()));
                    i += 1;
                } else {
                    break;
                }
            }
            blocks.push(TypesetBlock::Blockquote(quote_lines.join(" ")));
            continue;
        }

        // Pipe table (| A | B | + | --- | --- |)
        if trimmed.starts_with('|')
            && i + 1 < lines.len()
            && is_table_separator(lines[i + 1].trim())
        {
            let headers = split_table_row(trimmed);
            i += 2;
            let mut rows = Vec::new();
            while i < lines.len() {
                let row_line = lines[i].trim();
                if row_line.starts_with('|') && !row_line.is_empty() {
                    rows.push(split_table_row(row_line));
                    i += 1;
                } else {
                    break;
                }
            }
            blocks.push(TypesetBlock::Table { headers, rows });
            continue;
        }

        // Unordered list (- item or * item)
        if is_unordered_item(trimmed) {
            let mut items = Vec::new();
            while i < lines.len() {
                let t = lines[i].trim();
                if let Some(rest) = strip_unordered_marker(t) {
                    items.push(rest.to_string());
                    i += 1;
                } else {
                    break;
                }
            }
            blocks.push(TypesetBlock::UnorderedList(items));
            continue;
        }

        // Ordered list (1. item)
        if strip_ordered_marker(trimmed).is_some() {
            let mut items = Vec::new();
            while i < lines.len() {
                let t = lines[i].trim();
                if let Some(rest) = strip_ordered_marker(t) {
                    items.push(rest.to_string());
                    i += 1;
                } else {
                    break;
                }
            }
            blocks.push(TypesetBlock::OrderedList(items));
            continue;
        }

        // Paragraph: collect contiguous non-special lines
        let mut para = Vec::new();
        while i < lines.len() {
            let t = lines[i].trim();
            if t.is_empty()
                || t.starts_with("```")
                || t.starts_with('>')
                || is_horizontal_rule(t)
                || parse_heading(t).is_some()
                || is_unordered_item(t)
                || strip_ordered_marker(t).is_some()
                || (t.starts_with('|')
                    && i + 1 < lines.len()
                    && is_table_separator(lines[i + 1].trim()))
            {
                break;
            }
            para.push(t);
            i += 1;
        }
        if !para.is_empty() {
            blocks.push(TypesetBlock::Paragraph(clean_inline_markdown(&para.join(" "))));
        }
    }

    blocks
}

fn is_horizontal_rule(line: &str) -> bool {
    let stripped: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    stripped.len() >= 3
        && (stripped.chars().all(|c| c == '-') || stripped.chars().all(|c| c == '*'))
}

fn parse_heading(line: &str) -> Option<(u8, &str)> {
    let hashes = line.bytes().take_while(|&b| b == b'#').count();
    if (1..=4).contains(&hashes) {
        let rest = &line[hashes..];
        if let Some(text) = rest.strip_prefix(' ') {
            return Some((hashes as u8, text.trim()));
        }
    }
    None
}

fn is_unordered_item(line: &str) -> bool {
    strip_unordered_marker(line).is_some()
}

fn strip_unordered_marker(line: &str) -> Option<&str> {
    line.strip_prefix("- ")
        .or_else(|| line.strip_prefix("* "))
        .map(str::trim)
}

fn strip_ordered_marker(line: &str) -> Option<&str> {
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    if digits > 0 {
        let rest = &line[digits..];
        if let Some(after) = rest.strip_prefix(". ") {
            return Some(after.trim());
        }
    }
    None
}

fn is_table_separator(line: &str) -> bool {
    if !line.starts_with('|') {
        return false;
    }
    let cells = split_table_row(line);
    !cells.is_empty()
        && cells.iter().all(|c| {
            let s = c.trim();
            !s.is_empty() && s.chars().all(|ch| ch == '-' || ch == ':' || ch == ' ')
        })
}

fn split_table_row(line: &str) -> Vec<String> {
    let trimmed = line.trim().trim_start_matches('|').trim_end_matches('|');
    trimmed
        .split('|')
        .map(|cell| clean_inline_markdown(cell.trim()))
        .collect()
}

/// Strips inline Markdown punctuation (`**bold**`, `` `code` ``, `[label](url)`) into clean prose.
#[must_use]
pub fn clean_inline_markdown(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        // Markdown link [label](url) -> label
        if chars[i] == '['
            && let Some(close_bracket) = chars[i + 1..].iter().position(|&c| c == ']')
        {
            let bracket_idx = i + 1 + close_bracket;
            if bracket_idx + 1 < chars.len()
                && chars[bracket_idx + 1] == '('
                && let Some(close_paren) = chars[bracket_idx + 2..].iter().position(|&c| c == ')')
            {
                for &ch in &chars[i + 1..bracket_idx] {
                    if ch != '`' && ch != '*' {
                        out.push(ch);
                    }
                }
                i = bracket_idx + 2 + close_paren + 1;
                continue;
            }
        }
        // Bold **...**
        if chars[i] == '*' && i + 1 < chars.len() && chars[i + 1] == '*' {
            i += 2;
            continue;
        }
        // Inline code `...`
        if chars[i] == '`' {
            i += 1;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// Splits a list item with a bold lead-in (`**Lead-in.** body`) into `(Some(lead), body)`.
fn split_bold_lead(raw: &str) -> (Option<String>, String) {
    if let Some(after_open) = raw.strip_prefix("**")
        && let Some(end_idx) = after_open.find("**")
    {
        let lead = clean_inline_markdown(&after_open[..end_idx]);
        let rest = clean_inline_markdown(after_open[end_idx + 2..].trim_start());
        return (Some(lead), rest);
    }
    (None, clean_inline_markdown(raw))
}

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
                TypesetBlock::Heading { level, text: content } => {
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
                    if level == 2 {
                        let underline = div().w_full().h(BORDER_W).bg(s.border).build(arena);
                        div()
                            .col()
                            .w_full()
                            .gap((base_size * 0.45).max(6.0))
                            .children([txt, underline])
                            .build(arena)
                    } else {
                        div().col().w_full().child(txt).build(arena)
                    }
                }
                TypesetBlock::Paragraph(content) => {
                    let txt = text_with_family(
                        arena,
                        content,
                        s.body_fg,
                        base_size,
                        FontWeight::Regular,
                        cfg.body_family,
                    );
                    div().col().w_full().py(lead_pad).child(txt).build(arena)
                }
                TypesetBlock::CodeBlock { lang, code } => {
                    let code_size = (base_size * 0.87).clamp(11.0, 20.0);
                    let mut block_children = Vec::new();
                    if let Some(lang_tag) = lang {
                        let hdr = div()
                            .row()
                            .w_full()
                            .items_center()
                            .px(theme.space.md)
                            .py(6.0)
                            .bg(theme.colors.elevated)
                            .child(text_mono(
                                arena,
                                lang_tag,
                                s.muted_fg,
                                (code_size - 1.5).max(10.0),
                            ))
                            .build(arena);
                        let sep = div().w_full().h(BORDER_W).bg(s.border).build(arena);
                        block_children.push(hdr);
                        block_children.push(sep);
                    }
                    let mut line_nodes = Vec::new();
                    for raw_line in code.lines() {
                        let display = if raw_line.is_empty() { " " } else { raw_line };
                        let trimmed = raw_line.trim_start();
                        let col = if trimmed.starts_with("//") || trimmed.starts_with("/*") {
                            s.muted_fg
                        } else {
                            s.heading_fg
                        };
                        line_nodes.push(text_with_family(
                            arena,
                            display,
                            col,
                            code_size,
                            FontWeight::Regular,
                            cfg.mono_family,
                        ));
                    }
                    let code_body = div()
                        .col()
                        .w_full()
                        .gap((lead_pad * 0.6).max(3.0))
                        .p(theme.space.md)
                        .children(line_nodes)
                        .build(arena);
                    block_children.push(code_body);

                    div()
                        .col()
                        .w_full()
                        .bg(s.code_bg)
                        .border(BORDER_W, s.border)
                        .rounded(theme.radius.lg)
                        .clip()
                        .children(block_children)
                        .build(arena)
                }
                TypesetBlock::UnorderedList(items) => {
                    let indent = cfg.list_indent();
                    let item_gap = (cfg.block_gap() * 0.45 + lead_pad).max(5.0);
                    let rows: Vec<NodeId> = items
                        .into_iter()
                        .map(|raw| {
                            let bullet = div()
                                .row()
                                .w(indent)
                                .items_center()
                                .child(text_with_family(
                                    arena,
                                    "•",
                                    s.muted_fg,
                                    base_size,
                                    FontWeight::Bold,
                                    cfg.body_family,
                                ))
                                .build(arena);
                            let content_node = match split_bold_lead(&raw) {
                                (Some(lead), rest) if !rest.is_empty() => {
                                    let lead_txt = text_with_family(
                                        arena,
                                        lead,
                                        s.heading_fg,
                                        base_size,
                                        FontWeight::SemiBold,
                                        cfg.body_family,
                                    );
                                    let rest_txt = text_with_family(
                                        arena,
                                        rest,
                                        s.body_fg,
                                        base_size,
                                        FontWeight::Regular,
                                        cfg.body_family,
                                    );
                                    div()
                                        .col()
                                        .grow(1.0)
                                        .gap(2.0)
                                        .children([lead_txt, rest_txt])
                                        .build(arena)
                                }
                                (Some(lead), _) => div()
                                    .col()
                                    .grow(1.0)
                                    .child(text_with_family(
                                        arena,
                                        lead,
                                        s.heading_fg,
                                        base_size,
                                        FontWeight::SemiBold,
                                        cfg.body_family,
                                    ))
                                    .build(arena),
                                (None, clean) => div()
                                    .col()
                                    .grow(1.0)
                                    .child(text_with_family(
                                        arena,
                                        clean,
                                        s.body_fg,
                                        base_size,
                                        FontWeight::Regular,
                                        cfg.body_family,
                                    ))
                                    .build(arena),
                            };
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
                                .child(text_mono(
                                    arena,
                                    format!("{}.", n + 1),
                                    s.muted_fg,
                                    (base_size * 0.9).max(11.0),
                                ))
                                .build(arena);
                            let body = div()
                                .col()
                                .grow(1.0)
                                .child(text_with_family(
                                    arena,
                                    clean_inline_markdown(&raw),
                                    s.body_fg,
                                    base_size,
                                    FontWeight::Regular,
                                    cfg.body_family,
                                ))
                                .build(arena);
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
                        .bg(s.quote_border)
                        .rounded(2.0)
                        .build(arena);
                    let txt = div()
                        .col()
                        .grow(1.0)
                        .py(lead_pad.max(2.0))
                        .child(text_with_family(
                            arena,
                            content,
                            s.muted_fg,
                            base_size,
                            FontWeight::Regular,
                            cfg.body_family,
                        ))
                        .build(arena);
                    div()
                        .row()
                        .w_full()
                        .gap(theme.space.md)
                        .px(theme.space.sm)
                        .py(4.0)
                        .children([rail, txt])
                        .build(arena)
                }
                TypesetBlock::Rule => div().w_full().h(BORDER_W).bg(s.border).build(arena),
                TypesetBlock::Table { headers, rows } => {
                    let cell_size = (base_size * 0.9).clamp(11.0, 18.0);
                    let cell_py = (6.0 + lead_pad * 0.5).round();
                    let header_cells: Vec<NodeId> = headers
                        .into_iter()
                        .map(|h| {
                            div()
                                .col()
                                .grow(1.0)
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
                                let fg = if col_idx == 0 { s.heading_fg } else { s.body_fg };
                                div()
                                    .col()
                                    .grow(1.0)
                                    .px(theme.space.sm)
                                    .py(cell_py)
                                    .child(text_with_family(
                                        arena,
                                        val,
                                        fg,
                                        cell_size,
                                        weight,
                                        cfg.body_family,
                                    ))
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

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(matches!(blocks[6], TypesetBlock::CodeBlock { ref lang, .. } if lang.as_deref() == Some("rust")));
        assert!(matches!(blocks[7], TypesetBlock::Table { ref headers, ref rows } if headers.len() == 2 && rows.len() == 2));
    }

    #[test]
    fn typeset_config_should_derive_heading_scale_and_rhythm_from_three_controls() {
        let docs = TypesetConfig::docs();
        let large = TypesetConfig::large();
        assert!(docs.heading_size(1) > docs.heading_size(2));
        assert!(docs.heading_size(2) > docs.heading_size(3));
        assert!(large.block_gap() > docs.block_gap());
        assert!(docs.rust_preset_code("typeset_docs").contains("TypesetConfig::docs()"));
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
}
