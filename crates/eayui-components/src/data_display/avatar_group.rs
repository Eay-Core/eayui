use std::borrow::Cow;

use eayui_core::{
    Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_mono,
    text_semibold,
};

#[cfg(doc)]
use super::Avatar;
use super::avatar::{AvatarDirection, AvatarSize};
use crate::{BORDER_W, Badge, BadgeTone, Icon, IconKind, Kbd};

/// Z-index layer for [`AvatarDetailPopup`] overlays (above modals and popovers).
pub const AVATAR_POPUP_Z_INDEX: i32 = 275;

/// Trailing count or icon circle (`AvatarGroupCount`) displayed at the end of an [`AvatarGroup`].
#[derive(Debug, Clone)]
pub struct AvatarGroupCount<'a> {
    label: Option<Cow<'a, str>>,
    icon: Option<IconKind>,
    size: AvatarSize,
    custom_size: Option<f32>,
    bg: Option<Rgba>,
    fg: Option<Rgba>,
    ring_color: Option<Rgba>,
    on_click: Option<ActionId>,
}

impl<'a> AvatarGroupCount<'a> {
    /// Creates a numeric/text count indicator (e.g. `"+3"`).
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: Some(label.into()),
            icon: None,
            size: AvatarSize::Default,
            custom_size: None,
            bg: None,
            fg: None,
            ring_color: None,
            on_click: None,
        }
    }

    /// Creates an icon-based group overflow indicator (e.g. `IconKind::Plus`).
    #[must_use]
    pub const fn icon(icon: IconKind) -> Self {
        Self {
            label: None,
            icon: Some(icon),
            size: AvatarSize::Default,
            custom_size: None,
            bg: None,
            fg: None,
            ring_color: None,
            on_click: None,
        }
    }

    /// Matches the diameter of the group's [`AvatarSize`].
    #[must_use]
    pub const fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    /// Overrides the count circle diameter in logical pixels.
    #[must_use]
    pub fn custom_size(mut self, px: f32) -> Self {
        self.custom_size = Some(px.max(16.0));
        self
    }

    /// Sets custom fill colour.
    #[must_use]
    pub const fn bg(mut self, color: Rgba) -> Self {
        self.bg = Some(color);
        self
    }

    /// Sets custom text/icon colour.
    #[must_use]
    pub const fn fg(mut self, color: Rgba) -> Self {
        self.fg = Some(color);
        self
    }

    /// Sets the cutout border ring colour.
    #[must_use]
    pub const fn ring_color(mut self, color: Rgba) -> Self {
        self.ring_color = Some(color);
        self
    }

    /// Registers a click [`ActionId`].
    #[must_use]
    pub fn on_click(mut self, action: impl Into<Action>) -> Self {
        self.on_click = Some(action.into().id());
        self
    }

    /// Emits the count circle node into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let d = self.custom_size.unwrap_or_else(|| self.size.px());
        let bg = self.bg.unwrap_or(c.elevated);
        let fg = self.fg.unwrap_or(c.text_muted);
        let ring = self.ring_color.unwrap_or(c.canvas);

        let a11y_lbl = self
            .label
            .as_deref()
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| "More avatars".to_string());
        let content = if let Some(ic) = self.icon {
            Icon::new(ic)
                .size((d * 0.45).clamp(10.0, 18.0))
                .color(fg)
                .build(arena, theme)
        } else {
            let lbl = self.label.unwrap_or(Cow::Borrowed("+"));
            text_medium(arena, lbl, fg, self.size.font_size(theme))
        };

        let mut pill = div()
            .row()
            .w(d)
            .h(d)
            .shrink_0()
            .items_center()
            .justify_center()
            .bg(bg)
            .border(2.0, ring)
            .rounded(theme.radius.full)
            .child(content);
        if let Some(act) = self.on_click {
            pill = pill
                .hover_bg(c.hover)
                .on_click(Action::from_id(act))
                .accessible(eayui_core::Accessible::new(
                    eayui_core::AccessRole::Button,
                    a11y_lbl,
                ));
        }
        pill.build(arena)
    }
}

/// Overlapping horizontal stack of [`Avatar`] items with optional trailing [`AvatarGroupCount`].
#[derive(Debug, Clone)]
pub struct AvatarGroup {
    items: Vec<NodeId>,
    count: Option<NodeId>,
    item_size: f32,
    overlap: f32,
    direction: AvatarDirection,
}

impl AvatarGroup {
    /// Creates an [`AvatarGroup`] from pre-built [`Avatar`] nodes.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            items: items.into_iter().collect(),
            count: None,
            item_size: AvatarSize::Default.px(),
            overlap: 8.0,
            direction: AvatarDirection::Ltr,
        }
    }

    /// Sets the diameter matching the member avatars (default `32px`).
    #[must_use]
    pub fn item_size(mut self, px: f32) -> Self {
        self.item_size = px.max(16.0);
        self
    }

    /// Sets the overlap offset in logical pixels between consecutive avatars (default `8px`).
    #[must_use]
    pub fn overlap(mut self, px: f32) -> Self {
        self.overlap = px.max(0.0);
        self
    }

    /// Appends a trailing [`AvatarGroupCount`] node to the group.
    #[must_use]
    pub const fn count(mut self, count_node: NodeId) -> Self {
        self.count = Some(count_node);
        self
    }

    /// Sets layout direction (`Ltr` or `Rtl`).
    #[must_use]
    pub const fn direction(mut self, direction: AvatarDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Emits the overlapping avatar group into `arena`.
    pub fn build(self, arena: &mut UiArena) -> NodeId {
        let mut all = self.items;
        if let Some(cnt) = self.count {
            all.push(cnt);
        }
        if all.is_empty() {
            return div().row().build(arena);
        }

        let n = all.len();
        let step = (self.item_size - self.overlap).max(8.0);
        let total_w = self.item_size + (n.saturating_sub(1) as f32) * step;
        let is_rtl = self.direction == AvatarDirection::Rtl;

        let mut slots = Vec::with_capacity(n);
        for (idx, child) in all.into_iter().enumerate() {
            let visual_idx = if is_rtl { n - 1 - idx } else { idx };
            let left = visual_idx as f32 * step;
            let slot = div()
                .row()
                .absolute()
                .inset(Some(0.0), None, None, Some(left))
                .w(self.item_size)
                .h(self.item_size)
                .z_index((idx as i32) + 1)
                .child(child)
                .build(arena);
            slots.push(slot);
        }

        div()
            .row()
            .w(total_w)
            .min_w(total_w)
            .h(self.item_size)
            .min_h(self.item_size)
            .shrink_0()
            .children(slots)
            .build(arena)
    }
}

/// Smooth GPU spring-animated detail popup card launched when clicking an interactive [`Avatar`].
///
/// Always pass `open` every frame so both opening and closing transitions animate seamlessly
/// via `arena.animate_spring`. Returns `None` once fully closed (`progress < 0.01`).
#[derive(Debug, Clone)]
pub struct AvatarDetailPopup<'a> {
    id: u64,
    open: bool,
    name: Cow<'a, str>,
    handle: Cow<'a, str>,
    role: Cow<'a, str>,
    bio: Cow<'a, str>,
    status_label: Cow<'a, str>,
    status_tone: BadgeTone,
    avatar_preview: NodeId,
    properties: Vec<(Cow<'a, str>, Cow<'a, str>)>,
    footer_actions: Vec<NodeId>,
    on_dismiss: ActionId,
    dismiss_on_scrim: bool,
}

impl<'a> AvatarDetailPopup<'a> {
    /// Creates a new [`AvatarDetailPopup`] displaying `avatar_preview` and profile details.
    #[must_use]
    pub fn new(
        open: bool,
        name: impl Into<Cow<'a, str>>,
        handle: impl Into<Cow<'a, str>>,
        avatar_preview: NodeId,
        on_dismiss: impl Into<Action>,
    ) -> Self {
        Self {
            id: 0xA7A7_0001,
            open,
            name: name.into(),
            handle: handle.into(),
            role: Cow::Borrowed("Member"),
            bio: Cow::Borrowed(""),
            status_label: Cow::Borrowed("Active"),
            status_tone: BadgeTone::Success,
            avatar_preview,
            properties: Vec::new(),
            footer_actions: Vec::new(),
            on_dismiss: on_dismiss.into().id(),
            dismiss_on_scrim: true,
        }
    }

    /// Sets the animation spring identity key.
    #[must_use]
    pub const fn id(mut self, id: u64) -> Self {
        self.id = id;
        self
    }

    /// Sets the user's role badge text.
    #[must_use]
    pub fn role(mut self, role: impl Into<Cow<'a, str>>) -> Self {
        self.role = role.into();
        self
    }

    /// Sets the short bio or description text.
    #[must_use]
    pub fn bio(mut self, bio: impl Into<Cow<'a, str>>) -> Self {
        self.bio = bio.into();
        self
    }

    /// Sets the status pill text and semantic [`BadgeTone`].
    #[must_use]
    pub fn status(mut self, label: impl Into<Cow<'a, str>>, tone: BadgeTone) -> Self {
        self.status_label = label.into();
        self.status_tone = tone;
        self
    }

    /// Adds a key-value custom property pill displayed in the detail grid.
    #[must_use]
    pub fn property(
        mut self,
        key: impl Into<Cow<'a, str>>,
        value: impl Into<Cow<'a, str>>,
    ) -> Self {
        self.properties.push((key.into(), value.into()));
        self
    }

    /// Appends interactive footer buttons/toggles inside the popup.
    #[must_use]
    pub fn footer_actions(mut self, actions: impl IntoIterator<Item = NodeId>) -> Self {
        self.footer_actions.extend(actions);
        self
    }

    /// Controls whether clicking the dimmed backdrop dismisses the popup (default `true`).
    #[must_use]
    pub const fn dismiss_on_scrim(mut self, enabled: bool) -> Self {
        self.dismiss_on_scrim = enabled;
        self
    }

    /// Emits the spring-animated popup overlay if open or still animating out; returns `None` when settled closed.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> Option<NodeId> {
        let target = if self.open { 1.0 } else { 0.0 };
        let anim_key = 0xA7A7_9000_0000_0000 ^ self.id;
        let t = arena.animate_spring(anim_key, target).clamp(0.0, 1.0);
        if !self.open && t < 0.015 {
            return None;
        }

        let c = &theme.colors;
        let close_btn = div()
            .row()
            .items_center()
            .justify_center()
            .p(6.0)
            .rounded(theme.radius.sm)
            .hover_bg(c.hover)
            .on_click(Action::from_id(self.on_dismiss))
            .accessible(eayui_core::Accessible::new(
                eayui_core::AccessRole::Button,
                "Close profile popup",
            ))
            .child(
                Icon::new(IconKind::Close)
                    .size(13.0)
                    .color(c.text_muted)
                    .build(arena, theme),
            )
            .build(arena);

        let name_row = div()
            .row()
            .items_center()
            .gap(theme.space.xs)
            .children([
                text_semibold(arena, self.name, c.text, theme.type_scale.heading),
                Badge::new(self.role)
                    .tone(BadgeTone::Neutral)
                    .build(arena, theme),
            ])
            .build(arena);

        let handle_row = div()
            .row()
            .items_center()
            .gap(theme.space.xs)
            .children([
                text_mono(arena, self.handle, c.text_muted, theme.type_scale.caption),
                Badge::new(self.status_label)
                    .tone(self.status_tone)
                    .build(arena, theme),
            ])
            .build(arena);

        let title_col = div()
            .col()
            .grow(1.0)
            .gap(4.0)
            .children([name_row, handle_row])
            .build(arena);

        let header = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(theme.space.md)
            .children([self.avatar_preview, title_col, close_btn])
            .build(arena);

        let mut card_children = vec![header];
        if !self.bio.is_empty() {
            card_children.push(text(arena, self.bio, c.text_muted, theme.type_scale.small));
        }

        if !self.properties.is_empty() {
            card_children.push(div().w_full().h(1.0).bg(c.border).build(arena));
            let mut prop_rows = Vec::new();
            for chunk in self.properties.chunks(2) {
                let mut row_items = Vec::new();
                for (k, v) in chunk {
                    let cell = div()
                        .col()
                        .grow(1.0)
                        .gap(2.0)
                        .px(10.0)
                        .py(8.0)
                        .bg(c.canvas)
                        .border(BORDER_W, c.border)
                        .rounded(theme.radius.sm)
                        .children([
                            text(arena, k.clone(), c.text_muted, theme.type_scale.caption),
                            text_medium(arena, v.clone(), c.text, theme.type_scale.small),
                        ])
                        .build(arena);
                    row_items.push(cell);
                }
                prop_rows.push(
                    div()
                        .row()
                        .w_full()
                        .gap(theme.space.xs)
                        .children(row_items)
                        .build(arena),
                );
            }
            card_children.push(
                div()
                    .col()
                    .w_full()
                    .gap(theme.space.xs)
                    .children(prop_rows)
                    .build(arena),
            );
        }

        card_children.push(div().w_full().h(1.0).bg(c.border).build(arena));
        let esc_hint = div()
            .row()
            .items_center()
            .gap(6.0)
            .children([
                Kbd::new("Esc").build(arena, theme),
                text(arena, "to close", c.text_muted, theme.type_scale.caption),
            ])
            .build(arena);
        let right_actions = div()
            .row()
            .items_center()
            .gap(theme.space.xs)
            .children(self.footer_actions)
            .build(arena);
        let footer = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(theme.space.sm)
            .children([esc_hint, right_actions])
            .build(arena);
        card_children.push(footer);

        let slide_y = (1.0 - t) * 18.0;
        let mut card_b = div()
            .col()
            .w(420.0)
            .gap(theme.space.md)
            .p(theme.space.lg)
            .bg(c.surface)
            .border(BORDER_W, c.border_strong)
            .rounded(theme.radius.lg)
            .box_shadow(theme.shadow.lg)
            .opacity(t)
            .translate(0.0, slide_y)
            .z_index(AVATAR_POPUP_Z_INDEX + 1)
            .children(card_children);
        if self.open {
            card_b = card_b.blocks_pointer();
        }
        let card = card_b.build(arena);
        if self.open {
            arena.set_focus_trap(card);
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
            .z_index(AVATAR_POPUP_Z_INDEX + 1)
            .child(card)
            .build(arena);

        let mut scrim = div()
            .absolute()
            .inset_all(0.0)
            .w_full()
            .h_full()
            .bg(Rgba::rgba8(0, 0, 0, 255).with_alpha(0.56 * t))
            .z_index(AVATAR_POPUP_Z_INDEX);
        if self.open {
            scrim = scrim.blocks_pointer();
            if self.dismiss_on_scrim {
                scrim = scrim.on_click(Action::from_id(self.on_dismiss)).accessible(
                    eayui_core::Accessible::new(
                        eayui_core::AccessRole::Button,
                        "Dismiss profile popup",
                    ),
                );
            }
        }

        Some(
            div()
                .absolute()
                .inset_all(0.0)
                .w_full()
                .h_full()
                .z_index(AVATAR_POPUP_Z_INDEX)
                .children([scrim.build(arena), centered])
                .build(arena),
        )
    }
}
