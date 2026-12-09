use std::borrow::Cow;

use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, ScrollId, UiArena, div, text, text_semibold,
};

use crate::{BORDER_W, Badge, BadgeTone, Icon, IconKind};

/// Default z-index for [`ModalDialog`] overlays.
pub const MODAL_DIALOG_Z_INDEX: i32 = 260;
/// Top offset for the centered [`ModalDialog`] card in logical pixels.
const MODAL_DIALOG_TOP_OFFSET: f32 = 96.0;
/// Backdrop scrim opacity behind a [`ModalDialog`].
const MODAL_DIALOG_SCRIM_ALPHA: f32 = 0.60;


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

