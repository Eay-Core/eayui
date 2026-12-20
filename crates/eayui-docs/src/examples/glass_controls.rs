//! "Examples & Variants" of `GlassPanel` that go beyond panels: glass
//! controls, rotated glass, and the reduce-transparency switch.

use crate::DocsApp;
use eayui_components::{ControlSize, GlassPanel, SegmentOption, SegmentedControl, Slider, Switch};
use eayui_core::{
    AUTO_ACTION, LiquidGlass, NodeId, UiArena, auto_toggle_action, div, text_semibold,
};

/// Auto-state key of the docs-wide "reduce transparency" switch.
pub(crate) const REDUCE_TRANSPARENCY_KEY: u64 = 0x4D46_0201;

impl DocsApp {
    /// A stage with the glass backdrop and `content` centred on it.
    fn glass_stage(&self, arena: &mut UiArena, height: f32, content: NodeId) -> NodeId {
        let backdrop = crate::previews::glass_backdrop(arena, &self.theme);
        let front = div()
            .absolute()
            .inset_all(0.0)
            .row()
            .items_center()
            .justify_center()
            .child(content)
            .build(arena);
        div()
            .w(520.0)
            .h(height)
            .rounded(16.0)
            .clip()
            .children([backdrop, front])
            .build(arena)
    }

    pub(super) fn examples_glass_controls(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let segmented = SegmentedControl::new(
            [
                SegmentOption::new("Day", eayui_core::Action::from_id(AUTO_ACTION)),
                SegmentOption::new("Week", eayui_core::Action::from_id(AUTO_ACTION)),
                SegmentOption::new("Month", eayui_core::Action::from_id(AUTO_ACTION)),
            ],
            1,
        )
        .glass(true)
        .build(arena, t);
        let switch = Switch::new("", true)
            .size(ControlSize::Lg)
            .glass(true)
            .build(arena, t);
        let slider = Slider::new(40.0, 0.0, 100.0)
            .width(180.0)
            .show_value(false)
            .size(ControlSize::Lg)
            .glass(true)
            .build(arena, t);
        let bar = div()
            .row()
            .items_center()
            .gap(t.space.lg)
            .children([switch, slider])
            .build(arena);
        let bar = GlassPanel::new(bar)
            .radius(26.0)
            .padding(14.0)
            .build(arena, t);
        let controls = div()
            .col()
            .items_center()
            .gap(t.space.lg)
            .children([segmented, bar])
            .build(arena);
        let controls = self.glass_stage(arena, 220.0, controls);

        let chip = |arena: &mut UiArena, label: &str, degrees: f32| {
            let lbl = text_semibold(arena, label, c.text, 13.0);
            div()
                .row()
                .items_center()
                .justify_center()
                .w(132.0)
                .h(56.0)
                .rounded(20.0)
                .rotate(degrees)
                .liquid_glass(LiquidGlass::REGULAR.dark(true))
                .child(lbl)
                .build(arena)
        };
        let upright = chip(arena, "Upright", 0.0);
        let turned = chip(arena, "Turned 35°", 35.0);
        let side = chip(arena, "On its side", 90.0);
        let chips = div()
            .row()
            .items_center()
            .gap(56.0)
            .children([upright, turned, side])
            .build(arena);
        let chips = self.glass_stage(arena, 200.0, chips);

        let reduced = arena.auto_bool(REDUCE_TRANSPARENCY_KEY, arena.prefers_reduced_transparency);
        let toggle = Switch::new("Reduce transparency", reduced)
            .description("Applies to this whole site, chrome included.")
            .on_click(eayui_core::Action::from_id(auto_toggle_action(
                REDUCE_TRANSPARENCY_KEY,
            )))
            .build(arena, t);
        let toggle = div().w(360.0).child(toggle).build(arena);

        vec![
            self.example_frame(
                arena,
                "Glass controls",
                "`SegmentedControl::glass(true)` frosts the strip and slides a clear thumb that swells while pressed. `Switch::glass(true)` and `Slider::glass(true)` turn the knob into a `LENS` while it is held: press the switch or drag the slider.",
                controls,
            ),
            self.example_frame(
                arena,
                "Rotated glass",
                "Glass follows `.rotate(..)`: the edge bends the backdrop along the turned outline, and the rim is still lit from the top of the screen.",
                chips,
            ),
            self.example_frame(
                arena,
                "Reduce transparency",
                "`arena.reduced_transparency = true` draws every frosted and glass surface as an opaque fill with a hairline edge. On the web it starts from the `prefers-reduced-transparency` setting.",
                toggle,
            ),
        ]
    }
}
