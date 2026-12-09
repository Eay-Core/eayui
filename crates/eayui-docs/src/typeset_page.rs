//! Dedicated `Typeset` documentation & interactive pure Rust Typeset Builder (`/typeset`).

use crate::{
    ACT_NAV_HOME, ACT_TYPESET_CONTEXT_BASE, ACT_TYPESET_COPY_CODE, ACT_TYPESET_FONT_TOGGLE,
    ACT_TYPESET_MEASURE_BASE, ACT_TYPESET_PRESET_BASE, ACT_TYPESET_SLIDER_FLOW,
    ACT_TYPESET_SLIDER_LEADING, ACT_TYPESET_SLIDER_SIZE, ACT_TYPESET_STREAM_NEXT,
    ACT_TYPESET_STREAM_RESET, ACT_TYPESET_TAB_BUILDER, ACT_TYPESET_TAB_DOCS,
    ANCHOR_TYPESET_BUILDER_CODE, ANCHOR_TYPESET_BUILDER_CONTROLS, ANCHOR_TYPESET_BUILDER_PREVIEW,
    ANCHOR_TYPESET_INTRO, ANCHOR_TYPESET_OPT_OUT, ANCHOR_TYPESET_PRINCIPLES,
    ANCHOR_TYPESET_STREAMING, DocsApp,
};
use eayui_components::{
    Badge, BadgeTone, Breadcrumb, BreadcrumbItem, Button, ButtonVariant, Card, ControlSize,
    Separator, Slider, Typeset, TypesetConfig, TypesetPreset,
};
use eayui_core::{
    FontFamily, NodeId, UiArena, div, text, text_bold, text_medium, text_mono, text_semibold,
};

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

const BUILDER_SAMPLE_DOCS: &str = "\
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

const BUILDER_SAMPLE_ARTICLE: &str = "\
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

const STREAMING_CHUNKS: [&str; 6] = [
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
            BreadcrumbItem::link("Home", ACT_NAV_HOME),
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
            .on_click(ACT_TYPESET_TAB_DOCS)
            .build(arena, t);
        let builder_tab = Button::new("Typeset Builder")
            .variant(if self.typeset_builder_mode {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            })
            .size(ControlSize::Sm)
            .on_click(ACT_TYPESET_TAB_BUILDER)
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
            .on_click(ACT_TYPESET_TAB_BUILDER)
            .build(arena, t);
        let cta_row = div()
            .row()
            .w_full()
            .py(4.0)
            .child(build_cta)
            .build(arena);

        // Live untouched `not_typeset` embedded Card right inside prose
        let opt_out_badge = Badge::new("not_typeset")
            .tone(BadgeTone::Neutral)
            .build(arena, t);
        let opt_out_btn = Button::new("Try Builder")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(ACT_TYPESET_TAB_BUILDER)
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

    fn render_typeset_builder(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let cfg = self.typeset_config;

        // 1. Preset selector row
        let preset_btns: Vec<NodeId> = TypesetPreset::ALL
            .iter()
            .enumerate()
            .map(|(i, &p)| {
                Button::new(p.label())
                    .variant(if self.typeset_preset == Some(p) {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    })
                    .size(ControlSize::Sm)
                    .on_click(ACT_TYPESET_PRESET_BASE + i as u64)
                    .build(arena, t)
            })
            .collect();
        let preset_row = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(t.space.sm)
            .children([
                text_semibold(arena, "Preset", c.text, t.type_scale.small),
                div().row().gap(4.0).children(preset_btns).build(arena),
            ])
            .build(arena);

        // 2. Three rhythm sliders (Size, Leading, Flow)
        let slider_size = Slider::new(cfg.size, 12.0, 22.0)
            .label("Size (px)")
            .step(0.5)
            .on_change(ACT_TYPESET_SLIDER_SIZE)
            .build(arena, t);
        let slider_leading = Slider::new(cfg.leading, 1.3, 2.1)
            .label("Leading (line-height)")
            .step(0.05)
            .on_change(ACT_TYPESET_SLIDER_LEADING)
            .build(arena, t);
        let slider_flow = Slider::new(cfg.flow, 0.75, 2.2)
            .label("Flow (block gap em)")
            .step(0.05)
            .on_change(ACT_TYPESET_SLIDER_FLOW)
            .build(arena, t);

        // 3. Measure & Font controls
        let measure_opts: [(&str, Option<f32>); 4] = [
            ("Fluid", None),
            ("540px", Some(540.0)),
            ("680px", Some(680.0)),
            ("780px", Some(780.0)),
        ];
        let measure_btns: Vec<NodeId> = measure_opts
            .iter()
            .enumerate()
            .map(|(i, (lbl, m))| {
                Button::new(*lbl)
                    .variant(if cfg.measure == *m {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    })
                    .size(ControlSize::Sm)
                    .on_click(ACT_TYPESET_MEASURE_BASE + i as u64)
                    .build(arena, t)
            })
            .collect();

        let font_btn = Button::new(if cfg.body_family == FontFamily::Mono {
            "Font: JetBrains Mono"
        } else {
            "Font: Inter Sans"
        })
        .variant(ButtonVariant::Secondary)
        .size(ControlSize::Sm)
        .on_click(ACT_TYPESET_FONT_TOGGLE)
        .build(arena, t);

        let measure_row = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(t.space.sm)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(t.space.xs)
                    .children([
                        text_medium(arena, "Measure", c.text_muted, t.type_scale.small),
                        div().row().gap(4.0).children(measure_btns).build(arena),
                    ])
                    .build(arena),
                font_btn,
            ])
            .build(arena);

        // Derived metrics readout
        let metrics_txt = text_mono(
            arena,
            format!(
                "H1 {:.0}px  •  H2 {:.0}px  •  H3 {:.0}px  •  Block gap {:.1}px",
                cfg.heading_size(1),
                cfg.heading_size(2),
                cfg.heading_size(3),
                cfg.block_gap()
            ),
            c.text_muted,
            t.type_scale.caption,
        );

        let controls_card = div()
            .col()
            .w_full()
            .anchor(ANCHOR_TYPESET_BUILDER_CONTROLS)
            .gap(t.space.md)
            .p(t.space.lg)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                preset_row,
                Separator::horizontal().build(arena, t),
                slider_size,
                slider_leading,
                slider_flow,
                Separator::horizontal().build(arena, t),
                measure_row,
                metrics_txt,
            ])
            .build(arena);

        // 4. Context switcher + Live preview stage
        let ctx_labels = ["Docs", "Article", "Streaming Chat"];
        let ctx_btns: Vec<NodeId> = ctx_labels
            .iter()
            .enumerate()
            .map(|(i, lbl)| {
                Button::new(*lbl)
                    .variant(if self.typeset_context == i {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ControlSize::Sm)
                    .on_click(ACT_TYPESET_CONTEXT_BASE + i as u64)
                    .build(arena, t)
            })
            .collect();

        let mut toolbar_right = Vec::new();
        if self.typeset_context == 2 {
            let next_lbl = if self.typeset_stream_count < STREAMING_CHUNKS.len() {
                format!(
                    "Stream Next ({}/{})",
                    self.typeset_stream_count,
                    STREAMING_CHUNKS.len()
                )
            } else {
                "All Blocks Streamed".to_string()
            };
            toolbar_right.push(
                Button::new(next_lbl)
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Sm)
                    .disabled(self.typeset_stream_count >= STREAMING_CHUNKS.len())
                    .on_click(ACT_TYPESET_STREAM_NEXT)
                    .build(arena, t),
            );
            toolbar_right.push(
                Button::new("Reset")
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Sm)
                    .on_click(ACT_TYPESET_STREAM_RESET)
                    .build(arena, t),
            );
        }

        let stage_toolbar = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(t.space.md)
            .py(t.space.sm)
            .bg(c.elevated)
            .children([
                div().row().gap(4.0).children(ctx_btns).build(arena),
                div().row().gap(6.0).children(toolbar_right).build(arena),
            ])
            .build(arena);

        let sample_md = match self.typeset_context {
            1 => BUILDER_SAMPLE_ARTICLE.to_string(),
            2 => {
                let count = self.typeset_stream_count.clamp(1, STREAMING_CHUNKS.len());
                STREAMING_CHUNKS[..count].join("\n\n")
            }
            _ => BUILDER_SAMPLE_DOCS.to_string(),
        };

        let preview_content = Typeset::markdown(&sample_md)
            .config(cfg)
            .build(arena, t);

        let stage_body = div()
            .col()
            .w_full()
            .p(t.space.xl)
            .items_start()
            .child(preview_content)
            .build(arena);

        let preview_card = div()
            .col()
            .w_full()
            .anchor(ANCHOR_TYPESET_BUILDER_PREVIEW)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .clip()
            .children([
                stage_toolbar,
                Separator::horizontal().build(arena, t),
                stage_body,
            ])
            .build(arena);

        // 5. Generated Pure Rust Preset Code
        let preset_fn_name = match self.typeset_preset {
            Some(p) => format!("typeset_{}", p.slug()),
            None => "typeset_custom".to_string(),
        };
        let snippet = TypesetConfig { ..cfg }.rust_preset_code(&preset_fn_name);
        let code_hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(t.space.md)
            .py(t.space.xs)
            .bg(c.elevated)
            .children([
                text_medium(arena, "Pure Rust Preset", c.text_muted, t.type_scale.caption),
                Button::new(if self.typeset_code_copied {
                    "Copied!"
                } else {
                    "Copy"
                })
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Sm)
                .on_click(ACT_TYPESET_COPY_CODE)
                .build(arena, t),
            ])
            .build(arena);

        let code_lines: Vec<NodeId> = snippet
            .lines()
            .map(|line| {
                let display = if line.is_empty() { " " } else { line };
                let col = if line.trim_start().starts_with("//") {
                    c.text_muted
                } else {
                    c.text
                };
                text_mono(arena, display, col, t.type_scale.small)
            })
            .collect();
        let code_body = div()
            .col()
            .w_full()
            .gap(4.0)
            .p(t.space.md)
            .children(code_lines)
            .build(arena);
        let code_card = div()
            .col()
            .w_full()
            .anchor(ANCHOR_TYPESET_BUILDER_CODE)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .clip()
            .children([
                code_hdr,
                Separator::horizontal().build(arena, t),
                code_body,
            ])
            .build(arena);

        div()
            .col()
            .w_full()
            .gap(t.space.lg)
            .children([controls_card, preview_card, code_card])
            .build(arena)
    }
}
