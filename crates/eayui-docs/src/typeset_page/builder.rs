use crate::{
    ANCHOR_TYPESET_BUILDER_CODE, ANCHOR_TYPESET_BUILDER_CONTROLS, ANCHOR_TYPESET_BUILDER_PREVIEW,
    DocsApp,
};
use eayui_components::{
    Button, ButtonVariant, ControlSize, Separator, Slider, Typeset, TypesetConfig, TypesetPreset,
};
use eayui_core::{FontFamily, NodeId, UiArena, div, text_medium, text_mono, text_semibold};

use super::{BUILDER_SAMPLE_ARTICLE, BUILDER_SAMPLE_DOCS, STREAMING_CHUNKS};

impl DocsApp {
    pub(super) fn render_typeset_builder(&self, arena: &mut UiArena) -> NodeId {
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
                    .on_click(crate::Msg::from(
                        crate::page_msg::TypesetPageMsg::TypesetPresetBase((i as u64) as usize),
                    ))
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
            .on_change(crate::Msg::from(
                crate::page_msg::TypesetPageMsg::TypesetSliderSize,
            ))
            .build(arena, t);
        let slider_leading = Slider::new(cfg.leading, 1.3, 2.1)
            .label("Leading (line-height)")
            .step(0.05)
            .on_change(crate::Msg::from(
                crate::page_msg::TypesetPageMsg::TypesetSliderLeading,
            ))
            .build(arena, t);
        let slider_flow = Slider::new(cfg.flow, 0.75, 2.2)
            .label("Flow (block gap em)")
            .step(0.05)
            .on_change(crate::Msg::from(
                crate::page_msg::TypesetPageMsg::TypesetSliderFlow,
            ))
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
                    .on_click(crate::Msg::from(
                        crate::page_msg::TypesetPageMsg::TypesetMeasureBase((i as u64) as usize),
                    ))
                    .build(arena, t)
            })
            .collect();

        let font_btn = Button::new(if cfg.body_family == FontFamily::Mono {
            "Font: JetBrains Mono"
        } else {
            "Font: Geist Sans"
        })
        .variant(ButtonVariant::Secondary)
        .size(ControlSize::Sm)
        .on_click(crate::Msg::from(
            crate::page_msg::TypesetPageMsg::TypesetFontToggle,
        ))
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
                    .on_click(crate::Msg::from(
                        crate::page_msg::TypesetPageMsg::TypesetContextBase((i as u64) as usize),
                    ))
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
                    .on_click(crate::Msg::from(
                        crate::page_msg::TypesetPageMsg::TypesetStreamNext,
                    ))
                    .build(arena, t),
            );
            toolbar_right.push(
                Button::new("Reset")
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(
                        crate::page_msg::TypesetPageMsg::TypesetStreamReset,
                    ))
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

        let preview_content = Typeset::markdown(&sample_md).config(cfg).build(arena, t);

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
                text_medium(
                    arena,
                    "Pure Rust Preset",
                    c.text_muted,
                    t.type_scale.caption,
                ),
                Button::new(if self.typeset_code_copied {
                    "Copied!"
                } else {
                    "Copy"
                })
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Sm)
                .on_click(crate::Msg::from(
                    crate::page_msg::TypesetPageMsg::TypesetCopyCode,
                ))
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
            .children([code_hdr, Separator::horizontal().build(arena, t), code_body])
            .build(arena);

        div()
            .col()
            .w_full()
            .gap(t.space.lg)
            .children([controls_card, preview_card, code_card])
            .build(arena)
    }
}
