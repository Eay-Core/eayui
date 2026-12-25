//! [`Keycap`]: a key of a mechanical keyboard that goes down under the finger.

use super::block::{Block, grow, rect};
use super::{BLACK, HardwareStyle, Material, WHITE, resolve_hardware_style};
use crate::glass_lens::is_dark;
use crate::thumb::tuned;
use crate::{Icon, IconKind};
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, BoxShadow, CursorStyle, EayTheme, Gradient, NodeId,
    UiArena, div, text_medium, text_semibold,
};
use std::borrow::Cow;

/// A key of a mechanical keyboard: sloped sides, a dished top, and a way to go down.
///
/// Set several in a row for a keyboard; [`Self::width`] counts in keys. [`Self::down`] presses
/// it from outside, for example while the real key is held.
#[derive(Debug, Clone)]
pub struct Keycap<'a> {
    label: Cow<'a, str>,
    second: Cow<'a, str>,
    icon: Option<IconKind>,
    width: f32,
    size: f32,
    lit: bool,
    down: bool,
    disabled: bool,
    on_press: Option<ActionId>,
    style: HardwareStyle,
}

impl<'a> Keycap<'a> {
    /// Creates a key with `label` printed on it.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
            second: Cow::Borrowed(""),
            icon: None,
            width: 1.0,
            size: 56.0,
            lit: false,
            down: false,
            disabled: false,
            on_press: None,
            style: HardwareStyle::default(),
        }
    }

    /// Prints a smaller second sign above the label, such as `"!"` over `"1"`.
    #[must_use]
    pub fn second(mut self, second: impl Into<Cow<'a, str>>) -> Self {
        self.second = second.into();
        self
    }

    /// Prints an icon in place of the label, which stays for assistive technology.
    #[must_use]
    pub fn icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets how many keys wide it is, such as `1.5` for Tab or `6.25` for the space bar.
    #[must_use]
    pub fn width(mut self, keys: f32) -> Self {
        self.width = keys.clamp(0.75, 12.0);
        self
    }

    /// Sets the height in logical pixels, which is also the width of one key.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.clamp(20.0, 240.0);
        self
    }

    /// Lets light out from under the key and through its label.
    #[must_use]
    pub fn lit(mut self, lit: bool) -> Self {
        self.lit = lit;
        self
    }

    /// Holds it down.
    #[must_use]
    pub fn down(mut self, down: bool) -> Self {
        self.down = down;
        self
    }

    /// Fades it and keeps it from being pressed.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Attaches the action of a press.
    #[must_use]
    pub fn on_press(mut self, action: impl Into<Action>) -> Self {
        self.on_press = Some(action.into().id());
        self
    }

    /// Overrides its colours: `body` paints it, `glow` is the light and `text` the print.
    #[must_use]
    pub fn style(mut self, style: HardwareStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the key into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let key = crate::auto::key(arena, ("keycap", &*self.label));
        if self.disabled {
            self.on_press = None;
        } else if crate::auto::is_auto(self.on_press) {
            // Nobody listens, but it still goes down.
            crate::auto::bool_opt(arena, &mut self.on_press, &mut false, "keycap-press");
        }
        let held = self.on_press.is_some() && arena.active_action == self.on_press;
        let to = if held || self.down { 1.0 } else { 0.0 };
        // Down in no time, and up again with a little bounce.
        let spring = if to > 0.5 {
            tuned(0.09, 1.0)
        } else {
            tuned(0.2, 0.55)
        };
        let down = arena.animate_spring_with(key ^ 0xE1, to, spring);

        let s = resolve_hardware_style(theme, self.style);
        let m = Material::painted(s.plastic);
        let (u, w) = (self.size, self.size * self.width);
        // It stands on a plate; the room above and below it is part of the key.
        let up = u * 0.13 * (1.0 - down.clamp(-0.3, 1.0));
        let y = u * 0.1 - up * 0.7;
        let foot = [u * 0.03, y, w - u * 0.06, u * 0.92];
        let top = [
            foot[0] + u * 0.12,
            foot[1] + u * 0.05,
            foot[2] - u * 0.24,
            foot[3] - u * 0.24,
        ];
        let block = Block {
            foot: (foot, u * 0.12),
            top: (top, u * 0.13),
        };
        let mut layers = Vec::with_capacity(20);
        if self.lit {
            let glow = s.glow.with_alpha(0.55);
            layers.push(
                rect(
                    grow([foot[0], u * 0.1, foot[2], foot[3]], -u * 0.03),
                    u * 0.12,
                )
                .bg(glow)
                .box_shadow(BoxShadow::new(0.0, 0.0, u * 0.2, u * 0.03, glow))
                .build(arena),
            );
        }
        let shade = if theme.is_dark() { 0.6 } else { 0.32 };
        block.shadow(arena, up.max(0.5), shade, &mut layers);
        block.sides(arena, &m, &mut layers);
        // The top is a little hollow: its left side turns away from the light.
        let edge = m.at(0.95).lerp(WHITE, 0.12);
        layers.push(rect(top, u * 0.13).bg(edge).build(arena));
        let face = grow(top, -(u * 0.012).max(0.7));
        let hollow = [0.66, 0.74, 0.86].map(|lit| m.at(lit));
        layers.push(
            rect(face, u * 0.12)
                .bg_gradient(Gradient::linear_stops(100.0, &hollow))
                .build(arena),
        );

        let ink = self.style.text.unwrap_or(match (self.lit, is_dark(m.mid)) {
            (true, _) => s.glow.lerp(WHITE, 0.25),
            (_, true) => WHITE.with_alpha(0.86),
            _ => BLACK.with_alpha(0.74),
        });
        let mut print = Vec::with_capacity(2);
        if !self.second.is_empty() {
            print.push(text_medium(arena, &*self.second, ink, u * 0.19));
        }
        if let Some(icon) = self.icon {
            print.push(Icon::new(icon).size(u * 0.3).color(ink).build(arena, theme));
        } else if !self.label.is_empty() {
            // A word is printed smaller than a letter.
            let long = self.label.chars().count() > 1;
            let size = if long { 0.2 } else { 0.3 };
            let word = text_semibold(arena, &*self.label, ink, u * size);
            print.push(eayui_core::text_no_wrap(arena, word));
        }
        layers.push(
            rect(face, 0.0)
                .col()
                .items_center()
                .justify_center()
                .children(print)
                .build(arena),
        );
        let node = div()
            .w(w)
            .h(u * 1.08)
            .shrink_0()
            .children(layers)
            .accessible(Accessible::new(AccessRole::Button, &*self.label).disabled(self.disabled));
        match self.on_press {
            Some(act) => node
                .cursor(CursorStyle::Pointer)
                .on_click(Action::from_id(act)),
            None => node.opacity(0.5),
        }
        .build(arena)
    }
}
