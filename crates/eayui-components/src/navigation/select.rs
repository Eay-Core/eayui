use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, FocusNav, NodeId, Rgba, ScrollId, UiArena,
    div, text, text_medium, text_mono, text_no_wrap,
};

use crate::{BORDER_W, ControlSize, ControlState, FOCUS_RING_W, Icon, IconKind, Separator};

mod parts;
pub use parts::resolve_select_style;
#[allow(unused_imports)]
pub(crate) use parts::*;

/// Default z-index for [`Select`] dropdown menus and dismissal scrims.
pub const SELECT_Z_INDEX: i32 = 150;
/// Default width of a [`Select`] trigger and menu in logical pixels.
const SELECT_DEFAULT_WIDTH: f32 = 240.0;
/// Cap open menu height so long option lists scroll.
const SELECT_MENU_MAX_H: f32 = 240.0;
/// Persistent scroll id base for open option menus.
const SELECT_MENU_SCROLL: ScrollId = 0x5345_4C45_4354_0001;

pub use super::select_option::{SelectOption, resolve_select_label};

/// Per-instance style overrides for [`Select`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SelectStyle {
    /// Override trigger background fill colour.
    pub trigger_bg: Option<Rgba>,
    /// Override trigger hover background colour.
    pub hover_bg: Option<Rgba>,
    /// Override dropdown menu surface colour.
    pub menu_bg: Option<Rgba>,
    /// Override active/selected option highlight fill colour.
    pub active_option_bg: Option<Rgba>,
    /// Override border / focus ring colour.
    pub border: Option<Rgba>,
    /// Override border / focus ring thickness in logical pixels.
    pub border_width: Option<f32>,
    /// Override primary label text colour.
    pub fg: Option<Rgba>,
    /// Override placeholder text colour.
    pub placeholder_fg: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override horizontal padding in logical pixels.
    pub pad_x: Option<f32>,
    /// Override vertical padding in logical pixels.
    pub pad_y: Option<f32>,
    /// Override font size in logical pixels.
    pub font_size: Option<f32>,
}

/// Fully resolved visual properties for [`Select`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedSelectStyle {
    /// Trigger background colour.
    pub trigger_bg: Rgba,
    /// Trigger hover background colour, if interactive.
    pub hover_bg: Option<Rgba>,
    /// Dropdown menu surface colour.
    pub menu_bg: Rgba,
    /// Active/selected option background colour.
    pub active_option_bg: Rgba,
    /// Border or focus ring colour.
    pub border: Rgba,
    /// Border or focus ring thickness in logical pixels.
    pub border_width: f32,
    /// Primary text colour.
    pub fg: Rgba,
    /// Placeholder text colour.
    pub placeholder_fg: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Horizontal padding in logical pixels.
    pub pad_x: f32,
    /// Vertical padding in logical pixels.
    pub pad_y: f32,
    /// Font size in logical pixels.
    pub font_size: f32,
    /// Minimum trigger height in logical pixels (`30/36/42`) matching [`crate::Button`] & [`crate::TextInput`].
    pub min_h: f32,
}

/// Trigger button + floating z-layered dropdown option menu with groups, scroll, and RTL support.
#[derive(Debug, Clone)]
pub struct Select<'a> {
    options: Vec<SelectOption<'a>>,
    selected: Option<usize>,
    placeholder: Cow<'a, str>,
    label: Option<Cow<'a, str>>,
    error_message: Option<Cow<'a, str>>,
    open: bool,
    width: f32,
    max_menu_height: f32,
    size: ControlSize,
    state: ControlState,
    invalid: bool,
    align_item_with_trigger: bool,
    rtl: bool,
    on_toggle: Option<ActionId>,
    on_dismiss: Option<ActionId>,
    style: SelectStyle,
}

impl<'a> Select<'a> {
    /// Creates a new [`Select`] with `options` and the currently `selected` index.
    #[must_use]
    pub fn new(
        options: impl IntoIterator<Item = SelectOption<'a>>,
        selected: Option<usize>,
    ) -> Self {
        Self {
            options: options.into_iter().collect(),
            selected,
            placeholder: Cow::Borrowed("Select an option..."),
            label: None,
            error_message: None,
            open: false,
            width: SELECT_DEFAULT_WIDTH,
            max_menu_height: SELECT_MENU_MAX_H,
            size: ControlSize::Md,
            state: ControlState::default(),
            invalid: false,
            align_item_with_trigger: false,
            rtl: false,
            on_toggle: None,
            on_dismiss: None,
            style: SelectStyle::default(),
        }
    }

    /// Sets the placeholder text shown when no option is selected.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets an optional field label above the trigger.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets an optional error caption displayed below the trigger when `invalid` is true.
    #[must_use]
    pub fn error_message(mut self, msg: impl Into<Cow<'a, str>>) -> Self {
        self.error_message = Some(msg.into());
        self
    }

    /// Sets whether the dropdown menu is currently open.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the width of the trigger and dropdown menu in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(120.0);
        self
    }

    /// Sets the maximum dropdown menu height before vertical scrolling engages.
    #[must_use]
    pub fn max_menu_height(mut self, height: f32) -> Self {
        self.max_menu_height = height.max(96.0);
        self
    }

    /// Sets the control size tier (`Sm`, `Md`, `Lg`).
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the interactive [`ControlState`] (`focused`, `disabled`).
    #[must_use]
    pub fn state(mut self, state: ControlState) -> Self {
        self.state = state;
        self
    }

    /// Marks the select trigger as keyboard-focused.
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.state.focused = focused;
        self
    }

    /// Marks the select as disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.state.disabled = disabled;
        self
    }

    /// Marks the trigger as invalid (renders a `danger` border).
    #[must_use]
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Controls popup alignment: `true` overlays the menu onto the trigger; `false` anchors below its edge.
    #[must_use]
    pub fn align_item_with_trigger(mut self, align: bool) -> Self {
        self.align_item_with_trigger = align;
        self
    }

    /// Enables right-to-left layout for the trigger, chevron, checkmarks, and option rows.
    #[must_use]
    pub fn rtl(mut self, rtl: bool) -> Self {
        self.rtl = rtl;
        self
    }

    /// Action dispatched when clicking the trigger button to open/close the menu.
    #[must_use]
    pub fn on_toggle(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle = Some(action.into().id());
        self
    }

    /// Action dispatched when clicking the transparent backdrop scrim behind an open menu.
    #[must_use]
    pub fn on_dismiss(mut self, action: impl Into<Action>) -> Self {
        self.on_dismiss = Some(action.into().id());
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: SelectStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the select trigger (and floating z-layered dropdown menu when `open`) into `arena`.
    /// Without [`Self::on_toggle`] (and with [`eayui_core::AUTO_ACTION`] options) it is uncontrolled.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let labels: Vec<String> = self.options.iter().map(|o| o.label.to_string()).collect();
        crate::auto::select_popup(
            arena,
            &mut self.on_toggle,
            &mut self.on_dismiss,
            self.options.iter_mut().map(|o| &mut o.on_select).collect(),
            &mut self.open,
            &mut self.selected,
            ("select", &labels),
        );
        let is_open = self.open && !self.state.disabled;
        let has_label = self.label.is_some();
        let s = resolve_select_style(
            theme,
            self.size,
            self.state,
            is_open,
            self.invalid,
            self.style,
        );
        let (display_text, is_placeholder) =
            resolve_select_label(&self.options, self.selected, self.placeholder.as_ref());

        let value_color = if is_placeholder {
            s.placeholder_fg
        } else {
            s.fg
        };
        let value_raw = text(arena, display_text, value_color, s.font_size);
        let value_node = text_no_wrap(arena, value_raw);
        let spacer = div().grow(1.0).build(arena);
        let chev_kind = if is_open {
            IconKind::ChevronUp
        } else {
            IconKind::ChevronDown
        };
        let chevron = Icon::new(chev_kind)
            .size(12.0)
            .color(theme.colors.text_muted)
            .build(arena, theme);

        let trigger_children = if self.rtl {
            [chevron, spacer, value_node]
        } else {
            [value_node, spacer, chevron]
        };
        let mut trigger = div()
            .row()
            .items_center()
            .w(self.width)
            .min_h(s.min_h)
            .gap(theme.space.sm)
            .px(s.pad_x)
            .py(s.pad_y)
            .bg(s.trigger_bg)
            .border(s.border_width, s.border)
            .rounded(s.radius)
            .children(trigger_children);

        if let Some(hbg) = s.hover_bg {
            trigger = trigger.hover_bg(hbg);
        }
        if !self.state.disabled
            && let Some(act) = self.on_toggle
        {
            trigger = trigger.on_click(Action::from_id(act));
        }
        let sel_val = self
            .selected
            .and_then(|i| self.options.get(i))
            .map(|o| o.label.to_string());
        let trigger_node = trigger
            .accessible(
                Accessible::new(
                    AccessRole::ComboBox,
                    self.label.as_deref().unwrap_or(self.placeholder.as_ref()),
                )
                .maybe_value(sel_val)
                .expanded(self.open)
                .disabled(self.state.disabled)
                .invalid(self.invalid),
            )
            .build(arena);

        let mut root_children = Vec::new();
        if let Some(lbl) = self.label {
            let lbl_n = text_medium(
                arena,
                lbl,
                if self.invalid {
                    theme.colors.danger
                } else {
                    theme.colors.text_secondary
                },
                theme.type_scale.small,
            );
            if self.rtl {
                root_children.push(
                    div()
                        .row()
                        .w(self.width)
                        .justify_end()
                        .child(lbl_n)
                        .build(arena),
                );
            } else {
                root_children.push(lbl_n);
            }
        }
        root_children.push(trigger_node);

        if self.invalid
            && let Some(err) = self.error_message
        {
            let err_n = text(arena, err, theme.colors.danger, theme.type_scale.caption);
            if self.rtl {
                root_children.push(
                    div()
                        .row()
                        .w(self.width)
                        .justify_end()
                        .child(err_n)
                        .build(arena),
                );
            } else {
                root_children.push(err_n);
            }
        }

        let menu_key = 0x5345_4C4D_0000_0000 ^ self.on_toggle.or(self.on_dismiss).unwrap_or(0);
        let anchor_key = crate::overlays::overlay_anchor_key(0x5345_4C41_0000_0000, menu_key);
        let pop = arena.animate_spring(menu_key, if is_open { 1.0 } else { 0.0 });
        if is_open || pop > 0.02 {
            let t = if is_open {
                pop.clamp(0.05, 1.0)
            } else {
                pop.clamp(0.0, 1.0)
            };
            let tr = arena
                .pointer
                .tracked_rects
                .get(&anchor_key)
                .map(|(r, _)| *r);
            if is_open && let Some(dismiss_act) = self.on_dismiss {
                root_children.push(crate::overlays::build_window_dismiss_scrim(
                    arena,
                    tr,
                    SELECT_Z_INDEX,
                    dismiss_act,
                ));
            }

            let menu_pad = theme.space.xs;
            let row_radius = (s.radius - menu_pad + 1.0).max(2.0);
            let mut menu_rows = Vec::with_capacity(self.options.len() + 4);
            let mut last_group: Option<Cow<'a, str>> = None;

            for (idx, opt) in self.options.into_iter().enumerate() {
                if let Some(grp) = opt.group {
                    let changed = last_group.as_deref() != Some(grp.as_ref());
                    if changed {
                        if !menu_rows.is_empty() {
                            menu_rows.push(
                                div()
                                    .w_full()
                                    .py(2.0)
                                    .child(Separator::horizontal().build(arena, theme))
                                    .build(arena),
                            );
                        }
                        let grp_txt = text_mono(
                            arena,
                            grp.as_ref().to_uppercase(),
                            theme.colors.text_muted,
                            10.0,
                        );
                        let mut grp_row = div()
                            .row()
                            .w_full()
                            .px(s.pad_x)
                            .pt(4.0)
                            .pb(2.0)
                            .child(grp_txt);
                        if self.rtl {
                            grp_row = grp_row.justify_end();
                        }
                        menu_rows.push(grp_row.build(arena));
                        last_group = Some(grp);
                    }
                }

                let is_selected = self.selected == Some(idx);
                let row_bg = if is_selected {
                    s.active_option_bg
                } else {
                    s.menu_bg
                };
                let label_color = if opt.disabled {
                    theme.colors.text_muted
                } else {
                    s.fg
                };
                let mut marker_slot = div()
                    .row()
                    .items_center()
                    .justify_center()
                    .w(14.0)
                    .h(14.0)
                    .shrink_0();
                if is_selected {
                    marker_slot = marker_slot.child(
                        Icon::new(IconKind::Check)
                            .size(12.0)
                            .color(theme.colors.accent)
                            .build(arena, theme),
                    );
                }
                let marker_slot = marker_slot.build(arena);
                let access = Accessible::new(AccessRole::ListBoxOption, opt.label.as_ref())
                    .selected(is_selected)
                    .disabled(opt.disabled);
                let lbl = if is_selected {
                    text_medium(arena, opt.label, label_color, s.font_size)
                } else {
                    text(arena, opt.label, label_color, s.font_size)
                };
                let row_children = if self.rtl {
                    let mut rc = Vec::with_capacity(4);
                    if let Some(detail) = opt.detail {
                        rc.push(text(
                            arena,
                            detail,
                            theme.colors.text_muted,
                            theme.type_scale.caption,
                        ));
                    }
                    rc.push(div().grow(1.0).build(arena));
                    rc.push(lbl);
                    rc.push(marker_slot);
                    rc
                } else {
                    let mut rc = vec![marker_slot, lbl];
                    if let Some(detail) = opt.detail {
                        rc.push(div().grow(1.0).build(arena));
                        rc.push(text(
                            arena,
                            detail,
                            theme.colors.text_muted,
                            theme.type_scale.caption,
                        ));
                    }
                    rc
                };

                let mut row = div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(theme.space.sm)
                    .px(s.pad_x)
                    .py(s.pad_y)
                    .bg(row_bg)
                    .rounded(row_radius)
                    .children(row_children);

                if is_open {
                    row = row.accessible(access);
                    if !opt.disabled {
                        row = row
                            .hover_bg(theme.colors.hover)
                            .on_click(Action::from_id(opt.on_select));
                    }
                }
                menu_rows.push(row.build(arena));
            }

            let trigger_top: f32 = if has_label { 24.0 } else { 0.0 };
            let fallback_h = if self.align_item_with_trigger {
                (trigger_top - 4.0).max(0.0)
            } else {
                trigger_top + s.min_h
            };
            let row_count = menu_rows.len();
            let est_h = ((row_count as f32) * (s.min_h.min(34.0) + 2.0) + menu_pad * 2.0)
                .min(self.max_menu_height);
            let scroll_id = SELECT_MENU_SCROLL
                ^ self
                    .on_toggle
                    .or(self.on_dismiss)
                    .unwrap_or(row_count as u64);
            // #198: when opening with a selected option below the fold, scroll it into view.
            if is_open
                && let Some(sel_idx) = self.selected
                && arena.scroll_offset(scroll_id) == 0.0
            {
                let row_stride = s.min_h.min(34.0) + 2.0;
                let target_y = (sel_idx as f32) * row_stride;
                if target_y + row_stride > self.max_menu_height {
                    let next = (target_y - self.max_menu_height * 0.5 + row_stride * 0.5).max(0.0);
                    arena.set_scroll_offset(scroll_id, next);
                }
            }
            let (left, top) = crate::overlays::compute_anchored_offset(
                tr,
                (arena.viewport_width, arena.viewport_height),
                crate::overlays::AnchorPlacement::BottomStart,
                (self.width, est_h),
                4.0,
                fallback_h,
            );

            let mut menu_b = div()
                .absolute()
                .escape_clip()
                .inset(Some(top), None, None, Some(left))
                .col()
                .w(self.width)
                .max_h(self.max_menu_height)
                .gap(2.0)
                .p(menu_pad)
                .bg(s.menu_bg)
                .border(BORDER_W, theme.colors.border_strong)
                .rounded(s.radius)
                .box_shadow(theme.shadow.md)
                .opacity(t)
                .scale(0.95 + 0.05 * t)
                .translate(0.0, -6.0 * (1.0 - t))
                .z_index(SELECT_Z_INDEX + 1)
                .scroll_y(scroll_id)
                .focus_nav(FocusNav::Vertical)
                .children(menu_rows);
            if is_open {
                menu_b = menu_b.blocks_pointer();
            }
            let menu_node = menu_b.build(arena);
            if is_open {
                arena.set_focus_trap(menu_node);
                if let Some(dismiss_act) = self.on_dismiss {
                    arena.set_modal_dismiss(Action::from_id(dismiss_act));
                }
            }
            root_children.push(menu_node);
        }

        div()
            .col()
            .gap(6.0)
            .track_bounds(anchor_key)
            .children(root_children)
            .build(arena)
    }
}
