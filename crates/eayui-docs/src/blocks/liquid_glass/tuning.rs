//! Liquid-glass tuning shared by the `glass-01` block and the glass-mode
//! Overview: sliders scale every liquid-glass surface at once (applied after
//! the scene is built, so widgets keep using their plain presets). Values
//! persist in `localStorage`.

use eayui_components::{Button, ButtonVariant, ControlSize, IconKind, LiquidGlass, Slider};
use eayui_core::{
    EayTheme, NodeId, UiArena, auto_drag_action, auto_toggle_action, div, text, text_semibold,
};

const K: u64 = 0x6C51_0040;
const OPEN: u64 = K;
const LIGHT: u64 = K + 1;
pub(crate) const RESET: u64 = K + 2;
pub(crate) const SLIDER: u64 = K + 0x10;
const LAST_RESET: u64 = 0x6C51_F000_0000_0040;
/// `localStorage` key: six multipliers then the light flag, comma separated.
const PREF_KEY: &str = "eayui.glass-tune.v1";

/// `(label, min, max, default)` multipliers, in [`Tune::apply`] order.
pub(crate) const KNOBS: [(&str, f32, f32, f32); 6] = [
    ("Refraction", 0.0, 2.5, 1.0),
    ("Edge depth", 0.3, 2.5, 1.0),
    ("Dispersion", 0.0, 5.0, 1.0),
    ("Blur", 0.0, 3.0, 1.0),
    ("Rim light", 0.0, 2.0, 1.0),
    ("Saturation", 0.5, 1.6, 1.0),
];

/// Four optical glass presets `(name, base material, multiplier overrides)` for the floating studio.
pub(crate) const GLASS_PRESETS: [(&str, LiquidGlass, [f32; 6]); 4] = [
    (
        "Regular",
        LiquidGlass::REGULAR,
        [1.0, 1.0, 1.0, 1.0, 1.0, 1.0],
    ),
    (
        "Clear",
        LiquidGlass::CLEAR,
        [0.85, 0.75, 0.6, 0.45, 0.9, 1.05],
    ),
    (
        "Thick",
        LiquidGlass::THICK,
        [1.35, 1.45, 1.4, 1.65, 1.25, 1.15],
    ),
    ("Lens", LiquidGlass::LENS, [2.1, 1.8, 3.0, 0.65, 1.65, 1.35]),
];

fn ratio_of(i: usize) -> f32 {
    let (_, min, max, def) = KNOBS[i];
    (def - min) / (max - min)
}

/// Current tuning read from the panel's auto-state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Tune {
    k: [f32; 6],
    light: bool,
}

impl Default for Tune {
    fn default() -> Self {
        Self {
            k: [1.0; 6],
            light: false,
        }
    }
}

/// Tuning saved by an earlier visit, loaded once.
fn saved() -> Option<Tune> {
    static SAVED: std::sync::OnceLock<Option<Tune>> = std::sync::OnceLock::new();
    *SAVED.get_or_init(|| {
        crate::browser_interop::load_pref(PREF_KEY).and_then(|raw| Tune::decode(&raw))
    })
}

/// Writes `tune` to storage when it differs from the last write.
fn persist(tune: Tune) {
    static LAST: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    let enc = tune.encode();
    if let Ok(mut last) = LAST.lock()
        && *last != enc
    {
        // The first read just mirrors what is stored; skip that write.
        if !last.is_empty() || saved() != Some(tune) {
            crate::browser_interop::save_pref(PREF_KEY, &enc);
        }
        *last = enc;
    }
}

impl Tune {
    fn encode(self) -> String {
        let mut out: Vec<String> = self.k.iter().map(|v| format!("{v:.3}")).collect();
        out.push(if self.light { "1" } else { "0" }.into());
        out.join(",")
    }

    fn decode(raw: &str) -> Option<Self> {
        let parts: Vec<&str> = raw.trim().split(',').collect();
        if parts.len() != 7 {
            return None;
        }
        let mut k = [1.0; 6];
        for (i, &(_, min, max, _)) in KNOBS.iter().enumerate() {
            k[i] = parts[i].parse::<f32>().ok()?.clamp(min, max);
        }
        Some(Self {
            k,
            light: parts[6] == "1",
        })
    }

    pub(crate) fn read(arena: &mut UiArena) -> Self {
        // A Reset click flips RESET; snap every slider back to its default.
        let flip = arena.auto_bool(RESET, false);
        let flip_f = if flip { 1.0 } else { 0.0 };
        if arena.auto_f32(LAST_RESET, flip_f) != flip_f {
            arena.set_auto_f32(LAST_RESET, flip_f);
            for i in 0..KNOBS.len() {
                arena.set_auto_ratio(SLIDER + i as u64, ratio_of(i));
            }
        }
        let init = saved();
        let mut k = [1.0; 6];
        for (i, &(_, min, max, _)) in KNOBS.iter().enumerate() {
            let start = init.map_or(ratio_of(i), |t| (t.k[i] - min) / (max - min));
            k[i] = min + arena.auto_ratio(SLIDER + i as u64, start) * (max - min);
        }
        let tune = Self {
            k,
            light: arena.auto_bool(LIGHT, init.is_some_and(|t| t.light)),
        };
        persist(tune);
        tune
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
            if let Some(g) = n.style.liquid_glass {
                n.style.liquid_glass = Some(self.tuned(g, set_dark));
            }
        }
    }

    /// Returns the six live multiplier values in [`KNOBS`] order.
    #[must_use]
    pub(crate) const fn multipliers(self) -> [f32; 6] {
        self.k
    }

    /// Writes six multiplier values into the arena auto-state sliders and persists them.
    pub(crate) fn write_multipliers(arena: &mut UiArena, k: [f32; 6]) {
        for (i, &(_, min, max, _)) in KNOBS.iter().enumerate() {
            let clamped = k[i].clamp(min, max);
            let ratio = ((clamped - min) / (max - min)).clamp(0.0, 1.0);
            arena.set_auto_ratio(SLIDER + i as u64, ratio);
        }
        let tune = Self {
            k,
            light: arena.auto_bool(LIGHT, false),
        };
        persist(tune);
    }

    /// Compact URL-safe encoding (`1.00,1.00,1.00,1.00,1.00,1.00`) for shareable links.
    #[must_use]
    pub(crate) fn encode_compact(self) -> String {
        self.k
            .iter()
            .map(|v| format!("{v:.2}"))
            .collect::<Vec<_>>()
            .join(",")
    }

    /// Parses six comma-separated multipliers from a shareable URL query parameter.
    #[must_use]
    pub(crate) fn decode_compact(raw: &str) -> Option<[f32; 6]> {
        let parts: Vec<&str> = raw.trim().split(',').collect();
        if parts.len() != 6 {
            return None;
        }
        let mut out = [1.0; 6];
        for (i, &(_, min, max, _)) in KNOBS.iter().enumerate() {
            out[i] = parts[i].parse::<f32>().ok()?.clamp(min, max);
        }
        Some(out)
    }
}

/// "Adjust glass" toggle button plus, when open, the slider panel.
pub(super) fn tuning_bar(arena: &mut UiArena, theme: &EayTheme, tune: Tune) -> NodeId {
    let c = &theme.colors;
    let open = arena.auto_bool(OPEN, false);
    let toggle = Button::new(if open {
        "Hide glass settings"
    } else {
        "Adjust glass"
    })
    .leading_icon(IconKind::Sliders)
    .variant(if open {
        ButtonVariant::Primary
    } else {
        ButtonVariant::Outline
    })
    .size(ControlSize::Sm)
    .on_click(eayui_core::Action::from_id(auto_toggle_action(OPEN)))
    .build(arena, theme);
    let hint = text(
        arena,
        "Tune refraction, dispersion, blur and rim for every glass surface below.",
        c.text_muted,
        12.0,
    );
    let head = div()
        .row()
        .wrap()
        .w_full()
        .items_center()
        .gap(12.0)
        .children([toggle, hint])
        .build(arena);
    if !open {
        return head;
    }
    let knobs: Vec<NodeId> = KNOBS
        .iter()
        .enumerate()
        .map(|(i, &(name, min, max, _))| {
            Slider::new(tune.k[i], min, max)
                .label(name)
                .width(200.0)
                .on_change(eayui_core::Action::from_id(auto_drag_action(
                    SLIDER + i as u64,
                )))
                .build(arena, theme)
        })
        .collect();
    let light = Button::new(if tune.light {
        "Light glass"
    } else {
        "Dark glass"
    })
    .variant(ButtonVariant::Secondary)
    .size(ControlSize::Sm)
    .on_click(eayui_core::Action::from_id(auto_toggle_action(LIGHT)))
    .build(arena, theme);
    let reset = Button::new("Reset")
        .variant(ButtonVariant::Ghost)
        .size(ControlSize::Sm)
        .on_click(eayui_core::Action::from_id(auto_toggle_action(RESET)))
        .build(arena, theme);
    let title = text_semibold(arena, "Glass settings", c.text, 13.0);
    let actions = div().row().gap(8.0).children([light, reset]).build(arena);
    let top = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .children([title, actions])
        .build(arena);
    let grid = div()
        .row()
        .wrap()
        .w_full()
        .gap(20.0)
        .children(knobs)
        .build(arena);
    let panel = div()
        .col()
        .w_full()
        .p(16.0)
        .gap(14.0)
        .rounded(theme.radius.lg)
        .bg(c.surface)
        .border(1.0, c.border)
        .children([top, grid])
        .build(arena);
    div()
        .col()
        .w_full()
        .gap(10.0)
        .children([head, panel])
        .build(arena)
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
    let title = text_semibold(arena, "Liquid glass", c.text, 15.0);
    let reset = Button::new("Reset")
        .variant(ButtonVariant::Ghost)
        .size(ControlSize::Sm)
        .on_click(eayui_core::Action::from_id(auto_toggle_action(RESET)))
        .build(arena, theme);
    let top = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .children([title, reset])
        .build(arena);
    let hint = text(
        arena,
        "Tunes every glass card and the floating appbar. Saved in this browser.",
        c.text_muted,
        12.5,
    );
    let mut out = vec![top, hint];
    out.extend(KNOBS.iter().enumerate().map(|(i, &(name, min, max, _))| {
        Slider::new(tune.k[i], min, max)
            .label(name)
            .width(width)
            .on_change(eayui_core::Action::from_id(auto_drag_action(
                SLIDER + i as u64,
            )))
            .build(arena, theme)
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
        let t = Tune::read(&mut arena);
        assert!(t.k.iter().all(|&v| (v - 1.0).abs() < 1e-4));
        arena.set_auto_ratio(SLIDER, 1.0);
        let t = Tune::read(&mut arena);
        assert!((t.k[0] - 2.5).abs() < 1e-4);
        let start = arena.nodes.len();
        mk().liquid_glass(LiquidGlass::REGULAR).build(&mut arena);
        let end = arena.nodes.len();
        t.apply(&mut arena, start..end, true);
        let g = arena.nodes[start].style.liquid_glass.expect("glass");
        assert!((g.refraction - LiquidGlass::REGULAR.refraction * 2.5).abs() < 1e-3);
        assert!(arena.auto_state_action(auto_toggle_action(RESET)));
        assert!((Tune::read(&mut arena).k[0] - 1.0).abs() < 1e-4);
    }

    #[test]
    fn tune_should_round_trip_through_storage_string() {
        let t = Tune {
            k: [2.0, 0.5, 0.0, 1.5, 1.0, 1.2],
            light: true,
        };
        assert_eq!(Tune::decode(&t.encode()), Some(t));
        assert_eq!(Tune::decode("garbage"), None);
        // Out-of-range values are clamped, not rejected.
        assert_eq!(Tune::decode("9,1,1,1,1,1,0").map(|t| t.k[0]), Some(2.5));
    }
}
