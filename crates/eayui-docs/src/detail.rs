//! Per-component interactive documentation page (`/docs/components/<slug>`).

use crate::catalog::{COMPONENTS, ComponentId, find_by_id, index_of};
use crate::code_syntax::{CodeSyntax, format_import_for_syntax};
use crate::previews::build_preview;
use crate::{
    ACT_COPY_CODE, ACT_CYCLE_THEME, ACT_DETAIL_TAB_CODE, ACT_DETAIL_TAB_PLAYGROUND,
    ACT_DETAIL_TAB_PREVIEW, ACT_MATRIX_SIZE_LG, ACT_MATRIX_SIZE_MD, ACT_MATRIX_SIZE_SM,
    ACT_MATRIX_STATE_DEFAULT, ACT_MATRIX_STATE_DISABLED, ACT_MATRIX_STATE_FOCUSED,
    ACT_MATRIX_STATE_INVALID, ACT_NAV_COMPONENTS, ACT_NAV_DOCS, ACT_SELECT_COMPONENT_BASE,
    ANCHOR_COMP_API, ANCHOR_COMP_EXAMPLES, ANCHOR_COMP_INSTALL, ANCHOR_COMP_PREVIEW,
    ANCHOR_COMP_USAGE, DetailTab, DocsApp,
};
use eayui_components::{
    Badge, BadgeTone, Breadcrumb, BreadcrumbItem, Button, ButtonVariant, ControlSize, DataTable,
    Kbd, Separator, TableColumn, TableRow,
};
use eayui_core::{ActionId, NodeId, UiArena, div, text, text_bold, text_medium, text_semibold};

impl DocsApp {
    pub(crate) fn render_component_detail(&self, arena: &mut UiArena, id: ComponentId) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let doc = find_by_id(id);
        let current_idx = index_of(id);

        let crumb = Breadcrumb::new([
            BreadcrumbItem::link("Docs", ACT_NAV_DOCS),
            BreadcrumbItem::link("Components", ACT_NAV_COMPONENTS),
            BreadcrumbItem::current(doc.name),
        ])
        .separator(">")
        .build(arena, t);

        let title = text_bold(arena, doc.name, c.text, 28.0);
        let summary = text(arena, doc.summary, c.text_muted, t.type_scale.body);

        let badge_cat = Badge::new(doc.category.label())
            .tone(BadgeTone::Neutral)
            .build(arena, t);
        let badge_api = Badge::new("ui! Macro + Builder")
            .tone(BadgeTone::Accent)
            .build(arena, t);
        let badge_row = div()
            .row()
            .wrap()
            .items_center()
            .gap(t.space.xs)
            .children([badge_cat, badge_api])
            .build(arena);

        // Sleek underline Preview | Code | Playground tabs with crisp keyboard focus ring
        let kbd_ring = self.kbd_focus_ring_active;
        let underline_tab = |arena: &mut UiArena, label: &str, active: bool, action: ActionId| {
            let lbl = if active {
                text_semibold(arena, label, c.text, t.type_scale.small)
            } else {
                text_medium(arena, label, c.text_muted, t.type_scale.small)
            };
            let bar = div()
                .w_full()
                .h(2.0)
                .bg(if active { c.accent } else { c.canvas })
                .build(arena);
            let mut tab_div = div()
                .col()
                .gap(t.space.xs)
                .px(t.space.sm)
                .py(t.space.xs)
                .hover_bg(c.elevated)
                .rounded(t.radius.sm)
                .on_click(action)
                .children([lbl, bar]);
            if active && kbd_ring {
                tab_div = tab_div.border(1.5, c.focus_ring);
            }
            tab_div.build(arena)
        };
        let tab_preview = underline_tab(
            arena,
            "Preview",
            self.detail_tab == DetailTab::Preview,
            ACT_DETAIL_TAB_PREVIEW,
        );
        let tab_code = underline_tab(
            arena,
            "Code",
            self.detail_tab == DetailTab::Code,
            ACT_DETAIL_TAB_CODE,
        );
        let tab_playground = underline_tab(
            arena,
            "Playground",
            self.detail_tab == DetailTab::Playground,
            ACT_DETAIL_TAB_PLAYGROUND,
        );

        let kbd_hints = div()
            .row()
            .wrap()
            .items_center()
            .gap(6.0)
            .children([
                Kbd::new("Tab").build(arena, t),
                text(arena, "Switch", c.text_muted, 11.0),
                Kbd::new("←/→").build(arena, t),
                text(arena, "Step", c.text_muted, 11.0),
                Kbd::new("F1").build(arena, t),
                text(arena, "Search", c.text_muted, 11.0),
            ])
            .build(arena);

        let tabs_bar = div()
            .col()
            .w_full()
            .anchor(ANCHOR_COMP_PREVIEW)
            .children([
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(t.space.sm)
                    .children([
                        div()
                            .row()
                            .items_center()
                            .gap(t.space.sm)
                            .children([tab_preview, tab_code, tab_playground])
                            .build(arena),
                        kbd_hints,
                    ])
                    .build(arena),
                Separator::horizontal().build(arena, t),
            ])
            .build(arena);

        let mut children = vec![crumb, title, summary, badge_row, tabs_bar];

        match self.detail_tab {
            DetailTab::Preview => {
                // Top toolbar inside the Preview Stage (Theme + optional Size/State matrix)
                let mut toolbar_left = vec![
                    Badge::new(format!("Theme: {}", self.preset.label()))
                        .tone(BadgeTone::Neutral)
                        .build(arena, t),
                ];
                if doc.supports_control_matrix {
                    let sm = Button::new("Sm")
                        .variant(if self.preview.size == ControlSize::Sm {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_MATRIX_SIZE_SM)
                        .build(arena, t);
                    let md = Button::new("Md")
                        .variant(if self.preview.size == ControlSize::Md {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_MATRIX_SIZE_MD)
                        .build(arena, t);
                    let lg = Button::new("Lg")
                        .variant(if self.preview.size == ControlSize::Lg {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_MATRIX_SIZE_LG)
                        .build(arena, t);
                    let sep = Separator::vertical().length(16.0).build(arena, t);
                    let st_def = Button::new("Default")
                        .variant(
                            if !self.preview.control_state.focused
                                && !self.preview.control_state.disabled
                                && !self.preview.input_invalid
                            {
                                ButtonVariant::Secondary
                            } else {
                                ButtonVariant::Ghost
                            },
                        )
                        .size(ControlSize::Sm)
                        .on_click(ACT_MATRIX_STATE_DEFAULT)
                        .build(arena, t);
                    let st_foc = Button::new("Focused")
                        .variant(if self.preview.control_state.focused {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_MATRIX_STATE_FOCUSED)
                        .build(arena, t);
                    let st_dis = Button::new("Disabled")
                        .variant(if self.preview.control_state.disabled {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_MATRIX_STATE_DISABLED)
                        .build(arena, t);
                    let st_inv = Button::new("Invalid")
                        .variant(if self.preview.input_invalid {
                            ButtonVariant::Danger
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_MATRIX_STATE_INVALID)
                        .build(arena, t);
                    toolbar_left.extend([sm, md, lg, sep, st_def, st_foc, st_dis, st_inv]);
                }

                let left_grp = div()
                    .row()
                    .wrap()
                    .items_center()
                    .gap(t.space.xs)
                    .children(toolbar_left)
                    .build(arena);
                let vp_switcher = self.render_viewport_switcher(arena);
                let theme_switch = Button::new(format!("Preset: {}", self.preset.label()))
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Sm)
                    .on_click(ACT_CYCLE_THEME)
                    .build(arena, t);
                let right_grp = div()
                    .row()
                    .wrap()
                    .items_center()
                    .gap(t.space.xs)
                    .children([vp_switcher, theme_switch])
                    .build(arena);
                let stage_toolbar = div()
                    .row()
                    .wrap()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(t.space.sm)
                    .children([left_grp, right_grp])
                    .build(arena);

                let preview_body = build_preview(arena, t, id, &self.preview);
                let framed_preview = self.wrap_stage_viewport(arena, t, preview_body);
                let preview_center = div()
                    .col()
                    .w_full()
                    .grow(1.0)
                    .min_h(260.0)
                    .items_center()
                    .justify_center()
                    .py(t.space.xl)
                    .child(framed_preview)
                    .build(arena);

                let stage = div()
                    .col()
                    .w_full()
                    .min_h(320.0)
                    .p(t.space.md)
                    .bg(c.canvas)
                    .border(1.0, c.border)
                    .rounded(t.radius.lg)
                    .children([stage_toolbar, preview_center])
                    .build(arena);
                children.push(stage);
            }
            DetailTab::Code => {
                let full_snippet = self.component_code_snippet(id);
                let code_card = self.render_syntax_code_block(
                    arena,
                    &format!("examples/{}.rs", doc.slug.replace('-', "_")),
                    &full_snippet,
                    true,
                    ACT_COPY_CODE,
                    self.code_copied,
                );
                children.push(code_card);
            }
            DetailTab::Playground => {
                children.push(self.render_playground_panel(arena, id));
            }
        }

        // Installation section matching v3.shadcn.com
        let install_hdr = div()
            .row()
            .w_full()
            .anchor(ANCHOR_COMP_INSTALL)
            .child(text_semibold(
                arena,
                "Installation",
                c.text,
                t.type_scale.heading,
            ))
            .build(arena);
        let install_sep = Separator::horizontal().build(arena, t);
        let install_cmd = match self.code_syntax {
            CodeSyntax::UiMacro => {
                "cargo add eayui-core eayui-components --features eayui-components/macros"
            }
            CodeSyntax::Builder => "cargo add eayui-core eayui-components",
        };
        let install_box = self.render_code_block(arena, "Cargo CLI", install_cmd, false);
        children.extend([install_hdr, install_sep, install_box]);

        let usage_hdr = div()
            .row()
            .w_full()
            .anchor(ANCHOR_COMP_USAGE)
            .child(text_semibold(arena, "Usage", c.text, t.type_scale.heading))
            .build(arena);
        let usage_sep = Separator::horizontal().build(arena, t);
        let formatted_import = format_import_for_syntax(doc.import_path, self.code_syntax);
        let import_box =
            self.render_code_block(arena, "Rust Import", &formatted_import, false);
        children.extend([usage_hdr, usage_sep, import_box]);

        let examples_section = div()
            .col()
            .w_full()
            .anchor(ANCHOR_COMP_EXAMPLES)
            .child(self.render_component_examples(arena, id))
            .build(arena);
        children.push(examples_section);

        let props_hdr = div()
            .row()
            .w_full()
            .anchor(ANCHOR_COMP_API)
            .child(text_semibold(
                arena,
                "API Reference",
                c.text,
                t.type_scale.heading,
            ))
            .build(arena);
        let props_sep = Separator::horizontal().build(arena, t);
        let prop_rows: Vec<TableRow<'_>> = doc
            .props
            .iter()
            .map(|&(name, ty, desc)| TableRow::new([name, ty, desc]))
            .collect();
        let vw = arena.viewport_width;
        let (prop_col_w, type_col_w) = if vw >= 1120.0 {
            (176.0, 204.0)
        } else if vw >= 760.0 {
            (152.0, 172.0)
        } else {
            (132.0, 148.0)
        };
        let props_table = DataTable::new(
            [
                TableColumn::new("Prop / Method")
                    .width(prop_col_w)
                    .mono(true),
                TableColumn::new("Type")
                    .width(type_col_w)
                    .mono(true)
                    .muted(true),
                TableColumn::new("Description"),
            ],
            prop_rows,
        )
        .build(arena, t);
        children.extend([props_hdr, props_sep, props_table]);

        children.push(Separator::horizontal().margin(4.0).build(arena, t));

        let mut pager_children = Vec::new();
        if current_idx > 0 {
            let prev = &COMPONENTS[current_idx - 1];
            let prev_btn = Button::new(format!("<- {}", prev.name))
                .variant(ButtonVariant::Secondary)
                .size(ControlSize::Sm)
                .on_click(ACT_SELECT_COMPONENT_BASE + (current_idx - 1) as u64)
                .build(arena, t);
            pager_children.push(prev_btn);
        }
        pager_children.push(div().grow(1.0).build(arena));
        if current_idx + 1 < COMPONENTS.len() {
            let next = &COMPONENTS[current_idx + 1];
            let next_btn = Button::new(format!("{} ->", next.name))
                .variant(ButtonVariant::Secondary)
                .size(ControlSize::Sm)
                .on_click(ACT_SELECT_COMPONENT_BASE + (current_idx + 1) as u64)
                .build(arena, t);
            pager_children.push(next_btn);
        }
        let pager = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .gap(t.space.sm)
            .children(pager_children)
            .build(arena);
        children.push(pager);

        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children(children)
            .build(arena)
    }
}
