//! Base-Nova boolean toggle [`Switch`] with spring knob & colour transitions,
//! scaled size tiers, helper description, clickable Choice Card, invalid state, and RTL.

use std::borrow::Cow;

use eayui_core::{
    Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_no_wrap,
};

use crate::thumb::{Flex, Thumb, ThumbPose, elastic, tuned};
use crate::{
    BORDER_W, ControlSize, ControlState, FOCUS_RING_W, SWITCH_INSET, SWITCH_KNOB, SWITCH_TRACK_H,
    SWITCH_TRACK_W,
};

/// Reading direction for [`Switch`] layout and knob travel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SwitchDirection {
    /// Left-to-right layout; knob travels left-to-right when enabled.
    #[default]
    Ltr,
    /// Right-to-left layout; knob starts on the right and travels right-to-left when enabled.
    Rtl,
}

/// Per-instance style overrides for [`Switch`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SwitchStyle {
    /// Override track background colour.
    pub track_bg: Option<Rgba>,
    /// Override knob colour.
    pub knob_bg: Option<Rgba>,
    /// Override border / focus ring colour.
    pub border: Option<Rgba>,
    /// Override border / focus ring width in logical pixels.
    pub border_width: Option<f32>,
    /// Override label colour.
    pub fg: Option<Rgba>,
    /// Override label font size in logical pixels.
    pub font_size: Option<f32>,
}

/// Resolved visual properties for [`Switch`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedSwitchStyle {
    /// Track background colour.
    pub track_bg: Rgba,
    /// Knob colour.
    pub knob_bg: Rgba,
    /// Border or focus ring colour.
    pub border: Rgba,
    /// Border or focus ring width in logical pixels.
    pub border_width: f32,
    /// Label text colour.
    pub fg: Rgba,
    /// Label font size in logical pixels.
    pub font_size: f32,
    /// Track width in logical pixels.
    pub track_w: f32,
    /// Track height in logical pixels.
    pub track_h: f32,
    /// Circular knob diameter in logical pixels.
    pub knob_size: f32,
    /// Edge inset between track and knob in logical pixels.
    pub inset: f32,
}

/// Resolves a [`Switch`]'s visual properties from `theme`, `enabled`, `size`,
/// `state`, and `overrides`.
#[must_use]
pub fn resolve_switch_style(
    theme: &EayTheme,
    enabled: bool,
    size: ControlSize,
    state: ControlState,
    overrides: SwitchStyle,
) -> ResolvedSwitchStyle {
    resolve_switch_style_ex(theme, enabled, size, state, false, overrides)
}

/// Resolves a [`Switch`]'s visual properties including `invalid` (`aria-invalid`) state
/// and size-scaled pill track geometry.
#[must_use]
pub fn resolve_switch_style_ex(
    theme: &EayTheme,
    enabled: bool,
    size: ControlSize,
    state: ControlState,
    invalid: bool,
    overrides: SwitchStyle,
) -> ResolvedSwitchStyle {
    let c = &theme.colors;
    let (default_track, default_knob, default_fg) = if state.disabled {
        (c.surface, c.text_muted, c.text_muted)
    } else if enabled {
        (
            c.accent,
            c.on_accent,
            if invalid { c.danger } else { c.text },
        )
    } else {
        (
            c.elevated,
            c.text_muted,
            if invalid { c.danger } else { c.text },
        )
    };

    let (default_border, default_border_w) = if state.disabled {
        (c.border, BORDER_W)
    } else if invalid {
        (c.danger, FOCUS_RING_W)
    } else if state.focused {
        (c.focus_ring, FOCUS_RING_W)
    } else {
        (c.border, BORDER_W)
    };

    let (track_w, track_h, knob_size, inset, default_font) = match size {
        ControlSize::Sm => (28.0, 16.0, 12.0, 2.0, theme.type_scale.small),
        ControlSize::Md => (
            SWITCH_TRACK_W,
            SWITCH_TRACK_H,
            SWITCH_KNOB,
            SWITCH_INSET,
            theme.type_scale.body,
        ),
        ControlSize::Lg => (44.0, 24.0, 18.0, 3.0, theme.type_scale.label),
    };

    ResolvedSwitchStyle {
        track_bg: overrides.track_bg.unwrap_or(default_track),
        knob_bg: overrides.knob_bg.unwrap_or(default_knob),
        border: overrides.border.unwrap_or(default_border),
        border_width: overrides.border_width.unwrap_or(default_border_w),
        fg: overrides.fg.unwrap_or(default_fg),
        font_size: overrides.font_size.unwrap_or(default_font),
        track_w,
        track_h,
        knob_size,
        inset,
    }
}

/// A Base-Nova boolean toggle switch supporting spring knob & color transitions,
/// size tiers (`Sm`/`Md`/`Lg`), descriptions, Choice Cards, invalid/disabled states, and RTL.
#[derive(Debug, Clone)]
pub struct Switch<'a> {
    label: Cow<'a, str>,
    description: Option<Cow<'a, str>>,
    enabled: bool,
    size: ControlSize,
    state: ControlState,
    invalid: bool,
    card: bool,
    full_width: bool,
    direction: SwitchDirection,
    anim_id: Option<u64>,
    on_click: Option<ActionId>,
    glass: bool,
    style: SwitchStyle,
}

impl<'a> Switch<'a> {
    /// Creates a new [`Switch`]. Pass `""` for a standalone switch without a label.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, enabled: bool) -> Self {
        Self {
            label: label.into(),
            description: None,
            enabled,
            size: ControlSize::Md,
            state: ControlState::default(),
            invalid: false,
            card: false,
            full_width: false,
            direction: SwitchDirection::Ltr,
            anim_id: None,
            on_click: None,
            glass: false,
            style: SwitchStyle::default(),
        }
    }

    /// Adds muted helper description text paired with the switch label.
    #[must_use]
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the control size tier (`Sm`, `Md`, or `Lg`), scaling both track and knob geometry.
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the interactive [`ControlState`] (`focused` / `disabled`).
    #[must_use]
    pub fn state(mut self, state: ControlState) -> Self {
        self.state = state;
        self
    }

    /// Marks the switch as keyboard-focused.
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.state.focused = focused;
        self
    }

    /// Marks the switch as disabled (muted and non-interactive).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.state.disabled = disabled;
        self
    }

    /// Marks the switch invalid (`aria-invalid` / `data-invalid` danger ring and label tint).
    #[must_use]
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Renders the switch inside a clickable Choice Card container that highlights when checked.
    #[must_use]
    pub fn card(mut self, card: bool) -> Self {
        self.card = card;
        self
    }

    /// Stretches the switch row or Choice Card to fill its parent width.
    #[must_use]
    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    /// Sets the reading direction (`Ltr` or `Rtl`), mirroring layout and knob travel.
    #[must_use]
    pub fn direction(mut self, direction: SwitchDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Sets an explicit animation ID to isolate spring transitions across switches.
    #[must_use]
    pub fn anim_id(mut self, id: u64) -> Self {
        self.anim_id = Some(id);
        self
    }

    /// Attaches the action fired when clicked (ignored when disabled).
    #[must_use]
    pub fn on_click(mut self, action: impl Into<Action>) -> Self {
        self.on_click = Some(action.into().id());
        self
    }

    /// Turns the knob into a glass lens while the switch is held: it grows
    /// and shows the track through it, then settles back on release.
    #[must_use]
    pub fn glass(mut self, glass: bool) -> Self {
        self.glass = glass;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: SwitchStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the switch into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        if !self.state.disabled {
            let seed = ("switch", &*self.label);
            crate::auto::bool_opt(arena, &mut self.on_click, &mut self.enabled, seed);
        }
        let off_s = resolve_switch_style_ex(
            theme,
            false,
            self.size,
            self.state,
            self.invalid,
            self.style,
        );
        let on_s =
            resolve_switch_style_ex(theme, true, self.size, self.state, self.invalid, self.style);
        let s = if self.enabled { on_s } else { off_s };

        let home = if self.enabled { 1.0 } else { 0.0 };
        let travel = (s.track_w - s.knob_size - 2.0 * s.inset).max(1.0);
        let knob = s.knob_size;
        let (mut target, mut follow, mut held) = (home, tuned(0.32, 0.80), false);
        if let Some(action) = self.on_click.filter(|_| !self.state.disabled)
            && let Some(slide) = arena.slide_press(Action::from_id(action))
        {
            held = true;
            if let Some(dx) = slide.travel_x() {
                let dx = match self.direction {
                    SwitchDirection::Ltr => dx,
                    SwitchDirection::Rtl => -dx,
                };
                let t = home + dx / travel;
                target = elastic(t, 0.0, 1.0, travel, knob * 0.22);
                follow = tuned(0.14, 0.90);
                let flips = (t > 0.5) != self.enabled;
                arena.slide_release(Action::from_id(action), flips.then_some(action));
            }
        }
        let pose = match self.anim_id.or(self.on_click) {
            Some(key) => Thumb {
                key: 0x5717_0000_0000_0000 ^ key,
                unit: travel,
                rest: (knob, knob),
                lifted: if self.glass {
                    (s.track_w * 0.87, s.track_h * 1.3)
                } else {
                    (knob * 1.3, knob * 1.1)
                },
                flex: Flex::Thumb,
                hop: true,
            }
            .step(arena, target, follow, held),
            None => ThumbPose {
                pos: home,
                lift: 0.0,
                size: (knob, knob),
            },
        };
        let t = pose.pos.clamp(0.0, 1.0);
        let progress = match self.direction {
            SwitchDirection::Ltr => pose.pos,
            SwitchDirection::Rtl => 1.0 - pose.pos,
        };
        let (knob_w, knob_h) = pose.size;
        let on_track = progress.clamp(0.0, 1.0);
        let mut left_x = s.inset + travel * on_track + (knob - knob_w) * 0.5;
        if !self.glass {
            // A solid knob widens inside the track.
            let last = s.inset + travel + knob - knob_w;
            left_x = left_x.clamp(s.inset.min(last), last.max(s.inset));
        }
        left_x += travel * (progress - on_track);
        let track_bg = off_s.track_bg.lerp(on_s.track_bg, t);
        let knob_bg = off_s.knob_bg.lerp(on_s.knob_bg, t);

        let top = (s.track_h - 2.0 * s.border_width - knob_h) * 0.5;
        let knob = div()
            .absolute()
            .inset(Some(top), None, None, Some(left_x))
            .w(knob_w)
            .h(knob_h)
            .rounded(theme.radius.full);
        let lens = if self.glass { pose.lift } else { 0.0 };
        let knob = crate::glass_lens::lens_thumb(arena, knob, knob_bg, lens, knob_h).build(arena);

        let track = div()
            .row()
            .w(s.track_w)
            .h(s.track_h)
            .shrink_0()
            .items_center()
            .bg(track_bg)
            .border(s.border_width, s.border)
            .rounded(theme.radius.full)
            .child(knob)
            .build(arena);

        let has_label = !self.label.is_empty();
        let has_desc = self.description.is_some();

        // Standalone switch (`<Switch />`)
        let a11y_lbl = if self.label.is_empty() {
            "Switch"
        } else {
            self.label.as_ref()
        };
        let a11y = eayui_core::Accessible::new(eayui_core::AccessRole::Switch, a11y_lbl)
            .checked(self.enabled)
            .disabled(self.state.disabled)
            .invalid(self.invalid);
        if !has_label && !has_desc && !self.card {
            let mut wrap = div()
                .row()
                .shrink_0()
                .items_center()
                .child(track)
                .accessible(a11y);
            if !self.state.disabled
                && let Some(action) = self.on_click
            {
                wrap = wrap.on_click(Action::from_id(action));
            }
            return wrap.build(arena);
        }

        let is_field_layout = has_desc || self.card;
        let c = &theme.colors;
        let mut root = div().row().gap(theme.space.sm);

        if is_field_layout {
            let mut text_nodes = Vec::with_capacity(2);
            if has_label {
                text_nodes.push(text_medium(arena, self.label, s.fg, s.font_size));
            }
            if let Some(desc) = self.description {
                let desc_col = if self.state.disabled {
                    c.text_muted.with_alpha(0.7)
                } else {
                    c.text_muted
                };
                text_nodes.push(text(arena, desc, desc_col, theme.type_scale.caption));
            }
            let mut text_col = div().col().grow(1.0).gap(2.0).children(text_nodes);
            if self.direction == SwitchDirection::Rtl {
                text_col = text_col.items_end();
            }
            let text_col_id = text_col.build(arena);

            root = root.items_center().justify_between();
            if self.full_width || self.card {
                root = root.w_full();
            }
            if self.direction == SwitchDirection::Rtl {
                root = root.children([track, text_col_id]);
            } else {
                root = root.children([text_col_id, track]);
            }

            if self.card {
                let card_bg = if self.state.disabled {
                    c.surface
                } else if self.enabled {
                    c.accent.with_alpha(0.08)
                } else {
                    c.surface
                };
                let card_border = if self.state.disabled {
                    c.border
                } else if self.invalid {
                    c.danger
                } else if self.enabled {
                    c.accent
                } else {
                    c.border
                };
                root = root
                    .p(theme.space.md)
                    .bg(card_bg)
                    .border(BORDER_W, card_border)
                    .rounded(theme.radius.lg);
                if !self.state.disabled {
                    root = root.hover_bg(c.hover.with_alpha(0.35));
                }
            } else {
                root = root.py(theme.space.xs);
            }
        } else {
            let raw_txt = text_medium(arena, self.label, s.fg, s.font_size);
            let txt = text_no_wrap(arena, raw_txt);
            root = root.items_center().py(theme.space.xs);
            if self.full_width {
                root = root.w_full().justify_between();
            } else {
                root = root.shrink_0();
            }
            if self.direction == SwitchDirection::Rtl {
                root = root.children([txt, track]);
            } else {
                root = root.children([track, txt]);
            }
        }

        if !self.state.disabled
            && let Some(action) = self.on_click
        {
            root = root.on_click(Action::from_id(action));
        }

        root.accessible(a11y).build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switch_focused_invalid_sizes_and_card_should_resolve_cleanly() {
        let t = EayTheme::dark();
        let focused = resolve_switch_style(
            &t,
            true,
            ControlSize::Md,
            ControlState {
                focused: true,
                disabled: false,
            },
            SwitchStyle::default(),
        );
        assert_eq!(focused.border, t.colors.focus_ring);
        assert_eq!(focused.border_width, FOCUS_RING_W);

        let mut arena = UiArena::default();
        let id = Switch::new("Demo", true)
            .disabled(true)
            .on_click(Action::from_id(99))
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[id].on_click, None);

        let sm = resolve_switch_style_ex(
            &t,
            false,
            ControlSize::Sm,
            ControlState::default(),
            true,
            SwitchStyle::default(),
        );
        let lg = resolve_switch_style_ex(
            &t,
            true,
            ControlSize::Lg,
            ControlState::default(),
            false,
            SwitchStyle::default(),
        );
        assert_eq!(sm.border, t.colors.danger);
        assert_eq!(sm.fg, t.colors.danger);
        assert!(lg.track_w > sm.track_w && lg.knob_size > sm.knob_size);

        let card_id = Switch::new("Choice", true)
            .description("Subtitle")
            .card(true)
            .direction(SwitchDirection::Rtl)
            .on_click(Action::from_id(100))
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[card_id].on_click, Some(100));
    }
}
