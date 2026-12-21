//! Sidebar / header profile tile: avatar, presence, name, and optional menu chevron.

use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, CursorStyle, EayTheme, NodeId, Rgba, UiArena, div,
    text, text_no_wrap, text_semibold,
};

use crate::{Avatar, AvatarShape, AvatarStatus, BORDER_W, ControlSize, Icon, IconKind, IconStyle};

/// Per-instance style overrides for [`UserTile`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct UserTileStyle {
    /// Override resting background colour.
    pub bg: Option<Rgba>,
    /// Override hover background colour.
    pub hover_bg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Fully resolved visual properties for [`UserTile`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedUserTileStyle {
    /// Resting background colour.
    pub bg: Rgba,
    /// Hover background colour.
    pub hover_bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
}

/// Pure style-resolution function for [`UserTile`].
#[must_use]
pub fn resolve_user_tile_style(
    theme: &EayTheme,
    overrides: UserTileStyle,
) -> ResolvedUserTileStyle {
    let c = &theme.colors;
    ResolvedUserTileStyle {
        bg: overrides.bg.unwrap_or(Rgba::rgba8(0, 0, 0, 0)),
        hover_bg: overrides.hover_bg.unwrap_or(c.hover),
        border: overrides.border.unwrap_or(c.border),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
    }
}

fn status_color(theme: &EayTheme, status: AvatarStatus) -> Rgba {
    let c = &theme.colors;
    match status {
        AvatarStatus::Online => c.success,
        AvatarStatus::Away => c.warning,
        AvatarStatus::Busy => c.danger,
        AvatarStatus::Offline => c.text_muted,
    }
}

fn status_label(status: AvatarStatus) -> &'static str {
    match status {
        AvatarStatus::Online => "Online",
        AvatarStatus::Away => "Away",
        AvatarStatus::Busy => "Busy",
        AvatarStatus::Offline => "Offline",
    }
}

/// Sidebar/header user profile tile pairing an [`Avatar`], display name,
/// secondary email/role line, presence, and optional account-menu chevron.
#[derive(Debug, Clone)]
pub struct UserTile<'a> {
    name: Cow<'a, str>,
    subtitle: Option<Cow<'a, str>>,
    status: Option<AvatarStatus>,
    compact: bool,
    bordered: bool,
    show_status_label: bool,
    show_chevron: Option<bool>,
    selected: bool,
    on_click: Option<ActionId>,
    style: UserTileStyle,
}

impl<'a> UserTile<'a> {
    /// Creates a new [`UserTile`] for `name`.
    #[must_use]
    pub fn new(name: impl Into<Cow<'a, str>>) -> Self {
        Self {
            name: name.into(),
            subtitle: None,
            status: None,
            compact: false,
            bordered: false,
            show_status_label: false,
            show_chevron: None,
            selected: false,
            on_click: None,
            style: UserTileStyle::default(),
        }
    }

    /// Sets the secondary line below the name (e.g. `"m@example.com"` or `"Workspace Admin"`).
    #[must_use]
    pub fn subtitle(mut self, subtitle: impl Into<Cow<'a, str>>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Attaches an online/presence status dot to the avatar.
    #[must_use]
    pub fn status(mut self, status: AvatarStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Shows a tiny coloured presence pill (`Online` / `Away` / …) under the subtitle.
    #[must_use]
    pub fn show_status_label(mut self, show: bool) -> Self {
        self.show_status_label = show;
        self
    }

    /// Collapses the tile to avatar-only mode (ideal for collapsed sidebars).
    #[must_use]
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// Draws an elevated surface with hairline border and soft shadow.
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Forces the trailing chevron on/off. Default: shown when [`Self::on_click`] is set.
    #[must_use]
    pub fn show_chevron(mut self, show: bool) -> Self {
        self.show_chevron = Some(show);
        self
    }

    /// Highlights the tile as the active / selected account.
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Attaches a click action ID (e.g. to open account menu).
    #[must_use]
    pub fn on_click(mut self, action: impl Into<Action>) -> Self {
        self.on_click = Some(action.into().id());
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: UserTileStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the user tile into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let s = resolve_user_tile_style(theme, self.style);
        let interactive = self.on_click.is_some();
        let chevron = self.show_chevron.unwrap_or(interactive && !self.compact);

        let av_size = if self.compact {
            ControlSize::Sm
        } else {
            ControlSize::Md
        };
        let mut av = Avatar::new(self.name.as_ref())
            .size(av_size)
            .shape(AvatarShape::RoundedSquare);
        if let Some(st) = self.status {
            av = av.status(st);
        }
        let avatar_node = av.build(arena, theme);

        let pad = if self.compact { 6.0 } else { theme.space.sm };
        let bg = if self.selected {
            c.accent.with_alpha(0.10)
        } else if self.bordered {
            c.surface
        } else {
            s.bg
        };
        let hover = if self.selected {
            c.accent.with_alpha(0.16)
        } else {
            s.hover_bg
        };

        let mut row = div()
            .row()
            .items_center()
            .p(pad)
            .gap(if self.compact { 0.0 } else { theme.space.sm })
            .bg(bg)
            .hover_bg(hover)
            .rounded(s.radius);

        if self.bordered || self.selected {
            let border_c = if self.selected {
                c.accent.with_alpha(0.45)
            } else {
                s.border
            };
            row = row.border(BORDER_W, border_c).box_shadow(theme.shadow.sm);
        }
        if let Some(act) = self.on_click {
            let mut a11y = Accessible::new(AccessRole::Button, self.name.as_ref());
            if self.selected {
                a11y = a11y.selected(true);
            }
            row = row
                .on_click(Action::from_id(act))
                .cursor(CursorStyle::Pointer)
                .accessible(a11y);
        }

        if self.compact {
            return row.justify_center().child(avatar_node).build(arena);
        }

        // Single-line name/subtitle: a content-sized tile must not shrink-wrap them.
        let name = text_semibold(arena, self.name.as_ref(), c.text, theme.type_scale.small);
        let mut text_lines = vec![text_no_wrap(arena, name)];
        if let Some(sub) = self.subtitle.as_ref() {
            let sub = text(arena, sub.as_ref(), c.text_muted, 11.0);
            text_lines.push(text_no_wrap(arena, sub));
        }
        if self.show_status_label
            && let Some(st) = self.status
        {
            let tone = status_color(theme, st);
            let pill = div()
                .row()
                .items_center()
                .gap(5.0)
                .px(6.0)
                .py(2.0)
                .rounded(theme.radius.full)
                .bg(tone.with_alpha(0.14))
                .child(
                    div()
                        .w(6.0)
                        .h(6.0)
                        .rounded(theme.radius.full)
                        .bg(tone)
                        .build(arena),
                )
                .child(text(arena, status_label(st), tone, 10.0))
                .build(arena);
            text_lines.push(pill);
        }

        let info = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .gap(2.0)
            .children(text_lines)
            .build(arena);

        let left = div()
            .row()
            .grow(1.0)
            .min_w(0.0)
            .items_center()
            .gap(theme.space.sm)
            .children([avatar_node, info])
            .build(arena);

        let mut kids = vec![left];
        if chevron {
            let chev = Icon::new(IconKind::ChevronDown)
                .size(14.0)
                .style(IconStyle::Outline)
                .color(c.text_muted)
                .build(arena, theme);
            let trail = div()
                .row()
                .items_center()
                .justify_center()
                .w(22.0)
                .h(22.0)
                .rounded(theme.radius.full)
                .hover_bg(c.elevated)
                .child(chev)
                .build(arena);
            kids.push(trail);
        }

        row.w_full().justify_between().children(kids).build(arena)
    }
}
