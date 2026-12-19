//! Per-component interactive documentation page (`/docs/components/<slug>`),
//! redesigned to match the modern 3-column explorer architecture: breadcrumb + circular
//! Prev/Next arrows, `ui! Macro | Builder API` syntax bar, unified Preview/Code/Playground
//! stage, 3-tab Installation card, Usage, Examples, API Reference, FAQ, and Related.

use crate::catalog::{COMPONENTS, ComponentId, find_by_id, index_of};
use crate::code_syntax::{CodeSyntax, format_import_for_syntax};
use crate::previews::build_preview;
use crate::{
    ACT_CODE_SYNTAX_BUILDER, ACT_CODE_SYNTAX_UI, ACT_COPY_CODE, ACT_CYCLE_THEME,
    ACT_DETAIL_TAB_CODE, ACT_DETAIL_TAB_PLAYGROUND, ACT_DETAIL_TAB_PREVIEW, ACT_NAV_COMPONENTS,
    ACT_NAV_DOCS, ACT_SELECT_COMPONENT_BASE, ACT_TOGGLE_DOCS_SIDEBAR, ANCHOR_COMP_API,
    ANCHOR_COMP_EXAMPLES, ANCHOR_COMP_PREVIEW, ANCHOR_COMP_USAGE, DetailTab, DocsApp,
};
use eayui_components::{
    Badge, BadgeTone, Breadcrumb, BreadcrumbItem, Button, ButtonVariant, ControlSize, DataTable,
    Icon, IconKind, Separator, TableColumn, TableRow,
};
use eayui_core::{
    ActionId, CursorStyle, NodeId, UiArena, div, text, text_bold, text_medium, text_mono,
    text_no_wrap,
};

impl DocsApp {
    pub(crate) fn render_component_detail(&self, arena: &mut UiArena, id: ComponentId) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let doc = find_by_id(id);
        let current_idx = index_of(id);
        let total = COMPONENTS.len();
        let prev_idx = (current_idx + total - 1) % total;
        let next_idx = (current_idx + 1) % total;

        // 1. Top row: optional [PanelLeftOpen] + Breadcrumb on left, circular < > arrows on right
        let mut left_crumb = Vec::new();
        if !self.detail_ui.sidebar_open && arena.viewport_width >= 820.0 {
            left_crumb.push(
                div()
                    .row()
                    .w(28.0)
                    .h(28.0)
                    .shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(t.radius.sm)
                    .border(1.0, c.border)
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(ACT_TOGGLE_DOCS_SIDEBAR)
                    .child(
                        Icon::new(IconKind::PanelLeftOpen)
                            .size(14.0)
                            .color(c.text_muted)
                            .build(arena, t),
                    )
                    .build(arena),
            );
        }
        let crumb = Breadcrumb::new([
            BreadcrumbItem::link("Docs", ACT_NAV_DOCS),
            BreadcrumbItem::link("Components", ACT_NAV_COMPONENTS),
            BreadcrumbItem::current(doc.category.label()),
        ])
        .separator("/")
        .build(arena, t);
        let slug_badge = Badge::new(doc.slug)
            .tone(BadgeTone::Neutral)
            .build(arena, t);
        left_crumb.extend([crumb, slug_badge]);

        let circle_nav = |arena: &mut UiArena, icon: IconKind, action: ActionId| {
            div()
                .row()
                .w(28.0)
                .h(28.0)
                .shrink_0()
                .items_center()
                .justify_center()
                .rounded(t.radius.full)
                .bg(c.surface)
                .border(1.0, c.border)
                .hover_bg(c.hover)
                .cursor(CursorStyle::Pointer)
                .on_click(action)
                .child(Icon::new(icon).size(14.0).color(c.text).build(arena, t))
                .build(arena)
        };
        let nav_arrows = div()
            .row()
            .items_center()
            .gap(6.0)
            .children([
                circle_nav(
                    arena,
                    IconKind::ChevronLeft,
                    ACT_SELECT_COMPONENT_BASE + prev_idx as u64,
                ),
                circle_nav(
                    arena,
                    IconKind::ChevronRight,
                    ACT_SELECT_COMPONENT_BASE + next_idx as u64,
                ),
            ])
            .build(arena);

        let top_bar = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .children([
                div()
                    .row()
                    .wrap()
                    .items_center()
                    .gap(8.0)
                    .children(left_crumb)
                    .build(arena),
                nav_arrows,
            ])
            .build(arena);

        // 2. Hero title + description + syntax switcher bar
        let title = text_bold(arena, doc.name, c.text, 30.0);
        let summary = div()
            .max_w(720.0)
            .child(text(arena, doc.summary, c.text_muted, 14.5))
            .build(arena);

        let syntax_pill = |arena: &mut UiArena, label: &str, active: bool, act: ActionId| {
            let ic = Icon::new(if act == ACT_CODE_SYNTAX_UI {
                IconKind::Sparkles
            } else {
                IconKind::Code
            })
            .size(12.5)
            .color(if active { c.accent } else { c.text_muted })
            .build(arena, t);
            let txt = text_medium(
                arena,
                label,
                if active { c.text } else { c.text_muted },
                12.0,
            );
            div()
                .row()
                .items_center()
                .gap(6.0)
                .px(11.0)
                .py(5.0)
                .rounded(t.radius.full)
                .bg(if active {
                    c.elevated
                } else {
                    c.canvas.with_alpha(0.0)
                })
                .border(
                    if active { 1.0 } else { 0.0 },
                    if active {
                        c.border_strong
                    } else {
                        c.canvas.with_alpha(0.0)
                    },
                )
                .hover_bg(c.hover)
                .cursor(CursorStyle::Pointer)
                .on_click(act)
                .children([ic, text_no_wrap(arena, txt)])
                .build(arena)
        };
        let syntax_group = div()
            .row()
            .items_center()
            .gap(2.0)
            .p(3.0)
            .rounded(t.radius.full)
            .bg(c.surface)
            .border(1.0, c.border)
            .children([
                syntax_pill(
                    arena,
                    "ui! Macro",
                    self.code_syntax == CodeSyntax::UiMacro,
                    ACT_CODE_SYNTAX_UI,
                ),
                syntax_pill(
                    arena,
                    "Builder API",
                    self.code_syntax == CodeSyntax::Builder,
                    ACT_CODE_SYNTAX_BUILDER,
                ),
            ])
            .build(arena);

        let engine_lbl = text_mono(arena, "eayui 0.20 · wgpu", c.text_secondary, 11.0);
        let engine_pill = div()
            .row()
            .items_center()
            .gap(6.0)
            .px(11.0)
            .py(6.0)
            .rounded(t.radius.full)
            .bg(c.surface)
            .border(1.0, c.border)
            .children([
                Icon::new(IconKind::Layers)
                    .size(12.5)
                    .color(c.accent)
                    .build(arena, t),
                text_no_wrap(arena, engine_lbl),
            ])
            .build(arena);

        let syntax_bar = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(10.0)
            .pt(4.0)
            .children([syntax_group, engine_pill])
            .build(arena);

        // 3. Unified Preview | Code | Playground stage card
        let kbd_ring = self.kbd_focus_ring_active;
        let stage_tab = |arena: &mut UiArena, label: &str, active: bool, action: ActionId| {
            let lbl = text_medium(
                arena,
                label,
                if active { c.text } else { c.text_muted },
                12.0,
            );
            let mut pill = div()
                .row()
                .items_center()
                .px(12.0)
                .py(5.0)
                .rounded(t.radius.full)
                .bg(if active {
                    c.elevated
                } else {
                    c.canvas.with_alpha(0.0)
                })
                .border(
                    if active { 1.0 } else { 0.0 },
                    if active && kbd_ring {
                        c.focus_ring
                    } else if active {
                        c.border_strong
                    } else {
                        c.canvas.with_alpha(0.0)
                    },
                )
                .hover_bg(c.hover)
                .cursor(CursorStyle::Pointer)
                .on_click(action)
                .child(text_no_wrap(arena, lbl));
            if active && kbd_ring {
                pill = pill.border(1.5, c.focus_ring);
            }
            pill.build(arena)
        };
        let mode_pills = div()
            .row()
            .items_center()
            .gap(2.0)
            .p(2.0)
            .rounded(t.radius.full)
            .bg(c.canvas.with_alpha(if t.is_dark() { 0.72 } else { 0.92 }))
            .border(1.0, c.border)
            .children([
                stage_tab(
                    arena,
                    "Preview",
                    self.detail_tab == DetailTab::Preview,
                    ACT_DETAIL_TAB_PREVIEW,
                ),
                stage_tab(
                    arena,
                    "Code",
                    self.detail_tab == DetailTab::Code,
                    ACT_DETAIL_TAB_CODE,
                ),
                stage_tab(
                    arena,
                    "Playground",
                    self.detail_tab == DetailTab::Playground,
                    ACT_DETAIL_TAB_PLAYGROUND,
                ),
            ])
            .build(arena);

        let vp_switcher = self.render_viewport_switcher(arena);
        let theme_btn = Button::new(self.preset.label())
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .on_click(ACT_CYCLE_THEME)
            .build(arena, t);
        let stage_top = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .px(12.0)
            .py(9.0)
            .bg(c.surface.with_alpha(if t.is_dark() { 0.86 } else { 0.96 }))
            .border_sides(eayui_core::BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
            .children([
                mode_pills,
                div()
                    .row()
                    .wrap()
                    .items_center()
                    .gap(6.0)
                    .children([vp_switcher, theme_btn])
                    .build(arena),
            ])
            .build(arena);

        let stage_body = match self.detail_tab {
            DetailTab::Preview => {
                let mut body_kids = Vec::new();
                if doc.supports_control_matrix {
                    let matrix_bar = self.render_control_matrix_bar(arena);
                    body_kids.push(matrix_bar);
                }
                let framed = self.render_stage_viewport(arena, t, |arena| {
                    build_preview(arena, t, id, &self.preview)
                });
                let preview_center = div()
                    .col()
                    .w_full()
                    .grow(1.0)
                    .min_h(260.0)
                    .items_center()
                    .justify_center()
                    .p(t.space.xl)
                    .child(framed)
                    .build(arena);
                body_kids.push(preview_center);
                div()
                    .col()
                    .w_full()
                    .bg(c.canvas)
                    .children(body_kids)
                    .build(arena)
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
                div()
                    .col()
                    .w_full()
                    .p(12.0)
                    .bg(c.canvas)
                    .child(code_card)
                    .build(arena)
            }
            DetailTab::Playground => div()
                .col()
                .w_full()
                .p(12.0)
                .bg(c.canvas)
                .child(self.render_playground_panel(arena, id))
                .build(arena),
        };

        let stage_card = div()
            .col()
            .w_full()
            .rounded(t.radius.lg)
            .border(1.0, c.border)
            .clip()
            .anchor(ANCHOR_COMP_PREVIEW)
            .children([stage_top, stage_body])
            .build(arena);

        // 4. Lower sections: Installation -> Usage -> Examples -> API Reference -> FAQ -> Related
        let install_section = self.render_comp_install_card(arena, doc);

        let usage_hdr = div()
            .row()
            .w_full()
            .anchor(ANCHOR_COMP_USAGE)
            .child(text_bold(arena, "Usage", c.text, 20.0))
            .build(arena);
        let formatted_import = format_import_for_syntax(doc.import_path, self.code_syntax);
        let import_box = self.render_code_block(arena, "Rust Import", &formatted_import, false);

        let examples_section = div()
            .col()
            .w_full()
            .anchor(ANCHOR_COMP_EXAMPLES)
            .child(self.render_component_examples(arena, id))
            .build(arena);

        let props_hdr = div()
            .row()
            .w_full()
            .anchor(ANCHOR_COMP_API)
            .child(text_bold(arena, "API Reference", c.text, 20.0))
            .build(arena);
        let prop_rows: Vec<TableRow<'_>> = doc
            .props
            .iter()
            .map(|&(name, ty, desc)| TableRow::new([name, ty, desc]))
            .collect();
        let vw = arena.viewport_width;
        let (prop_col_w, type_col_w) = if vw >= 1120.0 {
            (176.0, 204.0)
        } else if !arena.is_compact() {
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

        let faq_section = self.render_comp_faq_section(arena, doc);
        let related_section = self.render_comp_related_section(arena, id);

        // 5. Bottom Prev / Next component pager
        let prev = &COMPONENTS[prev_idx];
        let next = &COMPONENTS[next_idx];
        let pager = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(t.space.sm)
            .pt(8.0)
            .children([
                Button::new(format!("<- {}", prev.name))
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Sm)
                    .on_click(ACT_SELECT_COMPONENT_BASE + prev_idx as u64)
                    .build(arena, t),
                Button::new(format!("{} ->", next.name))
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Sm)
                    .on_click(ACT_SELECT_COMPONENT_BASE + next_idx as u64)
                    .build(arena, t),
            ])
            .build(arena);

        div()
            .col()
            .w_full()
            .gap(20.0)
            .pb(48.0)
            .children([
                top_bar,
                div()
                    .col()
                    .w_full()
                    .gap(8.0)
                    .children([title, summary])
                    .build(arena),
                syntax_bar,
                stage_card,
                install_section,
                div()
                    .col()
                    .w_full()
                    .gap(10.0)
                    .children([usage_hdr, import_box])
                    .build(arena),
                examples_section,
                div()
                    .col()
                    .w_full()
                    .gap(10.0)
                    .children([props_hdr, props_table])
                    .build(arena),
                faq_section,
                related_section,
                Separator::horizontal().margin(4.0).build(arena, t),
                pager,
            ])
            .build(arena)
    }

    fn render_control_matrix_bar(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let btn = |arena: &mut UiArena,
                   lbl: &str,
                   active: bool,
                   danger: bool,
                   act: eayui_core::Action| {
            Button::new(lbl)
                .variant(if active {
                    if danger {
                        ButtonVariant::Danger
                    } else {
                        ButtonVariant::Secondary
                    }
                } else {
                    ButtonVariant::Ghost
                })
                .size(ControlSize::Sm)
                .on_click(act)
                .build(arena, t)
        };
        let is_default = !self.preview.control_state.focused
            && !self.preview.control_state.disabled
            && !self.preview.input_invalid;
        div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .gap(4.0)
            .px(12.0)
            .py(7.0)
            .bg(c.surface.with_alpha(0.45))
            .border_sides(eayui_core::BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
            .children([
                btn(
                    arena,
                    "Sm",
                    self.preview.size == ControlSize::Sm,
                    false,
                    eayui_core::Action::from(crate::Msg::Preview(crate::PreviewMsg::SizeSm)),
                ),
                btn(
                    arena,
                    "Md",
                    self.preview.size == ControlSize::Md,
                    false,
                    eayui_core::Action::from(crate::Msg::Preview(crate::PreviewMsg::SizeMd)),
                ),
                btn(
                    arena,
                    "Lg",
                    self.preview.size == ControlSize::Lg,
                    false,
                    eayui_core::Action::from(crate::Msg::Preview(crate::PreviewMsg::SizeLg)),
                ),
                Separator::vertical().length(14.0).build(arena, t),
                btn(
                    arena,
                    "Default",
                    is_default,
                    false,
                    eayui_core::Action::from(crate::Msg::Preview(crate::PreviewMsg::StateDefault)),
                ),
                btn(
                    arena,
                    "Focused",
                    self.preview.control_state.focused,
                    false,
                    eayui_core::Action::from(crate::Msg::Preview(crate::PreviewMsg::StateFocused)),
                ),
                btn(
                    arena,
                    "Disabled",
                    self.preview.control_state.disabled,
                    false,
                    eayui_core::Action::from(crate::Msg::Preview(crate::PreviewMsg::StateDisabled)),
                ),
                btn(
                    arena,
                    "Invalid",
                    self.preview.input_invalid,
                    true,
                    eayui_core::Action::from(crate::Msg::Preview(crate::PreviewMsg::StateInvalid)),
                ),
            ])
            .build(arena)
    }
}
