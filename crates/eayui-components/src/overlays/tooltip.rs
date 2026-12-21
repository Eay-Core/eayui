use std::borrow::Cow;

use eayui_core::{AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, UiArena, div, text};

use super::tooltip_types::{
    TooltipContent, TooltipDirection, TooltipPlacement, TooltipProvider, TooltipStyle,
    TooltipTrigger, resolve_tooltip_style,
};
use crate::BORDER_W;

/// Z-layered, zero-layout-shift GPU spring-animated floating tooltip anchored to a trigger.
#[derive(Debug, Clone)]
pub struct Tooltip<'a> {
    content: Cow<'a, str>,
    shortcut: Option<Cow<'a, str>>,
    trigger: NodeId,
    id: Option<u64>,
    visible: bool,
    disabled: bool,
    placement: TooltipPlacement,
    side_offset: Option<f32>,
    arrow: Option<bool>,
    direction: Option<TooltipDirection>,
    provider: TooltipProvider,
    hover_action: Option<ActionId>,
    style: TooltipStyle,
}

impl<'a> Tooltip<'a> {
    /// Creates a new [`Tooltip`] anchoring `content` around `trigger`.
    #[must_use]
    pub fn new(content: impl Into<Cow<'a, str>>, trigger: NodeId) -> Self {
        Self {
            content: content.into(),
            shortcut: None,
            trigger,
            id: None,
            visible: false,
            disabled: false,
            placement: TooltipPlacement::Top,
            side_offset: None,
            arrow: None,
            direction: None,
            provider: TooltipProvider::default(),
            hover_action: None,
            style: TooltipStyle::default(),
        }
    }

    /// Creates a [`Tooltip`] from a structured [`TooltipContent`] and trigger [`NodeId`].
    #[must_use]
    pub fn from_content(content: TooltipContent<'a>, trigger: NodeId) -> Self {
        Self {
            content: content.text,
            shortcut: content.shortcut,
            trigger,
            id: None,
            visible: false,
            disabled: false,
            placement: content.side,
            side_offset: content.side_offset,
            arrow: content.arrow,
            direction: content.direction,
            provider: TooltipProvider::default(),
            hover_action: None,
            style: content.style,
        }
    }

    /// Creates a [`Tooltip`] from a [`TooltipContent`] and [`TooltipTrigger`].
    #[must_use]
    pub fn from_trigger(content: TooltipContent<'a>, trigger: TooltipTrigger) -> Self {
        Self {
            content: content.text,
            shortcut: content.shortcut,
            trigger: trigger.node,
            id: None,
            visible: false,
            disabled: false,
            placement: content.side,
            side_offset: content.side_offset,
            arrow: content.arrow,
            direction: content.direction,
            provider: TooltipProvider::default(),
            hover_action: trigger.hover_action,
            style: content.style,
        }
    }

    /// Sets an explicit stable animation key for spring interpolation.
    #[must_use]
    pub const fn id(mut self, id: u64) -> Self {
        self.id = Some(id);
        self
    }

    /// Forces the floating hint box open (e.g. pinned preview or controlled open state).
    #[must_use]
    pub const fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// Prevents the tooltip popup from opening when `true`.
    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the placement relative to the trigger (`Top`, `Bottom`, `Left`, `Right`).
    #[must_use]
    pub const fn placement(mut self, placement: TooltipPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Alias for [`Tooltip::placement`] matching shadcn/ui `side` terminology.
    #[must_use]
    pub const fn side(mut self, side: TooltipPlacement) -> Self {
        self.placement = side;
        self
    }

    /// Sets the gap distance between trigger and tooltip bubble in logical pixels.
    #[must_use]
    pub const fn side_offset(mut self, offset: f32) -> Self {
        self.side_offset = Some(offset);
        self
    }

    /// Attaches a keyboard shortcut keycap inside the tooltip bubble.
    #[must_use]
    pub fn shortcut(mut self, shortcut: impl Into<Cow<'a, str>>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Controls whether the directional pointer arrow caret is rendered.
    #[must_use]
    pub const fn arrow(mut self, arrow: bool) -> Self {
        self.arrow = Some(arrow);
        self
    }

    /// Sets the reading and mirroring direction (`Ltr` or `Rtl`).
    #[must_use]
    pub const fn direction(mut self, direction: TooltipDirection) -> Self {
        self.direction = Some(direction);
        self
    }

    /// Applies shared defaults from a [`TooltipProvider`].
    #[must_use]
    pub const fn provider(mut self, provider: TooltipProvider) -> Self {
        self.provider = provider;
        self
    }

    /// Wires pointer hover activation through an [`ActionId`] (also enables disabled triggers).
    #[must_use]
    pub fn hover_action(mut self, action: impl Into<Action>) -> Self {
        self.hover_action = Some(action.into().id());
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub const fn style(mut self, style: TooltipStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the trigger and optional zero-layout-shift GPU spring tooltip into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let hover_act = self.hover_action;
        let hovered = hover_act.is_some_and(|act| arena.is_hovered(Action::from_id(act)));
        let is_open = !self.disabled && (self.visible || hovered);

        // Static non-hover hidden tooltip returns trigger directly (zero overhead & test compat).
        if hover_act.is_none() && !is_open {
            return self.trigger;
        }

        // Compute smooth spring progress when hover-driven or explicitly keyed.
        let progress = if let Some(key) = self
            .id
            .or_else(|| hover_act.map(|a| a ^ 0x544F_4F4C_5449_5000))
        {
            let target = if is_open { 1.0 } else { 0.0 };
            arena.animate_spring(key, target)
        } else if is_open {
            1.0
        } else {
            0.0
        };

        let direction = self.direction.unwrap_or(self.provider.direction);
        let side = self.placement.resolve(direction);
        let side_offset = self
            .side_offset
            .unwrap_or(self.provider.side_offset)
            .max(2.0);
        let show_arrow = self.arrow.unwrap_or(self.provider.arrow);

        // Wrap trigger in a hover-sensor inline span when hover_action is wired so disabled
        // child buttons still receive pointer hover cleanly.
        let trigger_label = if self.content.is_empty() {
            "Tooltip trigger".to_string()
        } else {
            self.content.as_ref().to_string()
        };
        let wrap_trigger = |arena: &mut UiArena, extra: Option<NodeId>| {
            let mut root = div().row().items_center().justify_center();
            if let Some(act) = hover_act {
                root = root
                    .accessible(Accessible::new(AccessRole::Group, trigger_label.as_str()))
                    .on_click(Action::from_id(act));
            }
            if let Some(overlay) = extra {
                // Keep overlay first so children[0] has TOOLTIP_Z_INDEX and paints on top via z_index.
                root = root.children([overlay, self.trigger]);
            } else {
                root = root.child(self.trigger);
            }
            root.build(arena)
        };

        if progress <= 0.01 {
            return wrap_trigger(arena, None);
        }

        let s = resolve_tooltip_style(theme, self.style);
        let c = &theme.colors;
        let clamped = progress.clamp(0.0, 1.0);

        // Estimate crisp single-line bubble width so zero-extent absolute anchor never causes
        // premature cosmic-text wrapping.
        let char_w = s.font_size * 0.58;
        let label_w = (self.content.chars().count() as f32 * char_w).max(24.0);
        let kbd_w = self.shortcut.as_ref().map_or(0.0, |sc| {
            (sc.chars().count() as f32 * (s.font_size * 0.56)) + 16.0 + 6.0
        });
        let bubble_w = (label_w + kbd_w + s.pad_x * 2.0 + 8.0).clamp(48.0, 320.0);

        let hint_text = text(arena, self.content.as_ref(), s.fg, s.font_size);
        let mut pill_children = Vec::with_capacity(2);
        if let Some(sc) = self.shortcut {
            let kbd_fg = s.fg.with_alpha(0.92);
            let kbd_bg = s.fg.with_alpha(0.14);
            let kbd_border = s.fg.with_alpha(0.24);
            let kbd_chip = div()
                .row()
                .items_center()
                .justify_center()
                .px(5.0)
                .py(1.0)
                .bg(kbd_bg)
                .border(1.0, kbd_border)
                .rounded(4.0)
                .shrink_0()
                .child(text(arena, sc, kbd_fg, (s.font_size - 1.0).max(10.0)))
                .build(arena);
            if direction == TooltipDirection::Rtl {
                pill_children.push(kbd_chip);
                pill_children.push(hint_text);
            } else {
                pill_children.push(hint_text);
                pill_children.push(kbd_chip);
            }
        } else {
            pill_children.push(hint_text);
        }

        // Smooth directional glide toward resting position as spring settles to 1.0.
        let travel = (1.0 - clamped) * 6.0;
        let (dx, dy) = match side {
            TooltipPlacement::Top => (0.0, travel),
            TooltipPlacement::Bottom => (0.0, -travel),
            TooltipPlacement::Left => (travel, 0.0),
            TooltipPlacement::Right => (-travel, 0.0),
        };

        let bubble_pill = div()
            .row()
            .items_center()
            .justify_center()
            .gap(6.0)
            .w(bubble_w)
            .min_w(bubble_w)
            .shrink_0()
            .px(s.pad_x)
            .py(s.pad_y)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .box_shadow(theme.shadow.md)
            .z_index(s.z_index)
            .accessible(Accessible::new(AccessRole::Tooltip, self.content))
            .children(pill_children)
            .build(arena);

        let caret_node = |arena: &mut UiArena, vertical: bool| {
            let (w, h) = if vertical { (8.0, 4.0) } else { (4.0, 8.0) };
            div()
                .w(w)
                .h(h)
                .bg(s.bg)
                .border(0.5, c.border_strong.with_alpha(0.35))
                .rounded(2.0)
                .shrink_0()
                .z_index(s.z_index)
                .build(arena)
        };

        let tooltip_stack = match side {
            TooltipPlacement::Top => {
                let mut col = div()
                    .col()
                    .items_center()
                    .justify_end()
                    .z_index(s.z_index)
                    .child(bubble_pill);
                if show_arrow {
                    col = col.child(caret_node(arena, true));
                }
                col.build(arena)
            }
            TooltipPlacement::Bottom => {
                let mut col = div()
                    .col()
                    .items_center()
                    .justify_start()
                    .z_index(s.z_index);
                if show_arrow {
                    col = col.child(caret_node(arena, true));
                }
                col.child(bubble_pill).build(arena)
            }
            TooltipPlacement::Left => {
                let mut row = div()
                    .row()
                    .items_center()
                    .justify_end()
                    .z_index(s.z_index)
                    .child(bubble_pill);
                if show_arrow {
                    row = row.child(caret_node(arena, false));
                }
                row.build(arena)
            }
            TooltipPlacement::Right => {
                let mut row = div()
                    .row()
                    .items_center()
                    .justify_start()
                    .z_index(s.z_index);
                if show_arrow {
                    row = row.child(caret_node(arena, false));
                }
                row.child(bubble_pill).build(arena)
            }
        };

        // Zero-layout-shift absolute anchor positioned cleanly on the target side.
        let anchor = match side {
            TooltipPlacement::Top => div()
                .col()
                .items_center()
                .justify_end()
                .absolute()
                .inset(Some(-side_offset), Some(0.0), None, Some(0.0))
                .h(0.0)
                .opacity(clamped)
                .translate(dx, dy)
                .z_index(s.z_index)
                .child(tooltip_stack)
                .build(arena),
            TooltipPlacement::Bottom => div()
                .col()
                .items_center()
                .justify_start()
                .absolute()
                .inset(None, Some(0.0), Some(-side_offset), Some(0.0))
                .h(0.0)
                .opacity(clamped)
                .translate(dx, dy)
                .z_index(s.z_index)
                .child(tooltip_stack)
                .build(arena),
            TooltipPlacement::Left => div()
                .row()
                .items_center()
                .justify_end()
                .absolute()
                .inset(Some(0.0), None, Some(0.0), Some(-side_offset))
                .w(0.0)
                .opacity(clamped)
                .translate(dx, dy)
                .z_index(s.z_index)
                .child(tooltip_stack)
                .build(arena),
            TooltipPlacement::Right => div()
                .row()
                .items_center()
                .justify_start()
                .absolute()
                .inset(Some(0.0), Some(-side_offset), Some(0.0), None)
                .w(0.0)
                .opacity(clamped)
                .translate(dx, dy)
                .z_index(s.z_index)
                .child(tooltip_stack)
                .build(arena),
        };

        wrap_trigger(arena, Some(anchor))
    }
}
