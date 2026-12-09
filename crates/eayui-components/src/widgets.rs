//! Composable interactive widget module providing full-featured [`InteractiveTabs`]
//! (with icons, badges, closable tabs, style variants, and integrated tab panels)
//! and [`ModalDialog`] (sized, tone-aware dialog overlay with scrollable body and
//! split footer slots).

use std::borrow::Cow;

use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, ScrollId, UiArena, div, text, text_medium, text_semibold,
};

use crate::{BORDER_W, Badge, BadgeTone, ControlSize, Icon, IconKind};

/// Default z-index for [`ModalDialog`] overlays.
pub const MODAL_DIALOG_Z_INDEX: i32 = 260;
/// Top offset for the centered [`ModalDialog`] card in logical pixels.
const MODAL_DIALOG_TOP_OFFSET: f32 = 96.0;
/// Backdrop scrim opacity behind a [`ModalDialog`].
const MODAL_DIALOG_SCRIM_ALPHA: f32 = 0.60;

// ---------------------------------------------------------------------------
// InteractiveTabs
// ---------------------------------------------------------------------------

/// Clamps `active` into a valid index for a tab collection of length `len`.
#[must_use]
pub const fn clamp_active_tab(active: usize, len: usize) -> usize {
    if len == 0 {
        0
    } else if active >= len {
        len - 1
    } else {
        active
    }
}

/// Visual presentation style of an [`InteractiveTabs`] strip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TabVariant {
    /// Bottom-border underline indicator beneath the active tab.
    #[default]
    Underline,
    /// Segmented pill strip with elevated active tab surface.
    Pill,
    /// Bordered card tabs joined seamlessly with the content panel below.
    Enclosed,
}

/// A single tab entry inside [`InteractiveTabs`], optionally carrying a GPU icon,
/// count badge, close button, disabled flag, and associated panel [`NodeId`].
#[derive(Debug, Clone)]
pub struct InteractiveTabItem<'a> {
    /// Tab heading label.
    pub label: Cow<'a, str>,
    /// Action dispatched when this tab is clicked.
    pub on_select: ActionId,
    /// Optional leading GPU [`IconKind`].
    pub icon: Option<IconKind>,
    /// Optional trailing badge text (e.g. `"4"`, `"Beta"`).
    pub badge: Option<Cow<'a, str>>,
    /// Disables click interaction and mutes visual emphasis when `true`.
    pub disabled: bool,
    /// Optional close (`X`) button action for closable workspace/editor tabs.
    pub on_close: Option<ActionId>,
    /// Optional panel [`NodeId`] displayed below the strip when this tab is active.
    pub panel: Option<NodeId>,
}

impl<'a> InteractiveTabItem<'a> {
    /// Creates a new [`InteractiveTabItem`] with `label` and `on_select` action.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, on_select: ActionId) -> Self {
        Self {
            label: label.into(),
            on_select,
            icon: None,
            badge: None,
            disabled: false,
            on_close: None,
            panel: None,
        }
    }

    /// Attaches a leading GPU [`IconKind`].
    #[must_use]
    pub fn icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Attaches a trailing badge count or tag.
    #[must_use]
    pub fn badge(mut self, badge: impl Into<Cow<'a, str>>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Marks this tab as disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Enables a trailing close (`X`) button firing `action`.
    #[must_use]
    pub fn on_close(mut self, action: ActionId) -> Self {
        self.on_close = Some(action);
        self
    }

    /// Binds a content panel [`NodeId`] rendered when this tab is active.
    #[must_use]
    pub fn panel(mut self, node: NodeId) -> Self {
        self.panel = Some(node);
        self
    }
}

/// Per-instance style overrides for [`InteractiveTabs`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct InteractiveTabsStyle {
    /// Override tab strip background colour.
    pub strip_bg: Option<Rgba>,
    /// Override active tab background fill.
    pub active_bg: Option<Rgba>,
    /// Override active indicator / underline accent colour.
    pub indicator_color: Option<Rgba>,
    /// Override active tab foreground colour.
    pub active_fg: Option<Rgba>,
    /// Override inactive tab foreground colour.
    pub inactive_fg: Option<Rgba>,
    /// Override panel container background colour.
    pub panel_bg: Option<Rgba>,
    /// Override hairline border colour.
    pub border: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Fully resolved visual properties for [`InteractiveTabs`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedInteractiveTabsStyle {
    /// Tab strip background colour.
    pub strip_bg: Rgba,
    /// Active tab background fill colour.
    pub active_bg: Rgba,
    /// Active underline / accent indicator colour.
    pub indicator_color: Rgba,
    /// Active tab text colour.
    pub active_fg: Rgba,
    /// Inactive tab text colour.
    pub inactive_fg: Rgba,
    /// Tab panel container background colour.
    pub panel_bg: Rgba,
    /// Border colour shared by strip and panel.
    pub border: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Horizontal tab padding.
    pub pad_x: f32,
    /// Vertical tab padding.
    pub pad_y: f32,
    /// Label font size.
    pub font_size: f32,
}

/// Pure style-resolution function for [`InteractiveTabs`].
#[must_use]
pub fn resolve_interactive_tabs_style(
    theme: &EayTheme,
    variant: TabVariant,
    size: ControlSize,
    overrides: InteractiveTabsStyle,
) -> ResolvedInteractiveTabsStyle {
    let c = &theme.colors;
    let (pad_x, pad_y, font_size) = match size {
        ControlSize::Sm => (theme.space.sm, 5.0, theme.type_scale.caption),
        ControlSize::Md => (theme.space.md, 7.0, theme.type_scale.small),
        ControlSize::Lg => (theme.space.lg, 9.0, theme.type_scale.body),
    };
    let default_strip_bg = match variant {
        TabVariant::Underline => Rgba::rgba8(0, 0, 0, 0),
        TabVariant::Pill => c.surface,
        TabVariant::Enclosed => c.canvas,
    };
    let default_active_bg = match variant {
        TabVariant::Underline => Rgba::rgba8(0, 0, 0, 0),
        TabVariant::Pill => c.elevated,
        TabVariant::Enclosed => c.surface,
    };
    ResolvedInteractiveTabsStyle {
        strip_bg: overrides.strip_bg.unwrap_or(default_strip_bg),
        active_bg: overrides.active_bg.unwrap_or(default_active_bg),
        indicator_color: overrides.indicator_color.unwrap_or(c.accent),
        active_fg: overrides.active_fg.unwrap_or(c.text),
        inactive_fg: overrides.inactive_fg.unwrap_or(c.text_muted),
        panel_bg: overrides.panel_bg.unwrap_or(c.surface),
        border: overrides.border.unwrap_or(c.border),
        radius: overrides.radius.unwrap_or(theme.radius.md),
        pad_x,
        pad_y,
        font_size,
    }
}

/// Full-featured [`InteractiveTabs`] widget combining a styled tab bar (`Underline`,
/// `Pill`, or `Enclosed`), optional icons/badges/close buttons, trailing slot,
/// and an automatically switched active content panel.
#[derive(Debug, Clone)]
pub struct InteractiveTabs<'a> {
    items: Vec<InteractiveTabItem<'a>>,
    active_index: usize,
    variant: TabVariant,
    size: ControlSize,
    full_width: bool,
    trailing: Option<NodeId>,
    style: InteractiveTabsStyle,
}

impl<'a> InteractiveTabs<'a> {
    /// Creates a new [`InteractiveTabs`] widget from `items` with `active_index`.
    #[must_use]
    pub fn new(
        items: impl IntoIterator<Item = InteractiveTabItem<'a>>,
        active_index: usize,
    ) -> Self {
        Self {
            items: items.into_iter().collect(),
            active_index,
            variant: TabVariant::Underline,
            size: ControlSize::Md,
            full_width: false,
            trailing: None,
            style: InteractiveTabsStyle::default(),
        }
    }

    /// Sets the visual presentation variant (`Underline`, `Pill`, or `Enclosed`).
    #[must_use]
    pub fn variant(mut self, variant: TabVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the control size tier (`Sm`, `Md`, `Lg`).
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Distributes tabs evenly across the full available width when `true`.
    #[must_use]
    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    /// Appends a trailing node at the right end of the tab bar (e.g. a `"+"` button).
    #[must_use]
    pub fn trailing(mut self, node: NodeId) -> Self {
        self.trailing = Some(node);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: InteractiveTabsStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the tab strip and active content panel (if provided) into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_interactive_tabs_style(theme, self.variant, self.size, self.style);
        let c = &theme.colors;
        let active_idx = clamp_active_tab(self.active_index, self.items.len());
        let mut active_panel: Option<NodeId> = None;

        let mut tab_nodes = Vec::with_capacity(self.items.len());
        for (idx, item) in self.items.into_iter().enumerate() {
            let is_active = idx == active_idx && !item.disabled;
            if is_active {
                active_panel = item.panel;
            }
            let fg = if item.disabled {
                c.text_muted.with_alpha(0.5)
            } else if is_active {
                s.active_fg
            } else {
                s.inactive_fg
            };

            let mut row_parts = Vec::new();
            if let Some(ic) = item.icon {
                row_parts.push(
                    Icon::new(ic)
                        .size(13.0)
                        .color(if is_active { s.indicator_color } else { fg })
                        .build(arena, theme),
                );
            }
            row_parts.push(if is_active {
                text_semibold(arena, item.label, fg, s.font_size)
            } else {
                text_medium(arena, item.label, fg, s.font_size)
            });
            if let Some(badge_txt) = item.badge {
                row_parts.push(
                    Badge::new(badge_txt)
                        .tone(if is_active {
                            BadgeTone::Accent
                        } else {
                            BadgeTone::Neutral
                        })
                        .build(arena, theme),
                );
            }
            if let Some(close_act) = item.on_close {
                let close_ic = Icon::new(IconKind::Close)
                    .size(10.0)
                    .color(c.text_muted)
                    .build(arena, theme);
                let mut close_btn = div()
                    .row()
                    .items_center()
                    .justify_center()
                    .p(2.0)
                    .rounded(theme.radius.sm)
                    .child(close_ic);
                if !item.disabled {
                    close_btn = close_btn.hover_bg(c.hover).on_click(close_act);
                }
                row_parts.push(close_btn.build(arena));
            }

            let mut tab_row = div()
                .row()
                .items_center()
                .justify_center()
                .gap(6.0)
                .px(s.pad_x)
                .py(s.pad_y)
                .children(row_parts);

            let tab_node = match self.variant {
                TabVariant::Underline => {
                    let indicator = div()
                        .w_full()
                        .h(2.0)
                        .bg(if is_active {
                            s.indicator_color
                        } else {
                            Rgba::rgba8(0, 0, 0, 0)
                        })
                        .rounded(1.0)
                        .build(arena);
                    let mut col = div()
                        .col()
                        .items_center()
                        .rounded(theme.radius.sm)
                        .children([tab_row.build(arena), indicator]);
                    if self.full_width {
                        col = col.grow(1.0);
                    }
                    if !item.disabled {
                        col = col.hover_bg(c.hover).on_click(item.on_select);
                    }
                    col.build(arena)
                }
                TabVariant::Pill => {
                    if self.full_width {
                        tab_row = tab_row.grow(1.0);
                    }
                    tab_row = tab_row.rounded(theme.radius.sm);
                    if is_active {
                        tab_row = tab_row.bg(s.active_bg).border(BORDER_W, s.border);
                    }
                    if !item.disabled {
                        tab_row = tab_row.hover_bg(c.hover).on_click(item.on_select);
                    }
                    tab_row.build(arena)
                }
                TabVariant::Enclosed => {
                    if self.full_width {
                        tab_row = tab_row.grow(1.0);
                    }
                    tab_row = tab_row.rounded(theme.radius.sm);
                    if is_active {
                        tab_row = tab_row.bg(s.active_bg).border(BORDER_W, c.border_strong);
                    } else {
                        tab_row = tab_row.bg(c.elevated.with_alpha(0.45));
                    }
                    if !item.disabled {
                        tab_row = tab_row.hover_bg(c.hover).on_click(item.on_select);
                    }
                    tab_row.build(arena)
                }
            };
            tab_nodes.push(tab_node);
        }

        let tabs_row = div()
            .row()
            .grow(1.0)
            .items_center()
            .gap(theme.space.xs)
            .children(tab_nodes)
            .build(arena);

        let mut header_children = vec![tabs_row];
        if let Some(tr) = self.trailing {
            header_children.push(tr);
        }

        let header = match self.variant {
            TabVariant::Underline => {
                let row = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(theme.space.xs)
                    .children(header_children)
                    .build(arena);
                let rule = div().w_full().h(1.0).bg(s.border).build(arena);
                div().col().w_full().children([row, rule]).build(arena)
            }
            TabVariant::Pill => div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(theme.space.xs)
                .p(4.0)
                .bg(s.strip_bg)
                .border(BORDER_W, s.border)
                .rounded(s.radius)
                .children(header_children)
                .build(arena),
            TabVariant::Enclosed => div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(theme.space.xs)
                .px(theme.space.xs)
                .py(theme.space.xs)
                .bg(s.strip_bg)
                .border(BORDER_W, s.border)
                .rounded(s.radius)
                .children(header_children)
                .build(arena),
        };

        if let Some(panel) = active_panel {
            let panel_box = div()
                .col()
                .w_full()
                .p(theme.space.md)
                .bg(s.panel_bg)
                .border(BORDER_W, s.border)
                .rounded(s.radius)
                .child(panel)
                .build(arena);
            div()
                .col()
                .w_full()
                .gap(theme.space.sm)
                .children([header, panel_box])
                .build(arena)
        } else {
            header
        }
    }
}

// ---------------------------------------------------------------------------
// ModalDialog
// ---------------------------------------------------------------------------

/// Width preset for [`ModalDialog`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DialogSize {
    /// Compact dialog (`380px`).
    Sm,
    /// Standard dialog (`480px`, default).
    #[default]
    Md,
    /// Wide dialog (`620px`).
    Lg,
    /// Extra-wide workspace dialog (`760px`).
    Xl,
}

impl DialogSize {
    /// Returns the logical width in pixels for this size preset.
    #[must_use]
    pub const fn width_px(self) -> f32 {
        match self {
            Self::Sm => 380.0,
            Self::Md => 480.0,
            Self::Lg => 620.0,
            Self::Xl => 760.0,
        }
    }
}

/// Semantic tone for a [`ModalDialog`] header emblem and emphasis border.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DialogTone {
    /// Default monochrome dialog.
    #[default]
    Neutral,
    /// Informational accent emphasis.
    Info,
    /// Cautionary warning emphasis.
    Warning,
    /// Destructive / critical emphasis.
    Destructive,
}

/// Per-instance style overrides for [`ModalDialog`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ModalDialogStyle {
    /// Override dialog surface background colour.
    pub bg: Option<Rgba>,
    /// Override dialog border colour.
    pub border: Option<Rgba>,
    /// Override backdrop scrim fill colour.
    pub scrim_bg: Option<Rgba>,
    /// Override dialog corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override inner padding in logical pixels.
    pub padding: Option<f32>,
    /// Override explicit dialog width in logical pixels.
    pub width: Option<f32>,
    /// Override base z-index layer.
    pub z_index: Option<i32>,
}

/// Fully resolved visual properties for [`ModalDialog`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedModalDialogStyle {
    /// Dialog surface background colour.
    pub bg: Rgba,
    /// Dialog border colour.
    pub border: Rgba,
    /// Tone accent colour used for the optional icon emblem.
    pub tone_accent: Rgba,
    /// Backdrop scrim fill colour.
    pub scrim_bg: Rgba,
    /// Dialog corner radius.
    pub radius: f32,
    /// Dialog padding.
    pub padding: f32,
    /// Dialog width in logical pixels.
    pub width: f32,
    /// Base z-index for the backdrop scrim (`dialog` uses `z_index + 1`).
    pub z_index: i32,
}

/// Pure style-resolution function for [`ModalDialog`].
#[must_use]
pub fn resolve_modal_dialog_style(
    theme: &EayTheme,
    size: DialogSize,
    tone: DialogTone,
    overrides: ModalDialogStyle,
) -> ResolvedModalDialogStyle {
    let c = &theme.colors;
    let (default_border, tone_accent) = match tone {
        DialogTone::Neutral => (c.border_strong, c.text),
        DialogTone::Info => (c.accent.with_alpha(0.55), c.accent),
        DialogTone::Warning => (c.warning.with_alpha(0.55), c.warning),
        DialogTone::Destructive => (c.danger.with_alpha(0.60), c.danger),
    };
    ResolvedModalDialogStyle {
        bg: overrides.bg.unwrap_or(c.elevated),
        border: overrides.border.unwrap_or(default_border),
        tone_accent,
        scrim_bg: overrides
            .scrim_bg
            .unwrap_or_else(|| c.canvas.with_alpha(MODAL_DIALOG_SCRIM_ALPHA)),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
        padding: overrides.padding.unwrap_or(theme.space.lg),
        width: overrides.width.unwrap_or(size.width_px()).max(260.0),
        z_index: overrides.z_index.unwrap_or(MODAL_DIALOG_Z_INDEX),
    }
}

/// Full-featured [`ModalDialog`] overlay with size tiers (`Sm`/`Md`/`Lg`/`Xl`),
/// semantic tones (`Neutral`/`Info`/`Warning`/`Destructive`), optional header icon
/// and badge, scrollable body slot, split footer bar, and configurable scrim dismissal.
#[derive(Debug, Clone)]
pub struct ModalDialog<'a> {
    title: Cow<'a, str>,
    description: Option<Cow<'a, str>>,
    badge: Option<Cow<'a, str>>,
    icon: Option<IconKind>,
    size: DialogSize,
    tone: DialogTone,
    dismiss_on_scrim: bool,
    scroll_id: Option<ScrollId>,
    max_body_height: Option<f32>,
    body: Vec<NodeId>,
    footer_left: Option<NodeId>,
    footer_actions: Vec<NodeId>,
    on_dismiss: ActionId,
    style: ModalDialogStyle,
}

impl<'a> ModalDialog<'a> {
    /// Creates a new [`ModalDialog`] with `title` and `on_dismiss` action.
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, on_dismiss: ActionId) -> Self {
        Self {
            title: title.into(),
            description: None,
            badge: None,
            icon: None,
            size: DialogSize::Md,
            tone: DialogTone::Neutral,
            dismiss_on_scrim: true,
            scroll_id: None,
            max_body_height: None,
            body: Vec::new(),
            footer_left: None,
            footer_actions: Vec::new(),
            on_dismiss,
            style: ModalDialogStyle::default(),
        }
    }

    /// Sets an optional muted subtitle under the title.
    #[must_use]
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Attaches a status badge beside the dialog title.
    #[must_use]
    pub fn badge(mut self, badge: impl Into<Cow<'a, str>>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Displays a framed GPU [`IconKind`] emblem in the header.
    #[must_use]
    pub fn icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the dialog width preset (`Sm`, `Md`, `Lg`, `Xl`).
    #[must_use]
    pub fn size(mut self, size: DialogSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the semantic tone (`Neutral`, `Info`, `Warning`, `Destructive`).
    #[must_use]
    pub fn tone(mut self, tone: DialogTone) -> Self {
        self.tone = tone;
        self
    }

    /// Controls whether clicking outside the dialog scrim triggers `on_dismiss` (default `true`).
    #[must_use]
    pub fn dismiss_on_scrim(mut self, dismiss: bool) -> Self {
        self.dismiss_on_scrim = dismiss;
        self
    }

    /// Enables smooth vertical scrolling inside the body slot with optional max height.
    #[must_use]
    pub fn scroll_body(mut self, scroll_id: ScrollId, max_height: f32) -> Self {
        self.scroll_id = Some(scroll_id);
        self.max_body_height = Some(max_height.max(80.0));
        self
    }

    /// Appends a child node to the dialog body.
    #[must_use]
    pub fn child(mut self, node: NodeId) -> Self {
        self.body.push(node);
        self
    }

    /// Appends multiple child nodes to the dialog body.
    #[must_use]
    pub fn children(mut self, nodes: impl IntoIterator<Item = NodeId>) -> Self {
        self.body.extend(nodes);
        self
    }

    /// Places a leading helper node on the left side of the footer (e.g. a `Kbd` hint).
    #[must_use]
    pub fn footer_left(mut self, node: NodeId) -> Self {
        self.footer_left = Some(node);
        self
    }

    /// Appends right-aligned action buttons to the dialog footer.
    #[must_use]
    pub fn footer_actions(mut self, actions: impl IntoIterator<Item = NodeId>) -> Self {
        self.footer_actions.extend(actions);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: ModalDialogStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the scrim and centered modal dialog into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_modal_dialog_style(theme, self.size, self.tone, self.style);
        let c = &theme.colors;
        let badge_tone = match self.tone {
            DialogTone::Neutral => BadgeTone::Neutral,
            DialogTone::Info => BadgeTone::Accent,
            DialogTone::Warning => BadgeTone::Warning,
            DialogTone::Destructive => BadgeTone::Danger,
        };

        let mut title_row_parts = vec![text_semibold(
            arena,
            self.title,
            c.text,
            theme.type_scale.heading,
        )];
        if let Some(b) = self.badge {
            title_row_parts.push(Badge::new(b).tone(badge_tone).build(arena, theme));
        }
        let title_row = div()
            .row()
            .items_center()
            .gap(theme.space.xs)
            .children(title_row_parts)
            .build(arena);

        let mut title_col_parts = vec![title_row];
        if let Some(desc) = self.description {
            title_col_parts.push(text(arena, desc, c.text_muted, theme.type_scale.small));
        }
        let title_col = div()
            .col()
            .grow(1.0)
            .gap(3.0)
            .children(title_col_parts)
            .build(arena);

        let mut header_left = Vec::new();
        if let Some(ic) = self.icon {
            let emblem = div()
                .row()
                .w(34.0)
                .h(34.0)
                .items_center()
                .justify_center()
                .bg(s.tone_accent.with_alpha(0.14))
                .border(BORDER_W, s.tone_accent.with_alpha(0.35))
                .rounded(theme.radius.md)
                .child(
                    Icon::new(ic)
                        .size(16.0)
                        .color(s.tone_accent)
                        .build(arena, theme),
                )
                .build(arena);
            header_left.push(emblem);
        }
        header_left.push(title_col);

        let close_btn = div()
            .row()
            .items_center()
            .justify_center()
            .p(6.0)
            .rounded(theme.radius.sm)
            .hover_bg(c.hover)
            .on_click(self.on_dismiss)
            .child(
                Icon::new(IconKind::Close)
                    .size(13.0)
                    .color(c.text_muted)
                    .build(arena, theme),
            )
            .build(arena);

        let header = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(theme.space.sm)
            .children([
                div()
                    .row()
                    .grow(1.0)
                    .items_center()
                    .gap(theme.space.sm)
                    .children(header_left)
                    .build(arena),
                close_btn,
            ])
            .build(arena);

        let mut dialog_children = vec![header];
        if !self.body.is_empty() {
            dialog_children.push(div().w_full().h(1.0).bg(c.border).build(arena));
            let mut body_col = div()
                .col()
                .w_full()
                .gap(theme.space.sm)
                .children(self.body);
            if let Some(sid) = self.scroll_id {
                body_col = body_col.scroll_y(sid);
            }
            if let Some(max_h) = self.max_body_height {
                body_col = body_col.h(max_h);
            }
            dialog_children.push(body_col.build(arena));
        }

        if self.footer_left.is_some() || !self.footer_actions.is_empty() {
            dialog_children.push(div().w_full().h(1.0).bg(c.border).build(arena));
            let left_slot = self
                .footer_left
                .unwrap_or_else(|| div().grow(1.0).build(arena));
            let right_slot = div()
                .row()
                .items_center()
                .gap(theme.space.sm)
                .children(self.footer_actions)
                .build(arena);
            let footer = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(theme.space.sm)
                .children([left_slot, right_slot])
                .build(arena);
            dialog_children.push(footer);
        }

        let dialog_card = div()
            .col()
            .gap(theme.space.md)
            .p(s.padding)
            .w(s.width)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .shadow_lg()
            .z_index(s.z_index + 1)
            .children(dialog_children)
            .build(arena);

        let centered = div()
            .row()
            .absolute()
            .inset(Some(MODAL_DIALOG_TOP_OFFSET), Some(0.0), None, Some(0.0))
            .px(theme.space.xl)
            .z_index(s.z_index + 1)
            .child(div().grow(1.0).build(arena))
            .child(dialog_card)
            .child(div().grow(1.0).build(arena))
            .build(arena);

        let mut scrim = div()
            .absolute()
            .inset_all(0.0)
            .bg(s.scrim_bg)
            .z_index(s.z_index);
        if self.dismiss_on_scrim {
            scrim = scrim.on_click(self.on_dismiss);
        }

        div()
            .absolute()
            .inset_all(0.0)
            .z_index(s.z_index)
            .children([scrim.build(arena), centered])
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interactive_tabs_should_clamp_active_index_and_render_active_panel() {
        assert_eq!(clamp_active_tab(0, 0), 0);
        assert_eq!(clamp_active_tab(5, 3), 2);
        assert_eq!(clamp_active_tab(1, 3), 1);

        let mut arena = UiArena::default();
        let t = EayTheme::dark();
        let p0 = text(&mut arena, "Panel 0", t.colors.text, 13.0);
        let p1 = text(&mut arena, "Panel 1", t.colors.text, 13.0);

        for variant in [TabVariant::Underline, TabVariant::Pill, TabVariant::Enclosed] {
            let node = InteractiveTabs::new(
                [
                    InteractiveTabItem::new("Overview", 1)
                        .icon(IconKind::Grid)
                        .badge("2")
                        .panel(p0),
                    InteractiveTabItem::new("Shaders", 2)
                        .on_close(3)
                        .panel(p1),
                    InteractiveTabItem::new("Disabled", 4).disabled(true),
                ],
                1,
            )
            .variant(variant)
            .build(&mut arena, &t);
            assert_eq!(arena.nodes[node].children.len(), 2);
        }
    }

    #[test]
    fn modal_dialog_should_respect_size_tone_and_scrim_dismissal() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();
        let body = text(&mut arena, "Dialog body", t.colors.text, 13.0);
        let hint = text(&mut arena, "Esc", t.colors.text_muted, 11.0);
        let ok = text(&mut arena, "Confirm", t.colors.on_accent, 13.0);

        let dismissible = ModalDialog::new("Confirm", 99)
            .size(DialogSize::Lg)
            .tone(DialogTone::Destructive)
            .icon(IconKind::AlertTriangle)
            .badge("Danger")
            .child(body)
            .footer_left(hint)
            .footer_actions([ok])
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[dismissible].style.z_index, MODAL_DIALOG_Z_INDEX);
        assert_eq!(
            arena.nodes[arena.nodes[dismissible].children[0]].on_click,
            Some(99)
        );

        let blocking = ModalDialog::new("Locked", 100)
            .dismiss_on_scrim(false)
            .build(&mut arena, &t);
        assert_eq!(
            arena.nodes[arena.nodes[blocking].children[0]].on_click,
            None
        );
    }
}
