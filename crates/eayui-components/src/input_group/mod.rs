//! Composable shadcn Base-Nova [`InputGroup`] primitives: [`InputGroup`],
//! [`InputGroupAddon`], [`InputGroupButton`], [`InputGroupText`],
//! [`InputGroupInput`], and [`InputGroupTextarea`].

mod controls;

pub use controls::{InputGroupButton, InputGroupInput, InputGroupText, InputGroupTextarea};

use std::borrow::Cow;

use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div, text_mono, text_no_wrap};

use crate::{BORDER_W, FOCUS_RING_W, Icon, IconKind};

/// Alignment slot for an [`InputGroupAddon`] relative to the group's control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InputGroupAlign {
    /// Positioned at the inline start edge (left in LTR, right in RTL). Default.
    #[default]
    InlineStart,
    /// Positioned at the inline end edge (right in LTR, left in RTL).
    InlineEnd,
    /// Positioned as a full-width header bar above the control (ideal for textareas).
    BlockStart,
    /// Positioned as a full-width footer bar below the control (ideal for textareas).
    BlockEnd,
}

/// Reading direction for [`InputGroup`] layout mirroring.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InputGroupDirection {
    /// Standard left-to-right layout.
    #[default]
    Ltr,
    /// Right-to-left mirrored layout (`InlineStart` on right, `InlineEnd` on left).
    Rtl,
}

/// Size presets for [`InputGroupButton`] matching shadcn's compact addon buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InputGroupButtonSize {
    /// Extra-small text button (`xs`, default).
    #[default]
    Xs,
    /// Extra-small square icon-only button (`icon-xs`).
    IconXs,
    /// Small text button (`sm`).
    Sm,
    /// Small square icon-only button (`icon-sm`).
    IconSm,
}

/// Per-instance style overrides for [`InputGroup`].
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct InputGroupStyle {
    /// Override outer container fill colour.
    pub bg: Option<Rgba>,
    /// Override resting border colour.
    pub border: Option<Rgba>,
    /// Override corner radius.
    pub radius: Option<f32>,
}

/// Resolved visual tokens produced by [`resolve_input_group_style`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedInputGroupStyle {
    /// Container background colour.
    pub bg: Rgba,
    /// Active border colour (reflecting focus, invalid, or resting state).
    pub border: Rgba,
    /// Border stroke width (`FOCUS_RING_W` when focused, `BORDER_W` otherwise).
    pub border_width: f32,
    /// Corner radius in logical pixels.
    pub radius: f32,
}

/// Pure deterministic style resolver for [`InputGroup`].
#[must_use]
pub fn resolve_input_group_style(
    theme: &EayTheme,
    focused: bool,
    invalid: bool,
    disabled: bool,
    overrides: InputGroupStyle,
) -> ResolvedInputGroupStyle {
    let c = &theme.colors;
    let bg = overrides
        .bg
        .unwrap_or(if disabled { c.surface } else { c.canvas });
    let (border, border_width) = if disabled {
        (overrides.border.unwrap_or(c.input_border), BORDER_W)
    } else if invalid {
        (c.danger, if focused { FOCUS_RING_W } else { BORDER_W })
    } else if focused {
        (c.focus_ring, FOCUS_RING_W)
    } else {
        (overrides.border.unwrap_or(c.input_border), BORDER_W)
    };
    ResolvedInputGroupStyle {
        bg,
        border,
        border_width,
        radius: overrides.radius.unwrap_or(theme.radius.md),
    }
}

/// Addon slot attached to an [`InputGroup`] via [`InputGroupAlign`].
#[derive(Debug, Clone)]
pub struct InputGroupAddon {
    /// Visual alignment edge (`InlineStart`, `InlineEnd`, `BlockStart`, `BlockEnd`).
    pub align: InputGroupAlign,
    /// Ordered child nodes (icons, [`InputGroupText`], [`InputGroupButton`], `Kbd`, `Spinner`).
    pub children: Vec<NodeId>,
    /// Draws a subtle hairline divider between a block addon and the control.
    pub bordered: bool,
    /// Spreads children apart with `justify_between` (useful for block toolbars).
    pub space_between: bool,
}

impl InputGroupAddon {
    /// Creates an addon containing `children` with default [`InputGroupAlign::InlineStart`].
    #[must_use]
    pub fn new(children: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            align: InputGroupAlign::InlineStart,
            children: children.into_iter().collect(),
            bordered: false,
            space_between: false,
        }
    }

    /// Creates an addon containing a single child node.
    #[must_use]
    pub fn single(child: NodeId) -> Self {
        Self::new([child])
    }

    /// Sets the visual slot (`InlineStart`, `InlineEnd`, `BlockStart`, `BlockEnd`).
    #[must_use]
    pub fn align(mut self, align: InputGroupAlign) -> Self {
        self.align = align;
        self
    }

    /// Enables a hairline separator between this block addon and the input/textarea.
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Spreads addon children across the full bar width (`justify_between`).
    #[must_use]
    pub fn space_between(mut self, space_between: bool) -> Self {
        self.space_between = space_between;
        self
    }
}

/// Composable input container pairing an input/textarea control with aligned
/// [`InputGroupAddon`] bars (`inline-start`, `inline-end`, `block-start`, `block-end`),
/// unified focus/invalid borders, and RTL mirroring.
#[derive(Debug, Clone)]
pub struct InputGroup<'a> {
    leading: Option<Cow<'a, str>>,
    leading_icon: Option<IconKind>,
    input: NodeId,
    trailing: Option<NodeId>,
    addons: Vec<InputGroupAddon>,
    focused: bool,
    invalid: bool,
    disabled: bool,
    direction: InputGroupDirection,
    width: Option<f32>,
    style: InputGroupStyle,
}

impl<'a> InputGroup<'a> {
    /// Wraps `input` (`InputGroupInput`, `InputGroupTextarea`, `TextInput`, or custom control).
    #[must_use]
    pub fn new(input: NodeId) -> Self {
        Self {
            leading: None,
            leading_icon: None,
            input,
            trailing: None,
            addons: Vec::new(),
            focused: false,
            invalid: false,
            disabled: false,
            direction: InputGroupDirection::Ltr,
            width: None,
            style: InputGroupStyle::default(),
        }
    }

    /// Attaches an [`InputGroupAddon`] (placed visually according to its `align` property).
    #[must_use]
    pub fn addon(mut self, addon: InputGroupAddon) -> Self {
        self.addons.push(addon);
        self
    }

    /// Attaches multiple [`InputGroupAddon`]s at once.
    #[must_use]
    pub fn addons(mut self, addons: impl IntoIterator<Item = InputGroupAddon>) -> Self {
        self.addons.extend(addons);
        self
    }

    /// Shorthand: prepends a pill-styled text addon (backward-compatible legacy helper).
    #[must_use]
    pub fn leading_text(mut self, text_val: impl Into<Cow<'a, str>>) -> Self {
        self.leading = Some(text_val.into());
        self
    }

    /// Shorthand: prepends a GPU icon addon (backward-compatible legacy helper).
    #[must_use]
    pub fn leading_icon(mut self, icon: IconKind) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    /// Shorthand: appends a trailing node (backward-compatible legacy helper).
    #[must_use]
    pub fn trailing(mut self, node: NodeId) -> Self {
        self.trailing = Some(node);
        self
    }

    /// Highlights the unified container with `theme.colors.focus_ring`.
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Highlights the unified container with `theme.colors.danger` (`aria-invalid`).
    #[must_use]
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Marks the input group disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets reading direction (`Ltr` or mirrored `Rtl`).
    #[must_use]
    pub fn direction(mut self, direction: InputGroupDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Sets an explicit outer width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(120.0));
        self
    }

    /// Applies per-instance [`InputGroupStyle`] overrides.
    #[must_use]
    pub fn style(mut self, style: InputGroupStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the composed input group into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let rtl = self.direction == InputGroupDirection::Rtl;
        let resolved =
            resolve_input_group_style(theme, self.focused, self.invalid, self.disabled, self.style);

        let mut block_start: Vec<NodeId> = Vec::new();
        let mut inline_start: Vec<NodeId> = Vec::new();
        let mut inline_end: Vec<NodeId> = Vec::new();
        let mut block_end: Vec<NodeId> = Vec::new();

        if let Some(ic) = self.leading_icon {
            inline_start.push(
                div()
                    .row()
                    .shrink_0()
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
            let raw = text_mono(arena, prefix, c.text_muted, theme.type_scale.caption);
            let lbl = text_no_wrap(arena, raw);
            inline_start.push(
                div()
                    .row()
                    .shrink_0()
                    .items_center()
                    .px(theme.space.sm)
                    .py(theme.space.xs)
                    .bg(c.elevated)
                    .border(BORDER_W, c.border)
                    .rounded(theme.radius.sm)
                    .child(lbl)
                    .build(arena),
            );
        }

        for addon in self.addons {
            let mut bar = div().row().items_center().gap(6.0);
            match addon.align {
                InputGroupAlign::InlineStart => {
                    bar = bar.shrink_0().px(8.0);
                    let mut kids = addon.children;
                    if rtl {
                        kids.reverse();
                    }
                    inline_start.push(bar.children(kids).build(arena));
                }
                InputGroupAlign::InlineEnd => {
                    bar = bar.shrink_0().px(8.0);
                    let mut kids = addon.children;
                    if rtl {
                        kids.reverse();
                    }
                    inline_end.push(bar.children(kids).build(arena));
                }
                InputGroupAlign::BlockStart => {
                    bar = bar.w_full().wrap().px(10.0).py(7.0);
                    if addon.space_between {
                        bar = bar.justify_between();
                    } else if rtl {
                        bar = bar.justify_end();
                    }
                    let mut kids = addon.children;
                    if rtl {
                        kids.reverse();
                    }
                    block_start.push(bar.children(kids).build(arena));
                    if addon.bordered {
                        block_start.push(div().w_full().h(BORDER_W).bg(c.border).build(arena));
                    }
                }
                InputGroupAlign::BlockEnd => {
                    if addon.bordered {
                        block_end.push(div().w_full().h(BORDER_W).bg(c.border).build(arena));
                    }
                    bar = bar.w_full().wrap().px(10.0).py(7.0);
                    if addon.space_between {
                        bar = bar.justify_between();
                    } else if rtl {
                        bar = bar.justify_end();
                    }
                    let mut kids = addon.children;
                    if rtl {
                        kids.reverse();
                    }
                    block_end.push(bar.children(kids).build(arena));
                }
            }
        }

        if let Some(tr) = self.trailing {
            inline_end.push(tr);
        }

        let control_wrap = div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .child(self.input)
            .build(arena);
        let mut middle_parts = Vec::with_capacity(inline_start.len() + inline_end.len() + 1);
        if rtl {
            middle_parts.extend(inline_end);
            middle_parts.push(control_wrap);
            middle_parts.extend(inline_start);
        } else {
            middle_parts.extend(inline_start);
            middle_parts.push(control_wrap);
            middle_parts.extend(inline_end);
        }

        let has_blocks = !block_start.is_empty() || !block_end.is_empty();
        if !has_blocks {
            let mut row = div()
                .row()
                .items_center()
                .gap(theme.space.xs)
                .p(3.0)
                .bg(resolved.bg)
                .border(resolved.border_width, resolved.border)
                .rounded(resolved.radius)
                .children(middle_parts);
            if let Some(w) = self.width {
                row = row.w(w);
            } else {
                row = row.w_full();
            }
            return row.build(arena);
        }

        let mid_row = div()
            .row()
            .w_full()
            .items_center()
            .gap(theme.space.xs)
            .children(middle_parts)
            .build(arena);

        let mut col_children = Vec::with_capacity(block_start.len() + block_end.len() + 1);
        col_children.extend(block_start);
        col_children.push(mid_row);
        col_children.extend(block_end);

        let mut shell = div()
            .col()
            .bg(resolved.bg)
            .border(resolved.border_width, resolved.border)
            .rounded(resolved.radius)
            .clip()
            .children(col_children);
        if let Some(w) = self.width {
            shell = shell.w(w);
        } else {
            shell = shell.w_full();
        }
        shell
            .accessible(
                eayui_core::Accessible::new(eayui_core::AccessRole::Group, "Input group")
                    .disabled(self.disabled)
                    .invalid(self.invalid),
            )
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_group_should_support_all_four_addon_alignments() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();
        let ctrl = InputGroupTextarea::new("hello").build(&mut arena, &t);
        let hdr = InputGroupText::new("script.rs").build(&mut arena, &t);
        let start = InputGroupText::new("$").build(&mut arena, &t);
        let end = InputGroupButton::new("Send").build(&mut arena, &t);
        let ftr = InputGroupText::new("120 chars left").build(&mut arena, &t);

        let node = InputGroup::new(ctrl)
            .addon(
                InputGroupAddon::single(hdr)
                    .align(InputGroupAlign::BlockStart)
                    .bordered(true),
            )
            .addon(InputGroupAddon::single(start).align(InputGroupAlign::InlineStart))
            .addon(InputGroupAddon::single(end).align(InputGroupAlign::InlineEnd))
            .addon(
                InputGroupAddon::single(ftr)
                    .align(InputGroupAlign::BlockEnd)
                    .bordered(true),
            )
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[node].children.len(), 5);
    }

    #[test]
    fn input_group_style_should_reflect_focus_and_invalid_states() {
        let t = EayTheme::dark();
        let focused = resolve_input_group_style(&t, true, false, false, InputGroupStyle::default());
        assert_eq!(focused.border, t.colors.focus_ring);
        assert_eq!(focused.border_width, FOCUS_RING_W);

        let invalid = resolve_input_group_style(&t, false, true, false, InputGroupStyle::default());
        assert_eq!(invalid.border, t.colors.danger);
    }

    #[test]
    fn input_group_rtl_should_mirror_inline_addons() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();
        let ctrl = InputGroupInput::new("بحث").rtl(true).build(&mut arena, &t);
        let start = InputGroupText::new("start").build(&mut arena, &t);
        let end = InputGroupText::new("end").build(&mut arena, &t);
        let node = InputGroup::new(ctrl)
            .direction(InputGroupDirection::Rtl)
            .addon(InputGroupAddon::single(start).align(InputGroupAlign::InlineStart))
            .addon(InputGroupAddon::single(end).align(InputGroupAlign::InlineEnd))
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[node].children.len(), 3);
    }
}
