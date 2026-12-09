//! Selection and navigation components: [`Select`], [`Breadcrumb`], and [`Accordion`].

use std::borrow::Cow;

use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium};

use crate::{BORDER_W, ControlSize, ControlState, FOCUS_RING_W, Icon, IconKind};

/// Default z-index for [`Select`] dropdown menus and dismissal scrims.
pub const SELECT_Z_INDEX: i32 = 150;
/// Default width of a [`Select`] trigger and menu in logical pixels.
const SELECT_DEFAULT_WIDTH: f32 = 240.0;

// ---------------------------------------------------------------------------
// Select
// ---------------------------------------------------------------------------

/// A single selectable option inside a [`Select`] dropdown menu.
#[derive(Debug, Clone)]
pub struct SelectOption<'a> {
    /// Visible option text.
    pub label: Cow<'a, str>,
    /// Optional secondary hint shown beside the option.
    pub detail: Option<Cow<'a, str>>,
    /// Action dispatched when this option is clicked.
    pub on_select: ActionId,
    /// Whether this option is disabled.
    pub disabled: bool,
}

impl<'a> SelectOption<'a> {
    /// Creates an enabled [`SelectOption`].
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, on_select: ActionId) -> Self {
        Self {
            label: label.into(),
            detail: None,
            on_select,
            disabled: false,
        }
    }

    /// Attaches a muted detail hint to the option row.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<Cow<'a, str>>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Marks this option as disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Resolves the trigger label for a [`Select`] given `options`, `selected`, and `placeholder`.
#[must_use]
pub fn resolve_select_label<'a>(
    options: &'a [SelectOption<'a>],
    selected: Option<usize>,
    placeholder: &'a str,
) -> (&'a str, bool) {
    if let Some(idx) = selected
        && let Some(opt) = options.get(idx)
    {
        return (opt.label.as_ref(), false);
    }
    (placeholder, true)
}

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
}

/// Pure style-resolution function for [`Select`].
#[must_use]
pub fn resolve_select_style(
    theme: &EayTheme,
    size: ControlSize,
    state: ControlState,
    open: bool,
    overrides: SelectStyle,
) -> ResolvedSelectStyle {
    let c = &theme.colors;
    let (default_px, default_py, default_font) = match size {
        ControlSize::Sm => (theme.space.sm, theme.space.xs, theme.type_scale.small),
        ControlSize::Md => (theme.space.md, theme.space.sm, theme.type_scale.body),
        ControlSize::Lg => (theme.space.lg, theme.space.md, theme.type_scale.label),
    };

    let (default_bg, default_hover, default_fg) = if state.disabled {
        (c.surface, None, c.text_muted)
    } else {
        (c.elevated, Some(c.hover), c.text)
    };

    let (default_border, default_border_w) = if (state.focused || open) && !state.disabled {
        (c.focus_ring, FOCUS_RING_W)
    } else {
        (c.border, BORDER_W)
    };

    ResolvedSelectStyle {
        trigger_bg: overrides.trigger_bg.unwrap_or(default_bg),
        hover_bg: overrides.hover_bg.or(default_hover),
        menu_bg: overrides.menu_bg.unwrap_or(c.elevated),
        active_option_bg: overrides.active_option_bg.unwrap_or(c.hover),
        border: overrides.border.unwrap_or(default_border),
        border_width: overrides.border_width.unwrap_or(default_border_w),
        fg: overrides.fg.unwrap_or(default_fg),
        placeholder_fg: overrides.placeholder_fg.unwrap_or(c.text_muted),
        radius: overrides.radius.unwrap_or(theme.radius.md),
        pad_x: overrides.pad_x.unwrap_or(default_px),
        pad_y: overrides.pad_y.unwrap_or(default_py),
        font_size: overrides.font_size.unwrap_or(default_font),
    }
}

/// Trigger button + z-layered dropdown option menu with optional scrim dismissal.
#[derive(Debug, Clone)]
pub struct Select<'a> {
    options: Vec<SelectOption<'a>>,
    selected: Option<usize>,
    placeholder: Cow<'a, str>,
    label: Option<Cow<'a, str>>,
    open: bool,
    width: f32,
    size: ControlSize,
    state: ControlState,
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
            open: false,
            width: SELECT_DEFAULT_WIDTH,
            size: ControlSize::Md,
            state: ControlState::default(),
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

    /// Action dispatched when clicking the trigger button to open/close the menu.
    #[must_use]
    pub fn on_toggle(mut self, action: ActionId) -> Self {
        self.on_toggle = Some(action);
        self
    }

    /// Action dispatched when clicking the transparent backdrop scrim behind an open menu.
    #[must_use]
    pub fn on_dismiss(mut self, action: ActionId) -> Self {
        self.on_dismiss = Some(action);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: SelectStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the select trigger (and z-layered dropdown menu when `open`) into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let is_open = self.open && !self.state.disabled;
        let s = resolve_select_style(theme, self.size, self.state, is_open, self.style);
        let (display_text, is_placeholder) =
            resolve_select_label(&self.options, self.selected, self.placeholder.as_ref());

        let value_color = if is_placeholder {
            s.placeholder_fg
        } else {
            s.fg
        };
        let value_node = text(arena, display_text, value_color, s.font_size);
        let spacer = div().grow(1.0).build(arena);
        let chevron = text(
            arena,
            if is_open { "^" } else { "v" },
            theme.colors.text_muted,
            theme.type_scale.small,
        );

        let mut trigger = div()
            .row()
            .items_center()
            .w(self.width)
            .gap(theme.space.sm)
            .px(s.pad_x)
            .py(s.pad_y)
            .bg(s.trigger_bg)
            .border(s.border_width, s.border)
            .rounded(s.radius)
            .children([value_node, spacer, chevron]);

        if let Some(hbg) = s.hover_bg {
            trigger = trigger.hover_bg(hbg);
        }
        if !self.state.disabled
            && let Some(act) = self.on_toggle
        {
            trigger = trigger.on_click(act);
        }
        let trigger_node = trigger.build(arena);

        let mut root_children = Vec::new();
        if let Some(lbl) = self.label {
            root_children.push(text(
                arena,
                lbl,
                theme.colors.text_secondary,
                theme.type_scale.small,
            ));
        }
        root_children.push(trigger_node);

        if is_open {
            if let Some(dismiss_act) = self.on_dismiss {
                let scrim = div()
                    .absolute()
                    .inset_all(0.0)
                    .z_index(SELECT_Z_INDEX)
                    .on_click(dismiss_act)
                    .build(arena);
                root_children.push(scrim);
            }

            let mut menu_rows = Vec::with_capacity(self.options.len());
            for (idx, opt) in self.options.into_iter().enumerate() {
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
                let marker = text(
                    arena,
                    if is_selected { "*" } else { " " },
                    theme.colors.accent,
                    s.font_size,
                );
                let lbl = text(arena, opt.label, label_color, s.font_size);

                let mut row_children = vec![marker, lbl];
                if let Some(detail) = opt.detail {
                    row_children.push(div().grow(1.0).build(arena));
                    row_children.push(text(
                        arena,
                        detail,
                        theme.colors.text_muted,
                        theme.type_scale.caption,
                    ));
                }

                let mut row = div()
                    .row()
                    .gap(theme.space.sm)
                    .px(s.pad_x)
                    .py(s.pad_y)
                    .bg(row_bg)
                    .rounded(theme.radius.sm)
                    .children(row_children);

                if !opt.disabled {
                    row = row.hover_bg(theme.colors.hover).on_click(opt.on_select);
                }
                menu_rows.push(row.build(arena));
            }

            let menu = div()
                .col()
                .w(self.width)
                .gap(2.0)
                .p(theme.space.xs)
                .bg(s.menu_bg)
                .border(BORDER_W, theme.colors.border_strong)
                .rounded(s.radius)
                .shadow_md()
                .z_index(SELECT_Z_INDEX + 1)
                .children(menu_rows)
                .build(arena);
            root_children.push(menu);
        }

        div()
            .col()
            .gap(theme.space.xs)
            .children(root_children)
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// Breadcrumb
// ---------------------------------------------------------------------------

/// A single navigation segment in a [`Breadcrumb`] trail.
#[derive(Debug, Clone)]
pub struct BreadcrumbItem<'a> {
    /// Segment label.
    pub label: Cow<'a, str>,
    /// Optional click action ID (typically `None` for the current/final segment).
    pub on_click: Option<ActionId>,
}

impl<'a> BreadcrumbItem<'a> {
    /// Creates a non-interactive (current page) [`BreadcrumbItem`].
    #[must_use]
    pub fn current(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
            on_click: None,
        }
    }

    /// Creates a clickable ancestor [`BreadcrumbItem`].
    #[must_use]
    pub fn link(label: impl Into<Cow<'a, str>>, on_click: ActionId) -> Self {
        Self {
            label: label.into(),
            on_click: Some(on_click),
        }
    }
}

/// Per-instance style overrides for [`Breadcrumb`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BreadcrumbStyle {
    /// Override clickable link text colour.
    pub link_fg: Option<Rgba>,
    /// Override current/last segment text colour.
    pub current_fg: Option<Rgba>,
    /// Override separator glyph colour.
    pub separator_fg: Option<Rgba>,
    /// Override hover background colour for clickable segments.
    pub hover_bg: Option<Rgba>,
    /// Override label font size in logical pixels.
    pub font_size: Option<f32>,
    /// Override horizontal gap between items and separators.
    pub gap: Option<f32>,
}

/// Fully resolved visual properties for [`Breadcrumb`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedBreadcrumbStyle {
    /// Clickable ancestor link text colour.
    pub link_fg: Rgba,
    /// Current/final segment text colour.
    pub current_fg: Rgba,
    /// Separator text colour.
    pub separator_fg: Rgba,
    /// Hover background colour for clickable segments.
    pub hover_bg: Rgba,
    /// Font size in logical pixels.
    pub font_size: f32,
    /// Gap between segments and separators.
    pub gap: f32,
}

/// Pure style-resolution function for [`Breadcrumb`].
#[must_use]
pub fn resolve_breadcrumb_style(
    theme: &EayTheme,
    overrides: BreadcrumbStyle,
) -> ResolvedBreadcrumbStyle {
    let c = &theme.colors;
    ResolvedBreadcrumbStyle {
        link_fg: overrides.link_fg.unwrap_or(c.text_muted),
        current_fg: overrides.current_fg.unwrap_or(c.text),
        separator_fg: overrides.separator_fg.unwrap_or(c.border_strong),
        hover_bg: overrides.hover_bg.unwrap_or(c.hover),
        font_size: overrides.font_size.unwrap_or(theme.type_scale.small),
        gap: overrides.gap.unwrap_or(theme.space.xs),
    }
}

/// Horizontal navigation trail with clickable segments and customizable separator.
#[derive(Debug, Clone)]
pub struct Breadcrumb<'a> {
    items: Vec<BreadcrumbItem<'a>>,
    separator: Cow<'a, str>,
    style: BreadcrumbStyle,
}

impl<'a> Breadcrumb<'a> {
    /// Creates a new [`Breadcrumb`] trail from `items`.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = BreadcrumbItem<'a>>) -> Self {
        Self {
            items: items.into_iter().collect(),
            separator: Cow::Borrowed("/"),
            style: BreadcrumbStyle::default(),
        }
    }

    /// Sets the separator string placed between segments (default `"/"`).
    #[must_use]
    pub fn separator(mut self, separator: impl Into<Cow<'a, str>>) -> Self {
        self.separator = separator.into();
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: BreadcrumbStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the breadcrumb trail into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_breadcrumb_style(theme, self.style);
        let count = self.items.len();
        let mut nodes = Vec::with_capacity(count.saturating_mul(2));

        for (idx, item) in self.items.into_iter().enumerate() {
            let is_last = idx + 1 == count;
            let color = if is_last { s.current_fg } else { s.link_fg };
            let lbl = text(arena, item.label, color, s.font_size);

            let seg = if let Some(action) = item.on_click {
                div()
                    .row()
                    .px(theme.space.xs)
                    .py(2.0)
                    .hover_bg(s.hover_bg)
                    .rounded(theme.radius.sm)
                    .on_click(action)
                    .child(lbl)
                    .build(arena)
            } else {
                div()
                    .row()
                    .px(theme.space.xs)
                    .py(2.0)
                    .child(lbl)
                    .build(arena)
            };
            nodes.push(seg);

            if !is_last {
                nodes.push(text(
                    arena,
                    self.separator.as_ref(),
                    s.separator_fg,
                    s.font_size,
                ));
            }
        }

        div()
            .row()
            .items_center()
            .gap(s.gap)
            .children(nodes)
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// Accordion
// ---------------------------------------------------------------------------

/// Returns the chevron glyph for an [`AccordionItem`] (`"v"` expanded, `">"` collapsed).
#[must_use]
pub const fn accordion_chevron(expanded: bool) -> &'static str {
    if expanded { "v" } else { ">" }
}

/// A single collapsible section in an [`Accordion`].
#[derive(Debug, Clone)]
pub struct AccordionItem<'a> {
    /// Section header title.
    pub title: Cow<'a, str>,
    /// Whether this section is currently expanded.
    pub expanded: bool,
    /// Action dispatched when the header trigger is clicked.
    pub on_toggle: ActionId,
    /// Body content node displayed when `expanded == true`.
    pub body: Option<NodeId>,
}

impl<'a> AccordionItem<'a> {
    /// Creates a new [`AccordionItem`].
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, expanded: bool, on_toggle: ActionId) -> Self {
        Self {
            title: title.into(),
            expanded,
            on_toggle,
            body: None,
        }
    }

    /// Attaches the body [`NodeId`] displayed when expanded.
    #[must_use]
    pub fn body(mut self, body: NodeId) -> Self {
        self.body = Some(body);
        self
    }
}

/// Per-instance style overrides for [`Accordion`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AccordionStyle {
    /// Override section background fill colour.
    pub bg: Option<Rgba>,
    /// Override header hover background colour.
    pub header_hover_bg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override header title text colour.
    pub header_fg: Option<Rgba>,
    /// Override chevron indicator colour.
    pub chevron_fg: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override inner padding in logical pixels.
    pub padding: Option<f32>,
    /// Override gap between sections in logical pixels.
    pub gap: Option<f32>,
}

/// Fully resolved visual properties for [`Accordion`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedAccordionStyle {
    /// Section surface background colour.
    pub bg: Rgba,
    /// Header hover background colour.
    pub header_hover_bg: Rgba,
    /// Section border colour.
    pub border: Rgba,
    /// Header title colour.
    pub header_fg: Rgba,
    /// Chevron glyph colour.
    pub chevron_fg: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Inner padding in logical pixels.
    pub padding: f32,
    /// Gap between sections in logical pixels.
    pub gap: f32,
}

/// Pure style-resolution function for [`Accordion`].
#[must_use]
pub fn resolve_accordion_style(
    theme: &EayTheme,
    overrides: AccordionStyle,
) -> ResolvedAccordionStyle {
    let c = &theme.colors;
    ResolvedAccordionStyle {
        bg: overrides.bg.unwrap_or(c.surface),
        header_hover_bg: overrides.header_hover_bg.unwrap_or(c.hover),
        border: overrides.border.unwrap_or(c.border),
        header_fg: overrides.header_fg.unwrap_or(c.text),
        chevron_fg: overrides.chevron_fg.unwrap_or(c.text_muted),
        radius: overrides.radius.unwrap_or(theme.radius.md),
        padding: overrides.padding.unwrap_or(theme.space.md),
        gap: overrides.gap.unwrap_or(theme.space.sm),
    }
}

/// Collapsible accordion container composed of [`AccordionItem`] sections.
#[derive(Debug, Clone)]
pub struct Accordion<'a> {
    items: Vec<AccordionItem<'a>>,
    style: AccordionStyle,
}

impl<'a> Accordion<'a> {
    /// Creates a new [`Accordion`] from `items`.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = AccordionItem<'a>>) -> Self {
        Self {
            items: items.into_iter().collect(),
            style: AccordionStyle::default(),
        }
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: AccordionStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the accordion node tree into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_accordion_style(theme, self.style);
        let mut sections = Vec::with_capacity(self.items.len() * 2);

        for item in self.items {
            let title_node = text_medium(arena, item.title, s.header_fg, theme.type_scale.body);
            let spacer = div().grow(1.0).build(arena);
            let chev = Icon::new(if item.expanded {
                IconKind::ChevronDown
            } else {
                IconKind::ChevronRight
            })
            .size(12.0)
            .color(s.chevron_fg)
            .build(arena, theme);

            let header = div()
                .row()
                .w_full()
                .items_center()
                .px(theme.space.xs)
                .py(s.padding)
                .hover_bg(s.header_hover_bg)
                .rounded(theme.radius.sm)
                .on_click(item.on_toggle)
                .children([title_node, spacer, chev])
                .build(arena);

            let mut section_children = vec![header];
            if let Some(body_id) = item.body
                && let Some(body_wrap) = arena.collapsible_box(
                    0xACC0_0000_0000_0000 ^ item.on_toggle,
                    item.expanded,
                    |arena| {
                        div()
                            .col()
                            .w_full()
                            .px(theme.space.xs)
                            .py(theme.space.sm)
                            .child(body_id)
                            .build(arena)
                    },
                )
            {
                section_children.push(body_wrap);
            }

            let divider = div().w_full().h(BORDER_W).bg(s.border).build(arena);
            section_children.push(divider);

            let section = div().col().w_full().children(section_children).build(arena);
            sections.push(section);
        }

        div().col().w_full().children(sections).build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn select_should_resolve_placeholder_and_open_menu_with_z_index() {
        let t = EayTheme::dark();
        let opts = [
            SelectOption::new("Metal", 1),
            SelectOption::new("Vulkan", 2),
        ];
        assert_eq!(
            resolve_select_label(&opts, None, "Choose"),
            ("Choose", true)
        );
        assert_eq!(
            resolve_select_label(&opts, Some(1), "Choose"),
            ("Vulkan", false)
        );

        let mut arena = UiArena::default();
        let root = Select::new(opts, Some(0))
            .open(true)
            .on_toggle(10)
            .on_dismiss(11)
            .build(&mut arena, &t);
        // Children: [trigger, scrim, menu]
        assert_eq!(arena.nodes[root].children.len(), 3);
        let scrim = arena.nodes[root].children[1];
        let menu = arena.nodes[root].children[2];
        assert_eq!(arena.nodes[scrim].on_click, Some(11));
        assert_eq!(arena.nodes[scrim].style.z_index, SELECT_Z_INDEX);
        assert_eq!(arena.nodes[menu].style.z_index, SELECT_Z_INDEX + 1);
    }

    #[test]
    fn breadcrumb_should_interleave_separators_and_attach_link_actions() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();
        let id = Breadcrumb::new([
            BreadcrumbItem::link("Docs", 1),
            BreadcrumbItem::link("Components", 2),
            BreadcrumbItem::current("Button"),
        ])
        .separator(">")
        .build(&mut arena, &t);
        // 3 items + 2 separators = 5 children
        assert_eq!(arena.nodes[id].children.len(), 5);
        assert_eq!(arena.nodes[arena.nodes[id].children[0]].on_click, Some(1));
        assert_eq!(arena.nodes[arena.nodes[id].children[4]].on_click, None);
    }

    #[test]
    fn accordion_should_only_mount_body_when_expanded() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();
        let b1 = text(
            &mut arena,
            "Body 1",
            t.colors.text_muted,
            t.type_scale.small,
        );
        let b2 = text(
            &mut arena,
            "Body 2",
            t.colors.text_muted,
            t.type_scale.small,
        );
        let acc = Accordion::new([
            AccordionItem::new("Open", true, 50).body(b1),
            AccordionItem::new("Closed", false, 51).body(b2),
        ])
        .build(&mut arena, &t);

        assert_eq!(accordion_chevron(true), "v");
        assert_eq!(accordion_chevron(false), ">");
        let open_sec = arena.nodes[acc].children[0];
        let closed_sec = arena.nodes[acc].children[1];
        // Open: [header, body_wrap, divider]; Closed: [header, divider]
        assert_eq!(arena.nodes[open_sec].children.len(), 3);
        assert_eq!(arena.nodes[closed_sec].children.len(), 2);
    }
}
