use std::borrow::Cow;

use eayui_core::{AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, UiArena, div, text};

use super::tooltip_types::{
    TooltipContent, TooltipDirection, TooltipPlacement, TooltipProvider, TooltipStyle,
    TooltipTrigger, resolve_tooltip_style,
};
use crate::BORDER_W;

const TOOLTIP_KEY_MASK: u64 = 0x544F_4F4C_5449_5000;
const TOOLTIP_LAST_CLOSE_KEY: u64 = 0x544F_4F4C_434C_4F53;
const VIEWPORT_MARGIN: f32 = 8.0;
const MAX_TOOLTIP_WIDTH: f32 = 280.0;

fn subtree_matches_action(arena: &UiArena, root: NodeId, target: ActionId) -> bool {
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        let Some(node) = arena.nodes.get(id) else {
            continue;
        };
        if node.on_click == Some(target) {
            return true;
        }
        stack.extend_from_slice(&node.children);
    }
    false
}

fn flip_and_shift(
    preferred: TooltipPlacement,
    trigger: Option<(f32, f32, f32, f32)>,
    bubble: Option<(f32, f32, f32, f32)>,
    viewport: (f32, f32),
    side_offset: f32,
) -> (TooltipPlacement, f32, f32) {
    let (vw, vh) = viewport;
    let Some((tx, ty, tw, th)) = trigger else {
        return (preferred, 0.0, 0.0);
    };
    if vw <= 1.0 || vh <= 1.0 {
        return (preferred, 0.0, 0.0);
    }
    let (bw, bh) = bubble.map_or((120.0, 32.0), |(_, _, w, h)| (w.max(1.0), h.max(1.0)));

    let side = match preferred {
        TooltipPlacement::Top => {
            let space_above = ty - VIEWPORT_MARGIN;
            let space_below = vh - (ty + th) - VIEWPORT_MARGIN;
            if space_above < bh + side_offset && space_below > space_above {
                TooltipPlacement::Bottom
            } else {
                TooltipPlacement::Top
            }
        }
        TooltipPlacement::Bottom => {
            let space_below = vh - (ty + th) - VIEWPORT_MARGIN;
            let space_above = ty - VIEWPORT_MARGIN;
            if space_below < bh + side_offset && space_above > space_below {
                TooltipPlacement::Top
            } else {
                TooltipPlacement::Bottom
            }
        }
        TooltipPlacement::Left => {
            let space_left = tx - VIEWPORT_MARGIN;
            let space_right = vw - (tx + tw) - VIEWPORT_MARGIN;
            if space_left < bw + side_offset && space_right > space_left {
                TooltipPlacement::Right
            } else {
                TooltipPlacement::Left
            }
        }
        TooltipPlacement::Right => {
            let space_right = vw - (tx + tw) - VIEWPORT_MARGIN;
            let space_left = tx - VIEWPORT_MARGIN;
            if space_right < bw + side_offset && space_left > space_right {
                TooltipPlacement::Left
            } else {
                TooltipPlacement::Right
            }
        }
    };

    let (shift_x, shift_y) = match side {
        TooltipPlacement::Top | TooltipPlacement::Bottom => {
            let natural_left = tx + (tw - bw) * 0.5;
            let min_left = VIEWPORT_MARGIN;
            let max_left = (vw - VIEWPORT_MARGIN - bw).max(min_left);
            let clamped_left = natural_left.clamp(min_left, max_left);
            (clamped_left - natural_left, 0.0)
        }
        TooltipPlacement::Left | TooltipPlacement::Right => {
            let natural_top = ty + (th - bh) * 0.5;
            let min_top = VIEWPORT_MARGIN;
            let max_top = (vh - VIEWPORT_MARGIN - bh).max(min_top);
            let clamped_top = natural_top.clamp(min_top, max_top);
            (0.0, clamped_top - natural_top)
        }
    };

    (side, shift_x, shift_y)
}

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
        let hovered = hover_act.is_some_and(|act| arena.is_hovered(Action::from_id(act)))
            || arena
                .hovered_action
                .is_some_and(|h| subtree_matches_action(arena, self.trigger, h));
        let focused = hover_act.is_some_and(|act| arena.focused_action() == Some(act))
            || arena
                .focused_action()
                .is_some_and(|f| subtree_matches_action(arena, self.trigger, f));

        let state_key = self.id.or(hover_act).unwrap_or(self.trigger as u64) ^ TOOLTIP_KEY_MASK;
        let start_key = state_key ^ 0x101;
        let was_open_key = state_key ^ 0x102;
        let esc_gen_key = state_key ^ 0x103;
        let dismissed_key = state_key ^ 0x104;
        let trigger_bounds_key = state_key ^ 0x201;
        let bubble_bounds_key = state_key ^ 0x202;

        let now = arena.now.as_secs_f32();
        let esc_gen = arena.tooltip_escape_generation() as f32;
        let prev_esc_gen = arena.auto_f32(esc_gen_key, esc_gen);
        let was_open = arena.auto_f32(was_open_key, 0.0) > 0.5;
        let mut dismissed = arena.auto_f32(dismissed_key, 0.0) > 0.5;
        if was_open && (esc_gen - prev_esc_gen).abs() > 0.5 {
            dismissed = true;
            arena.set_auto_f32(dismissed_key, 1.0);
        }
        arena.set_auto_f32(esc_gen_key, esc_gen);

        let raw_active = !self.disabled && (hovered || focused);
        let delay_elapsed = if !raw_active {
            if was_open {
                arena.set_auto_f32(TOOLTIP_LAST_CLOSE_KEY, now);
            }
            arena.set_auto_f32(start_key, -1.0);
            arena.set_auto_f32(dismissed_key, 0.0);
            false
        } else if dismissed {
            false
        } else if focused {
            true
        } else {
            let delay_secs = (self.provider.delay_duration as f32) / 1000.0;
            let skip_secs = (self.provider.skip_delay_duration as f32) / 1000.0;
            let last_close = arena.auto_f32(TOOLTIP_LAST_CLOSE_KEY, -1000.0);
            let in_skip_window = last_close >= 0.0 && (now - last_close) <= skip_secs;
            let mut hover_start = arena.auto_f32(start_key, -1.0);
            if hover_start < 0.0 {
                hover_start = now;
                arena.set_auto_f32(start_key, hover_start);
            }
            let left = hover_start + delay_secs - now;
            let open = in_skip_window || left <= 0.0;
            if !open {
                arena.redraw_after(std::time::Duration::from_secs_f32(left));
            }
            open
        };

        let is_open = !self.disabled && (self.visible || (raw_active && delay_elapsed));
        arena.set_auto_f32(was_open_key, if is_open { 1.0 } else { 0.0 });
        if is_open {
            arena.has_open_tooltip = true;
        }

        // Static non-hover hidden tooltip returns trigger directly (zero overhead & test compat).
        if hover_act.is_none() && !is_open && !raw_active {
            return self.trigger;
        }

        // Compute smooth spring progress when hover-driven or explicitly keyed.
        let progress = if self.visible && !raw_active && self.id.is_none() && hover_act.is_none() {
            1.0
        } else if let Some(key) = self
            .id
            .or_else(|| hover_act.map(|a| a ^ TOOLTIP_KEY_MASK))
            .or(focused.then_some(state_key))
        {
            let target = if is_open { 1.0 } else { 0.0 };
            arena.animate_spring(key, target)
        } else if is_open {
            1.0
        } else {
            0.0
        };

        let direction = self.direction.unwrap_or(self.provider.direction);
        let preferred_side = self.placement.resolve(direction);
        let side_offset = self
            .side_offset
            .unwrap_or(self.provider.side_offset)
            .max(2.0);
        let show_arrow = self.arrow.unwrap_or(self.provider.arrow);

        let trigger_label = if self.content.is_empty() {
            "Tooltip trigger".to_string()
        } else {
            self.content.as_ref().to_string()
        };
        let wrap_trigger = |arena: &mut UiArena, extra: Option<NodeId>| {
            let mut root = div()
                .row()
                .items_center()
                .justify_center()
                .track_bounds(trigger_bounds_key);
            if let Some(act) = hover_act {
                root = root
                    .tab_stop(false)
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
        let viewport = (arena.viewport_width, arena.viewport_height);
        let max_bubble_w = if viewport.0 > 64.0 {
            (viewport.0 - VIEWPORT_MARGIN * 2.0).min(MAX_TOOLTIP_WIDTH)
        } else {
            MAX_TOOLTIP_WIDTH
        };

        let (side, shift_x, shift_y) = flip_and_shift(
            preferred_side,
            arena
                .tracked_bounds(trigger_bounds_key)
                .map(|r| (r.x, r.y, r.width, r.height)),
            arena
                .tracked_bounds(bubble_bounds_key)
                .map(|r| (r.x, r.y, r.width, r.height)),
            viewport,
            side_offset,
        );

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

        let travel = (1.0 - clamped) * 6.0;
        let (dx, dy) = match side {
            TooltipPlacement::Top => (shift_x, travel + shift_y),
            TooltipPlacement::Bottom => (shift_x, -travel + shift_y),
            TooltipPlacement::Left => (travel + shift_x, shift_y),
            TooltipPlacement::Right => (-travel + shift_x, shift_y),
        };

        // Bubble width comes directly from Taffy + cosmic-text measurement, wrapping at max_bubble_w.
        let bubble_pill = div()
            .row()
            .items_center()
            .justify_center()
            .gap(6.0)
            .max_w(max_bubble_w)
            .shrink_0()
            .px(s.pad_x)
            .py(s.pad_y)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .box_shadow(theme.shadow.md)
            .z_index(s.z_index)
            .track_bounds(bubble_bounds_key)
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

        // Give the zero-layout-shift anchor enough room so cosmic-text measures full natural
        // width without premature wrapping while still staying centered on the trigger.
        let anchor = match side {
            TooltipPlacement::Top => div()
                .col()
                .items_center()
                .justify_end()
                .absolute()
                .inset(
                    Some(-side_offset),
                    Some(-max_bubble_w),
                    None,
                    Some(-max_bubble_w),
                )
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
                .inset(
                    None,
                    Some(-max_bubble_w),
                    Some(-side_offset),
                    Some(-max_bubble_w),
                )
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
