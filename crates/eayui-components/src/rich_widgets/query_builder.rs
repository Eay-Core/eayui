//! Visual multi-condition AND/OR [`QueryBuilder`] for data-heavy workspaces and analytics consoles.

use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, CursorStyle, EayTheme, NodeId, UiArena, div, text,
    text_medium, text_mono, text_no_wrap, text_semibold,
};
use eayui_icons::{Icon, IconKind};

use super::query_builder_model::{QueryCombinator, QueryRule, format_query_sql};

/// Visual GPU-instanced AND/OR rule builder with live SQL expression readout.
#[derive(Debug, Clone)]
pub struct QueryBuilder<'a> {
    combinator: QueryCombinator,
    rules: &'a [QueryRule<'a>],
    title: Cow<'a, str>,
    match_count: Option<usize>,
    width: Option<f32>,
    show_sql_preview: bool,
    copied_sql: bool,
    on_toggle_combinator: Option<ActionId>,
    on_toggle_rule_base: Option<ActionId>,
    on_cycle_op_base: Option<ActionId>,
    on_remove_rule_base: Option<ActionId>,
    on_add_rule: Option<ActionId>,
    on_clear_all: Option<ActionId>,
    on_copy_sql: Option<ActionId>,
}

impl<'a> QueryBuilder<'a> {
    /// Creates a new [`QueryBuilder`] for `rules` joined by `combinator`.
    #[must_use]
    pub fn new(combinator: QueryCombinator, rules: &'a [QueryRule<'a>]) -> Self {
        Self {
            combinator,
            rules,
            title: Cow::Borrowed("Query Builder"),
            match_count: None,
            width: None,
            show_sql_preview: true,
            copied_sql: false,
            on_toggle_combinator: None,
            on_toggle_rule_base: None,
            on_cycle_op_base: None,
            on_remove_rule_base: None,
            on_add_rule: None,
            on_clear_all: None,
            on_copy_sql: None,
        }
    }

    /// Sets the header title.
    #[must_use]
    pub fn title(mut self, title: impl Into<Cow<'a, str>>) -> Self {
        self.title = title.into();
        self
    }

    /// Displays a live matching record count badge in the header.
    #[must_use]
    pub fn match_count(mut self, count: usize) -> Self {
        self.match_count = Some(count);
        self
    }

    /// Constrains the builder width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Controls visibility of the live generated SQL preview footer.
    #[must_use]
    pub fn show_sql_preview(mut self, show: bool) -> Self {
        self.show_sql_preview = show;
        self
    }

    /// Sets whether the SQL copy action recently succeeded.
    #[must_use]
    pub fn copied_sql(mut self, copied: bool) -> Self {
        self.copied_sql = copied;
        self
    }

    /// Action triggered when clicking the `ALL (AND)` / `ANY (OR)` combinator pill.
    #[must_use]
    pub fn on_toggle_combinator(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle_combinator = Some(action.into().id());
        self
    }

    /// Message for toggling rule `i` enabled/disabled: `make(i)` for index `i`.
    #[must_use]
    pub fn on_toggle_rule<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_toggle_rule_base = Some(eayui_core::indexed(make));
        self
    }

    /// Message for cycling rule `i`'s comparison operator: `make(i)` for index `i`.
    #[must_use]
    pub fn on_cycle_op<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_cycle_op_base = Some(eayui_core::indexed(make));
        self
    }

    /// Message for removing rule `i`: `make(i)` for index `i`.
    #[must_use]
    pub fn on_remove_rule<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_remove_rule_base = Some(eayui_core::indexed(make));
        self
    }

    /// Action triggered when clicking `+ Add Rule`.
    #[must_use]
    pub fn on_add_rule(mut self, action: impl Into<Action>) -> Self {
        self.on_add_rule = Some(action.into().id());
        self
    }

    /// Action triggered when clicking `Clear`.
    #[must_use]
    pub fn on_clear_all(mut self, action: impl Into<Action>) -> Self {
        self.on_clear_all = Some(action.into().id());
        self
    }

    /// Action triggered when clicking `Copy SQL`.
    #[must_use]
    pub fn on_copy_sql(mut self, action: impl Into<Action>) -> Self {
        self.on_copy_sql = Some(action.into().id());
        self
    }

    /// Builds the [`QueryBuilder`] node tree into `arena`.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let icon = Icon::new(IconKind::Filter)
            .size(14.0)
            .color(c.accent)
            .build(arena, theme);
        let title_raw = text_semibold(arena, self.title.as_ref(), c.text, theme.type_scale.label);
        let title_lbl = text_no_wrap(arena, title_raw);

        let comb_raw = text_semibold(arena, self.combinator.label(), c.accent, 11.0);
        let comb_lbl = text_no_wrap(arena, comb_raw);
        let mut comb_pill = div()
            .row()
            .items_center()
            .px(8.0)
            .py(3.0)
            .bg(c.accent.with_alpha(0.14))
            .hover_bg(c.accent.with_alpha(0.24))
            .border(1.0, c.accent.with_alpha(0.45))
            .rounded(99.0)
            .cursor(CursorStyle::Pointer)
            .child(comb_lbl);
        if let Some(act) = self.on_toggle_combinator {
            comb_pill = comb_pill
                .on_click(Action::from_id(act))
                .accessible(Accessible::new(
                    AccessRole::Button,
                    format!("Combinator {}", self.combinator.label()),
                ));
        }
        let comb_node = comb_pill.build(arena);

        let mut hdr_left = vec![icon, title_lbl, comb_node];
        if let Some(count) = self.match_count {
            let cnt_raw = text_mono(
                arena,
                format!("{count} matches"),
                c.text_muted,
                theme.type_scale.caption,
            );
            hdr_left.push(
                div()
                    .row()
                    .px(7.0)
                    .py(2.0)
                    .bg(c.elevated)
                    .border(1.0, c.border)
                    .rounded(theme.radius.sm)
                    .child(text_no_wrap(arena, cnt_raw))
                    .build(arena),
            );
        }

        let mut hdr_right = Vec::new();
        if let Some(act) = self.on_add_rule {
            let plus = Icon::new(IconKind::Plus)
                .size(11.0)
                .color(c.text)
                .build(arena, theme);
            let add_raw = text_medium(arena, "Add Rule", c.text, 11.5);
            hdr_right.push(
                div()
                    .row()
                    .items_center()
                    .gap(4.0)
                    .px(9.0)
                    .py(4.0)
                    .bg(c.elevated)
                    .hover_bg(c.hover)
                    .border(1.0, c.border)
                    .rounded(theme.radius.sm)
                    .cursor(CursorStyle::Pointer)
                    .on_click(Action::from_id(act))
                    .accessible(Accessible::new(AccessRole::Button, "Add rule"))
                    .children([plus, text_no_wrap(arena, add_raw)])
                    .build(arena),
            );
        }
        if let Some(act) = self.on_clear_all
            && !self.rules.is_empty()
        {
            let clr_raw = text_medium(arena, "Clear", c.text_muted, 11.5);
            hdr_right.push(
                div()
                    .row()
                    .items_center()
                    .px(8.0)
                    .py(4.0)
                    .rounded(theme.radius.sm)
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(Action::from_id(act))
                    .accessible(Accessible::new(AccessRole::Button, "Clear rules"))
                    .child(text_no_wrap(arena, clr_raw))
                    .build(arena),
            );
        }

        let header = div()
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
                    .children(hdr_left)
                    .build(arena),
                div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .children(hdr_right)
                    .build(arena),
            ])
            .build(arena);

        let rules_body = if self.rules.is_empty() {
            let empty_msg = text(
                arena,
                "No rules active — showing all records. Click \"+ Add Rule\" to filter.",
                c.text_muted,
                theme.type_scale.small,
            );
            div()
                .row()
                .w_full()
                .px(12.0)
                .py(14.0)
                .bg(c.canvas)
                .border(1.0, c.border)
                .rounded(theme.radius.md)
                .child(empty_msg)
                .build(arena)
        } else {
            let mut rows = Vec::with_capacity(self.rules.len());
            for (i, rule) in self.rules.iter().enumerate() {
                rows.push(self.build_rule_row(arena, theme, i, rule));
            }
            let rail = div()
                .w(2.0)
                .shrink_0()
                .rounded(1.0)
                .bg(c.accent.with_alpha(0.35))
                .build(arena);
            let stack = div()
                .col()
                .grow(1.0)
                .min_w(0.0)
                .gap(6.0)
                .children(rows)
                .build(arena);
            div()
                .row()
                .w_full()
                .items_stretch()
                .gap(10.0)
                .children([rail, stack])
                .build(arena)
        };

        let mut parts = vec![header, rules_body];

        if self.show_sql_preview {
            let sql = format_query_sql(self.combinator, self.rules);
            let db_icon = Icon::new(IconKind::Database)
                .size(12.0)
                .color(c.text_muted)
                .build(arena, theme);
            let sql_node = div()
                .grow(1.0)
                .min_w(0.0)
                .child(text_mono(arena, sql, c.text_secondary, 11.5))
                .build(arena);
            let mut sql_kids = vec![db_icon, sql_node];
            if let Some(act) = self.on_copy_sql {
                let copy_lbl_raw = text_medium(
                    arena,
                    if self.copied_sql {
                        "Copied!"
                    } else {
                        "Copy SQL"
                    },
                    if self.copied_sql {
                        c.accent
                    } else {
                        c.text_muted
                    },
                    11.0,
                );
                sql_kids.push(
                    div()
                        .row()
                        .shrink_0()
                        .items_center()
                        .gap(4.0)
                        .px(7.0)
                        .py(3.0)
                        .bg(c.elevated)
                        .hover_bg(c.hover)
                        .border(1.0, c.border)
                        .rounded(theme.radius.sm)
                        .cursor(CursorStyle::Pointer)
                        .on_click(Action::from_id(act))
                        .accessible(Accessible::new(AccessRole::Button, "Copy SQL"))
                        .child(text_no_wrap(arena, copy_lbl_raw))
                        .build(arena),
                );
            }
            parts.push(
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(8.0)
                    .px(10.0)
                    .py(7.0)
                    .bg(c.canvas)
                    .border(1.0, c.border)
                    .rounded(theme.radius.md)
                    .children(sql_kids)
                    .build(arena),
            );
        }

        let mut root = div()
            .col()
            .gap(10.0)
            .p(14.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(theme.radius.lg)
            .children(parts);
        root = match self.width {
            Some(w) => root.w_full().max_w(w),
            None => root.w_full(),
        };
        root.accessible(eayui_core::Accessible::new(
            eayui_core::AccessRole::Group,
            "Query builder",
        ))
        .build(arena)
    }

    fn build_rule_row(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        idx: usize,
        rule: &QueryRule<'_>,
    ) -> NodeId {
        let c = &theme.colors;
        let prefix_str = if idx == 0 {
            "WHERE"
        } else {
            self.combinator.sql_keyword()
        };
        let prefix_raw = text_mono(
            arena,
            prefix_str,
            if rule.enabled { c.accent } else { c.text_muted },
            10.5,
        );
        let prefix = div()
            .row()
            .w(46.0)
            .shrink_0()
            .child(text_no_wrap(arena, prefix_raw))
            .build(arena);

        let dot_inner = div()
            .w(8.0)
            .h(8.0)
            .rounded(4.0)
            .bg(if rule.enabled { c.accent } else { c.border })
            .build(arena);
        let mut dot_btn = div()
            .row()
            .w(20.0)
            .h(20.0)
            .shrink_0()
            .items_center()
            .justify_center()
            .rounded(theme.radius.sm)
            .hover_bg(c.hover)
            .cursor(CursorStyle::Pointer)
            .child(dot_inner);
        if let Some(base) = self.on_toggle_rule_base {
            dot_btn = dot_btn
                .on_click(Action::from_id(base + idx as ActionId))
                .accessible(Accessible::new(
                    AccessRole::Button,
                    format!("Toggle rule on {}", rule.field),
                ));
        }
        let dot_node = dot_btn.build(arena);

        let field_raw = text_semibold(
            arena,
            rule.field.as_ref(),
            if rule.enabled { c.text } else { c.text_muted },
            12.0,
        );
        let field_chip = div()
            .row()
            .px(8.0)
            .py(4.0)
            .bg(c.elevated)
            .border(1.0, c.border)
            .rounded(theme.radius.sm)
            .child(text_no_wrap(arena, field_raw))
            .build(arena);

        let op_raw = text_mono(arena, rule.operator.label(), c.accent, 11.5);
        let mut op_chip = div()
            .row()
            .px(8.0)
            .py(4.0)
            .bg(c.accent.with_alpha(if rule.enabled { 0.12 } else { 0.05 }))
            .hover_bg(c.accent.with_alpha(0.22))
            .border(1.0, c.accent.with_alpha(0.32))
            .rounded(theme.radius.sm)
            .cursor(CursorStyle::Pointer)
            .child(text_no_wrap(arena, op_raw));
        if let Some(base) = self.on_cycle_op_base {
            op_chip = op_chip
                .on_click(Action::from_id(base + idx as ActionId))
                .accessible(Accessible::new(
                    AccessRole::Button,
                    format!("Operator for {}: {}", rule.field, rule.operator.label()),
                ));
        }
        let op_node = op_chip.build(arena);

        let val_raw = text_mono(
            arena,
            rule.value.as_ref(),
            if rule.enabled { c.text } else { c.text_muted },
            12.0,
        );
        let val_chip = div()
            .row()
            .grow(1.0)
            .min_w(90.0)
            .px(8.0)
            .py(4.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(theme.radius.sm)
            .child(val_raw)
            .build(arena);

        let mut kids = vec![prefix, dot_node, field_chip, op_node, val_chip];
        if let Some(base) = self.on_remove_rule_base {
            let x_icon = Icon::new(IconKind::Close)
                .size(11.0)
                .color(c.text_muted)
                .build(arena, theme);
            kids.push(
                div()
                    .row()
                    .w(24.0)
                    .h(24.0)
                    .shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(theme.radius.sm)
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(Action::from_id(base + idx as ActionId))
                    .accessible(Accessible::new(
                        AccessRole::Button,
                        format!("Remove rule on {}", rule.field),
                    ))
                    .child(x_icon)
                    .build(arena),
            );
        }

        div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .gap(6.0)
            .px(8.0)
            .py(6.0)
            .bg(if rule.enabled {
                c.canvas.with_alpha(0.65)
            } else {
                c.canvas.with_alpha(0.3)
            })
            .border(1.0, c.border)
            .rounded(theme.radius.md)
            .children(kids)
            .build(arena)
    }
}
