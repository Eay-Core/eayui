//! Modern shadcn/ui composition primitives: [`Spinner`], [`Empty`],
//! [`ToggleGroup`], [`InputGroup`], and [`Kbd`].

use std::borrow::Cow;
use std::f32::consts::TAU;

use eayui_core::{
    ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_mono, text_no_wrap,
    text_semibold,
};

use crate::{BORDER_W, ControlSize, Icon, IconKind};

// ---------------------------------------------------------------------------
// Spinner
// ---------------------------------------------------------------------------

/// Animated GPU loading spinner rendered with orbiting SDF dots.
#[derive(Debug, Clone, Copy)]
pub struct Spinner {
    size: f32,
    color: Option<Rgba>,
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

impl Spinner {
    /// Creates a new [`Spinner`] with default `16px` diameter.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            size: 16.0,
            color: None,
        }
    }

    /// Sets the spinner diameter in logical pixels.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(10.0);
        self
    }

    /// Overrides the spinner dot colour.
    #[must_use]
    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    /// Emits the animated spinner into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        arena.wants_continuous_frame = true;
        let fg = self.color.unwrap_or(theme.colors.text);
        let s = self.size;
        let r = s * 0.36;
        let dot_sz = (s * 0.18).max(2.0);
        let phase = arena.elapsed_secs * 5.5;
        let count = 6usize;

        let dots: Vec<NodeId> = (0..count)
            .map(|i| {
                let frac = i as f32 / count as f32;
                let angle = frac * TAU + phase;
                let alpha = 0.25 + 0.75 * (((i as f32 / count as f32) + phase * 0.15).fract());
                let x = s * 0.5 + r * angle.cos() - dot_sz * 0.5;
                let y = s * 0.5 + r * angle.sin() - dot_sz * 0.5;
                div()
                    .absolute()
                    .inset(Some(y), None, None, Some(x))
                    .w(dot_sz)
                    .h(dot_sz)
                    .bg(fg.with_alpha(fg.a * alpha))
                    .rounded(theme.radius.full)
                    .build(arena)
            })
            .collect();

        div().w(s).h(s).children(dots).build(arena)
    }
}

// ---------------------------------------------------------------------------
// Kbd
// ---------------------------------------------------------------------------

/// Keyboard shortcut keycap badge (e.g. `⌘K`, `Shift`, `Esc`).
#[derive(Debug, Clone)]
pub struct Kbd<'a> {
    label: Cow<'a, str>,
}

impl<'a> Kbd<'a> {
    /// Creates a new [`Kbd`] keycap displaying `label`.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
        }
    }

    /// Emits the keycap into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let raw_txt = text_mono(arena, self.label, c.text_secondary, 11.0);
        let txt = text_no_wrap(arena, raw_txt);
        div()
            .row()
            .items_center()
            .justify_center()
            .shrink_0()
            .px(6.0)
            .py(2.0)
            .bg(c.elevated)
            .border(BORDER_W, c.border_strong)
            .rounded(theme.radius.sm)
            .child(txt)
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// ToggleGroup
// ---------------------------------------------------------------------------

/// A single selectable option inside a [`ToggleGroup`].
#[derive(Debug, Clone)]
pub struct ToggleGroupItem<'a> {
    /// Option label.
    pub label: Cow<'a, str>,
    /// Optional leading GPU icon.
    pub icon: Option<IconKind>,
    /// Whether this item is currently pressed/selected.
    pub pressed: bool,
    /// Action dispatched on click.
    pub on_click: ActionId,
}

impl<'a> ToggleGroupItem<'a> {
    /// Creates a new [`ToggleGroupItem`].
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, pressed: bool, on_click: ActionId) -> Self {
        Self {
            label: label.into(),
            icon: None,
            pressed,
            on_click,
        }
    }

    /// Attaches a leading GPU [`IconKind`].
    #[must_use]
    pub fn icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// Segmented group of 2–7 toggle buttons (single or multi-select).
#[derive(Debug, Clone)]
pub struct ToggleGroup<'a> {
    items: Vec<ToggleGroupItem<'a>>,
    size: ControlSize,
}

impl<'a> ToggleGroup<'a> {
    /// Creates a new [`ToggleGroup`] from `items`.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = ToggleGroupItem<'a>>) -> Self {
        Self {
            items: items.into_iter().collect(),
            size: ControlSize::Md,
        }
    }

    /// Sets the control size tier (`Sm`, `Md`, `Lg`).
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Emits the toggle group into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let (px, py, fs) = match self.size {
            ControlSize::Sm => (theme.space.sm, 4.0, theme.type_scale.caption),
            ControlSize::Md => (theme.space.md, 6.0, theme.type_scale.small),
            ControlSize::Lg => (theme.space.lg, 8.0, theme.type_scale.body),
        };

        let children: Vec<NodeId> = self
            .items
            .into_iter()
            .map(|item| {
                let fg = if item.pressed { c.text } else { c.text_muted };
                let mut parts = Vec::new();
                if let Some(ic) = item.icon {
                    parts.push(Icon::new(ic).size(13.0).color(fg).build(arena, theme));
                }
                let raw_lbl = if item.pressed {
                    text_semibold(arena, item.label, fg, fs)
                } else {
                    text_medium(arena, item.label, fg, fs)
                };
                parts.push(text_no_wrap(arena, raw_lbl));
                div()
                    .row()
                    .shrink_0()
                    .items_center()
                    .gap(6.0)
                    .px(px)
                    .py(py)
                    .bg(if item.pressed {
                        c.elevated
                    } else {
                        Rgba::rgba8(0, 0, 0, 0)
                    })
                    .hover_bg(c.hover)
                    .rounded(theme.radius.sm)
                    .on_click(item.on_click)
                    .children(parts)
                    .build(arena)
            })
            .collect();

        div()
            .row()
            .wrap()
            .items_center()
            .gap(2.0)
            .p(3.0)
            .bg(c.surface)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.md)
            .children(children)
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// InputGroup
// ---------------------------------------------------------------------------

/// Composable input container pairing a leading addon, input node, and trailing addon
/// (e.g. `https://` prefix, `$` currency symbol, or inline action button).
#[derive(Debug, Clone)]
pub struct InputGroup<'a> {
    leading: Option<Cow<'a, str>>,
    leading_icon: Option<IconKind>,
    input: NodeId,
    trailing: Option<NodeId>,
    width: Option<f32>,
}

impl<'a> InputGroup<'a> {
    /// Wraps `input` inside a bordered [`InputGroup`].
    #[must_use]
    pub fn new(input: NodeId) -> Self {
        Self {
            leading: None,
            leading_icon: None,
            input,
            trailing: None,
            width: None,
        }
    }

    /// Prepends a text addon (e.g. `"https://"` or `"$"`).
    #[must_use]
    pub fn leading_text(mut self, text: impl Into<Cow<'a, str>>) -> Self {
        self.leading = Some(text.into());
        self
    }

    /// Prepends a GPU icon addon (e.g. [`IconKind::Search`]).
    #[must_use]
    pub fn leading_icon(mut self, icon: IconKind) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    /// Appends a trailing node (e.g. a compact `Button`, `Kbd`, or `Badge`).
    #[must_use]
    pub fn trailing(mut self, node: NodeId) -> Self {
        self.trailing = Some(node);
        self
    }

    /// Sets an explicit outer width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(120.0));
        self
    }

    /// Emits the input group into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let mut parts = Vec::new();
        if let Some(ic) = self.leading_icon {
            parts.push(
                div()
                    .row()
                    .items_center()
                    .px(theme.space.sm)
                    .child(
                        Icon::new(ic)
                            .size(14.0)
                            .color(c.text_muted)
                            .build(arena, theme),
                    )
                    .build(arena),
            );
        }
        if let Some(prefix) = self.leading {
            parts.push(
                div()
                    .row()
                    .items_center()
                    .px(theme.space.sm)
                    .py(theme.space.xs)
                    .bg(c.elevated)
                    .border(BORDER_W, c.border)
                    .rounded(theme.radius.sm)
                    .child(text_mono(
                        arena,
                        prefix,
                        c.text_muted,
                        theme.type_scale.caption,
                    ))
                    .build(arena),
            );
        }
        parts.push(div().col().grow(1.0).child(self.input).build(arena));
        if let Some(tr) = self.trailing {
            parts.push(tr);
        }

        let mut row = div()
            .row()
            .items_center()
            .gap(theme.space.xs)
            .p(4.0)
            .bg(c.surface)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.md)
            .children(parts);
        if let Some(w) = self.width {
            row = row.w(w);
        } else {
            row = row.w_full();
        }
        row.build(arena)
    }
}

// ---------------------------------------------------------------------------
// Empty
// ---------------------------------------------------------------------------

/// Structured empty-state container with icon emblem, title, description, and action slot.
#[derive(Debug, Clone)]
pub struct Empty<'a> {
    title: Cow<'a, str>,
    description: Option<Cow<'a, str>>,
    icon: Option<IconKind>,
    actions: Vec<NodeId>,
}

impl<'a> Empty<'a> {
    /// Creates a new [`Empty`] state card with `title`.
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>) -> Self {
        Self {
            title: title.into(),
            description: None,
            icon: None,
            actions: Vec::new(),
        }
    }

    /// Sets an explanatory subtitle below the title.
    #[must_use]
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Displays a framed GPU icon emblem above the title.
    #[must_use]
    pub fn icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Attaches action buttons (e.g. primary CTA + secondary link).
    #[must_use]
    pub fn actions(mut self, actions: impl IntoIterator<Item = NodeId>) -> Self {
        self.actions.extend(actions);
        self
    }

    /// Emits the empty state container into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let mut children = Vec::new();
        if let Some(ic) = self.icon {
            let emblem = div()
                .row()
                .w(40.0)
                .h(40.0)
                .items_center()
                .justify_center()
                .bg(c.elevated)
                .border(BORDER_W, c.border)
                .rounded(theme.radius.md)
                .child(
                    Icon::new(ic)
                        .size(18.0)
                        .color(c.text_secondary)
                        .build(arena, theme),
                )
                .build(arena);
            children.push(emblem);
        }
        children.push(text_semibold(
            arena,
            self.title,
            c.text,
            theme.type_scale.label,
        ));
        if let Some(desc) = self.description {
            children.push(text(arena, desc, c.text_muted, theme.type_scale.small));
        }
        if !self.actions.is_empty() {
            children.push(
                div()
                    .row()
                    .items_center()
                    .gap(theme.space.sm)
                    .children(self.actions)
                    .build(arena),
            );
        }

        div()
            .col()
            .w_full()
            .items_center()
            .justify_center()
            .gap(theme.space.sm)
            .p(theme.space.xl)
            .bg(c.surface)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.lg)
            .children(children)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spinner_kbd_toggle_group_input_group_and_empty_should_build() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();

        let sp = Spinner::new().size(18.0).build(&mut arena, &t);
        assert!(arena.wants_continuous_frame);
        assert_eq!(arena.nodes[sp].children.len(), 6);

        let k = Kbd::new("Cmd+K").build(&mut arena, &t);
        assert!(!arena.nodes[k].children.is_empty());

        let tg = ToggleGroup::new([
            ToggleGroupItem::new("Day", true, 1),
            ToggleGroupItem::new("Week", false, 2),
        ])
        .build(&mut arena, &t);
        assert_eq!(arena.nodes[tg].children.len(), 2);

        let raw_in = div().h(24.0).build(&mut arena);
        let ig = InputGroup::new(raw_in)
            .leading_text("https://")
            .trailing(k)
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[ig].children.len(), 3);

        let emp = Empty::new("No projects yet")
            .description("Create your first workspace to get started.")
            .icon(IconKind::Plus)
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[emp].children.len(), 3);
    }
}
