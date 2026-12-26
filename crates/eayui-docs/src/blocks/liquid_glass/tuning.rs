//! Liquid-glass tuning shared by the `glass-01` block and the glass-mode
//! Overview: sliders scale every liquid-glass surface at once (applied after
//! the scene is built, so widgets keep using their plain presets).

use eayui_components::{Button, ButtonVariant, ControlSize, IconKind, LiquidGlass, Slider, ui};
use eayui_core::{EayTheme, NodeId, UiArena, auto_drag_action, auto_toggle_action};

const K: u64 = 0x6C51_0040;
const OPEN: u64 = K;
pub(super) const LIGHT: u64 = K + 1;
pub(crate) const RESET: u64 = K + 2;
pub(crate) const SLIDER: u64 = K + 0x10;
const LAST_RESET: u64 = 0x6C51_F000_0000_0040;
/// `(label, min, max, default)` multipliers, in [`Tune::apply`] order.
pub(crate) const KNOBS: [(&str, f32, f32, f32); 6] = [
    ("Refraction", 0.0, 2.5, 1.8),
    ("Edge depth", 0.3, 2.5, 2.5),
    ("Dispersion", 0.0, 5.0, 3.1),
    ("Blur", 0.0, 3.0, 0.44),
    ("Rim light", 0.0, 2.0, 0.0),
    ("Saturation", 0.5, 1.6, 0.84),
];

/// Four looks for the floating studio `(name, multipliers)`.
pub(crate) const GLASS_PRESETS: [(&str, [f32; 6]); 4] = [
    ("Regular", [1.0; 6]),
    ("Clear", [0.85, 0.75, 0.6, 0.45, 0.9, 1.05]),
    ("Thick", [1.35, 1.45, 1.4, 1.65, 1.25, 1.15]),
    // The one glass mode starts with; the same values as in [`KNOBS`].
    ("Lens", [1.8, 2.5, 3.1, 0.44, 0.0, 0.84]),
];

fn ratio_of(i: usize) -> f32 {
    let (_, min, max, def) = KNOBS[i];
    (def - min) / (max - min)
}

/// Current tuning read from the panel's auto-state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Tune {
    pub(super) k: [f32; 6],
    pub(super) light: bool,
}

impl Default for Tune {
    fn default() -> Self {
        Self {
            k: KNOBS.map(|(_, _, _, start)| start),
            light: false,
        }
    }
}

impl Tune {
    /// What the sliders of the panel say; they start at `init`.
    pub(super) fn from_panel(arena: &mut UiArena, init: Self) -> Self {
        // A Reset click flips RESET; snap every slider back to its default.
        let flip = arena.auto_bool(RESET, false);
        let flip_f = if flip { 1.0 } else { 0.0 };
        if arena.auto_f32(LAST_RESET, flip_f) != flip_f {
            arena.set_auto_f32(LAST_RESET, flip_f);
            for i in 0..KNOBS.len() {
                arena.set_auto_ratio(SLIDER + i as u64, ratio_of(i));
            }
        }
        let mut k = [1.0; 6];
        for (i, &(_, min, max, _)) in KNOBS.iter().enumerate() {
            let start = (init.k[i] - min) / (max - min);
            k[i] = min + arena.auto_ratio(SLIDER + i as u64, start) * (max - min);
        }
        let light = arena.auto_bool(LIGHT, init.light);
        Self { k, light }
    }

    /// Applies the active tuning multipliers to a single [`LiquidGlass`] surface.
    pub(crate) fn tuned(self, mut g: LiquidGlass, set_dark: bool) -> LiquidGlass {
        g.refraction *= self.k[0];
        g.outer_refraction *= self.k[0];
        g.depth *= self.k[1];
        g.dispersion *= self.k[2];
        g.blur *= self.k[3];
        g.rim *= self.k[4];
        g.saturation *= self.k[5];
        if set_dark {
            g.dark = !self.light;
        }
        g
    }

    /// Re-tunes every glass node built in `nodes` (an arena index range).
    /// `set_dark` also applies the light/dark glass switch (block only; the
    /// Overview follows the theme).
    pub(crate) fn apply(self, arena: &mut UiArena, nodes: std::ops::Range<usize>, set_dark: bool) {
        for n in &mut arena.nodes[nodes] {
            if let Some(g) = n.style.liquid_glass.as_deref_mut() {
                *g = self.tuned(*g, set_dark);
            }
        }
    }

    /// Returns the six live multiplier values in [`KNOBS`] order.
    #[must_use]
    pub(crate) const fn multipliers(self) -> [f32; 6] {
        self.k
    }
}

/// "Adjust glass" toggle button plus, when open, the slider panel.
pub(super) fn tuning_bar(arena: &mut UiArena, theme: &EayTheme, tune: Tune) -> NodeId {
    let c = &theme.colors;
    let open = arena.auto_bool(OPEN, false);
    let head = ui!(arena, theme =>
        Row(
            wrap,
            w_full,
            items_center,
            gap: 12.0,
            children: [
                Button(
                    if open { "Hide glass settings" } else { "Adjust glass" },
                    leading_icon: IconKind::Sliders,
                    variant: if open { ButtonVariant::Primary } else { ButtonVariant::Outline },
                    size: ControlSize::Sm,
                    on_click: eayui_core::Action::from_id(auto_toggle_action(OPEN)),
                ),
                Text(
                    "Tune refraction, dispersion, blur and rim for every glass surface below.",
                    color: c.text_muted,
                    size: 12.0,
                ),
            ],
        )
    );
    if !open {
        return head;
    }
    ui!(arena, theme =>
        Column(
            w_full,
            gap: 10.0,
            children: [
                head,
                Column(
                    w_full,
                    p: 16.0,
                    gap: 14.0,
                    rounded: theme.radius.lg,
                    bg: c.surface,
                    border: (1.0, c.border),
                    children: [
                        Row(
                            w_full,
                            items_center,
                            justify_between,
                            children: [
                                Text("Glass settings", color: c.text, size: 13.0, weight: SemiBold),
                                Row(
                                    gap: 8.0,
                                    children: [
                                        Button(
                                            if tune.light { "Light glass" } else { "Dark glass" },
                                            variant: ButtonVariant::Secondary,
                                            size: ControlSize::Sm,
                                            on_click: eayui_core::Action::from_id(auto_toggle_action(
                                                LIGHT,
                                            )),
                                        ),
                                        Button(
                                            "Reset",
                                            variant: ButtonVariant::Ghost,
                                            size: ControlSize::Sm,
                                            on_click: eayui_core::Action::from_id(auto_toggle_action(
                                                RESET,
                                            )),
                                        ),
                                    ],
                                ),
                            ],
                        ),
                        Row(
                            wrap,
                            w_full,
                            gap: 20.0,
                            children: [
                                for (i, &(name, min, max, _)) in KNOBS.iter().enumerate() {
                                    Slider(
                                        tune.k[i],
                                        min,
                                        max,
                                        label: name,
                                        width: 200.0,
                                        on_change: eayui_core::Action::from_id(auto_drag_action(
                                            SLIDER + i as u64,
                                        )),
                                    )
                                }
                            ],
                        ),
                    ],
                ),
            ],
        )
    )
}

/// Body of the glass-mode Overview bento card: title, Reset, and one
/// full-width slider per knob.
pub(crate) fn tuning_card_body(
    arena: &mut UiArena,
    theme: &EayTheme,
    tune: Tune,
    width: f32,
) -> Vec<NodeId> {
    let c = &theme.colors;
    let top = ui!(arena, theme =>
        Row(
            w_full,
            items_center,
            justify_between,
            children: [
                Text("Liquid glass", color: c.text, size: 15.0, weight: SemiBold),
                Button(
                    "Reset",
                    variant: ButtonVariant::Ghost,
                    size: ControlSize::Sm,
                    on_click: eayui_core::Action::from_id(auto_toggle_action(RESET)),
                ),
            ],
        )
    );
    let hint = ui!(arena, theme =>
        Text(
            "Tunes every glass card and the floating appbar. Saved in this browser.",
            color: c.text_muted,
            size: 12.5,
        )
    );
    let mut out = vec![top, hint];
    out.extend(KNOBS.iter().enumerate().map(|(i, &(name, min, max, _))| {
        ui!(arena, theme =>
            Slider(
                tune.k[i],
                min,
                max,
                label: name,
                width: width,
                on_change: eayui_core::Action::from_id(auto_drag_action(SLIDER + i as u64)),
            )
        )
    }));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use eayui_core::div as mk;

    #[test]
    fn tune_should_scale_glass_and_reset_to_defaults() {
        let mut arena = UiArena::default();
        let t = Tune::from_panel(&mut arena, Tune::default());
        assert!((0..6).all(|i| (t.k[i] - KNOBS[i].3).abs() < 1e-4));
        arena.set_auto_ratio(SLIDER, 1.0);
        let t = Tune::from_panel(&mut arena, Tune::default());
        assert!((t.k[0] - 2.5).abs() < 1e-4);
        let start = arena.nodes.len();
        mk().liquid_glass(LiquidGlass::REGULAR).build(&mut arena);
        let end = arena.nodes.len();
        t.apply(&mut arena, start..end, true);
        let g = arena.nodes[start]
            .style
            .liquid_glass
            .as_deref()
            .expect("glass");
        assert!((g.refraction - LiquidGlass::REGULAR.refraction * 2.5).abs() < 1e-3);
        assert!(arena.auto_state_action(auto_toggle_action(RESET)));
        assert!((Tune::from_panel(&mut arena, Tune::default()).k[0] - KNOBS[0].3).abs() < 1e-4);
    }
}
