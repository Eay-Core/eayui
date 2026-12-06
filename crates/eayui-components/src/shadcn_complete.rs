//! Completing 100% `shadcn/ui` parity: [`Toggle`], bottom [`Drawer`],
//! stacked [`Sonner`] toast queue, and lightweight [`Table`].

use std::borrow::Cow;

use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_semibold,
};

use crate::{
    BORDER_W, Button, ButtonVariant, ControlSize, DRAWER_Z_INDEX, Icon, IconKind, ToastTone,
};

// ---------------------------------------------------------------------------
// Toggle
// ---------------------------------------------------------------------------

/// Visual style of a [`Toggle`] button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToggleVariant {
    /// Transparent resting fill, elevated when pressed.
    #[default]
    Default,
    /// Hairline bordered outline toggle.
    Outline,
}

/// Per-instance style overrides for [`Toggle`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ToggleStyle {
    /// Override pressed background colour.
    pub pressed_bg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Two-state pressable button (`pressed = true / false`) distinct from [`crate::Switch`].
#[derive(Debug, Clone)]
pub struct Toggle<'a> {
    label: Cow<'a, str>,
    pressed: bool,
    variant: ToggleVariant,
    size: ControlSize,
    icon: Option<IconKind>,
    disabled: bool,
    on_click: Option<ActionId>,
    style: ToggleStyle,
}

impl<'a> Toggle<'a> {
    /// Creates a new [`Toggle`] with `label` and `pressed` state.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, pressed: bool) -> Self {
        Self {
            label: label.into(),
            pressed,
            variant: ToggleVariant::Default,
            size: ControlSize::Md,
            icon: None,
            disabled: false,
            on_click: None,
            style: ToggleStyle::default(),
        }
    }

    /// Sets the visual variant (`Default` or `Outline`).
    #[must_use]
    pub fn variant(mut self, variant: ToggleVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the control size tier (`Sm`, `Md`, `Lg`).
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Attaches a leading GPU [`IconKind`].
    #[must_use]
    pub fn icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Disables pointer interaction when `true`.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Attaches a click action ID to toggle state.
    #[must_use]
    pub fn on_click(mut self, action: ActionId) -> Self {
        self.on_click = Some(action);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: ToggleStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the toggle button into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let (px, py, fs) = match self.size {
            ControlSize::Sm => (theme.space.sm, 4.0, theme.type_scale.caption),
            ControlSize::Md => (theme.space.md, 6.0, theme.type_scale.small),
            ControlSize::Lg => (theme.space.lg, 8.0, theme.type_scale.body),
        };
        let fg = if self.disabled {
            c.text_muted
        } else if self.pressed {
            c.text
        } else {
            c.text_secondary
        };
        let bg = if self.pressed {
            self.style.pressed_bg.unwrap_or(c.elevated)
        } else {
            Rgba::rgba8(0, 0, 0, 0)
        };

        let mut parts = Vec::new();
        if let Some(ic) = self.icon {
            parts.push(Icon::new(ic).size(13.0).color(fg).build(arena, theme));
        }
        if !self.label.is_empty() {
            parts.push(if self.pressed {
                text_semibold(arena, self.label, fg, fs)
            } else {
                text_medium(arena, self.label, fg, fs)
            });
        }

        let mut node = div()
            .row()
            .items_center()
            .justify_center()
            .gap(6.0)
            .px(px)
            .py(py)
            .bg(bg)
            .rounded(self.style.radius.unwrap_or(theme.radius.sm))
            .children(parts);

        if self.variant == ToggleVariant::Outline || self.pressed {
            node = node.border(
                BORDER_W,
                self.style.border.unwrap_or(if self.pressed {
                    c.border_strong
                } else {
                    c.border
                }),
            );
        }
        if !self.disabled {
            node = node.hover_bg(c.hover);
            if let Some(act) = self.on_click {
                node = node.on_click(act);
            }
        }
        node.build(arena)
    }
}

// ---------------------------------------------------------------------------
// Drawer (Bottom Sheet with Drag Handle)
// ---------------------------------------------------------------------------

/// Bottom-anchored interactive [`Drawer`] sheet with drag-handle pill, header,
/// body content, and optional footer actions.
#[derive(Debug, Clone)]
pub struct Drawer<'a> {
    title: Cow<'a, str>,
    description: Option<Cow<'a, str>>,
    children: Vec<NodeId>,
    footer: Vec<NodeId>,
    on_dismiss: ActionId,
    max_width: f32,
}

impl<'a> Drawer<'a> {
    /// Creates a new bottom [`Drawer`] with `title` and `on_dismiss` action.
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, on_dismiss: ActionId) -> Self {
        Self {
            title: title.into(),
            description: None,
            children: Vec::new(),
            footer: Vec::new(),
            on_dismiss,
            max_width: 520.0,
        }
    }

    /// Sets an optional description below the title.
    #[must_use]
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Appends a child node to the drawer body.
    #[must_use]
    pub fn child(mut self, child: NodeId) -> Self {
        self.children.push(child);
        self
    }

    /// Appends footer action buttons (e.g. Submit / Cancel).
    #[must_use]
    pub fn footer_actions(mut self, actions: impl IntoIterator<Item = NodeId>) -> Self {
        self.footer.extend(actions);
        self
    }

    /// Sets maximum width of the centered bottom sheet in logical pixels.
    #[must_use]
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = width.max(280.0);
        self
    }

    /// Emits the bottom drawer (inline or overlay) into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let handle = div()
            .w(44.0)
            .h(4.0)
            .bg(c.border_strong)
            .rounded(theme.radius.full)
            .build(arena);
        let handle_row = div()
            .row()
            .w_full()
            .justify_center()
            .child(handle)
            .build(arena);

        let close_btn = Button::new("Close")
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .on_click(self.on_dismiss)
            .build(arena, theme);
        let hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                text_semibold(arena, self.title, c.text, theme.type_scale.heading),
                close_btn,
            ])
            .build(arena);

        let mut sheet_children = vec![handle_row, hdr];
        if let Some(desc) = self.description {
            sheet_children.push(text(arena, desc, c.text_muted, theme.type_scale.small));
        }
        sheet_children.extend(self.children);
        if !self.footer.is_empty() {
            sheet_children.push(
                div()
                    .row()
                    .w_full()
                    .justify_end()
                    .gap(theme.space.sm)
                    .children(self.footer)
                    .build(arena),
            );
        }

        let sheet = div()
            .col()
            .w_full()
            .max_w(self.max_width)
            .gap(theme.space.sm)
            .p(theme.space.lg)
            .bg(c.surface)
            .border(BORDER_W, c.border_strong)
            .rounded(theme.radius.lg)
            .shadow_lg()
            .z_index(DRAWER_Z_INDEX)
            .children(sheet_children)
            .build(arena);

        div()
            .col()
            .w_full()
            .items_center()
            .justify_end()
            .p(theme.space.md)
            .bg(Rgba::rgba8(0, 0, 0, 110))
            .rounded(theme.radius.lg)
            .child(sheet)
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// Sonner (Stacked Multi-Toast Queue)
// ---------------------------------------------------------------------------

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
    pub fn action(mut self, label: impl Into<Cow<'a, str>>, action: ActionId) -> Self {
        self.action = Some((label.into(), action));
        self
    }

    /// Attaches a dismiss action ID.
    #[must_use]
    pub fn on_dismiss(mut self, action: ActionId) -> Self {
        self.on_dismiss = Some(action);
        self
    }
}

/// Stacked toast notification queue mirroring `sonner` in `shadcn/ui`.
#[derive(Debug, Clone)]
pub struct Sonner<'a> {
    items: Vec<SonnerItem<'a>>,
    width: f32,
}

impl<'a> Sonner<'a> {
    /// Creates a new [`Sonner`] stack from `items`.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = SonnerItem<'a>>) -> Self {
        Self {
            items: items.into_iter().collect(),
            width: 360.0,
        }
    }

    /// Sets the stack width in logical pixels (default `360.0`).
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(220.0);
        self
    }

    /// Emits the stacked toast queue into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let nodes: Vec<NodeId> = self
            .items
            .into_iter()
            .map(|item| {
                let dot_color = match item.tone {
                    ToastTone::Info => c.accent,
                    ToastTone::Success => c.success,
                    ToastTone::Warning => c.warning,
                    ToastTone::Danger => c.danger,
                };
                let dot = div()
                    .w(8.0)
                    .h(8.0)
                    .bg(dot_color)
                    .rounded(theme.radius.full)
                    .build(arena);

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
                    .gap(2.0)
                    .children(text_col)
                    .build(arena);

                let mut row_parts = vec![dot, content];
                if let Some((lbl, act)) = item.action {
                    row_parts.push(
                        Button::new(lbl)
                            .variant(ButtonVariant::Secondary)
                            .size(ControlSize::Sm)
                            .on_click(act)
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
                            .on_click(dismiss_act)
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
                    .shadow_md()
                    .children(row_parts)
                    .build(arena)
            })
            .collect();

        div().col().gap(theme.space.xs).children(nodes).build(arena)
    }
}

// ---------------------------------------------------------------------------
// Table (Lightweight Semantic Table)
// ---------------------------------------------------------------------------

/// Lightweight semantic [`Table`] primitive with optional caption, headers, and rows.
#[derive(Debug, Clone)]
pub struct Table<'a> {
    headers: Vec<Cow<'a, str>>,
    rows: Vec<Vec<Cow<'a, str>>>,
    caption: Option<Cow<'a, str>>,
}

impl<'a> Table<'a> {
    /// Creates a lightweight [`Table`] with column `headers` and string `rows`.
    #[must_use]
    pub fn new<H, R, C>(
        headers: impl IntoIterator<Item = H>,
        rows: impl IntoIterator<Item = R>,
    ) -> Self
    where
        H: Into<Cow<'a, str>>,
        R: IntoIterator<Item = C>,
        C: Into<Cow<'a, str>>,
    {
        Self {
            headers: headers.into_iter().map(Into::into).collect(),
            rows: rows
                .into_iter()
                .map(|r| r.into_iter().map(Into::into).collect())
                .collect(),
            caption: None,
        }
    }

    /// Sets an optional muted caption beneath the table.
    #[must_use]
    pub fn caption(mut self, caption: impl Into<Cow<'a, str>>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Emits the lightweight table into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let hdr_cells: Vec<NodeId> = self
            .headers
            .iter()
            .map(|h| {
                div()
                    .row()
                    .grow(1.0)
                    .px(theme.space.md)
                    .py(theme.space.sm)
                    .child(text_medium(
                        arena,
                        h.as_ref(),
                        c.text_muted,
                        theme.type_scale.caption,
                    ))
                    .build(arena)
            })
            .collect();
        let hdr_row = div()
            .row()
            .w_full()
            .bg(c.elevated)
            .border(BORDER_W, c.border)
            .children(hdr_cells)
            .build(arena);

        let mut table_rows = vec![hdr_row];
        for r in self.rows {
            let cells: Vec<NodeId> = (0..self.headers.len())
                .map(|i| {
                    let s = r.get(i).map(Cow::as_ref).unwrap_or("");
                    div()
                        .row()
                        .grow(1.0)
                        .px(theme.space.md)
                        .py(theme.space.sm)
                        .child(text(arena, s, c.text, theme.type_scale.small))
                        .build(arena)
                })
                .collect();
            table_rows.push(
                div()
                    .row()
                    .w_full()
                    .bg(c.surface)
                    .hover_bg(c.hover)
                    .border(BORDER_W, c.border)
                    .children(cells)
                    .build(arena),
            );
        }

        let box_node = div()
            .col()
            .w_full()
            .border(BORDER_W, c.border)
            .rounded(theme.radius.md)
            .clip()
            .children(table_rows)
            .build(arena);

        if let Some(cap) = self.caption {
            let cap_node = text(arena, cap, c.text_muted, theme.type_scale.caption);
            div()
                .col()
                .w_full()
                .items_center()
                .gap(theme.space.xs)
                .children([box_node, cap_node])
                .build(arena)
        } else {
            box_node
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_drawer_sonner_and_table_should_build_cleanly() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();

        let tg = Toggle::new("Bold", true)
            .variant(ToggleVariant::Outline)
            .on_click(1)
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[tg].on_click, Some(1));

        let dr = Drawer::new("Move Goal", 2)
            .description("Set your daily activity target.")
            .build(&mut arena, &t);
        assert!(!arena.nodes[dr].children.is_empty());

        let sn = Sonner::new([SonnerItem::new("Event created")
            .description("Sunday, December 06 at 5:00 PM")
            .tone(ToastTone::Success)
            .action("Undo", 3)
            .on_dismiss(4)])
        .build(&mut arena, &t);
        assert_eq!(arena.nodes[sn].children.len(), 1);

        let tbl = Table::new(["Invoice", "Amount"], [["INV-01", "$250.00"]])
            .caption("Recent invoices")
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[tbl].children.len(), 2);
    }
}
