use crate::{BORDER_W, Icon, IconKind};
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, UiArena, div, text_medium,
    text_no_wrap, text_semibold,
};

/// Size preset for [`FloatingActionButton`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FabSize {
    /// Compact 38x38 mini FAB.
    Small,
    /// Standard 48x48 circular FAB (default).
    #[default]
    Regular,
    /// Prominent 56x56 squircle FAB.
    Large,
    /// Pill-shaped extended FAB displaying both icon and text label.
    Extended,
}

/// Colour emphasis tone for [`FloatingActionButton`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FabTone {
    /// High-contrast theme accent surface (default).
    #[default]
    Accent,
    /// Elevated neutral surface with border.
    Surface,
    /// Destructive danger surface.
    Danger,
}

/// Secondary mini-action revealed when a [`FloatingActionButton`] Speed Dial is open.
#[derive(Debug, Clone)]
pub struct FabDialItem {
    /// Short caption displayed beside the mini FAB button.
    pub label: String,
    /// Geometric icon glyph.
    pub icon: IconKind,
    /// Action dispatched when clicked.
    pub action: ActionId,
}

impl FabDialItem {
    /// Creates a new [`FabDialItem`].
    #[must_use]
    pub fn new(label: impl Into<String>, icon: IconKind, action: impl Into<Action>) -> Self {
        Self {
            label: label.into(),
            icon,
            action: action.into().id(),
        }
    }
}

/// Flutter-inspired primary floating action button supporting `Small`, `Regular`,
/// `Large`, and `Extended` presets plus an optional spring-animated Speed Dial menu.
pub struct FloatingActionButton {
    id: u64,
    icon: IconKind,
    label: Option<String>,
    size: FabSize,
    tone: FabTone,
    on_click: ActionId,
    dial_open: bool,
    dial_items: Vec<FabDialItem>,
}

impl FloatingActionButton {
    /// Creates a circular [`FloatingActionButton`] with `icon` and `on_click`.
    #[must_use]
    pub fn new(icon: IconKind, on_click: impl Into<Action>) -> Self {
        let on_click = on_click.into().id();
        Self {
            id: on_click,
            icon,
            label: None,
            size: FabSize::Regular,
            tone: FabTone::Accent,
            on_click,
            dial_open: false,
            dial_items: Vec::new(),
        }
    }

    /// Creates an extended pill [`FloatingActionButton`] with icon and text `label`.
    #[must_use]
    pub fn extended(icon: IconKind, label: impl Into<String>, on_click: impl Into<Action>) -> Self {
        let on_click = on_click.into().id();
        Self::new(icon, Action::from_id(on_click))
            .size(FabSize::Extended)
            .label(label)
    }

    /// Sets the FAB size preset (`Small`, `Regular`, `Large`, or `Extended`).
    #[must_use]
    pub fn size(mut self, size: FabSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the FAB colour tone (`Accent`, `Surface`, or `Danger`).
    #[must_use]
    pub fn tone(mut self, tone: FabTone) -> Self {
        self.tone = tone;
        self
    }

    /// Sets optional label text (rendered when `size == FabSize::Extended`).
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Configures an expandable Speed Dial stack of mini actions above the FAB.
    #[must_use]
    pub fn speed_dial(mut self, open: bool, items: impl IntoIterator<Item = FabDialItem>) -> Self {
        self.dial_open = open;
        self.dial_items = items.into_iter().collect();
        self
    }

    /// Builds the [`FloatingActionButton`] (and Speed Dial stack if configured) into `arena`.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let (bg, fg, border_col) = match self.tone {
            FabTone::Accent => (c.accent, c.on_accent, c.accent),
            FabTone::Surface => (c.elevated, c.text, c.border_strong),
            FabTone::Danger => (c.danger, c.on_accent, c.danger),
        };

        let hover = arena.hover_factor(Action::from_id(self.on_click));
        let lift_y = -2.0 * hover;
        let icon_sz = match self.size {
            FabSize::Small => 14.0,
            FabSize::Regular | FabSize::Extended => 16.0,
            FabSize::Large => 20.0,
        };
        let active_icon = if self.dial_open && !self.dial_items.is_empty() {
            IconKind::Close
        } else {
            self.icon
        };
        let icon_node = Icon::new(active_icon)
            .size(icon_sz)
            .color(fg)
            .build(arena, theme);

        let a11y_label = self
            .label
            .as_deref()
            .filter(|s| !s.is_empty())
            .unwrap_or("Floating action");
        let mut fab_a11y = Accessible::new(AccessRole::Button, a11y_label);
        if !self.dial_items.is_empty() {
            fab_a11y = fab_a11y.expanded(self.dial_open);
        }

        let mut fab = div()
            .row()
            .items_center()
            .justify_center()
            .gap(8.0)
            .bg(bg)
            .border(BORDER_W, border_col)
            .box_shadow(theme.shadow.md)
            .translate(0.0, lift_y)
            .on_click(Action::from_id(self.on_click))
            .accessible(fab_a11y)
            .press_scale(0.92);

        fab = match self.size {
            FabSize::Small => fab.w(38.0).h(38.0).rounded(theme.radius.full),
            FabSize::Regular => fab.w(48.0).h(48.0).rounded(theme.radius.full),
            FabSize::Large => fab.w(56.0).h(56.0).rounded(theme.radius.lg),
            FabSize::Extended => fab.h(44.0).px(16.0).rounded(theme.radius.full),
        };

        let fab_node = if self.size == FabSize::Extended
            && let Some(lbl) = &self.label
        {
            let raw = text_semibold(arena, lbl, fg, theme.type_scale.small);
            let lbl_node = text_no_wrap(arena, raw);
            fab.children([icon_node, lbl_node]).build(arena)
        } else {
            fab.child(icon_node).build(arena)
        };

        if self.dial_items.is_empty() {
            return fab_node;
        }

        let open_t = arena
            .animate_spring(
                0x4641_4244_0000 ^ self.id,
                if self.dial_open { 1.0 } else { 0.0 },
            )
            .clamp(0.0, 1.0);

        let mut stack_kids = Vec::new();
        if open_t > 0.04 {
            let mut dial_rows = Vec::with_capacity(self.dial_items.len());
            for (idx, item) in self.dial_items.into_iter().enumerate() {
                let slide_y = (1.0 - open_t) * (12.0 + idx as f32 * 4.0);
                let chip_raw = text_medium(arena, &item.label, c.text, theme.type_scale.caption);
                let chip_lbl = text_no_wrap(arena, chip_raw);
                let chip = div()
                    .px(10.0)
                    .py(5.0)
                    .rounded(theme.radius.md)
                    .bg(c.surface)
                    .border(BORDER_W, c.border)
                    .box_shadow(theme.shadow.md)
                    .child(chip_lbl)
                    .build(arena);
                let mini = div()
                    .row()
                    .w(34.0)
                    .h(34.0)
                    .items_center()
                    .justify_center()
                    .rounded(theme.radius.full)
                    .bg(c.elevated)
                    .border(BORDER_W, c.border_strong)
                    .hover_bg(c.hover)
                    .accessible(Accessible::new(AccessRole::Button, &item.label))
                    .on_click(Action::from_id(item.action))
                    .child(
                        Icon::new(item.icon)
                            .size(14.0)
                            .color(c.text)
                            .build(arena, theme),
                    )
                    .build(arena);
                dial_rows.push(
                    div()
                        .row()
                        .items_center()
                        .gap(8.0)
                        .opacity(open_t)
                        .translate(0.0, slide_y)
                        .on_click(Action::from_id(item.action))
                        .accessible(Accessible::new(AccessRole::Button, &item.label))
                        .children([chip, mini])
                        .build(arena),
                );
            }
            stack_kids.push(
                div()
                    .col()
                    .items_end()
                    .gap(8.0)
                    .children(dial_rows)
                    .build(arena),
            );
        }
        stack_kids.push(fab_node);

        div()
            .col()
            .items_end()
            .gap(10.0)
            .children(stack_kids)
            .build(arena)
    }
}
