//! Dual-pane [`TransferList`] shuttle picker for moving items between source and target lists.

use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, CursorStyle, EayTheme, FocusNav, NodeId, Rgba,
    UiArena, div, text, text_medium, text_semibold,
};
use eayui_icons::{Icon, IconKind};

/// Single selectable item displayed in either the source or target pane of [`TransferList`].
#[derive(Debug, Clone)]
pub struct TransferItem<'a> {
    /// Primary item label.
    pub label: Cow<'a, str>,
    /// Optional secondary badge or metadata tag shown on the trailing edge.
    pub meta: Option<Cow<'a, str>>,
    /// Whether this item is currently checked for transfer.
    pub selected: bool,
    /// When `false`, the item resides in the source pane; when `true`, in the target pane.
    pub in_target: bool,
    /// Prevents toggling or moving this item.
    pub disabled: bool,
}

impl<'a> TransferItem<'a> {
    /// Creates an unselected source-pane item.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
            meta: None,
            selected: false,
            in_target: false,
            disabled: false,
        }
    }

    /// Sets an optional trailing metadata tag.
    #[must_use]
    pub fn meta(mut self, meta: impl Into<Cow<'a, str>>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    /// Marks the item as checked for transfer.
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Places the item in the target (`true`) or source (`false`) pane.
    #[must_use]
    pub fn in_target(mut self, in_target: bool) -> Self {
        self.in_target = in_target;
        self
    }

    /// Marks the item as disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Optional style overrides for [`TransferList`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TransferListStyle {
    /// Override pane surface colour.
    pub pane_bg: Option<Rgba>,
    /// Override pane header background colour.
    pub header_bg: Option<Rgba>,
    /// Override selected row highlight tint.
    pub selected_bg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override corner radius.
    pub radius: Option<f32>,
}

/// Resolved colours and geometry for [`TransferList`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedTransferListStyle {
    /// Pane body background.
    pub pane_bg: Rgba,
    /// Pane header background.
    pub header_bg: Rgba,
    /// Selected row background tint.
    pub selected_bg: Rgba,
    /// Hover row background tint.
    pub hover_bg: Rgba,
    /// Hairline border colour.
    pub border: Rgba,
    /// Primary text colour.
    pub text: Rgba,
    /// Muted text colour.
    pub text_muted: Rgba,
    /// Accent fill for checked boxes and active counts.
    pub accent: Rgba,
    /// Text colour on accent surfaces.
    pub on_accent: Rgba,
    /// Outer corner radius.
    pub radius: f32,
}

/// Pure style resolution for [`TransferList`] using [`EayTheme`] tokens.
#[must_use]
pub fn resolve_transfer_list_style(
    theme: &EayTheme,
    overrides: TransferListStyle,
) -> ResolvedTransferListStyle {
    ResolvedTransferListStyle {
        pane_bg: overrides.pane_bg.unwrap_or(theme.colors.surface),
        header_bg: overrides.header_bg.unwrap_or(theme.colors.elevated),
        selected_bg: overrides
            .selected_bg
            .unwrap_or(theme.colors.accent.with_alpha(0.14)),
        hover_bg: theme.colors.elevated,
        border: overrides.border.unwrap_or(theme.colors.border),
        text: theme.colors.text,
        text_muted: theme.colors.text_muted,
        accent: theme.colors.accent,
        on_accent: theme.colors.on_accent,
        radius: overrides.radius.unwrap_or(theme.radius.md),
    }
}

/// Dual-pane shuttle list allowing users to transfer items between Available and Assigned columns.
pub struct TransferList<'a> {
    items: &'a [TransferItem<'a>],
    source_title: Cow<'a, str>,
    target_title: Cow<'a, str>,
    empty_source: Cow<'a, str>,
    empty_target: Cow<'a, str>,
    width: f32,
    pane_height: f32,
    on_toggle_base: Option<ActionId>,
    on_move_right: Option<ActionId>,
    on_move_left: Option<ActionId>,
    on_move_all_right: Option<ActionId>,
    on_move_all_left: Option<ActionId>,
    on_toggle_all_source: Option<ActionId>,
    on_toggle_all_target: Option<ActionId>,
    style: TransferListStyle,
}

impl<'a> TransferList<'a> {
    /// Creates a new [`TransferList`] over `items`.
    #[must_use]
    pub fn new(items: &'a [TransferItem<'a>]) -> Self {
        Self {
            items,
            source_title: Cow::Borrowed("Available"),
            target_title: Cow::Borrowed("Assigned"),
            empty_source: Cow::Borrowed("All items assigned"),
            empty_target: Cow::Borrowed("No items assigned yet"),
            width: 580.0,
            pane_height: 224.0,
            on_toggle_base: None,
            on_move_right: None,
            on_move_left: None,
            on_move_all_right: None,
            on_move_all_left: None,
            on_toggle_all_source: None,
            on_toggle_all_target: None,
            style: TransferListStyle::default(),
        }
    }

    /// Sets the titles of the source (left) and target (right) panes.
    #[must_use]
    pub fn titles(
        mut self,
        source: impl Into<Cow<'a, str>>,
        target: impl Into<Cow<'a, str>>,
    ) -> Self {
        self.source_title = source.into();
        self.target_title = target.into();
        self
    }

    /// Sets the empty-state messages for source and target panes.
    #[must_use]
    pub fn empty_labels(
        mut self,
        source: impl Into<Cow<'a, str>>,
        target: impl Into<Cow<'a, str>>,
    ) -> Self {
        self.empty_source = source.into();
        self.empty_target = target.into();
        self
    }

    /// Sets the overall horizontal width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(360.0);
        self
    }

    /// Sets the list viewport height for each pane.
    #[must_use]
    pub fn pane_height(mut self, height: f32) -> Self {
        self.pane_height = height.max(120.0);
        self
    }

    /// Sets the base [`ActionId`] dispatched when row `i` is toggled (`base + i`).
    #[must_use]
    pub fn on_toggle<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_toggle_base = Some(eayui_core::indexed(make));
        self
    }

    /// Wires the four shuttle transfer buttons: selected right, selected left, all right, all left.
    #[must_use]
    pub fn on_move(
        mut self,
        to_target: impl Into<Action>,
        to_source: impl Into<Action>,
        all_to_target: impl Into<Action>,
        all_to_source: impl Into<Action>,
    ) -> Self {
        self.on_move_right = Some(to_target.into().id());
        self.on_move_left = Some(to_source.into().id());
        self.on_move_all_right = Some(all_to_target.into().id());
        self.on_move_all_left = Some(all_to_source.into().id());
        self
    }

    /// Wires the header "Select all" toggles for the source and target panes.
    #[must_use]
    pub fn on_toggle_all(mut self, source: impl Into<Action>, target: impl Into<Action>) -> Self {
        self.on_toggle_all_source = Some(source.into().id());
        self.on_toggle_all_target = Some(target.into().id());
        self
    }

    /// Applies style overrides.
    #[must_use]
    pub fn style(mut self, style: TransferListStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the dual-pane shuttle widget into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_transfer_list_style(theme, self.style);
        let src_total = self.items.iter().filter(|i| !i.in_target).count();
        let dst_total = self.items.len() - src_total;
        let src_sel = self
            .items
            .iter()
            .filter(|i| !i.in_target && i.selected && !i.disabled)
            .count();
        let dst_sel = self
            .items
            .iter()
            .filter(|i| i.in_target && i.selected && !i.disabled)
            .count();
        let src_movable = self.items.iter().any(|i| !i.in_target && !i.disabled);
        let dst_movable = self.items.iter().any(|i| i.in_target && !i.disabled);

        let left_pane = self.build_pane(
            arena,
            theme,
            &s,
            false,
            &self.source_title,
            &self.empty_source,
            src_sel,
            src_total,
            self.on_toggle_all_source,
        );
        let right_pane = self.build_pane(
            arena,
            theme,
            &s,
            true,
            &self.target_title,
            &self.empty_target,
            dst_sel,
            dst_total,
            self.on_toggle_all_target,
        );

        let controls = div()
            .col()
            .items_center()
            .justify_center()
            .gap(theme.space.xs)
            .px(theme.space.xs)
            .children([
                shuttle_btn(
                    arena,
                    theme,
                    &s,
                    IconKind::ArrowRight,
                    "Move selected right",
                    src_sel > 0,
                    self.on_move_right,
                ),
                shuttle_btn(
                    arena,
                    theme,
                    &s,
                    IconKind::ArrowRightToLine,
                    "Move all right",
                    src_movable,
                    self.on_move_all_right,
                ),
                shuttle_btn(
                    arena,
                    theme,
                    &s,
                    IconKind::ArrowLeft,
                    "Move selected left",
                    dst_sel > 0,
                    self.on_move_left,
                ),
                shuttle_btn(
                    arena,
                    theme,
                    &s,
                    IconKind::ArrowLeftToLine,
                    "Move all left",
                    dst_movable,
                    self.on_move_all_left,
                ),
            ])
            .build(arena);

        div()
            .row()
            .w(self.width)
            .items_stretch()
            .gap(theme.space.sm)
            .accessible(Accessible::new(AccessRole::Group, "Transfer list"))
            .children([left_pane, controls, right_pane])
            .build(arena)
    }

    #[allow(clippy::too_many_arguments)]
    fn build_pane(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        s: &ResolvedTransferListStyle,
        target_side: bool,
        title: &str,
        empty_msg: &str,
        selected_count: usize,
        total_count: usize,
        toggle_all_action: Option<ActionId>,
    ) -> NodeId {
        let count_text = format!("{selected_count}/{total_count}");
        let all_checked = total_count > 0 && selected_count == total_count;

        let mut hdr_left = div().row().items_center().gap(theme.space.xs).children([
            mini_check(arena, theme, s, all_checked, total_count == 0),
            text_semibold(arena, title, s.text, theme.type_scale.small),
        ]);
        if let Some(act) = toggle_all_action
            && total_count > 0
        {
            hdr_left = hdr_left
                .on_click(Action::from_id(act))
                .accessible(
                    Accessible::new(AccessRole::CheckBox, format!("Select all {title}"))
                        .checked(all_checked),
                )
                .cursor(CursorStyle::Pointer);
        }

        let count_pill = div()
            .row()
            .px(theme.space.xs)
            .py(2.0)
            .rounded(theme.radius.sm)
            .bg(if selected_count > 0 {
                s.selected_bg
            } else {
                s.pane_bg
            })
            .border(1.0, s.border)
            .child(text_medium(
                arena,
                count_text,
                if selected_count > 0 {
                    s.accent
                } else {
                    s.text_muted
                },
                theme.type_scale.caption,
            ))
            .build(arena);

        let header = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(theme.space.sm)
            .py(theme.space.xs + 2.0)
            .bg(s.header_bg)
            .border(1.0, s.border)
            .children([hdr_left.build(arena), count_pill])
            .build(arena);

        let mut rows = Vec::new();
        for (idx, item) in self.items.iter().enumerate() {
            if item.in_target != target_side {
                continue;
            }
            let bg = if item.selected {
                s.selected_bg
            } else {
                s.pane_bg.with_alpha(0.0)
            };
            let label_col = if item.disabled { s.text_muted } else { s.text };
            let mut row_kids = vec![
                mini_check(arena, theme, s, item.selected, item.disabled),
                text_medium(
                    arena,
                    item.label.as_ref(),
                    label_col,
                    theme.type_scale.small,
                ),
            ];
            let left_grp = div()
                .row()
                .items_center()
                .gap(theme.space.xs)
                .children(row_kids.drain(..))
                .build(arena);
            let mut outer_kids = vec![left_grp];
            if let Some(meta) = &item.meta {
                outer_kids.push(
                    div()
                        .row()
                        .px(theme.space.xs)
                        .py(1.0)
                        .rounded(theme.radius.sm)
                        .bg(s.header_bg)
                        .child(text(
                            arena,
                            meta.as_ref(),
                            s.text_muted,
                            theme.type_scale.caption,
                        ))
                        .build(arena),
                );
            }
            let mut row = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .px(theme.space.sm)
                .py(theme.space.xs)
                .rounded(theme.radius.sm)
                .bg(bg)
                .children(outer_kids);
            if item.disabled {
                row = row.opacity(0.5);
            } else {
                row = row.hover_bg(s.hover_bg).cursor(CursorStyle::Pointer);
                if let Some(base) = self.on_toggle_base {
                    row = row.on_click(Action::from_id(base + idx as ActionId));
                }
            }
            row = row.accessible(
                Accessible::new(AccessRole::CheckBox, item.label.as_ref())
                    .checked(item.selected)
                    .disabled(item.disabled),
            );
            rows.push(row.build(arena));
        }

        if rows.is_empty() {
            rows.push(
                div()
                    .col()
                    .w_full()
                    .h(self.pane_height - 24.0)
                    .items_center()
                    .justify_center()
                    .child(text(
                        arena,
                        empty_msg,
                        s.text_muted,
                        theme.type_scale.caption,
                    ))
                    .build(arena),
            );
        }

        let body = div()
            .col()
            .w_full()
            .min_h(self.pane_height)
            .p(theme.space.xs)
            .gap(2.0)
            .focus_nav(FocusNav::Vertical)
            .children(rows)
            .build(arena);

        div()
            .col()
            .grow(1.0)
            .bg(s.pane_bg)
            .border(1.0, s.border)
            .rounded(s.radius)
            .clip()
            .children([header, body])
            .build(arena)
    }
}

fn mini_check(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: &ResolvedTransferListStyle,
    checked: bool,
    disabled: bool,
) -> NodeId {
    let mut b = div()
        .row()
        .w(15.0)
        .h(15.0)
        .items_center()
        .justify_center()
        .rounded(4.0)
        .bg(if checked { s.accent } else { s.pane_bg })
        .border(1.0, if checked { s.accent } else { s.border });
    if disabled {
        b = b.opacity(0.5);
    }
    if checked {
        b = b.child(text_semibold(
            arena,
            "✓",
            s.on_accent,
            theme.type_scale.caption - 1.0,
        ));
    }
    b.build(arena)
}

fn shuttle_btn(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: &ResolvedTransferListStyle,
    icon: IconKind,
    label: &str,
    enabled: bool,
    action: Option<ActionId>,
) -> NodeId {
    let icon_color = if enabled { s.text } else { s.text_muted };
    let glyph = Icon::new(icon)
        .size(14.0)
        .color(icon_color)
        .build(arena, theme);
    let mut b = div()
        .row()
        .w(34.0)
        .h(30.0)
        .items_center()
        .justify_center()
        .rounded(theme.radius.sm)
        .bg(s.header_bg)
        .border(1.0, s.border)
        .accessible(Accessible::new(AccessRole::Button, label).disabled(!enabled))
        .child(glyph);
    if enabled {
        b = b.hover_bg(s.selected_bg).cursor(CursorStyle::Pointer);
        if let Some(act) = action {
            b = b.on_click(Action::from_id(act));
        }
    } else {
        b = b.opacity(0.42);
    }
    b.build(arena)
}

#[cfg(test)]
#[path = "transfer_list_tests.rs"]
mod tests;
