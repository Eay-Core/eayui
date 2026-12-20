//! Dedicated `Typeset` documentation & interactive pure Rust Typeset Builder (`/typeset`).

mod builder;

use crate::{
    ANCHOR_TYPESET_INTRO, ANCHOR_TYPESET_OPT_OUT, ANCHOR_TYPESET_PRINCIPLES,
    ANCHOR_TYPESET_STREAMING, DocsApp,
};
use eayui_components::{
    Badge, BadgeTone, Breadcrumb, BreadcrumbItem, Button, ButtonVariant, Card, ControlSize,
    Separator, Typeset, TypesetPreset,
};
use eayui_core::{NodeId, UiArena, div, text, text_bold};

const DOCS_INTRO_MD: &str = "\
You render markdown and get back plain unstyled text blocks: headings, paragraphs, lists, and tables. So you style the elements one by one: font sizes, line heights, spacing.

You do it for your blog. Then you do it again for the docs. Then again for the chat app. Every time you're fighting the same thing: sizing and spacing.

To fix this, eayui includes **Typeset** — a single pure Rust module (`eayui_components::Typeset`) that renders Markdown and structured prose natively on the GPU inside a `Typeset` container.

A typeset is just a small `TypesetConfig` preset struct. You can keep multiple presets in your app for different contexts.

```rust
pub fn typeset_docs() -> TypesetConfig {
    TypesetConfig::docs()
        .with_size(15.0)
        .with_leading(1.75)
        .with_flow(1.25)
}
```
";

const DOCS_BODY_MD: &str = "\
---

## Principles

We studied typographic systems: scale ratios, optical sizing, measure, leading, and the space above and below every element. Exposing dozens of knobs turns simple prose into configuration fatigue.

Instead, `eayui::Typeset` distills everything into three rhythm controls: **size**, **leading**, and **flow**. Heading sizes, list indents, gaps beneath headings, and spacing around horizontal rules all derive automatically from those three numbers.

---

## Features

- **Fits its container.** Drop `Typeset::markdown(msg)` into a compact chat bubble or a wide documentation article and it adapts cleanly without fixed breakpoints.
- **Uses your active theme.** Colors, surface borders, and corner radii inherit directly from `&EayTheme`. Switching Dark, Light, or Cobalt flips every block automatically.
- **Three rhythm controls.** Adjust `size`, `leading`, and `flow` in a `TypesetConfig` preset and the entire document hierarchy updates in lockstep.
- **Streaming-safe appends.** When a new Markdown block streams in, earlier blocks never change margins, borders, or layout metrics.

---

## Custom Presets

Keep multiple presets in one pure Rust application — a tighter rhythm for streaming chat and a roomier rhythm for documentation or long-form articles:

```rust
let chat_view = Typeset::markdown(message)
    .preset(TypesetPreset::Chat)
    .build(arena, theme);

let article_view = Typeset::markdown(article)
    .preset(TypesetPreset::Reading)
    .build(arena, theme);
```

---

## Opting Out (not_typeset)

To embed an interactive `eayui` widget inside prose without applying typographic styling to it, attach it with `.not_typeset(node_id)`. Below is a live untouched `Card` rendered directly inside this `Typeset` document:
";

const DOCS_STREAMING_AND_PRIOR_ART_MD: &str = "\
---

## Streaming

`Typeset` is engineered so that appending a new block never mutates the styles of blocks already on screen:

- **Unidirectional rhythm.** Spacing flows strictly top-down — each new block carries its own leading spacer derived from `size * flow`.
- **Append-stable tables.** Row dividers live on the top edge of each newly added row, so streaming a new row never restyles the row above it.
- **Graceful unclosed fences.** In-progress code blocks render cleanly even before the closing triple backticks arrive.

---

## Prior Art

| Capability | CSS Typography Plugin | eayui::Typeset (Pure Rust) |
| --- | --- | --- |
| Sizing | Fixed scale classes | Continuous float `size` + `leading` + `flow` |
| Dark mode | Separate invert class | Inherits `&EayTheme` tokens natively |
| Escape hatch | `not-prose` CSS class | `.not_typeset(node_id)` zero-style embed |
| Streaming | No append-stability contract | Strict top-down rhythm & top-bordered rows |
| Runtime | DOM + CSS stylesheet | Instanced SDF + cosmic-text GPU rendering |
";

pub(super) const BUILDER_SAMPLE_DOCS: &str = "\
# GPU Layout & Rhythm

Every block in `eayui::Typeset` derives its vertical cadence from **size**, **leading**, and **flow**. Drag any rhythm slider above to watch headings, lists, code, and tables respond together.

## Quick Setup

```rust
let doc = Typeset::markdown(markdown_source)
    .config(typeset_docs())
    .build(arena, theme);
```

- **Zero CSS dependencies.** Parsed and laid out natively via Taffy Flexbox and `cosmic-text`.
- **Theme-aware tokens.** Automatically honors Dark, Light, and custom accent presets.

| Control | Unit | Role |
| --- | --- | --- |
| `size` | Logical px | Base body size & heading scale root |
| `leading` | Multiplier | Line & paragraph vertical breathing room |
| `flow` | `em` | Unidirectional space between blocks |
";

pub(super) const BUILDER_SAMPLE_ARTICLE: &str = "\
# Designing Calm Interfaces in Rust

Good typography disappears. When the rhythm between headings, paragraphs, and pull quotes feels effortless, readers focus entirely on the ideas rather than the container.

> Rhythm is not decoration — it is the invisible grid that guides the eye from one paragraph to the next.

---

## Three Controls That Matter

1. Choose a comfortable base `size` suited to reading distance and viewport density.
2. Tune `leading` so lines breathe without drifting apart on dark surfaces.
3. Adjust `flow` to group headings tightly with their paragraphs while separating distinct topics.

When all three derive from a single `TypesetConfig` struct, your docs, changelogs, and release notes stay consistent across desktop and WebAssembly.
";

pub(super) const STREAMING_CHUNKS: [&str; 6] = [
    "### GPU Pipeline Audit\n\nInspecting your `eayui-core` render pass and glyph atlas metrics now.",
    "- **Z-layered batching.** Rects and glyphs interleave cleanly across overlay layers with zero bleed-through.\n- **Critically-damped springs.** Collapsible panels animate smoothly with real browser `performance.now()` delta timing.",
    "> Append-stability check: notice how previous blocks above stayed completely stationary as this quote arrived.",
    "```rust\n// Each streamed block carries its own top spacer\nTypeset::markdown(&stream_buffer)\n    .config(config)\n    .build(arena, theme)\n```",
    "| Metric | Status | Budget |\n| --- | --- | --- |\n| Frame time | 6.2 ms | < 16.6 ms |\n| Draw commands | 8 cmds | Instanced |",
    "Stream complete. Every block arrived cleanly without shifting or restyling earlier content.",
];

impl DocsApp {
    /// Renders the dedicated `/typeset` page with Documentation and Interactive Builder tabs.
    pub(crate) fn render_typeset_page(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let crumb = Breadcrumb::new([
            BreadcrumbItem::link("Home", crate::Msg::Nav(crate::Nav::Home)),
            BreadcrumbItem::current("Typeset"),
        ])
        .build(arena, t);

        let title = text_bold(arena, "Typeset", c.text, t.type_scale.title);
        let badge = Badge::new("Pure Rust")
            .tone(BadgeTone::Accent)
            .build(arena, t);
        let title_row = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([title, badge])
            .build(arena);

        let subtitle = text(
            arena,
            "A pure Rust typographic styling system for rendered Markdown and structured prose, from docs to streaming chat. One Rust module you own.",
            c.text_muted,
            t.type_scale.body,
        );

        let docs_tab = Button::new("Documentation")
            .variant(if !self.typeset_builder_mode {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            })
            .size(ControlSize::Sm)
            .on_click(crate::Msg::from(
                crate::page_msg::TypesetPageMsg::TypesetTabDocs,
            ))
            .build(arena, t);
        let builder_tab = Button::new("Typeset Builder")
            .variant(if self.typeset_builder_mode {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            })
            .size(ControlSize::Sm)
            .on_click(crate::Msg::from(
                crate::page_msg::TypesetPageMsg::TypesetTabBuilder,
            ))
            .build(arena, t);
        let mode_bar = div()
            .row()
            .items_center()
            .gap(t.space.xs)
            .children([docs_tab, builder_tab])
            .build(arena);

        let sep = Separator::horizontal().margin(4.0).build(arena, t);

        let content = if self.typeset_builder_mode {
            self.render_typeset_builder(arena)
        } else {
            self.render_typeset_docs(arena)
        };

        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children([crumb, title_row, subtitle, mode_bar, sep, content])
            .build(arena)
    }

    fn render_typeset_docs(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;

        let intro = div()
            .col()
            .w_full()
            .anchor(ANCHOR_TYPESET_INTRO)
            .child(
                Typeset::markdown(DOCS_INTRO_MD)
                    .preset(TypesetPreset::Docs)
                    .build(arena, t),
            )
            .build(arena);

        let build_cta = Button::new("Build your typeset")
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::from(
                crate::page_msg::TypesetPageMsg::TypesetTabBuilder,
            ))
            .build(arena, t);
        let cta_row = div().row().w_full().py(4.0).child(build_cta).build(arena);

        // Live untouched `not_typeset` embedded Card right inside prose
        let opt_out_badge = Badge::new("not_typeset")
            .tone(BadgeTone::Neutral)
            .build(arena, t);
        let opt_out_btn = Button::new("Try Builder")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::from(
                crate::page_msg::TypesetPageMsg::TypesetTabBuilder,
            ))
            .build(arena, t);
        let opt_out_footer = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(t.space.sm)
            .children([opt_out_badge, opt_out_btn])
            .build(arena);
        let opt_out_card = div()
            .col()
            .w_full()
            .anchor(ANCHOR_TYPESET_OPT_OUT)
            .child(
                Card::new("Untouched eayui::Card")
                    .subtitle("Embedded via .not_typeset(node_id) — retains native component layout and tokens.")
                    .child(opt_out_footer)
                    .build(arena, t),
            )
            .build(arena);

        let body = div()
            .col()
            .w_full()
            .anchor(ANCHOR_TYPESET_PRINCIPLES)
            .child(
                Typeset::markdown(DOCS_BODY_MD)
                    .preset(TypesetPreset::Docs)
                    .not_typeset(opt_out_card)
                    .build(arena, t),
            )
            .build(arena);

        let tail = div()
            .col()
            .w_full()
            .anchor(ANCHOR_TYPESET_STREAMING)
            .child(
                Typeset::markdown(DOCS_STREAMING_AND_PRIOR_ART_MD)
                    .preset(TypesetPreset::Docs)
                    .build(arena, t),
            )
            .build(arena);

        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children([intro, cta_row, body, tail])
            .build(arena)
    }
}
