use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, UiArena, div, text, text_semibold,
};

use crate::{BORDER_W, Button, ButtonVariant, ControlSize, Icon, IconKind, ToastTone};

/// A single notification entry inside a [`Sonner`] stacked toast viewport.
#[derive(Debug, Clone)]
pub struct SonnerItem<'a> {
    /// Toast heading.
    pub title: Cow<'a, str>,
    /// Optional supporting description.
    pub description: Option<Cow<'a, str>>,
    /// Semantic tone (`Neutral`, `Success`, `Warning`, `Danger`).
    pub tone: ToastTone,
    /// Optional action button label + action ID (e.g. `("Undo", ACT_UNDO)`).
    pub action: Option<(Cow<'a, str>, ActionId)>,
    /// Optional dismiss click action ID.
    pub on_dismiss: Option<ActionId>,
}

impl<'a> SonnerItem<'a> {
    /// Creates a new [`SonnerItem`] with `title`.
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>) -> Self {
        Self {
            title: title.into(),
            description: None,
            tone: ToastTone::Info,
            action: None,
            on_dismiss: None,
        }
    }

    /// Sets a secondary description line.
    #[must_use]
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the semantic tone.
    #[must_use]
    pub fn tone(mut self, tone: ToastTone) -> Self {
        self.tone = tone;
        self
    }

    /// Attaches an inline action button (e.g. `"Undo"`).
    #[must_use]
    pub fn action(mut self, label: impl Into<Cow<'a, str>>, action: impl Into<Action>) -> Self {
        let action = action.into().id();
        self.action = Some((label.into(), action));
        self
    }

    /// Attaches a dismiss action ID.
    #[must_use]
    pub fn on_dismiss(mut self, action: impl Into<Action>) -> Self {
        self.on_dismiss = Some(action.into().id());
        self
    }
}

/// Stacked toast notification queue mirroring `sonner` in `shadcn/ui` with GPU spring motion.
#[derive(Debug, Clone)]
pub struct Sonner<'a> {
    items: Vec<SonnerItem<'a>>,
    width: f32,
    stacked: bool,
    animated: bool,
    anim_id: u64,
}

impl<'a> Sonner<'a> {
    /// Creates a new [`Sonner`] stack from `items`.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = SonnerItem<'a>>) -> Self {
        Self {
            items: items.into_iter().collect(),
            width: 360.0,
            stacked: false,
            animated: true,
            anim_id: 0x534F_4E52,
        }
    }

    /// Sets the stack width in logical pixels (default `360.0`).
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(220.0);
        self
    }

    /// Enables compact Sonner-style stacked depth scaling for older toasts (default `false`).
    #[must_use]
    pub fn stacked(mut self, stacked: bool) -> Self {
        self.stacked = stacked;
        self
    }

    /// Enables or disables GPU spring entrance animations (default `true`).
    #[must_use]
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    /// Sets an explicit base animation key for per-toast spring motion.
    #[must_use]
    pub fn anim_id(mut self, anim_id: u64) -> Self {
        self.anim_id = anim_id;
        self
    }

    /// Emits the stacked toast queue into `arena` with smooth GPU spring entrance per item.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let total = self.items.len();
        let nodes: Vec<NodeId> = self
            .items
            .into_iter()
            .enumerate()
            .map(|(idx, item)| {
                let (tone_col, icon_kind) = match item.tone {
                    ToastTone::Info => (c.info, IconKind::Info),
                    ToastTone::Success => (c.success, IconKind::Check),
                    ToastTone::Warning => (c.warning, IconKind::AlertTriangle),
                    ToastTone::Danger => (c.danger, IconKind::AlertTriangle),
                };

                // Stable per-item spring key based on dismiss action or title hash.
                let mut item_key = 0x534F_4E52_0000_0000 ^ (self.anim_id << 8);
                if let Some(act) = item.on_dismiss {
                    item_key ^= act;
                } else {
                    for b in item.title.as_bytes() {
                        item_key = item_key.wrapping_mul(0x100_0000_01B3) ^ u64::from(*b);
                    }
                    item_key ^= idx as u64;
                }
                let enter = if self.animated {
                    arena
                        .animate_spring_from(item_key, 0.0, 1.0)
                        .clamp(0.0, 1.04)
                } else {
                    1.0
                };
                let enter_t = enter.clamp(0.0, 1.0);

                // Depth cascade when stacked (newest at index 0 stays crisp 1.0).
                let depth_from_front = idx.min(3) as f32;
                let stack_t = arena
                    .animate_spring(item_key ^ 0x5741_434B, if self.stacked { 1.0 } else { 0.0 });
                let depth_scale = 1.0 - stack_t * depth_from_front * 0.045;
                let depth_alpha = (1.0 - stack_t * depth_from_front * 0.16).clamp(0.45, 1.0);
                let stack_pull_y = -stack_t * depth_from_front * 10.0;
                let slide_y = (1.0 - enter) * 18.0 + stack_pull_y;
                let slide_x = (1.0 - enter) * 10.0;

                let icon_badge = div()
                    .row()
                    .items_center()
                    .justify_center()
                    .shrink_0()
                    .w(22.0)
                    .h(22.0)
                    .bg(tone_col.with_alpha(0.14))
                    .rounded(theme.radius.full)
                    .child(
                        Icon::new(icon_kind)
                            .size(12.0)
                            .color(tone_col)
                            .build(arena, theme),
                    )
                    .build(arena);

                let description = item.description.as_deref().unwrap_or_default();
                let alert_label = crate::overlays::spoken_message(&item.title, description);
                let mut text_col = vec![text_semibold(
                    arena,
                    item.title,
                    c.text,
                    theme.type_scale.small,
                )];
                if let Some(desc) = item.description {
                    text_col.push(text(arena, desc, c.text_muted, theme.type_scale.caption));
                }
                let content = div()
                    .col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(2.0)
                    .children(text_col)
                    .build(arena);

                let mut row_parts = vec![icon_badge, content];
                if let Some((lbl, act)) = item.action {
                    row_parts.push(
                        Button::new(lbl)
                            .variant(ButtonVariant::Secondary)
                            .size(ControlSize::Sm)
                            .on_click(Action::from_id(act))
                            .build(arena, theme),
                    );
                }
                if let Some(dismiss_act) = item.on_dismiss {
                    let x = Icon::new(IconKind::Close)
                        .size(12.0)
                        .color(c.text_muted)
                        .build(arena, theme);
                    row_parts.push(
                        div()
                            .row()
                            .p(4.0)
                            .rounded(theme.radius.sm)
                            .hover_bg(c.hover)
                            .cursor(eayui_core::CursorStyle::Pointer)
                            .on_click(Action::from_id(dismiss_act))
                            .accessible(Accessible::new(AccessRole::Button, "Dismiss"))
                            .child(x)
                            .build(arena),
                    );
                }

                div()
                    .row()
                    .w(self.width)
                    .items_center()
                    .gap(theme.space.sm)
                    .px(theme.space.md)
                    .py(theme.space.sm)
                    .bg(c.surface)
                    .border(BORDER_W, c.border_strong)
                    .rounded(theme.radius.md)
                    .box_shadow(theme.shadow.md)
                    .opacity(enter_t * depth_alpha)
                    .scale(depth_scale * (0.95 + 0.05 * enter))
                    .translate(slide_x, slide_y)
                    .z_index((total - idx) as i32)
                    .accessible(Accessible::new(AccessRole::Alert, alert_label).live(true))
                    .children(row_parts)
                    .build(arena)
            })
            .collect();

        div()
            .col()
            .gap(if self.stacked {
                2.0
            } else {
                theme.space.xs + 2.0
            })
            .children(nodes)
            .build(arena)
    }
}
