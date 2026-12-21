//! Smooth GPU spring-animated [`Popover`], composable sub-parts
//! ([`PopoverTrigger`], [`PopoverContent`], [`PopoverHeader`], [`PopoverTitle`],
//! [`PopoverDescription`]), and [`HoverCard`].

use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text,
    text_semibold,
};

use crate::BORDER_W;

/// Default z-index for [`Popover`] and [`HoverCard`] floating surfaces.
pub const POPOVER_Z_INDEX: i32 = 160;

/// Horizontal alignment of [`Popover`] content relative to its trigger.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PopoverAlign {
    /// Aligns the popover to the inline-start edge (`left` in LTR, `right` in RTL).
    Start,
    /// Centers the popover horizontally relative to the trigger (default).
    #[default]
    Center,
    /// Aligns the popover to the inline-end edge (`right` in LTR, `left` in RTL).
    End,
}

/// Edge placement side for [`Popover`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PopoverSide {
    /// Opens below the trigger (default).
    #[default]
    Bottom,
    /// Opens above the trigger.
    Top,
    /// Opens to the left of the trigger (mirrored in RTL).
    Left,
    /// Opens to the right of the trigger (mirrored in RTL).
    Right,
}

/// Reading direction for [`Popover`] layout and alignment mirroring.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PopoverDirection {
    /// Standard left-to-right layout.
    #[default]
    Ltr,
    /// Mirrored right-to-left layout.
    Rtl,
}

/// Per-instance style overrides for [`Popover`] and [`HoverCard`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PopoverStyle {
    /// Override panel background colour.
    pub bg: Option<Rgba>,
    /// Override panel border colour.
    pub border: Option<Rgba>,
    /// Override panel width in logical pixels.
    pub width: Option<f32>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Fully resolved visual properties for [`Popover`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedPopoverStyle {
    /// Panel background colour.
    pub bg: Rgba,
    /// Panel border colour.
    pub border: Rgba,
    /// Panel width in logical pixels.
    pub width: f32,
    /// Corner radius in logical pixels.
    pub radius: f32,
}

/// Pure style-resolution function for [`Popover`].
#[must_use]
pub fn resolve_popover_style(theme: &EayTheme, overrides: PopoverStyle) -> ResolvedPopoverStyle {
    ResolvedPopoverStyle {
        bg: overrides.bg.unwrap_or(theme.colors.elevated),
        border: overrides.border.unwrap_or(theme.colors.border_strong),
        width: overrides.width.unwrap_or(280.0).max(160.0),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
    }
}

/// Semantic trigger wrapper for [`Popover`].
#[derive(Debug, Clone, Copy)]
pub struct PopoverTrigger {
    child: NodeId,
}

impl PopoverTrigger {
    /// Wraps `child` as the interactive trigger of a [`Popover`].
    #[must_use]
    pub const fn new(child: NodeId) -> Self {
        Self { child }
    }

    /// Emits the trigger node.
    #[must_use]
    pub const fn build(self) -> NodeId {
        self.child
    }
}

/// Heading text inside a [`PopoverHeader`].
#[derive(Debug, Clone)]
pub struct PopoverTitle<'a> {
    label: Cow<'a, str>,
}

impl<'a> PopoverTitle<'a> {
    /// Creates a [`PopoverTitle`] displaying `label`.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
        }
    }

    /// Emits the title text node into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        text_semibold(arena, self.label, theme.colors.text, theme.type_scale.body)
    }
}

/// Supporting description text inside a [`PopoverHeader`].
#[derive(Debug, Clone)]
pub struct PopoverDescription<'a> {
    content: Cow<'a, str>,
}

impl<'a> PopoverDescription<'a> {
    /// Creates a [`PopoverDescription`] displaying `content`.
    #[must_use]
    pub fn new(content: impl Into<Cow<'a, str>>) -> Self {
        Self {
            content: content.into(),
        }
    }

    /// Emits the description text node into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        text(
            arena,
            self.content,
            theme.colors.text_muted,
            theme.type_scale.small,
        )
    }
}

/// Structured header container pairing [`PopoverTitle`] and [`PopoverDescription`].
#[derive(Debug, Clone)]
pub struct PopoverHeader {
    children: Vec<NodeId>,
    rtl: bool,
}

impl PopoverHeader {
    /// Creates a [`PopoverHeader`] from child nodes (typically title + description).
    #[must_use]
    pub fn new(children: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            children: children.into_iter().collect(),
            rtl: false,
        }
    }

    /// Right-aligns header lines for RTL layouts.
    #[must_use]
    pub fn rtl(mut self, rtl: bool) -> Self {
        self.rtl = rtl;
        self
    }

    /// Emits the header column into `arena`.
    pub fn build(self, arena: &mut UiArena) -> NodeId {
        let mut col = div().col().w_full().gap(3.0);
        if self.rtl {
            col = col.items_end();
        }
        col.children(self.children).build(arena)
    }
}

/// Structured content wrapper for [`Popover`].
#[derive(Debug, Clone)]
pub struct PopoverContent {
    children: Vec<NodeId>,
    gap: f32,
    rtl: bool,
}

impl PopoverContent {
    /// Creates a [`PopoverContent`] body column from `children`.
    #[must_use]
    pub fn new(children: impl IntoIterator<Item = NodeId>) -> Self {
        Self {
            children: children.into_iter().collect(),
            gap: 10.0,
            rtl: false,
        }
    }

    /// Sets vertical gap between sections inside the popover (default `10.0`).
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    /// Right-aligns content children for RTL layouts.
    #[must_use]
    pub fn rtl(mut self, rtl: bool) -> Self {
        self.rtl = rtl;
        self
    }

    /// Emits the content column into `arena`.
    pub fn build(self, arena: &mut UiArena) -> NodeId {
        let mut col = div().col().w_full().gap(self.gap);
        if self.rtl {
            col = col.items_end();
        }
        col.children(self.children).build(arena)
    }
}

/// Smooth GPU spring-animated floating content panel anchored to a `trigger` element.
#[derive(Debug, Clone)]
pub struct Popover {
    trigger: NodeId,
    content: NodeId,
    open: bool,
    align: PopoverAlign,
    side: PopoverSide,
    side_offset: f32,
    direction: PopoverDirection,
    anim_id: Option<u64>,
    animated: bool,
    on_dismiss: Option<ActionId>,
    trap_focus: bool,
    is_hover_card: bool,
    style: PopoverStyle,
}

impl Popover {
    /// Creates a new [`Popover`] pairing `trigger` with floating `content`.
    #[must_use]
    pub fn new(trigger: NodeId, content: NodeId) -> Self {
        Self {
            trigger,
            content,
            open: false,
            align: PopoverAlign::Center,
            side: PopoverSide::Bottom,
            side_offset: 8.0,
            direction: PopoverDirection::Ltr,
            anim_id: None,
            animated: true,
            on_dismiss: None,
            trap_focus: true,
            is_hover_card: false,
            style: PopoverStyle::default(),
        }
    }

    /// Controls whether the floating panel is open.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets horizontal alignment (`Start`, `Center`, `End`) relative to the trigger.
    #[must_use]
    pub fn align(mut self, align: PopoverAlign) -> Self {
        self.align = align;
        self
    }

    /// Sets anchor edge (`Bottom`, `Top`, `Left`, `Right`).
    #[must_use]
    pub fn side(mut self, side: PopoverSide) -> Self {
        self.side = side;
        self
    }

    /// Sets gap in logical pixels between trigger and floating panel (default `8.0`).
    #[must_use]
    pub fn side_offset(mut self, offset: f32) -> Self {
        self.side_offset = offset.max(0.0);
        self
    }

    /// Sets reading direction (`Ltr` or mirrored `Rtl`).
    #[must_use]
    pub fn direction(mut self, direction: PopoverDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Overrides the popover panel width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.style.width = Some(width.max(160.0));
        self
    }

    /// Enables smooth 120 FPS GPU spring entrance & exit keyed by `anim_id`.
    #[must_use]
    pub fn anim_id(mut self, anim_id: u64) -> Self {
        self.anim_id = Some(anim_id);
        self
    }

    /// Enables or disables GPU spring reveal transitions (default `true`).
    #[must_use]
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    /// Attaches backdrop scrim dismissal action.
    #[must_use]
    pub fn on_dismiss(mut self, action: impl Into<Action>) -> Self {
        self.on_dismiss = Some(action.into().id());
        self
    }

    /// Controls whether keyboard `Tab` focus is trapped inside the popover while open (default `true`).
    #[must_use]
    pub fn trap_focus(mut self, trap_focus: bool) -> Self {
        self.trap_focus = trap_focus;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: PopoverStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the popover into `arena` with smooth GPU spring entrance and exit.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        if !self.is_hover_card {
            let trigger_acc = arena
                .accessible(self.trigger)
                .cloned()
                .unwrap_or_else(|| Accessible::new(AccessRole::Button, "Popover"))
                .expanded(self.open);
            arena.set_accessible(self.trigger, trigger_acc);
        }
        let key_opt = self.anim_id.or(self.on_dismiss);
        let progress = if self.animated {
            if let Some(key) = key_opt {
                let target = if self.open { 1.0 } else { 0.0 };
                arena.animate_spring(0x504F_5056_0000_0000 ^ key, target)
            } else if self.open {
                1.0
            } else {
                0.0
            }
        } else if self.open {
            1.0
        } else {
            0.0
        };

        if !self.open && progress <= 0.015 {
            return self.trigger;
        }

        let s = resolve_popover_style(theme, self.style);
        let t = progress.clamp(0.0, 1.0);
        let rem = 1.0 - t;
        let rtl = self.direction == PopoverDirection::Rtl;

        let effective_side = match (self.side, rtl) {
            (PopoverSide::Left, true) => PopoverSide::Right,
            (PopoverSide::Right, true) => PopoverSide::Left,
            (side, _) => side,
        };
        let (dx, dy) = match effective_side {
            PopoverSide::Bottom => (0.0, -8.0 * rem),
            PopoverSide::Top => (0.0, 8.0 * rem),
            PopoverSide::Left => (8.0 * rem, 0.0),
            PopoverSide::Right => (-8.0 * rem, 0.0),
        };

        let dialog_label = if self.is_hover_card {
            "Hover card"
        } else {
            "Popover"
        };
        let panel = div()
            .col()
            .w(s.width)
            .p(theme.space.md)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .box_shadow(theme.shadow.md)
            .opacity(t)
            .scale(0.96 + 0.04 * t)
            .translate(dx, dy)
            .z_index(POPOVER_Z_INDEX + 1)
            .accessible(Accessible::new(AccessRole::Dialog, dialog_label))
            .child(self.content)
            .build(arena);

        let mut children = Vec::with_capacity(3);
        if self.open {
            if self.trap_focus {
                arena.set_focus_trap(panel);
            }
            if let Some(dismiss) = self.on_dismiss {
                arena.set_modal_dismiss(Action::from_id(dismiss));
                children.push(
                    div()
                        .absolute()
                        .inset_all(0.0)
                        .z_index(POPOVER_Z_INDEX)
                        .tab_stop(false)
                        .accessible(Accessible::new(AccessRole::Button, "Dismiss popover"))
                        .on_click(Action::from_id(dismiss))
                        .build(arena),
                );
            }
        }

        let visual_align = match (self.align, rtl) {
            (PopoverAlign::Start, true) => PopoverAlign::End,
            (PopoverAlign::End, true) => PopoverAlign::Start,
            (a, _) => a,
        };

        match effective_side {
            PopoverSide::Top => {
                children.push(panel);
                children.push(self.trigger);
                let mut col = div().col().gap(self.side_offset).children(children);
                col = match visual_align {
                    PopoverAlign::Start => col.items_start(),
                    PopoverAlign::Center => col.items_center(),
                    PopoverAlign::End => col.items_end(),
                };
                col.build(arena)
            }
            PopoverSide::Bottom => {
                children.push(self.trigger);
                children.push(panel);
                let mut col = div().col().gap(self.side_offset).children(children);
                col = match visual_align {
                    PopoverAlign::Start => col.items_start(),
                    PopoverAlign::Center => col.items_center(),
                    PopoverAlign::End => col.items_end(),
                };
                col.build(arena)
            }
            PopoverSide::Left => {
                children.push(panel);
                children.push(self.trigger);
                div()
                    .row()
                    .items_center()
                    .gap(self.side_offset)
                    .children(children)
                    .build(arena)
            }
            PopoverSide::Right => {
                children.push(self.trigger);
                children.push(panel);
                div()
                    .row()
                    .items_center()
                    .gap(self.side_offset)
                    .children(children)
                    .build(arena)
            }
        }
    }
}

/// Rich preview card floating near a trigger element when hovered/visible.
#[derive(Debug, Clone)]
pub struct HoverCard {
    trigger: NodeId,
    content: NodeId,
    visible: bool,
    anim_id: Option<u64>,
    style: PopoverStyle,
}

impl HoverCard {
    /// Creates a new [`HoverCard`].
    #[must_use]
    pub fn new(trigger: NodeId, content: NodeId) -> Self {
        Self {
            trigger,
            content,
            visible: false,
            anim_id: None,
            style: PopoverStyle::default(),
        }
    }

    /// Controls whether the hover preview card is visible.
    #[must_use]
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// Enables smooth GPU spring entrance & exit keyed by `anim_id`.
    #[must_use]
    pub fn anim_id(mut self, anim_id: u64) -> Self {
        self.anim_id = Some(anim_id);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: PopoverStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the hover card into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let mut p = Popover::new(self.trigger, self.content)
            .open(self.visible)
            .trap_focus(false)
            .style(self.style);
        p.is_hover_card = true;
        if let Some(id) = self.anim_id {
            p = p.anim_id(id);
        }
        p.build(arena, theme)
    }
}
