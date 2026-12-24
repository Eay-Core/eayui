//! "Examples & Variants" of `GlassPanel` that go beyond panels: glass
//! controls, rotated glass, and the reduce-transparency switch.

use crate::DocsApp;
use eayui_components::{
    BottomNavItem, ControlSize, FabDialItem, FloatingActionButton, FloatingTabBar, GlassPanel,
    IconKind, SegmentOption, SegmentedControl, Slider, Switch,
};
use eayui_core::{
    AUTO_ACTION, Action, EayTheme, LiquidGlass, NodeId, UiArena, auto_toggle_action, div,
    text_semibold,
};

/// Auto-state key of the docs-wide "reduce transparency" switch.
pub(crate) const REDUCE_TRANSPARENCY_KEY: u64 = 0x4D46_0201;

/// A stage with the glass backdrop and `content` centred on it.
fn glass_stage(arena: &mut UiArena, theme: &EayTheme, height: f32, content: NodeId) -> NodeId {
    let backdrop = crate::previews::glass_backdrop(arena, theme);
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

fn tab_bar() -> FloatingTabBar {
    let tab = |label: &str, icon| BottomNavItem::new(label, icon, Action::from_id(AUTO_ACTION));
    FloatingTabBar::new(
        [
            tab("Home", IconKind::Home),
            tab("Search", IconKind::Search),
            tab("Inbox", IconKind::Inbox).badge("3"),
            tab("You", IconKind::User),
        ],
        0,
    )
}

/// The glass tab bar over content; also the live preview of its page.
pub(crate) fn tab_bar_stage(arena: &mut UiArena, theme: &EayTheme) -> NodeId {
    let bar = tab_bar().glass(true).build(arena, theme);
    glass_stage(arena, theme, 200.0, bar)
}

impl DocsApp {
    pub(super) fn examples_floating_tab_bar(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let solid = tab_bar().build(arena, &self.theme);
        let glass = tab_bar_stage(arena, &self.theme);
        vec![
            self.example_frame(
                arena,
                "Drag the selection",
                "Hold a tab and move sideways: the selection lifts, follows the pointer and lands on the tab you let go over. A tap works as usual.",
                solid,
            ),
            self.example_frame(
                arena,
                "Liquid glass",
                "`.glass(true)`: the held selection is a clear blob over the labels. The bar turns light or dark with what is behind it.",
                glass,
            ),
        ]
    }

    /// Speed Dial whose actions split off the button.
    pub(super) fn example_glass_fab(&self, arena: &mut UiArena) -> NodeId {
        let msg = |m| crate::Msg::Demo(crate::DemoMsg::Ac(m));
        let fab = FloatingActionButton::new(IconKind::Plus, msg(crate::AcMsg::FabClick))
            .glass(true)
            .speed_dial(
                self.preview.app_chrome.fab_dial_open,
                [
                    FabDialItem::new("Photo", IconKind::Image, msg(crate::AcMsg::FabDial(0))),
                    FabDialItem::new("File", IconKind::File, msg(crate::AcMsg::FabDial(1))),
                    FabDialItem::new("Link", IconKind::Link, msg(crate::AcMsg::FabDial(2))),
                ],
            )
            .build(arena, &self.theme);
        let corner = div()
            .col()
            .h(220.0)
            .items_end()
            .justify_end()
            .child(fab)
            .build(arena);
        let stage = glass_stage(arena, &self.theme, 260.0, corner);
        self.example_frame(
            arena,
            "Liquid glass",
            "`.glass(true)`: the actions leave the button as drops of the same glass and run back into it. Build your own with `.glass_group(glass, fuse)` and `.glass_drop(tint)`.",
            stage,
        )
    }

    pub(super) fn examples_glass_controls(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let segmented = SegmentedControl::new(
            [
                SegmentOption::new("Day", Action::from_id(AUTO_ACTION)),
                SegmentOption::new("Week", Action::from_id(AUTO_ACTION)),
                SegmentOption::new("Month", Action::from_id(AUTO_ACTION)),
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
        let controls = glass_stage(arena, t, 220.0, controls);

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
        let chips = glass_stage(arena, t, 200.0, chips);

        let reduced = arena.auto_bool(REDUCE_TRANSPARENCY_KEY, arena.prefers_reduced_transparency);
        let toggle = Switch::new("Reduce transparency", reduced)
            .description("Applies to this whole site, chrome included.")
            .on_click(Action::from_id(auto_toggle_action(REDUCE_TRANSPARENCY_KEY)))
            .build(arena, t);
        let toggle = div().w(360.0).child(toggle).build(arena);

        vec![
            self.example_frame(
                arena,
                "Glass controls",
                "`SegmentedControl::glass(true)` frosts the strip and slides a clear thumb that swells while held and can be dragged. `Switch::glass(true)` and `Slider::glass(true)` turn the knob into a `LENS` while it is held: press the switch or drag the slider.",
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
