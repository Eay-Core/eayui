//! [`MultiSelect`] — multi-choice dropdown selector matching [`crate::Select`] styling
//! (`label`, `hint`, `error`, `disabled`, `invalid`, `size`, `style`), with search,
//! select-all/clear, max selections, `"+N"` chip collapse, and Backspace chip removal (#214).

use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, FocusNav, NamedKey, NodeId, UiArena, div,
    text, text_medium,
};

use crate::{
    BORDER_W, ControlSize, ControlState, Icon, IconKind, SELECT_Z_INDEX, SelectStyle,
    resolve_select_style,
};

/// A selectable option inside a [`MultiSelect`].
#[derive(Debug, Clone)]
pub struct MultiSelectOption<'a> {
    /// Display label.
    pub label: Cow<'a, str>,
    /// Whether this option is currently selected.
    pub selected: bool,
    /// Action dispatched when toggled.
    pub on_toggle: ActionId,
}

impl<'a> MultiSelectOption<'a> {
    /// Creates a new [`MultiSelectOption`].
    #[must_use]
    pub fn new(
        label: impl Into<Cow<'a, str>>,
        selected: bool,
        on_toggle: impl Into<Action>,
    ) -> Self {
        Self {
            label: label.into(),
            selected,
            on_toggle: on_toggle.into().id(),
        }
    }
}

/// Multi-choice dropdown selector displaying selected chips in its trigger (#214).
///
/// Matches [`crate::Select`] form chrome (`label`, `hint`, `error`, `disabled`, `invalid`,
/// `size`, `style`) and supports search filtering, select-all/clear, a maximum selection cap,
/// `"+N"` chip overflow collapsing, and Backspace removal of the last chip.
///
/// **Versus [`crate::Combobox`]**: use `MultiSelect` when you want a `Select`-style dropdown
/// trigger with chip overflow (`+N`), Select All / Clear actions, and a max-selection cap;
/// use `Combobox` when you want an inline search-first input with creatable or grouped options.
#[derive(Debug, Clone)]
pub struct MultiSelect<'a> {
    options: Vec<MultiSelectOption<'a>>,
    placeholder: Cow<'a, str>,
    label: Option<Cow<'a, str>>,
    hint: Option<Cow<'a, str>>,
    error_message: Option<Cow<'a, str>>,
    open: bool,
    on_toggle_open: ActionId,
    on_dismiss: Option<ActionId>,
    width: f32,
    max_height: f32,
    size: ControlSize,
    disabled: bool,
    invalid: bool,
    style: SelectStyle,
    searchable: bool,
    max_selected: Option<usize>,
    max_visible_chips: usize,
    on_select_all: Option<ActionId>,
    on_clear: Option<ActionId>,
}

impl<'a> MultiSelect<'a> {
    /// Creates a new [`MultiSelect`] with `options`.
    #[must_use]
    pub fn new(
        options: impl IntoIterator<Item = MultiSelectOption<'a>>,
        open: bool,
        on_toggle_open: impl Into<Action>,
    ) -> Self {
        Self {
            options: options.into_iter().collect(),
            placeholder: Cow::Borrowed("Select options..."),
            label: None,
            hint: None,
            error_message: None,
            open,
            on_toggle_open: on_toggle_open.into().id(),
            on_dismiss: None,
            width: 300.0,
            max_height: 240.0,
            size: ControlSize::Md,
            disabled: false,
            invalid: false,
            style: SelectStyle::default(),
            searchable: false,
            max_selected: None,
            max_visible_chips: 3,
            on_select_all: None,
            on_clear: None,
        }
    }

    /// Sets placeholder text when no options are selected (default `"Select options..."`).
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets an optional field label above the trigger (matches [`crate::Select::label`]).
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets helper/hint text displayed below the trigger when no error is shown.
    #[must_use]
    pub fn hint(mut self, hint: impl Into<Cow<'a, str>>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Sets an error message below the trigger and marks the control invalid.
    #[must_use]
    pub fn error(mut self, message: impl Into<Cow<'a, str>>) -> Self {
        self.error_message = Some(message.into());
        self.invalid = true;
        self
    }

    /// Marks the control disabled (non-interactive).
    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks the control visually invalid (`theme.colors.danger` border).
    #[must_use]
    pub const fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Sets the control size (`Sm`, `Md`, `Lg`) matching [`crate::Select`].
    #[must_use]
    pub const fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Applies per-instance [`SelectStyle`] overrides matching [`crate::Select`].
    #[must_use]
    pub const fn style(mut self, style: SelectStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets the dismiss action when clicking outside the open dropdown.
    #[must_use]
    pub fn on_dismiss(mut self, action: impl Into<Action>) -> Self {
        self.on_dismiss = Some(action.into().id());
        self
    }

    /// Enables an inline search filter inside the open dropdown for long lists (#214).
    #[must_use]
    pub const fn searchable(mut self, searchable: bool) -> Self {
        self.searchable = searchable;
        self
    }

    /// Caps the maximum number of selected options; unselected items become disabled at the cap.
    #[must_use]
    pub const fn max_selected(mut self, max: Option<usize>) -> Self {
        self.max_selected = max;
        self
    }

    /// Maximum number of chips rendered in the trigger before collapsing the rest to `"+N"`
    /// (defaults to `3`).
    #[must_use]
    pub fn max_visible_chips(mut self, count: usize) -> Self {
        self.max_visible_chips = count.max(1);
        self
    }

    /// Adds a `"Select all"` button inside the open dropdown header.
    #[must_use]
    pub fn on_select_all(mut self, action: impl Into<Action>) -> Self {
        self.on_select_all = Some(action.into().id());
        self
    }

    /// Adds a `"Clear"` button inside the open dropdown header.
    #[must_use]
    pub fn on_clear(mut self, action: impl Into<Action>) -> Self {
        self.on_clear = Some(action.into().id());
        self
    }

    /// Sets outer width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(160.0);
        self
    }

    /// Sets the maximum dropdown list height in logical pixels (defaults to `240.0`).
    #[must_use]
    pub fn max_height(mut self, max_height: f32) -> Self {
        self.max_height = max_height.max(64.0);
        self
    }

    /// Emits the multi-select into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        if !self.disabled {
            crate::auto::multi_select(
                arena,
                &mut self.options,
                &mut self.open,
                &mut self.on_toggle_open,
            );
        } else {
            self.open = false;
        }

        let state = ControlState {
            disabled: self.disabled,
            focused: self.open,
        };
        let invalid = self.invalid || self.error_message.is_some();
        let rs = resolve_select_style(theme, self.size, state, self.open, invalid, self.style);
        let c = &theme.colors;
        let a11y_label = self
            .label
            .as_deref()
            .unwrap_or(self.placeholder.as_ref())
            .to_string();

        let selected_opts: Vec<&MultiSelectOption<'_>> =
            self.options.iter().filter(|o| o.selected).collect();
        let selected_count = selected_opts.len();
        let at_limit = self.max_selected.is_some_and(|m| selected_count >= m);

        if !self.disabled
            && let Some(last) = selected_opts.last()
        {
            arena.bind_focus_key(self.on_toggle_open, NamedKey::Backspace, last.on_toggle);
        }

        let mut chip_nodes: Vec<NodeId> = selected_opts
            .iter()
            .take(self.max_visible_chips)
            .map(|o| {
                div()
                    .row()
                    .px(6.0)
                    .py(2.0)
                    .bg(c.elevated)
                    .border(BORDER_W, c.border)
                    .rounded(theme.radius.sm)
                    .child(text_medium(arena, o.label.as_ref(), rs.fg, 11.0))
                    .build(arena)
            })
            .collect();
        let overflow = selected_count.saturating_sub(self.max_visible_chips);
        if overflow > 0 {
            chip_nodes.push(
                div()
                    .row()
                    .px(6.0)
                    .py(2.0)
                    .bg(c.accent.with_alpha(0.16))
                    .border(BORDER_W, c.accent.with_alpha(0.4))
                    .rounded(theme.radius.sm)
                    .child(text_medium(arena, format!("+{overflow}"), c.accent, 11.0))
                    .build(arena),
            );
        }

        let trigger_left = if chip_nodes.is_empty() {
            text(arena, self.placeholder, rs.placeholder_fg, rs.font_size)
        } else {
            div()
                .row()
                .items_center()
                .gap(4.0)
                .children(chip_nodes)
                .build(arena)
        };
        let chev = Icon::new(if self.open {
            IconKind::ChevronUp
        } else {
            IconKind::ChevronDown
        })
        .size(12.0)
        .color(rs.placeholder_fg)
        .build(arena, theme);

        let mut trigger_b = div()
            .row()
            .w(self.width)
            .min_h(rs.min_h)
            .items_center()
            .justify_between()
            .px(rs.pad_x)
            .py(rs.pad_y)
            .bg(rs.trigger_bg)
            .border(rs.border_width, rs.border)
            .rounded(rs.radius)
            .accessible(
                Accessible::new(AccessRole::ComboBox, a11y_label)
                    .expanded(self.open)
                    .disabled(self.disabled),
            )
            .children([trigger_left, chev]);
        if !self.disabled {
            if let Some(hbg) = rs.hover_bg {
                trigger_b = trigger_b.hover_bg(hbg);
            }
            trigger_b = trigger_b.on_click(Action::from_id(self.on_toggle_open));
        }
        let trigger = trigger_b.build(arena);

        let dismiss_act = self.on_dismiss.unwrap_or(self.on_toggle_open);
        let anchor_key =
            crate::overlays::overlay_anchor_key(0x4D53_4541_0000_0000, self.on_toggle_open);
        let opt_count = self.options.len();
        let panel_opt = if self.open {
            let mut panel_kids = Vec::new();
            let query = if self.searchable {
                let search_id =
                    crate::auto::key(arena, ("multi_select_search", self.on_toggle_open));
                let (q, _focused) = arena.text_field(search_id, "", None);
                let focus_act = eayui_core::auto_field_action(search_id);
                let disp = if q.is_empty() {
                    "Search..."
                } else {
                    q.as_str()
                };
                let fg = if q.is_empty() { c.text_muted } else { c.text };
                panel_kids.push(
                    div()
                        .row()
                        .w_full()
                        .h(28.0)
                        .px(8.0)
                        .items_center()
                        .gap(6.0)
                        .bg(c.elevated)
                        .border(BORDER_W, c.border)
                        .rounded(theme.radius.sm)
                        .on_click(Action::from_id(focus_act))
                        .accessible(
                            Accessible::new(AccessRole::TextInput, "Search options")
                                .value(q.as_str()),
                        )
                        .children([
                            Icon::new(IconKind::Search)
                                .size(12.0)
                                .color(c.text_muted)
                                .build(arena, theme),
                            text(arena, disp, fg, theme.type_scale.caption),
                        ])
                        .build(arena),
                );
                q.to_lowercase()
            } else {
                String::new()
            };

            if self.on_select_all.is_some() || self.on_clear.is_some() {
                let mut bar_kids = Vec::new();
                if let Some(sa) = self.on_select_all {
                    bar_kids.push(
                        div()
                            .row()
                            .px(6.0)
                            .py(3.0)
                            .rounded(theme.radius.sm)
                            .hover_bg(c.hover)
                            .on_click(Action::from_id(sa))
                            .accessible(Accessible::new(AccessRole::Button, "Select all"))
                            .child(text_medium(
                                arena,
                                "Select all",
                                c.accent,
                                theme.type_scale.caption,
                            ))
                            .build(arena),
                    );
                }
                if let Some(cl) = self.on_clear {
                    bar_kids.push(
                        div()
                            .row()
                            .px(6.0)
                            .py(3.0)
                            .rounded(theme.radius.sm)
                            .hover_bg(c.hover)
                            .on_click(Action::from_id(cl))
                            .accessible(Accessible::new(AccessRole::Button, "Clear selection"))
                            .child(text_medium(
                                arena,
                                "Clear",
                                c.text_secondary,
                                theme.type_scale.caption,
                            ))
                            .build(arena),
                    );
                }
                panel_kids.push(
                    div()
                        .row()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .px(4.0)
                        .py(2.0)
                        .children(bar_kids)
                        .build(arena),
                );
            }

            let scroll_id = 0x4D53_454C_0000_0000 ^ self.on_toggle_open;
            let filtered: Vec<MultiSelectOption<'_>> = self
                .options
                .into_iter()
                .filter(|o| query.is_empty() || o.label.to_lowercase().contains(&query))
                .collect();

            if filtered.is_empty() {
                panel_kids.push(
                    div()
                        .row()
                        .w_full()
                        .px(theme.space.sm)
                        .py(8.0)
                        .child(text(
                            arena,
                            "No matching options",
                            c.text_muted,
                            theme.type_scale.caption,
                        ))
                        .build(arena),
                );
            } else {
                for o in filtered {
                    let item_disabled = !o.selected && at_limit;
                    let mark = if o.selected {
                        Icon::new(IconKind::Check)
                            .size(12.0)
                            .color(c.accent)
                            .build(arena, theme)
                    } else {
                        div().w(12.0).h(12.0).build(arena)
                    };
                    let opt_label = o.label.into_owned();
                    let lbl = text(
                        arena,
                        &opt_label,
                        if item_disabled { c.text_muted } else { rs.fg },
                        rs.font_size,
                    );
                    let mut row = div()
                        .row()
                        .w_full()
                        .items_center()
                        .gap(theme.space.sm)
                        .px(theme.space.sm)
                        .py(6.0)
                        .rounded(theme.radius.sm)
                        .accessible(
                            Accessible::new(AccessRole::ListBoxOption, opt_label)
                                .selected(o.selected)
                                .disabled(item_disabled),
                        )
                        .children([mark, lbl]);
                    if !item_disabled {
                        row = row.hover_bg(c.hover).on_click(Action::from_id(o.on_toggle));
                    }
                    panel_kids.push(row.build(arena));
                }
            }

            let dropdown = div()
                .col()
                .w(self.width)
                .max_h(self.max_height)
                .scroll_y(scroll_id)
                .gap(2.0)
                .p(4.0)
                .bg(rs.menu_bg)
                .border(BORDER_W, c.border_strong)
                .rounded(rs.radius)
                .box_shadow(theme.shadow.md)
                .blocks_pointer()
                .focus_nav(FocusNav::Vertical)
                .children(panel_kids)
                .build(arena);
            arena.set_focus_trap(dropdown);
            arena.set_modal_dismiss(Action::from_id(dismiss_act));
            Some(dropdown)
        } else {
            None
        };

        let est_h = ((opt_count as f32) * 32.0 + 48.0).min(self.max_height);
        let control = crate::overlays::wrap_anchored_overlay(
            arena,
            trigger,
            panel_opt,
            crate::overlays::AnchoredOverlay {
                anchor_key,
                placement: crate::overlays::AnchorPlacement::BottomStart,
                est_panel_size: (self.width, est_h),
                gap: 4.0,
                fallback_trigger_h: rs.min_h,
                z_index: SELECT_Z_INDEX,
                on_dismiss: self.open.then_some(dismiss_act),
            },
        );

        if self.label.is_none() && self.hint.is_none() && self.error_message.is_none() {
            return control;
        }
        let mut col_kids = Vec::with_capacity(3);
        if let Some(lbl) = self.label {
            col_kids.push(text_medium(arena, lbl, c.text, theme.type_scale.small));
        }
        col_kids.push(control);
        if let Some(err) = self.error_message {
            col_kids.push(text(arena, err, c.danger, theme.type_scale.caption));
        } else if let Some(hint) = self.hint {
            col_kids.push(text(arena, hint, c.text_muted, theme.type_scale.caption));
        }
        div()
            .col()
            .gap(theme.space.xs)
            .children(col_kids)
            .build(arena)
    }
}
