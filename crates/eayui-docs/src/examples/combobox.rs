//! Complete shadcn Base-Nova Combobox documentation sections (Part 1: Composition through Custom Items)
//! for `/docs/components/combobox`.

use crate::anchors::{
    ANCHOR_COMBO_BASIC, ANCHOR_COMBO_CLEAR, ANCHOR_COMBO_COMPOSITION, ANCHOR_COMBO_CUSTOM,
    ANCHOR_COMBO_GROUPS, ANCHOR_COMBO_MULTIPLE,
};
use crate::previews::{
    COMBO_SLOT_BASIC, COMBO_SLOT_CLEAR, COMBO_SLOT_CUSTOM, COMBO_SLOT_GROUPS, COMBO_SLOT_MULTI,
    combo_msg_chip_base, combo_msg_clear, combo_msg_dismiss, combo_msg_focus, combo_msg_opt,
    combo_msg_toggle,
};
use crate::{DocsApp, FocusedField};
use eayui_components::{Badge, BadgeTone, Combobox, ComboboxOption, ui};
use eayui_core::{NodeId, UiArena};

pub(super) const FRAMEWORKS: [&str; 5] = ["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"];

impl DocsApp {
    pub(super) fn combobox_section(
        &self,
        arena: &mut UiArena,
        anchor: u64,
        title: &str,
        desc: &str,
        body: NodeId,
    ) -> NodeId {
        ui!(arena =>
            Column(
                w_full,
                anchor: anchor,
                child: self.example_frame(arena, title, desc, body),
            )
        )
    }

    pub(super) fn framework_options(slot: u8) -> Vec<ComboboxOption<'static>> {
        FRAMEWORKS
            .iter()
            .enumerate()
            .map(|(i, label)| ComboboxOption::new(*label, combo_msg_opt(slot, i)))
            .collect()
    }

    pub(super) fn examples_combobox(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let fd = &self.preview.forms_demo;

        // 1. Composition
        let comp_card = |arena: &mut UiArena, heading: &str, tree: &str| {
            ui!(arena, t =>
                Column(
                    grow: 1.0,
                    gap: t.space.xs,
                    p: t.space.md,
                    bg: c.surface,
                    border: (1.0, c.border),
                    rounded: t.radius.md,
                    children: [
                        Text(heading, color: c.text, size: t.type_scale.small, weight: Medium),
                        Text(tree, color: c.text_muted, size: 11.0, family: Mono),
                    ],
                )
            )
        };
        let comp_row = ui!(arena, t =>
            Row(
                w_full,
                gap: t.space.sm,
                children: [
                    comp_card(
                        arena,
                        "Simple",
                        "Combobox\n├── ComboboxInput\n└── ComboboxContent\n    ├── ComboboxEmpty\n    └── ComboboxList\n        └── ComboboxItem",
                    ),
                    comp_card(
                        arena,
                        "With chips",
                        "Combobox (multiple)\n├── ComboboxChips\n│   ├── ComboboxChip\n│   └── ComboboxChipsInput\n└── ComboboxContent\n    └── ComboboxList",
                    ),
                    comp_card(
                        arena,
                        "With groups",
                        "Combobox\n├── ComboboxInput\n└── ComboboxContent\n    ├── ComboboxGroup\n    │   ├── ComboboxLabel\n    │   └── ComboboxItem\n    └── ComboboxSeparator",
                    ),
                ],
            )
        );
        let sec_comp = self.combobox_section(
            arena,
            ANCHOR_COMBO_COMPOSITION,
            "Composition",
            "Supports simple flat lists, multi-select chips, grouped collections with separators, popup triggers, and input-group addons.",
            comp_row,
        );

        // 2. Basic
        let basic_inst = &fd.combos[COMBO_SLOT_BASIC as usize];
        let basic_body = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.sm,
                children: [
                    Combobox(
                        Self::framework_options(COMBO_SLOT_BASIC),
                        basic_inst.selected,
                        basic_inst.query.as_str(),
                        placeholder: "Select a framework",
                        open: basic_inst.open,
                        focused: self.focused_field == Some(FocusedField::Combobox(COMBO_SLOT_BASIC)),
                        highlighted: basic_inst.highlighted,
                        width: 280.0,
                        on_toggle: combo_msg_toggle(COMBO_SLOT_BASIC),
                        field_id: crate::fields_bridge::fid(crate::FocusedField::Combobox(
                            COMBO_SLOT_BASIC,
                        )),
                        on_input_click: combo_msg_focus(COMBO_SLOT_BASIC),
                        on_dismiss: combo_msg_dismiss(COMBO_SLOT_BASIC),
                    ),
                    Text(
                        "Click the input and type to filter live, use Up/Down + Enter, or Esc to close.",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                    ),
                ],
            )
        );
        let sec_basic = self.combobox_section(
            arena,
            ANCHOR_COMBO_BASIC,
            "Basic",
            "A simple searchable combobox with smooth spring dropdown open/close and live keyboard filtering.",
            basic_body,
        );

        // 3. Multiple (ComboboxChips)
        let multi_inst = &fd.combos[COMBO_SLOT_MULTI as usize];
        let multi_body = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.sm,
                children: [
                    Combobox(
                        Self::framework_options(COMBO_SLOT_MULTI),
                        None,
                        multi_inst.query.as_str(),
                        selected_indices: fd.combo_multi_selected.iter().copied(),
                        placeholder: "Add framework...",
                        show_clear: true,
                        open: multi_inst.open,
                        focused: self.focused_field == Some(FocusedField::Combobox(COMBO_SLOT_MULTI)),
                        highlighted: multi_inst.highlighted,
                        width: 340.0,
                        on_toggle: combo_msg_toggle(COMBO_SLOT_MULTI),
                        field_id: crate::fields_bridge::fid(crate::FocusedField::Combobox(
                            COMBO_SLOT_MULTI,
                        )),
                        on_input_click: combo_msg_focus(COMBO_SLOT_MULTI),
                        on_clear: combo_msg_clear(COMBO_SLOT_MULTI),
                        on_remove_chip: combo_msg_chip_base(COMBO_SLOT_MULTI),
                        on_dismiss: combo_msg_dismiss(COMBO_SLOT_MULTI),
                    ),
                    Badge(
                        format!("{} selected", fd.combo_multi_selected.len()),
                        tone: BadgeTone::Accent,
                    ),
                ],
            )
        );
        let sec_multi = self.combobox_section(
            arena,
            ANCHOR_COMBO_MULTIPLE,
            "Multiple",
            "Multi-select combobox using .selected_indices(...) and removable animated ComboboxChips.",
            multi_body,
        );

        // 4. Clear Button
        let clear_inst = &fd.combos[COMBO_SLOT_CLEAR as usize];
        let clear_cb = ui!(arena, t =>
            Combobox(
                Self::framework_options(COMBO_SLOT_CLEAR),
                clear_inst.selected,
                clear_inst.query.as_str(),
                placeholder: "Select a framework",
                show_clear: true,
                open: clear_inst.open,
                focused: self.focused_field == Some(FocusedField::Combobox(COMBO_SLOT_CLEAR)),
                highlighted: clear_inst.highlighted,
                width: 280.0,
                on_toggle: combo_msg_toggle(COMBO_SLOT_CLEAR),
                field_id: crate::fields_bridge::fid(crate::FocusedField::Combobox(COMBO_SLOT_CLEAR)),
                on_input_click: combo_msg_focus(COMBO_SLOT_CLEAR),
                on_clear: combo_msg_clear(COMBO_SLOT_CLEAR),
                on_dismiss: combo_msg_dismiss(COMBO_SLOT_CLEAR),
            )
        );
        let sec_clear = self.combobox_section(
            arena,
            ANCHOR_COMBO_CLEAR,
            "Clear Button",
            "Use .show_clear(true) and .on_clear(...) to display a smoothly fading inline clear button.",
            clear_cb,
        );

        // 5. Groups
        let grp_inst = &fd.combos[COMBO_SLOT_GROUPS as usize];
        let tz_opts = [
            ("America/New_York", "Americas", "UTC-5"),
            ("America/Chicago", "Americas", "UTC-6"),
            ("America/Los_Angeles", "Americas", "UTC-8"),
            ("Europe/London", "Europe", "UTC+0"),
            ("Europe/Berlin", "Europe", "UTC+1"),
            ("Europe/Paris", "Europe", "UTC+1"),
            ("Asia/Tokyo", "Asia", "UTC+9"),
            ("Asia/Singapore", "Asia", "UTC+8"),
            ("Asia/Jakarta", "Asia", "UTC+7"),
        ];
        let grp_options: Vec<ComboboxOption<'static>> = tz_opts
            .iter()
            .enumerate()
            .map(|(i, (lbl, g, tz))| {
                ComboboxOption::new(*lbl, combo_msg_opt(COMBO_SLOT_GROUPS, i))
                    .group(*g)
                    .badge(*tz)
            })
            .collect();
        let grp_cb = ui!(arena, t =>
            Combobox(
                grp_options,
                grp_inst.selected,
                grp_inst.query.as_str(),
                placeholder: "Select a timezone",
                show_clear: true,
                open: grp_inst.open,
                focused: self.focused_field == Some(FocusedField::Combobox(COMBO_SLOT_GROUPS)),
                highlighted: grp_inst.highlighted,
                width: 300.0,
                on_toggle: combo_msg_toggle(COMBO_SLOT_GROUPS),
                field_id: crate::fields_bridge::fid(crate::FocusedField::Combobox(COMBO_SLOT_GROUPS)),
                on_input_click: combo_msg_focus(COMBO_SLOT_GROUPS),
                on_clear: combo_msg_clear(COMBO_SLOT_GROUPS),
                on_dismiss: combo_msg_dismiss(COMBO_SLOT_GROUPS),
            )
        );
        let sec_groups = self.combobox_section(
            arena,
            ANCHOR_COMBO_GROUPS,
            "Groups",
            "Attach .group(\"...\") to ComboboxOption items to render group labels and automatic hairline separators.",
            grp_cb,
        );

        // 6. Custom Items
        let cust_inst = &fd.combos[COMBO_SLOT_CUSTOM as usize];
        let currencies = [
            (
                "United States Dollar",
                "United States • North America",
                "USD",
            ),
            ("Euro", "European Union • Europe", "EUR"),
            ("Japanese Yen", "Japan • East Asia", "JPY"),
            ("British Pound", "United Kingdom • Europe", "GBP"),
            ("Indonesian Rupiah", "Indonesia • Southeast Asia", "IDR"),
        ];
        let cust_opts: Vec<ComboboxOption<'static>> = currencies
            .iter()
            .enumerate()
            .map(|(i, (lbl, desc, code))| {
                ComboboxOption::new(*lbl, combo_msg_opt(COMBO_SLOT_CUSTOM, i))
                    .description(*desc)
                    .badge(*code)
            })
            .collect();
        let cust_cb = ui!(arena, t =>
            Combobox(
                cust_opts,
                cust_inst.selected,
                cust_inst.query.as_str(),
                placeholder: "Search currencies...",
                show_clear: true,
                open: cust_inst.open,
                focused: self.focused_field == Some(FocusedField::Combobox(COMBO_SLOT_CUSTOM)),
                highlighted: cust_inst.highlighted,
                width: 330.0,
                on_toggle: combo_msg_toggle(COMBO_SLOT_CUSTOM),
                field_id: crate::fields_bridge::fid(crate::FocusedField::Combobox(COMBO_SLOT_CUSTOM)),
                on_input_click: combo_msg_focus(COMBO_SLOT_CUSTOM),
                on_clear: combo_msg_clear(COMBO_SLOT_CUSTOM),
                on_dismiss: combo_msg_dismiss(COMBO_SLOT_CUSTOM),
            )
        );
        let sec_custom = self.combobox_section(
            arena,
            ANCHOR_COMBO_CUSTOM,
            "Custom Items",
            "Render multi-line rich items with .description(...) and .badge(...) — search filters across labels and descriptions.",
            cust_cb,
        );

        let mut out = vec![
            sec_comp, sec_basic, sec_multi, sec_clear, sec_groups, sec_custom,
        ];
        out.extend(self.examples_combobox_extra(arena));
        out
    }
}
