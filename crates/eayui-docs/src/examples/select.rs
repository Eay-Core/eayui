//! Interactive "Examples & Variants" sections for `/docs/components/select`.

use crate::DocsApp;
use eayui_components::{ControlSize, Select, SelectOption, Switch, ui};
use eayui_core::{ActionId, NodeId, UiArena};

/// Base action ID for toggling any of the 7 Select example dropdowns (`11300..11307`).
pub(crate) const ACT_SELECT_EX_TOGGLE_BASE: ActionId = 11_300;
/// Toggles `align_item_with_trigger` in the Align Item With Trigger example.
pub(crate) const ACT_SELECT_EX_ALIGN_TOGGLE: ActionId = 11_310;
/// Dismisses any open Select example dropdown.
pub(crate) const ACT_SELECT_EX_DISMISS: ActionId = 11_311;
/// Base action ID for picking an option inside Select example `slot`:
/// `ACT_SELECT_EX_PICK_BASE + slot * 16 + option_index` (`11320..11432`).
pub(crate) const ACT_SELECT_EX_PICK_BASE: ActionId = 11_320;

const TIMEZONES: [(&str, &str, &str); 14] = [
    ("North America", "Eastern Standard Time", "EST"),
    ("North America", "Central Standard Time", "CST"),
    ("North America", "Mountain Standard Time", "MST"),
    ("North America", "Pacific Standard Time", "PST"),
    ("North America", "Alaska Standard Time", "AKST"),
    ("Europe & Africa", "Greenwich Mean Time", "GMT"),
    ("Europe & Africa", "Central European Time", "CET"),
    ("Europe & Africa", "Eastern European Time", "EET"),
    ("Europe & Africa", "West Africa Time", "WAT"),
    ("Asia & Pacific", "Western Indonesia Time", "WIB"),
    ("Asia & Pacific", "Singapore Time", "SGT"),
    ("Asia & Pacific", "Japan Standard Time", "JST"),
    ("Asia & Pacific", "Australian Eastern Time", "AEST"),
    ("Asia & Pacific", "New Zealand Time", "NZST"),
];

impl DocsApp {
    /// Handles interactive actions for the Select component examples page.
    pub(crate) fn handle_select_example_action(&mut self, action_id: ActionId) -> bool {
        if (ACT_SELECT_EX_TOGGLE_BASE..ACT_SELECT_EX_TOGGLE_BASE + 7).contains(&action_id) {
            let slot = (action_id - ACT_SELECT_EX_TOGGLE_BASE) as u8;
            self.preview.select_ex_open = if self.preview.select_ex_open == Some(slot) {
                None
            } else {
                Some(slot)
            };
            self.preview.select_open = false;
            return true;
        }
        if action_id == ACT_SELECT_EX_ALIGN_TOGGLE {
            self.preview.select_ex_align = !self.preview.select_ex_align;
            return true;
        }
        if action_id == ACT_SELECT_EX_DISMISS {
            self.preview.select_ex_open = None;
            return true;
        }
        if (ACT_SELECT_EX_PICK_BASE..ACT_SELECT_EX_PICK_BASE + 7 * 16).contains(&action_id) {
            let offset = (action_id - ACT_SELECT_EX_PICK_BASE) as usize;
            let slot = offset / 16;
            let opt = offset % 16;
            if slot < self.preview.select_ex_values.len() {
                self.preview.select_ex_values[slot] = Some(opt);
                self.preview.select_ex_open = None;
                return true;
            }
        }
        false
    }

    pub(super) fn examples_select(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let open_slot = self.preview.select_ex_open;
        let vals = self.preview.select_ex_values;
        let pick = |slot: usize, idx: usize| {
            crate::Msg::Demo(crate::DemoMsg::Select(crate::SelectMsg::ExPick(
                slot * 16 + idx,
            )))
        };

        let sizes = ui!(arena, t =>
            Row(
                wrap,
                w_full,
                items_start,
                justify_center,
                gap: t.space.lg,
                children: [
                    // 1. Control Sizes & Option Details (responsive wrap, independent triggers)
                    Select(
                        [
                            SelectOption::new("us-east-1", pick(0, 0)).detail("Virginia"),
                            SelectOption::new("eu-central-1", pick(0, 1)).detail("Frankfurt"),
                            SelectOption::new("ap-southeast-1", pick(0, 2)).detail("Singapore"),
                        ],
                        vals[0],
                        label: "Deployment Region (Sm)",
                        size: ControlSize::Sm,
                        width: 230.0,
                        open: open_slot == Some(0),
                        on_toggle: crate::Msg::Demo(crate::DemoMsg::Select(
                            crate::demo_msg::SelectMsg::ExToggle(0),
                        )),
                        on_dismiss: crate::Msg::Demo(crate::DemoMsg::Select(crate::SelectMsg::ExDismiss)),
                    ),
                    Select(
                        [
                            SelectOption::new("Metal", pick(1, 0)).detail("macOS"),
                            SelectOption::new("Vulkan", pick(1, 1)).detail("Linux / Win"),
                            SelectOption::new("WebGPU", pick(1, 2)).detail("Browser"),
                        ],
                        vals[1],
                        label: "Graphics Backend (Lg)",
                        size: ControlSize::Lg,
                        width: 230.0,
                        open: open_slot == Some(1),
                        on_toggle: crate::Msg::Demo(crate::DemoMsg::Select(crate::SelectMsg::ExToggle(1))),
                        on_dismiss: crate::Msg::Demo(crate::DemoMsg::Select(crate::SelectMsg::ExDismiss)),
                    ),
                ],
            )
        );

        // 2. Align Item With Trigger
        let align_on = self.preview.select_ex_align;
        let align_body = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.md,
                children: [
                    Switch(
                        "Align item with trigger",
                        align_on,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Demo(crate::DemoMsg::Select(
                            crate::SelectMsg::ExAlignToggle,
                        )),
                    ),
                    Select(
                        [
                            SelectOption::new("Apple", pick(2, 0)),
                            SelectOption::new("Banana", pick(2, 1)),
                            SelectOption::new("Blueberry", pick(2, 2)),
                            SelectOption::new("Grapes", pick(2, 3)),
                            SelectOption::new("Pineapple", pick(2, 4)),
                        ],
                        vals[2],
                        label: "Favorite Fruit",
                        placeholder: "Select a fruit...",
                        width: 240.0,
                        align_item_with_trigger: align_on,
                        open: open_slot == Some(2),
                        on_toggle: crate::Msg::Demo(crate::DemoMsg::Select(crate::SelectMsg::ExToggle(2))),
                        on_dismiss: crate::Msg::Demo(crate::DemoMsg::Select(crate::SelectMsg::ExDismiss)),
                    ),
                    Text(
                        if align_on {
                            "align_item_with_trigger(true) · popup overlays trigger"
                        } else {
                            "align_item_with_trigger(false) · popup anchors below edge"
                        },
                        color: c.text_muted,
                        size: 11.0,
                        family: Mono,
                    ),
                ],
            )
        );

        // 3. Groups & Separators
        let grouped = ui!(arena, t =>
            Select(
                [
                    SelectOption::new("Apple", pick(3, 0)).group("Fruits"),
                    SelectOption::new("Banana", pick(3, 1)).group("Fruits"),
                    SelectOption::new("Blueberry", pick(3, 2)).group("Fruits"),
                    SelectOption::new("Grapes", pick(3, 3))
                        .group("Fruits")
                        .disabled(true)
                        .detail("Out of stock"),
                    SelectOption::new("Carrot", pick(3, 4)).group("Vegetables"),
                    SelectOption::new("Broccoli", pick(3, 5)).group("Vegetables"),
                    SelectOption::new("Spinach", pick(3, 6)).group("Vegetables"),
                ],
                vals[3],
                label: "Produce",
                placeholder: "Select produce...",
                width: 260.0,
                open: open_slot == Some(3),
                on_toggle: crate::Msg::Demo(crate::DemoMsg::Select(crate::SelectMsg::ExToggle(3))),
                on_dismiss: crate::Msg::Demo(crate::DemoMsg::Select(crate::SelectMsg::ExDismiss)),
            )
        );

        // 4. Scrollable (14 grouped timezones inside a 210px scrolling viewport)
        let tz_opts = TIMEZONES.iter().enumerate().map(|(i, &(grp, name, code))| {
            SelectOption::new(name, pick(4, i)).group(grp).detail(code)
        });
        let scrollable = ui!(arena, t =>
            Select(
                tz_opts,
                vals[4],
                label: "Timezone (14 options · scroll inside menu)",
                placeholder: "Select a timezone...",
                width: 300.0,
                max_menu_height: 210.0,
                open: open_slot == Some(4),
                on_toggle: crate::Msg::Demo(crate::DemoMsg::Select(crate::SelectMsg::ExToggle(4))),
                on_dismiss: crate::Msg::Demo(crate::DemoMsg::Select(crate::SelectMsg::ExDismiss)),
            )
        );

        let is_invalid = vals[5].is_none();

        let states = ui!(arena, t =>
            Row(
                wrap,
                w_full,
                items_start,
                justify_center,
                gap: t.space.lg,
                children: [
                    // 5. Disabled & Invalid (clean responsive 2-item wrap, never clips)
                    Select(
                        [SelectOption::new(
                            "Production (Locked)",
                            crate::Msg::Demo(crate::DemoMsg::Select(crate::SelectMsg::ExDismiss)),
                        )],
                        Some(0),
                        label: "Environment",
                        width: 230.0,
                        disabled: true,
                    ),
                    Select(
                        [
                            SelectOption::new("Apple", pick(5, 0)),
                            SelectOption::new("Banana", pick(5, 1)),
                            SelectOption::new("Orange", pick(5, 2)),
                        ],
                        vals[5],
                        label: "Fruit (Required)",
                        placeholder: "Select a fruit...",
                        width: 230.0,
                        invalid: is_invalid,
                        error_message: "Please select a fruit.",
                        open: open_slot == Some(5),
                        on_toggle: crate::Msg::Demo(crate::DemoMsg::Select(crate::SelectMsg::ExToggle(5))),
                        on_dismiss: crate::Msg::Demo(crate::DemoMsg::Select(crate::SelectMsg::ExDismiss)),
                    ),
                ],
            )
        );
        let rtl_body = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.xs,
                children: [
                    // 6. RTL
                    Select(
                        [
                            SelectOption::new("Light", pick(6, 0)).detail("Day"),
                            SelectOption::new("Dark", pick(6, 1)).detail("Night"),
                            SelectOption::new("System", pick(6, 2)).detail("Auto"),
                        ],
                        vals[6],
                        label: "Theme (RTL)",
                        placeholder: "Choose theme...",
                        width: 240.0,
                        rtl: true,
                        open: open_slot == Some(6),
                        on_toggle: crate::Msg::Demo(crate::DemoMsg::Select(crate::SelectMsg::ExToggle(6))),
                        on_dismiss: crate::Msg::Demo(crate::DemoMsg::Select(crate::SelectMsg::ExDismiss)),
                    ),
                    Text(
                        "Mirrors trigger label, leading chevron, trailing checkmarks, and option details.",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                    ),
                ],
            )
        );

        vec![
            self.example_frame(
                arena,
                "Control Sizes & Option Details",
                "Small and Large triggers with independent menus and right-aligned metadata.",
                sizes,
            ),
            self.example_frame(
                arena,
                "Align Item With Trigger",
                "Toggle whether the floating popup overlays the trigger or anchors below its bottom edge.",
                align_body,
            ),
            self.example_frame(
                arena,
                "Groups & Disabled Options",
                "Organize options with .group(...) headings, automatic separators, and per-item .disabled(true).",
                grouped,
            ),
            self.example_frame(
                arena,
                "Scrollable",
                "Long option lists scroll smoothly inside a bounded GPU scissor viewport.",
                scrollable,
            ),
            self.example_frame(
                arena,
                "Disabled & Invalid",
                "Locked trigger state alongside an invalid field border and error caption that clears once selected.",
                states,
            ),
            self.example_frame(
                arena,
                "RTL",
                "Right-to-left trigger and popup alignment via .rtl(true).",
                rtl_body,
            ),
        ]
    }
}
