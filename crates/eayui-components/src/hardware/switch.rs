//! [`HardwareSwitch`]: rockers, levers and buttons that tip over and stay there.

use super::switch_draw::{Body, paint};
use super::{HardwareStyle, Material, held, resolve_hardware_style, view};
use crate::device_mockup::{DeviceFinish, DeviceTilt};
use crate::thumb::{elastic, tuned};
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, CursorStyle, DRAG_SLOP, EayTheme, NodeId, UiArena,
    div, text_medium,
};
use std::borrow::Cow;
use std::hash::{DefaultHasher, Hash, Hasher};

/// Shape of a [`HardwareSwitch`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SwitchKind {
    /// A rocker in a black frame with `I` and `O` on it.
    #[default]
    Rocker,
    /// A metal lever through a nut, as on a cockpit panel.
    Lever,
    /// A round button that stays in, with a ring of light.
    Push,
    /// A ribbed block in a slot.
    Slide,
    /// A wall switch on its plate.
    Wall,
    /// The handle of a circuit breaker with a flag that turns green.
    Breaker,
}

impl SwitchKind {
    /// All kinds in display order.
    pub const ALL: [Self; 6] = [
        Self::Rocker,
        Self::Lever,
        Self::Push,
        Self::Slide,
        Self::Wall,
        Self::Breaker,
    ];

    /// Human-readable name.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Rocker => "Rocker",
            Self::Lever => "Lever",
            Self::Push => "Push",
            Self::Slide => "Slide",
            Self::Wall => "Wall",
            Self::Breaker => "Breaker",
        }
    }

    /// Width and height as a part of its size.
    const fn proportions(self) -> (f32, f32) {
        match self {
            Self::Rocker => (0.66, 1.0),
            Self::Lever => (0.9, 1.44),
            Self::Push => (1.0, 1.0),
            Self::Slide => (1.16, 0.6),
            Self::Wall => (0.8, 1.2),
            Self::Breaker => (0.6, 1.24),
        }
    }

    /// How far the moving part travels as a part of its size.
    const fn travel(self) -> f32 {
        match self {
            Self::Slide => 0.5,
            Self::Lever => 0.6,
            _ => 0.4,
        }
    }
}

/// A switch modelled like the real thing. Click it, or drag its handle over: it leans under
/// the finger first and then snaps to the other side.
///
/// Without an action it keeps its own state.
#[derive(Debug, Clone)]
pub struct HardwareSwitch<'a> {
    label: Cow<'a, str>,
    on: bool,
    kind: SwitchKind,
    finish: DeviceFinish,
    size: f32,
    lamp: bool,
    marks: Option<(Cow<'a, str>, Cow<'a, str>)>,
    hide_label: bool,
    stiffness: f32,
    tilt: DeviceTilt,
    disabled: bool,
    on_click: Option<ActionId>,
    style: HardwareStyle,
}

impl<'a> HardwareSwitch<'a> {
    /// Creates a switch with a label under it.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, on: bool) -> Self {
        Self {
            label: label.into(),
            on,
            kind: SwitchKind::default(),
            finish: DeviceFinish::default(),
            size: 88.0,
            lamp: true,
            marks: None,
            hide_label: false,
            stiffness: 0.5,
            tilt: DeviceTilt::default(),
            disabled: false,
            on_click: None,
            style: HardwareStyle::default(),
        }
    }

    /// Sets the shape.
    #[must_use]
    pub fn kind(mut self, kind: SwitchKind) -> Self {
        self.kind = kind;
        self
    }

    /// Sets the metal of its metal parts.
    #[must_use]
    pub fn finish(mut self, finish: DeviceFinish) -> Self {
        self.finish = finish;
        self
    }

    /// Sets how large it is in logical pixels. A rocker is this high.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.clamp(24.0, 480.0);
        self
    }

    /// Lights it up while it is on (default).
    #[must_use]
    pub fn lamp(mut self, lamp: bool) -> Self {
        self.lamp = lamp;
        self
    }

    /// Prints words for on and off next to it, such as `"ARM"` and `"SAFE"`.
    #[must_use]
    pub fn marks(mut self, on: impl Into<Cow<'a, str>>, off: impl Into<Cow<'a, str>>) -> Self {
        self.marks = Some((on.into(), off.into()));
        self
    }

    /// Keeps the label for assistive technology but does not draw it.
    #[must_use]
    pub fn hide_label(mut self, hide: bool) -> Self {
        self.hide_label = hide;
        self
    }

    /// Sets how hard it snaps, from `0.0` (soft and slow) to `1.0` (stiff and quick).
    #[must_use]
    pub fn stiffness(mut self, stiffness: f32) -> Self {
        self.stiffness = stiffness.clamp(0.0, 1.0);
        self
    }

    /// Sets the side it is seen from.
    #[must_use]
    pub fn tilt(mut self, tilt: DeviceTilt) -> Self {
        self.tilt = tilt;
        self
    }

    /// Fades it and stops it from switching.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Attaches the action that switches it over.
    #[must_use]
    pub fn on_click(mut self, action: impl Into<Action>) -> Self {
        self.on_click = Some(action.into().id());
        self
    }

    /// Overrides its colours.
    #[must_use]
    pub fn style(mut self, style: HardwareStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the switch into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let seed = ("hardware-switch", &*self.label, self.kind.label());
        if self.disabled {
            self.on_click = None;
        } else {
            crate::auto::bool_opt(arena, &mut self.on_click, &mut self.on, seed);
        }
        let key = self.on_click.unwrap_or_else(|| {
            let mut h = DefaultHasher::new();
            seed.hash(&mut h);
            h.finish()
        }) ^ 0x5A1C_0000_0000_0000;

        let on = self.position(arena, key);
        let lit = arena.animate_spring_with(
            key ^ 0xB5,
            if self.on && self.lamp { 1.0 } else { 0.0 },
            tuned(0.22, 1.0),
        );
        let s = resolve_hardware_style(theme, self.style);
        let (w, h) = self.kind.proportions();
        let (w, h) = (w * self.size, h * self.size);
        let view = view(arena, key, self.tilt, self.on_click, false);
        let body = Body {
            kind: self.kind,
            w,
            h,
            s: self.size,
            view,
            on,
            lit: lit.clamp(0.0, 1.0),
            held: held(arena, key, self.on_click),
            plastic: Material::painted(s.plastic),
            metal: s.metal(self.finish),
            glow: s.glow,
            dark: theme.is_dark(),
        };
        let parts = paint(arena, &body);
        let mut node = div()
            .w(w)
            .h(h)
            .shrink_0()
            .track_bounds(key)
            .children(parts)
            .accessible(
                Accessible::new(AccessRole::Switch, &*self.label)
                    .checked(self.on)
                    .disabled(self.disabled),
            );
        node = match self.on_click {
            Some(act) => node
                .cursor(CursorStyle::Pointer)
                .on_click(Action::from_id(act)),
            None => node.opacity(0.5),
        };
        let mut middle = node.build(arena);

        if let Some((on_word, off_word)) = &self.marks {
            let size = theme.type_scale.caption;
            let mut word = |word: &str, is: bool| {
                let color = if is == self.on { s.text } else { s.mark };
                text_medium(arena, word, color, size)
            };
            let (on_word, off_word) = (word(on_word, true), word(off_word, false));
            let row = self.kind == SwitchKind::Slide;
            let kids = if row {
                [off_word, middle, on_word]
            } else {
                [on_word, middle, off_word]
            };
            let around = if row { div().row() } else { div().col() };
            middle = around.items_center().gap(6.0).children(kids).build(arena);
        }
        if self.label.is_empty() || self.hide_label {
            return middle;
        }
        let label = text_medium(arena, &*self.label, s.text, theme.type_scale.small);
        div()
            .col()
            .shrink_0()
            .items_center()
            .gap(theme.space.sm)
            .child(middle)
            .child(label)
            .build(arena)
    }

    /// Where the moving part stands, `0.0` off and `1.0` on. It passes both a little.
    fn position(&self, arena: &mut UiArena, key: u64) -> f32 {
        let home = if self.on { 1.0 } else { 0.0 };
        let away = 1.0 - 2.0 * home;
        let snap = tuned(0.42 - 0.24 * self.stiffness, 0.52);
        let (mut to, mut spring) = (home, snap);
        if let Some(act) = self.on_click
            && let Some(hold) = arena.slide_press(Action::from_id(act))
        {
            // It gives a little before it goes over.
            to = home + away * 0.14;
            spring = tuned(0.16, 0.9);
            let by = if self.kind == SwitchKind::Slide {
                hold.pos.0 - hold.start.0
            } else {
                hold.start.1 - hold.pos.1
            };
            if self.kind != SwitchKind::Push && by.abs() >= DRAG_SLOP {
                let travel = self.kind.travel() * self.size;
                let at = home + by / travel;
                to = elastic(at, 0.0, 1.0, travel, travel * 0.12);
                let over = (at > 0.5) != self.on;
                arena.slide_release(Action::from_id(act), over.then_some(act));
            }
        }
        arena.animate_spring_with(key ^ 0xB4, to, spring)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_builds_and_switches_itself() {
        let theme = EayTheme::light();
        let mut arena = UiArena::default();
        for kind in SwitchKind::ALL {
            for on in [false, true] {
                let switch = HardwareSwitch::new("", on).kind(kind);
                let id = switch.build(&mut arena, &theme);
                assert!(arena.nodes[id].on_click.is_some());
                assert!(!arena.nodes[id].children.is_empty());
            }
        }
        let off = HardwareSwitch::new("", true).disabled(true);
        let id = off.build(&mut arena, &theme);
        assert!(arena.nodes[id].on_click.is_none());
    }

    #[test]
    fn colours_come_from_the_theme_unless_overridden() {
        let theme = EayTheme::dark();
        let plain = resolve_hardware_style(&theme, HardwareStyle::default());
        assert_ne!(plain.glow, theme.colors.accent, "a white lamp");
        assert_eq!(plain.paint, None);
        let red = HardwareStyle {
            body: Some(theme.colors.danger),
            ..Default::default()
        };
        let painted = resolve_hardware_style(&theme, red);
        assert_eq!(painted.plastic, theme.colors.danger);
        assert_eq!(painted.paint, Some(theme.colors.danger));
    }
}
