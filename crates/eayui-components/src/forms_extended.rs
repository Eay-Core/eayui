//! Extended form and date components: [`Label`], [`FormField`], [`InputOtp`],
//! [`Combobox`], [`Calendar`], and [`DatePicker`].

use std::borrow::Cow;

use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_semibold,
};

use crate::{BORDER_W, Button, ButtonVariant, ControlSize, ControlState, FOCUS_RING_W, SELECT_Z_INDEX};

// ---------------------------------------------------------------------------
// Label
// ---------------------------------------------------------------------------

/// Per-instance style overrides for [`Label`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LabelStyle {
    /// Override label text colour.
    pub fg: Option<Rgba>,
    /// Override required asterisk colour.
    pub required_fg: Option<Rgba>,
    /// Override label font size in logical pixels.
    pub font_size: Option<f32>,
}

/// Fully resolved visual properties for [`Label`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedLabelStyle {
    /// Label text colour.
    pub fg: Rgba,
    /// Required asterisk colour.
    pub required_fg: Rgba,
    /// Label font size in logical pixels.
    pub font_size: f32,
}

/// Pure style-resolution function for [`Label`].
#[must_use]
pub fn resolve_label_style(
    theme: &EayTheme,
    disabled: bool,
    overrides: LabelStyle,
) -> ResolvedLabelStyle {
    let c = &theme.colors;
    ResolvedLabelStyle {
        fg: overrides
            .fg
            .unwrap_or(if disabled { c.text_muted } else { c.text }),
        required_fg: overrides.required_fg.unwrap_or(c.danger),
        font_size: overrides.font_size.unwrap_or(theme.type_scale.small),
    }
}

/// Accessible form field label with optional required indicator.
#[derive(Debug, Clone)]
pub struct Label<'a> {
    text: Cow<'a, str>,
    required: bool,
    disabled: bool,
    style: LabelStyle,
}

impl<'a> Label<'a> {
    /// Creates a new [`Label`].
    #[must_use]
    pub fn new(text: impl Into<Cow<'a, str>>) -> Self {
        Self {
            text: text.into(),
            required: false,
            disabled: false,
            style: LabelStyle::default(),
        }
    }

    /// Appends a semantic required (`*`) indicator.
    #[must_use]
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Mutes the label when its associated control is disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: LabelStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the label node into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_label_style(theme, self.disabled, self.style);
        let main = text_medium(arena, self.text, s.fg, s.font_size);
        if !self.required {
            return main;
        }
        let star = text_medium(arena, "*", s.required_fg, s.font_size);
        div()
            .row()
            .items_center()
            .gap(2.0)
            .children([main, star])
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// FormField
// ---------------------------------------------------------------------------

/// Per-instance style overrides for [`FormField`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FormFieldStyle {
    /// Override vertical gap between label, control, and message.
    pub gap: Option<f32>,
    /// Override description text colour.
    pub description_fg: Option<Rgba>,
    /// Override error text colour.
    pub error_fg: Option<Rgba>,
}

/// Fully resolved visual properties for [`FormField`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedFormFieldStyle {
    /// Vertical gap in logical pixels.
    pub gap: f32,
    /// Description text colour.
    pub description_fg: Rgba,
    /// Validation error text colour.
    pub error_fg: Rgba,
}

/// Pure style-resolution function for [`FormField`].
#[must_use]
pub fn resolve_form_field_style(
    theme: &EayTheme,
    overrides: FormFieldStyle,
) -> ResolvedFormFieldStyle {
    ResolvedFormFieldStyle {
        gap: overrides.gap.unwrap_or(theme.space.xs),
        description_fg: overrides.description_fg.unwrap_or(theme.colors.text_muted),
        error_fg: overrides.error_fg.unwrap_or(theme.colors.danger),
    }
}

/// Structured form field combining a [`Label`], a control [`NodeId`], description, and error state.
#[derive(Debug, Clone)]
pub struct FormField<'a> {
    label: Cow<'a, str>,
    control: NodeId,
    description: Option<Cow<'a, str>>,
    error: Option<Cow<'a, str>>,
    required: bool,
    style: FormFieldStyle,
}

impl<'a> FormField<'a> {
    /// Creates a new [`FormField`] wrapping `control` with `label`.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, control: NodeId) -> Self {
        Self {
            label: label.into(),
            control,
            description: None,
            error: None,
            required: false,
            style: FormFieldStyle::default(),
        }
    }

    /// Sets an optional muted helper description below the control.
    #[must_use]
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets an optional validation error message (replaces or highlights below description).
    #[must_use]
    pub fn error(mut self, error: impl Into<Cow<'a, str>>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Marks the field as required.
    #[must_use]
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: FormFieldStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the form field into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_form_field_style(theme, self.style);
        let lbl = Label::new(self.label)
            .required(self.required)
            .build(arena, theme);
        let mut children = vec![lbl, self.control];
        if let Some(desc) = self.description {
            children.push(text(arena, desc, s.description_fg, theme.type_scale.caption));
        }
        if let Some(err) = self.error {
            children.push(text_medium(arena, err, s.error_fg, theme.type_scale.caption));
        }
        div().col().w_full().gap(s.gap).children(children).build(arena)
    }
}

// ---------------------------------------------------------------------------
// InputOtp
// ---------------------------------------------------------------------------

/// Splits `value` into `slots` individual optional characters for [`InputOtp`].
#[must_use]
pub fn otp_slot_chars(value: &str, slots: usize) -> Vec<Option<char>> {
    let mut chars = value.chars();
    (0..slots.max(1)).map(|_| chars.next()).collect()
}

/// Per-instance style overrides for [`InputOtp`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct InputOtpStyle {
    /// Override slot background colour.
    pub bg: Option<Rgba>,
    /// Override slot border colour.
    pub border: Option<Rgba>,
    /// Override active slot focus ring colour.
    pub focus_border: Option<Rgba>,
    /// Override digit foreground colour.
    pub fg: Option<Rgba>,
    /// Override slot square side length in logical pixels.
    pub slot_size: Option<f32>,
    /// Override slot corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Fully resolved visual properties for [`InputOtp`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedInputOtpStyle {
    /// Slot background colour.
    pub bg: Rgba,
    /// Resting slot border colour.
    pub border: Rgba,
    /// Active/focused slot border colour.
    pub focus_border: Rgba,
    /// Digit foreground colour.
    pub fg: Rgba,
    /// Slot side length in logical pixels.
    pub slot_size: f32,
    /// Slot corner radius in logical pixels.
    pub radius: f32,
    /// Digit font size in logical pixels.
    pub font_size: f32,
}

/// Pure style-resolution function for [`InputOtp`].
#[must_use]
pub fn resolve_input_otp_style(
    theme: &EayTheme,
    size: ControlSize,
    state: ControlState,
    overrides: InputOtpStyle,
) -> ResolvedInputOtpStyle {
    let c = &theme.colors;
    let (default_size, font_size) = match size {
        ControlSize::Sm => (32.0, theme.type_scale.body),
        ControlSize::Md => (40.0, theme.type_scale.label),
        ControlSize::Lg => (48.0, theme.type_scale.heading),
    };
    ResolvedInputOtpStyle {
        bg: overrides
            .bg
            .unwrap_or(if state.disabled { c.surface } else { c.elevated }),
        border: overrides.border.unwrap_or(c.border_strong),
        focus_border: overrides.focus_border.unwrap_or(c.focus_ring),
        fg: overrides
            .fg
            .unwrap_or(if state.disabled { c.text_muted } else { c.text }),
        slot_size: overrides.slot_size.unwrap_or(default_size),
        radius: overrides.radius.unwrap_or(theme.radius.md),
        font_size,
    }
}

/// Multi-slot one-time passcode input with optional group separator.
#[derive(Debug, Clone)]
pub struct InputOtp<'a> {
    value: Cow<'a, str>,
    slots: usize,
    separator_after: Option<usize>,
    size: ControlSize,
    state: ControlState,
    on_click: Option<ActionId>,
    style: InputOtpStyle,
}

impl<'a> InputOtp<'a> {
    /// Creates a new [`InputOtp`] with `slots` digit boxes (default `6`).
    #[must_use]
    pub fn new(value: impl Into<Cow<'a, str>>, slots: usize) -> Self {
        Self {
            value: value.into(),
            slots: slots.max(1),
            separator_after: Some(3),
            size: ControlSize::Md,
            state: ControlState::default(),
            on_click: None,
            style: InputOtpStyle::default(),
        }
    }

    /// Inserts a `-` visual separator after `index` slots (or `None` to hide).
    #[must_use]
    pub fn separator_after(mut self, index: Option<usize>) -> Self {
        self.separator_after = index;
        self
    }

    /// Sets the control size tier.
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the interactive [`ControlState`].
    #[must_use]
    pub fn state(mut self, state: ControlState) -> Self {
        self.state = state;
        self
    }

    /// Attaches a click action ID to focus the OTP input.
    #[must_use]
    pub fn on_click(mut self, action: ActionId) -> Self {
        self.on_click = Some(action);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: InputOtpStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the OTP input into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_input_otp_style(theme, self.size, self.state, self.style);
        let chars = otp_slot_chars(self.value.as_ref(), self.slots);
        let active_idx = self.value.chars().count().min(self.slots.saturating_sub(1));

        let mut nodes = Vec::with_capacity(self.slots + 1);
        for (idx, ch) in chars.into_iter().enumerate() {
            if self.separator_after == Some(idx) && idx > 0 && idx < self.slots {
                nodes.push(text_medium(
                    arena,
                    "-",
                    theme.colors.text_muted,
                    theme.type_scale.body,
                ));
            }
            let is_active = self.state.focused && !self.state.disabled && idx == active_idx;
            let border_col = if is_active { s.focus_border } else { s.border };
            let border_w = if is_active { FOCUS_RING_W } else { BORDER_W };
            let digit = ch.map(|c| c.to_string()).unwrap_or_else(|| " ".to_string());
            let txt = text_semibold(arena, digit, s.fg, s.font_size);

            let slot = div()
                .row()
                .w(s.slot_size)
                .h(s.slot_size)
                .items_center()
                .justify_center()
                .bg(s.bg)
                .border(border_w, border_col)
                .rounded(s.radius)
                .child(txt)
                .build(arena);
            nodes.push(slot);
        }

        let mut root = div()
            .row()
            .items_center()
            .gap(theme.space.xs)
            .children(nodes);
        if !self.state.disabled
            && let Some(act) = self.on_click
        {
            root = root.on_click(act);
        }
        root.build(arena)
    }
}

// ---------------------------------------------------------------------------
// Combobox
// ---------------------------------------------------------------------------

/// A single filterable option in a [`Combobox`].
#[derive(Debug, Clone)]
pub struct ComboboxOption<'a> {
    /// Display label.
    pub label: Cow<'a, str>,
    /// Action dispatched when selected.
    pub on_select: ActionId,
}

impl<'a> ComboboxOption<'a> {
    /// Creates a new [`ComboboxOption`].
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, on_select: ActionId) -> Self {
        Self {
            label: label.into(),
            on_select,
        }
    }
}

/// Filters `options` by case-insensitive substring match against `query`.
#[must_use]
pub fn filter_combobox_options<'a>(
    options: &'a [ComboboxOption<'a>],
    query: &str,
) -> Vec<(usize, &'a ComboboxOption<'a>)> {
    let q = query.trim().to_ascii_lowercase();
    options
        .iter()
        .enumerate()
        .filter(|(_, opt)| q.is_empty() || opt.label.to_ascii_lowercase().contains(&q))
        .collect()
}

/// Per-instance style overrides for [`Combobox`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ComboboxStyle {
    /// Override trigger/menu background colour.
    pub bg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override corner radius.
    pub radius: Option<f32>,
}

/// Fully resolved visual properties for [`Combobox`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedComboboxStyle {
    /// Surface fill colour.
    pub bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
}

/// Pure style-resolution function for [`Combobox`].
#[must_use]
pub fn resolve_combobox_style(
    theme: &EayTheme,
    open: bool,
    overrides: ComboboxStyle,
) -> ResolvedComboboxStyle {
    let c = &theme.colors;
    ResolvedComboboxStyle {
        bg: overrides.bg.unwrap_or(c.elevated),
        border: overrides
            .border
            .unwrap_or(if open { c.focus_ring } else { c.border }),
        radius: overrides.radius.unwrap_or(theme.radius.md),
    }
}

/// Searchable autocomplete dropdown combining filter query display + z-layered option menu.
#[derive(Debug, Clone)]
pub struct Combobox<'a> {
    options: Vec<ComboboxOption<'a>>,
    selected: Option<usize>,
    query: Cow<'a, str>,
    placeholder: Cow<'a, str>,
    open: bool,
    width: f32,
    on_toggle: Option<ActionId>,
    on_dismiss: Option<ActionId>,
    style: ComboboxStyle,
}

impl<'a> Combobox<'a> {
    /// Creates a new [`Combobox`] with `options`, `selected` index, and live `query`.
    #[must_use]
    pub fn new(
        options: impl IntoIterator<Item = ComboboxOption<'a>>,
        selected: Option<usize>,
        query: impl Into<Cow<'a, str>>,
    ) -> Self {
        Self {
            options: options.into_iter().collect(),
            selected,
            query: query.into(),
            placeholder: Cow::Borrowed("Search framework..."),
            open: false,
            width: 240.0,
            on_toggle: None,
            on_dismiss: None,
            style: ComboboxStyle::default(),
        }
    }

    /// Sets placeholder text.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets whether the searchable menu is open.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(140.0);
        self
    }

    /// Sets trigger toggle action.
    #[must_use]
    pub fn on_toggle(mut self, action: ActionId) -> Self {
        self.on_toggle = Some(action);
        self
    }

    /// Sets backdrop scrim dismissal action.
    #[must_use]
    pub fn on_dismiss(mut self, action: ActionId) -> Self {
        self.on_dismiss = Some(action);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: ComboboxStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the combobox into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_combobox_style(theme, self.open, self.style);
        let c = &theme.colors;
        let trigger_label = self
            .selected
            .and_then(|i| self.options.get(i))
            .map(|o| o.label.as_ref())
            .unwrap_or(self.placeholder.as_ref());
        let trigger_fg = if self.selected.is_some() {
            c.text
        } else {
            c.text_muted
        };

        let mut trigger = div()
            .row()
            .w(self.width)
            .items_center()
            .justify_between()
            .px(theme.space.md)
            .py(theme.space.sm)
            .bg(s.bg)
            .hover_bg(c.hover)
            .border(if self.open { FOCUS_RING_W } else { BORDER_W }, s.border)
            .rounded(s.radius)
            .children([
                text(arena, trigger_label, trigger_fg, theme.type_scale.body),
                text(arena, if self.open { "^" } else { "v" }, c.text_muted, theme.type_scale.caption),
            ]);
        if let Some(act) = self.on_toggle {
            trigger = trigger.on_click(act);
        }
        let trigger_node = trigger.build(arena);

        let mut children = vec![trigger_node];
        if self.open {
            if let Some(dismiss) = self.on_dismiss {
                children.push(
                    div()
                        .absolute()
                        .inset_all(0.0)
                        .z_index(SELECT_Z_INDEX)
                        .on_click(dismiss)
                        .build(arena),
                );
            }
            let filtered = filter_combobox_options(&self.options, self.query.as_ref());
            let mut rows = Vec::with_capacity(filtered.len() + 2);
            let search_bar = div()
                .row()
                .w_full()
                .px(theme.space.sm)
                .py(theme.space.xs)
                .bg(c.surface)
                .border(BORDER_W, c.border)
                .rounded(theme.radius.sm)
                .child(text(
                    arena,
                    if self.query.is_empty() {
                        self.placeholder.as_ref()
                    } else {
                        self.query.as_ref()
                    },
                    if self.query.is_empty() {
                        c.text_muted
                    } else {
                        c.text
                    },
                    theme.type_scale.small,
                ))
                .build(arena);
            rows.push(search_bar);

            if filtered.is_empty() {
                rows.push(
                    div()
                        .p(theme.space.sm)
                        .child(text(
                            arena,
                            "No results found.",
                            c.text_muted,
                            theme.type_scale.small,
                        ))
                        .build(arena),
                );
            } else {
                for (orig_idx, opt) in filtered {
                    let is_sel = self.selected == Some(orig_idx);
                    let row = div()
                        .row()
                        .w_full()
                        .items_center()
                        .gap(theme.space.xs)
                        .px(theme.space.sm)
                        .py(theme.space.xs)
                        .bg(if is_sel { c.hover } else { s.bg })
                        .hover_bg(c.hover)
                        .rounded(theme.radius.sm)
                        .on_click(opt.on_select)
                        .children([
                            text(
                                arena,
                                if is_sel { "*" } else { " " },
                                c.accent,
                                theme.type_scale.small,
                            ),
                            text(arena, opt.label.as_ref(), c.text, theme.type_scale.small),
                        ])
                        .build(arena);
                    rows.push(row);
                }
            }

            let menu = div()
                .col()
                .w(self.width)
                .gap(2.0)
                .p(theme.space.xs)
                .bg(s.bg)
                .border(BORDER_W, c.border_strong)
                .rounded(s.radius)
                .z_index(SELECT_Z_INDEX + 1)
                .children(rows)
                .build(arena);
            children.push(menu);
        }

        div().col().gap(theme.space.xs).children(children).build(arena)
    }
}

// ---------------------------------------------------------------------------
// Calendar & DatePicker
// ---------------------------------------------------------------------------

/// Returns the display name for `month` (`1..=12`).
#[must_use]
pub const fn month_name(month: u32) -> &'static str {
    match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => "Month",
    }
}

/// Returns the number of days in `(year, month)`.
#[must_use]
pub const fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

/// Formats `(year, month, day)` as a human-readable date string (e.g. `"June 13, 2026"`).
#[must_use]
pub fn format_date(year: i32, month: u32, day: u32) -> String {
    format!("{} {}, {}", month_name(month), day, year)
}

/// Per-instance style overrides for [`Calendar`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CalendarStyle {
    /// Override card surface colour.
    pub bg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override selected day pill fill colour.
    pub selected_bg: Option<Rgba>,
    /// Override selected day text colour.
    pub selected_fg: Option<Rgba>,
    /// Override corner radius.
    pub radius: Option<f32>,
}

/// Fully resolved visual properties for [`Calendar`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedCalendarStyle {
    /// Card surface colour.
    pub bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Selected day fill colour.
    pub selected_bg: Rgba,
    /// Selected day text colour.
    pub selected_fg: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
}

/// Pure style-resolution function for [`Calendar`].
#[must_use]
pub fn resolve_calendar_style(theme: &EayTheme, overrides: CalendarStyle) -> ResolvedCalendarStyle {
    let c = &theme.colors;
    ResolvedCalendarStyle {
        bg: overrides.bg.unwrap_or(c.surface),
        border: overrides.border.unwrap_or(c.border),
        selected_bg: overrides.selected_bg.unwrap_or(c.accent),
        selected_fg: overrides.selected_fg.unwrap_or(c.on_accent),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
    }
}

/// Interactive month calendar grid with previous/next month buttons and clickable day cells.
#[derive(Debug, Clone, Copy)]
pub struct Calendar {
    year: i32,
    month: u32,
    selected_day: Option<u32>,
    on_prev_month: Option<ActionId>,
    on_next_month: Option<ActionId>,
    on_select_day_base: Option<ActionId>,
    style: CalendarStyle,
}

impl Calendar {
    /// Creates a new [`Calendar`] for `(year, month)` (`1..=12`).
    #[must_use]
    pub fn new(year: i32, month: u32) -> Self {
        Self {
            year,
            month: month.clamp(1, 12),
            selected_day: None,
            on_prev_month: None,
            on_next_month: None,
            on_select_day_base: None,
            style: CalendarStyle::default(),
        }
    }

    /// Highlights `day` (`1..=31`) as selected.
    #[must_use]
    pub fn selected_day(mut self, day: Option<u32>) -> Self {
        self.selected_day = day;
        self
    }

    /// Attaches navigation actions for `<` and `>`.
    #[must_use]
    pub fn on_navigate(mut self, prev: ActionId, next: ActionId) -> Self {
        self.on_prev_month = Some(prev);
        self.on_next_month = Some(next);
        self
    }

    /// Attaches a base action ID for clicking day `d` (`base + (d - 1)`).
    #[must_use]
    pub fn on_select_day_base(mut self, base: ActionId) -> Self {
        self.on_select_day_base = Some(base);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: CalendarStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the calendar grid into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_calendar_style(theme, self.style);
        let c = &theme.colors;
        let total_days = days_in_month(self.year, self.month);

        let mut prev_btn = Button::new("<").variant(ButtonVariant::Ghost).size(ControlSize::Sm);
        if let Some(a) = self.on_prev_month {
            prev_btn = prev_btn.on_click(a);
        }
        let mut next_btn = Button::new(">").variant(ButtonVariant::Ghost).size(ControlSize::Sm);
        if let Some(a) = self.on_next_month {
            next_btn = next_btn.on_click(a);
        }
        let hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                prev_btn.build(arena, theme),
                text_semibold(
                    arena,
                    format!("{} {}", month_name(self.month), self.year),
                    c.text,
                    theme.type_scale.small,
                ),
                next_btn.build(arena, theme),
            ])
            .build(arena);

        let dow_cells: Vec<NodeId> = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
            .into_iter()
            .map(|d| {
                div()
                    .row()
                    .w(32.0)
                    .justify_center()
                    .child(text(arena, d, c.text_muted, theme.type_scale.caption))
                    .build(arena)
            })
            .collect();
        let dow_row = div().row().gap(2.0).children(dow_cells).build(arena);

        let mut rows = vec![hdr, dow_row];
        let mut day = 1u32;
        while day <= total_days {
            let mut week = Vec::with_capacity(7);
            for _ in 0..7 {
                if day <= total_days {
                    let is_sel = self.selected_day == Some(day);
                    let fg = if is_sel { s.selected_fg } else { c.text };
                    let mut cell = div()
                        .row()
                        .w(32.0)
                        .h(28.0)
                        .items_center()
                        .justify_center()
                        .rounded(theme.radius.sm)
                        .hover_bg(if is_sel { s.selected_bg } else { c.hover })
                        .child(text_medium(
                            arena,
                            day.to_string(),
                            fg,
                            theme.type_scale.caption,
                        ));
                    if is_sel {
                        cell = cell.bg(s.selected_bg);
                    }
                    if let Some(base) = self.on_select_day_base {
                        cell = cell.on_click(base + u64::from(day - 1));
                    }
                    week.push(cell.build(arena));
                    day += 1;
                } else {
                    week.push(div().w(32.0).h(28.0).build(arena));
                }
            }
            rows.push(div().row().gap(2.0).children(week).build(arena));
        }

        div()
            .col()
            .gap(theme.space.xs)
            .p(theme.space.md)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .children(rows)
            .build(arena)
    }
}

/// Date picker trigger button paired with a z-layered [`Calendar`] popover.
#[derive(Debug, Clone)]
pub struct DatePicker<'a> {
    year: i32,
    month: u32,
    selected_day: Option<u32>,
    placeholder: Cow<'a, str>,
    open: bool,
    on_toggle: Option<ActionId>,
    on_dismiss: Option<ActionId>,
    on_prev_month: Option<ActionId>,
    on_next_month: Option<ActionId>,
    on_select_day_base: Option<ActionId>,
}

impl<'a> DatePicker<'a> {
    /// Creates a new [`DatePicker`] anchored on `(year, month)`.
    #[must_use]
    pub fn new(year: i32, month: u32) -> Self {
        Self {
            year,
            month: month.clamp(1, 12),
            selected_day: None,
            placeholder: Cow::Borrowed("Pick a date"),
            open: false,
            on_toggle: None,
            on_dismiss: None,
            on_prev_month: None,
            on_next_month: None,
            on_select_day_base: None,
        }
    }

    /// Sets the selected day (`1..=31`).
    #[must_use]
    pub fn selected_day(mut self, day: Option<u32>) -> Self {
        self.selected_day = day;
        self
    }

    /// Sets placeholder text when no day is selected.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Controls whether the calendar popover is open.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Attaches trigger toggle action.
    #[must_use]
    pub fn on_toggle(mut self, action: ActionId) -> Self {
        self.on_toggle = Some(action);
        self
    }

    /// Attaches scrim dismissal action.
    #[must_use]
    pub fn on_dismiss(mut self, action: ActionId) -> Self {
        self.on_dismiss = Some(action);
        self
    }

    /// Attaches month navigation actions.
    #[must_use]
    pub fn on_navigate(mut self, prev: ActionId, next: ActionId) -> Self {
        self.on_prev_month = Some(prev);
        self.on_next_month = Some(next);
        self
    }

    /// Attaches base action ID for clicking day cells.
    #[must_use]
    pub fn on_select_day_base(mut self, base: ActionId) -> Self {
        self.on_select_day_base = Some(base);
        self
    }

    /// Emits the date picker trigger and optional calendar popover into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let label = self
            .selected_day
            .map(|d| format_date(self.year, self.month, d))
            .unwrap_or_else(|| self.placeholder.into_owned());

        let mut btn = Button::new(label)
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Md);
        if let Some(act) = self.on_toggle {
            btn = btn.on_click(act);
        }
        let trigger = btn.build(arena, theme);

        let mut children = vec![trigger];
        if self.open {
            if let Some(dismiss) = self.on_dismiss {
                children.push(
                    div()
                        .absolute()
                        .inset_all(0.0)
                        .z_index(SELECT_Z_INDEX)
                        .on_click(dismiss)
                        .build(arena),
                );
            }
            let mut cal = Calendar::new(self.year, self.month).selected_day(self.selected_day);
            if let (Some(p), Some(n)) = (self.on_prev_month, self.on_next_month) {
                cal = cal.on_navigate(p, n);
            }
            if let Some(base) = self.on_select_day_base {
                cal = cal.on_select_day_base(base);
            }
            let pop = div()
                .col()
                .z_index(SELECT_Z_INDEX + 1)
                .child(cal.build(arena, theme))
                .build(arena);
            children.push(pop);
        }

        div().col().gap(theme.space.xs).children(children).build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn otp_slot_chars_should_pad_with_none() {
        assert_eq!(
            otp_slot_chars("42", 4),
            vec![Some('4'), Some('2'), None, None]
        );
    }

    #[test]
    fn combobox_filter_should_match_case_insensitively() {
        let opts = [
            ComboboxOption::new("Next.js", 1),
            ComboboxOption::new("Nuxt", 2),
            ComboboxOption::new("Rust", 3),
        ];
        let res = filter_combobox_options(&opts, "nu");
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].0, 1);
    }

    #[test]
    fn calendar_days_should_handle_leap_years_and_format_date() {
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(format_date(2026, 6, 13), "June 13, 2026");
    }
}
