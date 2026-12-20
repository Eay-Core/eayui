//! Interactive demo and Rust code snippet for `File Tree`.

use crate::DocsApp;
use eayui_components::{CodeBlock, Icon, IconKind, Separator};
use eayui_core::{
    ActionId, EayTheme, NodeId, UiArena, div, text, text_medium, text_mono, text_semibold,
};

// ---------------------------------------------------------------------------
// File Tree (idx == 5)
// ---------------------------------------------------------------------------

struct ChangedFile {
    path: &'static str,
    name: &'static str,
    badge: &'static str,
    added: u16,
    removed: u16,
    diff: [(&'static str, i8); 3],
}

const CHANGED_FILES: [ChangedFile; 5] = [
    ChangedFile {
        path: "crates/eayui-components/src/ai/chain_of_thought.rs",
        name: "chain_of_thought.rs",
        badge: "M",
        added: 42,
        removed: 6,
        diff: [
            ("- let body = div().col().children(steps);", -1),
            (
                "+ if let Some(body) = arena.collapsible_box(key, open, |a| {",
                1,
            ),
            (
                "+     div().col().w_full().children(step_nodes).build(a)",
                1,
            ),
        ],
    },
    ChangedFile {
        path: "crates/eayui-components/src/viz/calendar.rs",
        name: "calendar.rs",
        badge: "M",
        added: 58,
        removed: 19,
        diff: [
            (
                "- let tri = if p < 0.5 { p * 2.0 } else { (1.0 - p) * 2.0 };",
                -1,
            ),
            (
                "+ let pan = smooth_pan(arena.loop_phase(20.0)) * overflow;",
                1,
            ),
            (
                "+ div().absolute().w(view_w).h(viewport_h).clip().children(grid)",
                1,
            ),
        ],
    },
    ChangedFile {
        path: "crates/eayui-components/src/viz/mod.rs",
        name: "mod.rs",
        badge: "M",
        added: 8,
        removed: 2,
        diff: [
            ("  pub use calendar::{CalendarHeatmap, Weekday};", 0),
            ("+ pub(crate) use interact::{Hit, Reveal};", 1),
            ("  pub use density::{DensityChart, HeatmapChart};", 0),
        ],
    },
    ChangedFile {
        path: "crates/eayui-docs/src/ai/demo_model_prompt.rs",
        name: "demo_model_prompt.rs",
        badge: "A",
        added: 74,
        removed: 0,
        diff: [
            (
                "+ pub(super) fn render_model_selector(app, arena, t) -> NodeId {",
                1,
            ),
            ("+     floating_model_menu(arena, t, model_idx, open)", 1),
            ("+ }", 1),
        ],
    },
    ChangedFile {
        path: "crates/eayui-docs/src/charts/gallery/detail.rs",
        name: "detail.rs",
        badge: "M",
        added: 31,
        removed: 27,
        diff: [
            ("- div().col().w_full().gap(2.0).children(rows)", -1),
            ("+ div().row().wrap().w_full().items_center().gap(4.0)", 1),
            ("+     .children(std::iter::once(meta).chain(links))", 1),
        ],
    },
];

/// Code snippet displayed under the `Code` tab for `File Tree`.
pub(super) fn file_tree_code(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    CodeBlock::new(
        "// Spring-collapsible folders + selectable file rows with sibling actions\n\
         if let Some(children) = arena.collapsible_box(folder_key, is_open, |arena| {\n\
             div().row().pl(14.0).children([\n\
                 div().w(1.0).bg(c.border).build(arena),\n\
                 div().col().grow(1.0).pl(10.0).gap(2.0).children(file_rows).build(arena),\n\
             ]).build(arena)\n\
         }) {\n\
             tree_rows.push(children);\n\
         }",
    )
    .filename("file_tree.rs")
    .language("rust")
    .build(arena, t)
}

/// Renders the interactive `File Tree` demo (spring folders, clean status glyphs, live diff preview).
pub(super) fn render_file_tree(app: &DocsApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let st = &app.ai_demo;
    let open = |bit: u8| (st.ft_folders_open & (1 << bit)) != 0;

    let folder_btn = |arena: &mut UiArena, name: &str, count: &str, bit: u8| {
        let is_open = open(bit);
        let chev = if is_open {
            IconKind::ChevronDown
        } else {
            IconKind::ChevronRight
        };
        div()
            .row()
            .w_full()
            .items_center()
            .gap(6.0)
            .px(8.0)
            .py(5.0)
            .rounded(t.radius.sm)
            .hover_bg(c.hover)
            .on_click(crate::Msg::from(
                crate::page_msg::AiPageMsg::AiFtFolderBase((bit as ActionId) as usize),
            ))
            .children([
                Icon::new(chev)
                    .size(11.0)
                    .color(c.text_muted)
                    .build(arena, t),
                Icon::new(IconKind::Folder)
                    .size(13.0)
                    .color(c.text_secondary)
                    .build(arena, t),
                text_medium(arena, name, c.text, t.type_scale.small),
                div().grow(1.0).build(arena),
                text_mono(arena, count, c.text_muted, 10.0),
            ])
            .build(arena)
    };

    let file_row = |arena: &mut UiArena, idx: usize| {
        let f = &CHANGED_FILES[idx];
        let active = st.ft_selected as usize == idx;
        let badge_col = if f.badge == "A" { c.success } else { c.warning };
        let rail = div()
            .w(2.0)
            .h(14.0)
            .shrink_0()
            .rounded(1.0)
            .bg(if active {
                c.accent
            } else {
                c.surface.with_alpha(0.0)
            })
            .build(arena);
        let btn = div()
            .row()
            .grow(1.0)
            .min_w(0.0)
            .items_center()
            .gap(7.0)
            .px(8.0)
            .py(5.0)
            .rounded(t.radius.sm)
            .bg(if active { c.elevated } else { c.surface })
            .hover_bg(c.hover)
            .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiFtFileBase(
                (idx as ActionId) as usize,
            )))
            .children([
                rail,
                Icon::new(IconKind::File)
                    .size(13.0)
                    .color(if active { c.accent } else { c.text_muted })
                    .build(arena, t),
                text(
                    arena,
                    f.name,
                    if active { c.text } else { c.text_secondary },
                    t.type_scale.small,
                ),
                div().grow(1.0).build(arena),
                text_mono(arena, format!("+{}", f.added), c.success, 11.0),
                text_mono(arena, format!("-{}", f.removed), c.danger, 11.0),
                text_mono(arena, f.badge, badge_col, 10.0),
            ])
            .build(arena);

        let mut row_kids = vec![btn];
        if active {
            let ic = if st.ft_copied {
                IconKind::Check
            } else {
                IconKind::Copy
            };
            let copy_col = if st.ft_copied {
                c.success
            } else {
                c.text_muted
            };
            row_kids.push(
                div()
                    .row()
                    .items_center()
                    .justify_center()
                    .w(26.0)
                    .h(26.0)
                    .shrink_0()
                    .rounded(t.radius.sm)
                    .bg(c.elevated)
                    .hover_bg(c.hover)
                    .on_click(crate::Msg::from(crate::page_msg::AiPageMsg::AiFtCopy))
                    .child(Icon::new(ic).size(12.0).color(copy_col).build(arena, t))
                    .build(arena),
            );
        }
        div()
            .row()
            .w_full()
            .items_center()
            .gap(4.0)
            .children(row_kids)
            .build(arena)
    };

    let indent = |arena: &mut UiArena, kids: Vec<NodeId>| {
        let guide = div().w(1.0).bg(c.border).build(arena);
        let col = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .gap(2.0)
            .pl(10.0)
            .children(kids)
            .build(arena);
        div()
            .row()
            .w_full()
            .items_stretch()
            .pl(14.0)
            .children([guide, col])
            .build(arena)
    };

    let mut tree_rows = vec![folder_btn(arena, "crates", "5", 0)];
    if let Some(root_body) = arena.collapsible_box(0xF7EE_0000, open(0), |arena| {
        let mut crate_kids = vec![folder_btn(arena, "eayui-components/src", "3", 1)];
        if let Some(comp_body) = arena.collapsible_box(0xF7EE_0001, open(1), |arena| {
            let mut comp_kids = vec![folder_btn(arena, "ai", "1", 2)];
            if let Some(ai_body) = arena.collapsible_box(0xF7EE_0002, open(2), |arena| {
                let f0 = file_row(arena, 0);
                indent(arena, vec![f0])
            }) {
                comp_kids.push(ai_body);
            }
            comp_kids.push(folder_btn(arena, "viz", "2", 3));
            if let Some(viz_body) = arena.collapsible_box(0xF7EE_0003, open(3), |arena| {
                let f1 = file_row(arena, 1);
                let f2 = file_row(arena, 2);
                indent(arena, vec![f1, f2])
            }) {
                comp_kids.push(viz_body);
            }
            indent(arena, comp_kids)
        }) {
            crate_kids.push(comp_body);
        }
        crate_kids.push(folder_btn(arena, "eayui-docs/src", "2", 4));
        if let Some(docs_body) = arena.collapsible_box(0xF7EE_0004, open(4), |arena| {
            let f3 = file_row(arena, 3);
            let f4 = file_row(arena, 4);
            indent(arena, vec![f3, f4])
        }) {
            crate_kids.push(docs_body);
        }
        indent(arena, crate_kids)
    }) {
        tree_rows.push(root_body);
    }

    let header = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .px(12.0)
        .py(10.0)
        .children([
            div()
                .row()
                .items_center()
                .gap(8.0)
                .children([
                    text_semibold(arena, "Changed files", c.text, t.type_scale.small),
                    text_mono(arena, "5 files", c.text_muted, 11.0),
                ])
                .build(arena),
            div()
                .row()
                .items_center()
                .gap(6.0)
                .children([
                    text_mono(arena, "+213", c.success, 11.0),
                    text_mono(arena, "-54", c.danger, 11.0),
                ])
                .build(arena),
        ])
        .build(arena);

    let sel = &CHANGED_FILES[(st.ft_selected as usize).min(CHANGED_FILES.len() - 1)];
    let diff_lines: Vec<NodeId> = sel
        .diff
        .iter()
        .map(|&(line_txt, kind)| {
            let (bg, fg) = if kind > 0 {
                (c.success.with_alpha(0.10), c.success)
            } else if kind < 0 {
                (c.danger.with_alpha(0.10), c.danger)
            } else {
                (c.canvas, c.text_muted)
            };
            div()
                .row()
                .w_full()
                .px(10.0)
                .py(3.0)
                .bg(bg)
                .child(text_mono(arena, line_txt, fg, 11.0))
                .build(arena)
        })
        .collect();

    let diff_header = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .px(12.0)
        .py(7.0)
        .bg(c.elevated)
        .children([
            text_mono(arena, sel.path, c.text_secondary, 11.0),
            text_mono(
                arena,
                if st.ft_copied {
                    "Copied path"
                } else {
                    "Preview"
                },
                if st.ft_copied {
                    c.success
                } else {
                    c.text_muted
                },
                10.0,
            ),
        ])
        .build(arena);

    let diff_panel = div()
        .col()
        .w_full()
        .bg(c.canvas)
        .border(1.0, c.border)
        .rounded(t.radius.md)
        .clip()
        .children(
            std::iter::once(diff_header)
                .chain(std::iter::once(Separator::horizontal().build(arena, t)))
                .chain(diff_lines),
        )
        .build(arena);

    let body = div()
        .col()
        .w_full()
        .gap(2.0)
        .p(8.0)
        .children(tree_rows)
        .build(arena);

    div()
        .col()
        .w_full()
        .max_w(580.0)
        .gap(10.0)
        .children([
            div()
                .col()
                .w_full()
                .bg(c.surface)
                .border(1.0, c.border)
                .rounded(12.0)
                .children([header, Separator::horizontal().build(arena, t), body])
                .build(arena),
            diff_panel,
        ])
        .build(arena)
}
