//! Interactive demo and Rust code snippet for `Inline Citation`.

use crate::DocsApp;
use eayui_components::{CodeBlock, Icon, IconKind, Separator};
use eayui_core::{
    ActionId, EayTheme, NodeId, UiArena, div, text, text_medium, text_mono, text_no_wrap,
    text_semibold,
};

struct CiteSource {
    host: &'static str,
    title: &'static str,
    url: &'static str,
    quote: &'static str,
}

const CITE_GROUPS: [&[CiteSource]; 2] = [
    &[
        CiteSource {
            host: "docs.rs/taffy",
            title: "Taffy Flexbox & Grid Engine",
            url: "https://docs.rs/taffy/latest/taffy",
            quote: "Computes CSS Flexbox and Grid geometry in pure Rust with zero DOM overhead.",
        },
        CiteSource {
            host: "github.com/DioxusLabs/taffy",
            title: "Taffy Layout Benchmarks",
            url: "https://github.com/DioxusLabs/taffy",
            quote: "Sub-millisecond layout passes scale smoothly across thousands of UI nodes.",
        },
    ],
    &[CiteSource {
        host: "wgpu.rs",
        title: "wgpu Portable GPU API",
        url: "https://wgpu.rs",
        quote: "Single shader pipeline targeting Vulkan, Metal, DX12, WebGPU, and WebGL2.",
    }],
];

/// Code snippet displayed under the `Code` tab for `Inline Citation`.
pub(super) fn inline_citation_code(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    CodeBlock::new(
        "// Compact inline citation chip with a true floating source card (zero layout jump)\n\
         let chip = div().row().items_center().gap(4.0).px(7.0).py(2.0)\n\
             .rounded(theme.radius.full).bg(c.elevated).border(1.0, c.border)\n\
             .on_click(ACT_CITE_TOGGLE)\n\
             .child(text_mono(arena, \"docs.rs/taffy +1\", c.text_secondary, 11.0))\n\
             .build(arena);\n\
         \n\
         let card = div().absolute().inset(Some(26.0), None, None, Some(0.0))\n\
             .w(284.0).p(12.0).bg(c.elevated).border(1.0, c.border_strong)\n\
             .rounded(10.0).shadow_md().z_index(120)\n\
             .children([pager_row, title, host, excerpt])\n\
             .build(arena);",
    )
    .filename("inline_citation.rs")
    .language("rust")
    .build(arena, t)
}

/// Renders the interactive `Inline Citation` demo with compact chips and floating non-shifting cards.
pub(super) fn render_inline_citation(app: &DocsApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let st = &app.ai_demo;

    let build_cite = |arena: &mut UiArena, group_idx: usize, label: &str| {
        let group = CITE_GROUPS[group_idx];
        let is_open = st.cite_open == Some(group_idx as u8);
        let p = arena
            .animate_spring(
                0xC17E_5000 ^ group_idx as u64,
                if is_open { 1.0 } else { 0.0 },
            )
            .clamp(0.0, 1.0);
        let slide = if group.len() > 1 {
            (st.cite_slide as usize) % group.len()
        } else {
            0
        };
        let src = &group[slide];

        let chip_fg = if is_open { c.accent } else { c.text_secondary };
        let chip_txt = text_mono(arena, label, chip_fg, 11.0);
        let chip_txt = text_no_wrap(arena, chip_txt);
        let chip = div()
            .row()
            .items_center()
            .shrink_0()
            .gap(4.0)
            .px(7.0)
            .py(2.0)
            .rounded(t.radius.full)
            .bg(if is_open {
                c.accent.with_alpha(0.14)
            } else {
                c.elevated
            })
            .border(1.0, if is_open { c.accent } else { c.border })
            .hover_bg(c.hover)
            .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiCiteBase(
                (group_idx as ActionId) as usize,
            )))
            .child(chip_txt)
            .build(arena);

        let mut wrap_kids = vec![chip];
        if p > 0.015 {
            let mut card_kids = Vec::new();
            let top_left = if group.len() > 1 {
                let prev = div()
                    .row()
                    .items_center()
                    .justify_center()
                    .w(20.0)
                    .h(20.0)
                    .rounded(t.radius.sm)
                    .hover_bg(c.hover)
                    .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiCitePrev))
                    .child(Icon::new(IconKind::ChevronLeft).size(10.0).build(arena, t))
                    .build(arena);
                let next = div()
                    .row()
                    .items_center()
                    .justify_center()
                    .w(20.0)
                    .h(20.0)
                    .rounded(t.radius.sm)
                    .hover_bg(c.hover)
                    .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiCiteNext))
                    .child(Icon::new(IconKind::ChevronRight).size(10.0).build(arena, t))
                    .build(arena);
                div()
                    .row()
                    .items_center()
                    .gap(4.0)
                    .children([
                        prev,
                        next,
                        text_mono(
                            arena,
                            format!("{} / {}", slide + 1, group.len()),
                            c.text_muted,
                            10.0,
                        ),
                    ])
                    .build(arena)
            } else {
                text_mono(arena, "SOURCE", c.text_muted, 10.0)
            };
            let close_btn = div()
                .row()
                .items_center()
                .justify_center()
                .w(20.0)
                .h(20.0)
                .rounded(t.radius.sm)
                .hover_bg(c.hover)
                .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiCiteBase(
                    (group_idx as ActionId) as usize,
                )))
                .child(
                    Icon::new(IconKind::Close)
                        .size(10.0)
                        .color(c.text_muted)
                        .build(arena, t),
                )
                .build(arena);
            card_kids.push(
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .children([top_left, close_btn])
                    .build(arena),
            );
            card_kids.push(Separator::horizontal().build(arena, t));
            card_kids.push(text_semibold(arena, src.title, c.text, t.type_scale.small));
            card_kids.push(
                div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .children([
                        div().w(6.0).h(6.0).rounded(3.0).bg(c.accent).build(arena),
                        text_mono(arena, src.host, c.accent, 11.0),
                    ])
                    .build(arena),
            );
            card_kids.push(
                div()
                    .row()
                    .w_full()
                    .gap(8.0)
                    .children([
                        div().w(2.0).bg(c.border_strong).build(arena),
                        text(arena, src.quote, c.text_secondary, t.type_scale.caption),
                    ])
                    .build(arena),
            );
            card_kids.push(text_mono(arena, src.url, c.text_muted, 10.0));

            let left_offset = if group_idx == 1 { -120.0 } else { 0.0 };
            wrap_kids.push(
                div()
                    .absolute()
                    .inset(Some(28.0), None, None, Some(left_offset))
                    .w(288.0)
                    .col()
                    .gap(7.0)
                    .p(12.0)
                    .bg(c.elevated)
                    .border(1.0, c.border_strong)
                    .rounded(10.0)
                    .shadow_md()
                    .opacity(p)
                    .translate(0.0, (1.0 - p) * -6.0)
                    .z_index(120)
                    .children(card_kids)
                    .build(arena),
            );
        }

        div().col().shrink_0().children(wrap_kids).build(arena)
    };

    let head = div()
        .row()
        .items_center()
        .gap(6.0)
        .children([
            Icon::new(IconKind::Sparkles)
                .size(13.0)
                .color(c.accent)
                .build(arena, t),
            text_medium(arena, "Architecture Answer", c.text, t.type_scale.small),
        ])
        .build(arena);

    let clause1 = div()
        .row()
        .wrap()
        .w_full()
        .items_center()
        .gap(6.0)
        .children([
            text(
                arena,
                "Layout geometry is solved in pure Rust with Taffy",
                c.text_secondary,
                t.type_scale.small,
            ),
            build_cite(arena, 0, "docs.rs/taffy +1"),
        ])
        .build(arena);

    let clause2 = div()
        .row()
        .wrap()
        .w_full()
        .items_center()
        .gap(6.0)
        .children([
            text(
                arena,
                "and every SDF rect, border, and shadow draws on the GPU via wgpu",
                c.text_secondary,
                t.type_scale.small,
            ),
            build_cite(arena, 1, "wgpu.rs"),
        ])
        .build(arena);

    let footer = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .pt(6.0)
        .children([
            text(
                arena,
                "Click a citation pill to open its floating source preview.",
                c.text_muted,
                t.type_scale.caption,
            ),
            text_mono(arena, "3 refs", c.text_muted, 11.0),
        ])
        .build(arena);

    div()
        .col()
        .w_full()
        .max_w(580.0)
        .pb(if st.cite_open.is_some() { 130.0 } else { 0.0 })
        .child(
            div()
                .col()
                .w_full()
                .gap(10.0)
                .p(16.0)
                .bg(c.surface)
                .border(1.0, c.border)
                .rounded(12.0)
                .children([
                    head,
                    clause1,
                    clause2,
                    Separator::horizontal().build(arena, t),
                    footer,
                ])
                .build(arena),
        )
        .build(arena)
}
