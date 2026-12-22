use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, Rgba, ScrollId, UiArena, div, text,
    text_weighted,
};

use crate::{BORDER_W, Badge, BadgeTone, Icon, IconKind};

/// Default z-index for [`ModalDialog`] overlays.
pub const MODAL_DIALOG_Z_INDEX: i32 = 260;
/// Backdrop scrim opacity behind a [`ModalDialog`].
const MODAL_DIALOG_SCRIM_ALPHA: f32 = 0.60;

/// Layout reading direction for [`ModalDialog`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DialogDirection {
    /// Standard left-to-right header and footer alignment.
    #[default]
    Ltr,
    /// Mirrored right-to-left header, close button, and footer flow.
    Rtl,
}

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
        DialogTone::Info => (c.info.with_alpha(0.55), c.info),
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
/// semantic tones (`Neutral`/`Info`/`Warning`/`Destructive`), optional close button
/// or custom close control, RTL mirroring, scrollable body, sticky footer, and GPU spring motion.
#[derive(Debug, Clone)]
pub struct ModalDialog<'a> {
    title: Cow<'a, str>,
    description: Option<Cow<'a, str>>,
    badge: Option<Cow<'a, str>>,
    icon: Option<IconKind>,
    size: DialogSize,
    tone: DialogTone,
    direction: DialogDirection,
    show_close_button: bool,
    custom_close: Option<NodeId>,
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
    pub fn new(title: impl Into<Cow<'a, str>>, on_dismiss: impl Into<Action>) -> Self {
        Self {
            title: title.into(),
            description: None,
            badge: None,
            icon: None,
            size: DialogSize::Md,
            tone: DialogTone::Neutral,
            direction: DialogDirection::Ltr,
            show_close_button: true,
            custom_close: None,
            dismiss_on_scrim: true,
            scroll_id: None,
            max_body_height: None,
            body: Vec::new(),
            footer_left: None,
            footer_actions: Vec::new(),
            on_dismiss: on_dismiss.into().id(),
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

    /// Sets layout reading direction (`Ltr` or `Rtl`).
    #[must_use]
    pub fn direction(mut self, direction: DialogDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Shows or hides the header close button (default `true`).
    #[must_use]
    pub fn show_close_button(mut self, show: bool) -> Self {
        self.show_close_button = show;
        self
    }

    /// Replaces the default header close icon button with a custom node.
    #[must_use]
    pub fn custom_close(mut self, node: NodeId) -> Self {
        self.custom_close = Some(node);
        self
    }

    /// Controls whether clicking outside the dialog scrim triggers `on_dismiss` (default `true`).
    #[must_use]
    pub fn dismiss_on_scrim(mut self, dismiss: bool) -> Self {
        self.dismiss_on_scrim = dismiss;
        self
    }

    /// Enables smooth vertical scrolling inside the body slot with fixed max height.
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

    /// Places a leading helper node on the leading side of the footer (e.g. a `Kbd` hint).
    #[must_use]
    pub fn footer_left(mut self, node: NodeId) -> Self {
        self.footer_left = Some(node);
        self
    }

    /// Appends action buttons to the dialog footer.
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

    /// Emits the scrim and centered modal dialog into `arena` with smooth GPU spring entrance.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let key = 0x4D44_4C47_0000_0000 ^ self.on_dismiss;
        let progress = arena.animate_spring_from(key, 0.0, 1.0).clamp(0.0, 1.05);
        self.build_with_progress(arena, theme, progress, true)
    }

    /// Emits a spring-animated modal dialog that smoothly enters AND exits (`None` once settled closed).
    pub fn build_animated(
        self,
        arena: &mut UiArena,
        theme: &EayTheme,
        open: bool,
        anim_id: u64,
    ) -> Option<NodeId> {
        let target = if open { 1.0 } else { 0.0 };
        let progress = arena.animate_spring(anim_id, target);
        if !open && progress <= 0.01 {
            return None;
        }
        Some(self.build_with_progress(arena, theme, progress.clamp(0.0, 1.05), open))
    }

    fn build_with_progress(
        self,
        arena: &mut UiArena,
        theme: &EayTheme,
        progress: f32,
        interactive: bool,
    ) -> NodeId {
        let title_label = self.title.to_string();
        let s = resolve_modal_dialog_style(theme, self.size, self.tone, self.style);
        let c = &theme.colors;
        let is_rtl = self.direction == DialogDirection::Rtl;
        let t = progress.clamp(0.0, 1.0);
        let lift_y = (1.0 - progress) * 18.0;

        let badge_tone = match self.tone {
            DialogTone::Neutral => BadgeTone::Neutral,
            DialogTone::Info => BadgeTone::Info,
            DialogTone::Warning => BadgeTone::Warning,
            DialogTone::Destructive => BadgeTone::Danger,
        };

        let title_node = text_weighted(
            arena,
            self.title,
            c.text,
            theme.type_scale.heading,
            theme.font.heading_weight,
        );
        let mut title_row_parts = vec![title_node];
        if let Some(b) = self.badge {
            let badge_node = Badge::new(b).tone(badge_tone).build(arena, theme);
            if is_rtl {
                title_row_parts.insert(0, badge_node);
            } else {
                title_row_parts.push(badge_node);
            }
        }
        let mut title_row_b = div().row().items_center().gap(theme.space.xs);
        if is_rtl {
            title_row_b = title_row_b.justify_end();
        }
        let title_row = title_row_b.children(title_row_parts).build(arena);

        let mut title_col_parts = vec![title_row];
        if let Some(desc) = self.description {
            title_col_parts.push(text(arena, desc, c.text_muted, theme.type_scale.small));
        }
        let mut title_col_b = div().col().grow(1.0).basis_0().min_w(0.0).gap(3.0);
        if is_rtl {
            title_col_b = title_col_b.items_end();
        }
        let title_col = title_col_b.children(title_col_parts).build(arena);

        let mut header_main = Vec::new();
        if let Some(ic) = self.icon {
            let emblem = div()
                .row()
                .w(34.0)
                .h(34.0)
                .shrink_0()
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
            header_main.push(emblem);
        }
        header_main.push(title_col);
        if is_rtl {
            header_main.reverse();
        }
        let header_main_node = div()
            .row()
            .grow(1.0)
            .basis_0()
            .min_w(0.0)
            .items_center()
            .gap(theme.space.sm)
            .children(header_main)
            .build(arena);

        let close_node = if let Some(custom) = self.custom_close {
            Some(custom)
        } else if self.show_close_button {
            Some(
                div()
                    .row()
                    .shrink_0()
                    .items_center()
                    .justify_center()
                    .p(6.0)
                    .rounded(theme.radius.sm)
                    .hover_bg(c.hover)
                    .on_click(Action::from_id(self.on_dismiss))
                    .accessible(Accessible::new(AccessRole::Button, "Close"))
                    .child(
                        Icon::new(IconKind::Close)
                            .size(13.0)
                            .color(c.text_muted)
                            .build(arena, theme),
                    )
                    .build(arena),
            )
        } else {
            None
        };

        let mut header_items = vec![header_main_node];
        if let Some(cl) = close_node {
            if is_rtl {
                header_items.insert(0, cl);
            } else {
                header_items.push(cl);
            }
        }
        let header = div()
            .row()
            .w_full()
            .shrink_0()
            .items_center()
            .justify_between()
            .gap(theme.space.sm)
            .children(header_items)
            .build(arena);

        let mut dialog_children = vec![header];
        if !self.body.is_empty() {
            dialog_children.push(div().w_full().h(1.0).shrink_0().bg(c.border).build(arena));
            let body_scroll_id = self
                .scroll_id
                .unwrap_or(self.on_dismiss ^ 0x4D44_4C44_4C47_5343);
            let mut body_col = div()
                .col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll_y(body_scroll_id)
                .gap(theme.space.sm)
                .children(self.body);
            if is_rtl {
                body_col = body_col.items_end();
            }
            if let Some(max_h) = self.max_body_height {
                body_col = body_col.max_h(max_h);
            }
            dialog_children.push(body_col.build(arena));
        }

        if self.footer_left.is_some() || !self.footer_actions.is_empty() {
            dialog_children.push(div().w_full().h(1.0).shrink_0().bg(c.border).build(arena));
            let left_slot = self
                .footer_left
                .unwrap_or_else(|| div().grow(1.0).build(arena));
            let mut actions = self.footer_actions;
            if is_rtl {
                actions.reverse();
            }
            let right_slot = div()
                .row()
                .items_center()
                .gap(theme.space.sm)
                .children(actions)
                .build(arena);
            let footer_children = if is_rtl {
                [right_slot, left_slot]
            } else {
                [left_slot, right_slot]
            };
            let footer = div()
                .row()
                .w_full()
                .shrink_0()
                .items_center()
                .justify_between()
                .gap(theme.space.sm)
                .children(footer_children)
                .build(arena);
            dialog_children.push(footer);
        }

        let scale = 0.94 + 0.06 * progress;
        let mut card_b = div()
            .col()
            .gap(theme.space.md)
            .p(s.padding)
            .w(arena.fit_width(s.width, 16.0))
            .max_h_percent(100.0)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .box_shadow(theme.shadow.lg)
            .opacity(t)
            .scale(scale)
            .translate(0.0, lift_y)
            .accessible(Accessible::new(AccessRole::Dialog, title_label).modal(interactive))
            .children(dialog_children);
        if interactive {
            card_b = card_b.blocks_pointer();
        }
        let dialog_card = card_b.build(arena);
        if interactive {
            arena.set_focus_trap(dialog_card);
            arena.set_modal_dismiss(Action::from_id(self.on_dismiss));
        }

        let centered = div()
            .row()
            .absolute()
            .inset_all(0.0)
            .w_full()
            .h_full()
            .items_center()
            .justify_center()
            .px(theme.space.xl)
            .py(theme.space.lg)
            .z_index(1)
            .child(dialog_card)
            .build(arena);

        let mut scrim = div()
            .absolute()
            .inset_all(0.0)
            .w_full()
            .h_full()
            .bg(s.scrim_bg.with_alpha(s.scrim_bg.a * t));
        if interactive {
            scrim = scrim.blocks_pointer();
            if self.dismiss_on_scrim {
                scrim = scrim
                    .accessible(Accessible::new(AccessRole::Button, "Dismiss dialog"))
                    .on_click(Action::from_id(self.on_dismiss));
            }
        }

        div()
            .absolute()
            .inset_all(0.0)
            .w_full()
            .h_full()
            .z_index(s.z_index)
            .children([scrim.build(arena), centered])
            .build(arena)
    }
}
