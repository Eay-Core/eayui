//! Complete shadcn Base-Nova Combobox documentation sections (Part 2: Invalid through RTL)
//! for `/docs/components/combobox`.

use crate::anchors::{
    ANCHOR_COMBO_AUTO_HI, ANCHOR_COMBO_DISABLED, ANCHOR_COMBO_INPUT_GRP, ANCHOR_COMBO_INVALID,
    ANCHOR_COMBO_POPUP, ANCHOR_COMBO_RTL,
};
use crate::previews::{
    COMBO_SLOT_AUTOHI, COMBO_SLOT_INPUT_GROUP, COMBO_SLOT_INVALID, COMBO_SLOT_POPUP,
    COMBO_SLOT_RTL, combo_msg_clear, combo_msg_dismiss, combo_msg_focus, combo_msg_opt,
    combo_msg_toggle,
};
use crate::{DocsApp, FocusedField};
use eayui_components::{
    Button, ButtonVariant, Combobox, ComboboxDirection, ComboboxOption, ControlSize, IconKind, ui,
};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    pub(super) fn examples_combobox_extra(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let fd = &self.preview.forms_demo;

        // 7. Invalid
        let inv_inst = &fd.combos[COMBO_SLOT_INVALID as usize];
        let is_invalid = inv_inst.selected.is_none();
        let inv_builder = Combobox::new(
            Self::framework_options(COMBO_SLOT_INVALID),
            inv_inst.selected,
            inv_inst.query.as_str(),
        )
        .placeholder("Select a framework")
        .show_clear(true)
        .invalid(is_invalid)
        .open(inv_inst.open)
        .focused(self.focused_field == Some(FocusedField::Combobox(COMBO_SLOT_INVALID)))
        .highlighted(inv_inst.highlighted)
        .width(280.0)
        .on_toggle(combo_msg_toggle(COMBO_SLOT_INVALID))
        .field_id(crate::fields_bridge::fid(crate::FocusedField::Combobox(
            COMBO_SLOT_INVALID,
        )))
        .on_input_click(combo_msg_focus(COMBO_SLOT_INVALID))
        .on_clear(combo_msg_clear(COMBO_SLOT_INVALID))
        .on_dismiss(combo_msg_dismiss(COMBO_SLOT_INVALID));
        let inv_cb = if is_invalid {
            inv_builder
                .error("Please select a framework to continue.")
                .build(arena, t)
        } else {
            inv_builder.build(arena, t)
        };
        let sec_invalid = self.combobox_section(
            arena,
            ANCHOR_COMBO_INVALID,
            "Invalid",
            "Use .invalid(true) or .error(\"...\") to show destructive border and error feedback until a valid selection is made.",
            inv_cb,
        );

        // 8. Disabled
        let dis_cb = ui!(arena, t =>
            Combobox(
                Self::framework_options(COMBO_SLOT_INVALID),
                Some(0),
                "",
                placeholder: "Select a framework",
                disabled: true,
                width: 280.0,
            )
        );
        let sec_disabled = self.combobox_section(
            arena,
            ANCHOR_COMBO_DISABLED,
            "Disabled",
            "Use .disabled(true) to mute the control and prevent opening or text input.",
            dis_cb,
        );

        // 9. Auto Highlight
        let hi_inst = &fd.combos[COMBO_SLOT_AUTOHI as usize];
        let presets = ["All", "\"N\"", "\"Kit\"", "\"Ast\""];
        let hi_body = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.sm,
                children: [
                    Row(
                        items_center,
                        gap: 6.0,
                        children: [
                            for (i, lbl) in presets.iter().enumerate() {
                                Button(
                                    *lbl,
                                    variant: ButtonVariant::Outline,
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Combo(
                                        crate::ComboMsg::AutohiPreset(i),
                                    )),
                                )
                            }
                        ],
                    ),
                    Combobox(
                        Self::framework_options(COMBO_SLOT_AUTOHI),
                        hi_inst.selected,
                        hi_inst.query.as_str(),
                        placeholder: "Type to filter (auto-highlights #1)",
                        auto_highlight: true,
                        show_clear: true,
                        open: hi_inst.open,
                        focused: self.focused_field == Some(FocusedField::Combobox(COMBO_SLOT_AUTOHI)),
                        highlighted: hi_inst.highlighted,
                        width: 300.0,
                        on_toggle: combo_msg_toggle(COMBO_SLOT_AUTOHI),
                        field_id: crate::fields_bridge::fid(crate::FocusedField::Combobox(
                            COMBO_SLOT_AUTOHI,
                        )),
                        on_input_click: combo_msg_focus(COMBO_SLOT_AUTOHI),
                        on_clear: combo_msg_clear(COMBO_SLOT_AUTOHI),
                        on_dismiss: combo_msg_dismiss(COMBO_SLOT_AUTOHI),
                    ),
                    Text(
                        "Click a quick filter or type — the top match highlights automatically and accepts Enter.",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                    ),
                ],
            )
        );
        let sec_auto_hi = self.combobox_section(
            arena,
            ANCHOR_COMBO_AUTO_HI,
            "Auto Highlight",
            "Enable .auto_highlight(true) to automatically focus the first matching option as you filter.",
            hi_body,
        );

        // 10. Popup
        let pop_inst = &fd.combos[COMBO_SLOT_POPUP as usize];
        let countries = [
            ("United States", "US"),
            ("United Kingdom", "UK"),
            ("Germany", "DE"),
            ("Japan", "JP"),
            ("Singapore", "SG"),
            ("Indonesia", "ID"),
        ];
        let pop_opts: Vec<ComboboxOption<'static>> = countries
            .iter()
            .enumerate()
            .map(|(i, (lbl, code))| {
                ComboboxOption::new(*lbl, combo_msg_opt(COMBO_SLOT_POPUP, i)).badge(*code)
            })
            .collect();
        let pop_cb = ui!(arena, t =>
            Combobox(
                pop_opts,
                pop_inst.selected,
                pop_inst.query.as_str(),
                popup: true,
                trigger_label: "Select country",
                placeholder: "Search country...",
                open: pop_inst.open,
                focused: self.focused_field == Some(FocusedField::Combobox(COMBO_SLOT_POPUP)),
                highlighted: pop_inst.highlighted,
                width: 260.0,
                on_toggle: combo_msg_toggle(COMBO_SLOT_POPUP),
                field_id: crate::fields_bridge::fid(crate::FocusedField::Combobox(COMBO_SLOT_POPUP)),
                on_input_click: combo_msg_focus(COMBO_SLOT_POPUP),
                on_dismiss: combo_msg_dismiss(COMBO_SLOT_POPUP),
            )
        );
        let sec_popup = self.combobox_section(
            arena,
            ANCHOR_COMBO_POPUP,
            "Popup",
            "Use .popup(true) to render a button trigger that opens a spring-animated floating panel containing the search input.",
            pop_cb,
        );

        // 11. Input Group
        let ig_inst = &fd.combos[COMBO_SLOT_INPUT_GROUP as usize];
        let regions = [
            "UTC-08:00 Pacific",
            "UTC-05:00 Eastern",
            "UTC+00:00 London",
            "UTC+07:00 Jakarta",
            "UTC+09:00 Tokyo",
        ];
        let ig_opts: Vec<ComboboxOption<'static>> = regions
            .iter()
            .enumerate()
            .map(|(i, lbl)| ComboboxOption::new(*lbl, combo_msg_opt(COMBO_SLOT_INPUT_GROUP, i)))
            .collect();
        let ig_body = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.sm,
                children: [
                    Combobox(
                        ig_opts,
                        ig_inst.selected,
                        ig_inst.query.as_str(),
                        leading_icon: IconKind::Clock,
                        placeholder: "Select a timezone",
                        show_clear: true,
                        open: ig_inst.open,
                        focused: self.focused_field
                            == Some(FocusedField::Combobox(COMBO_SLOT_INPUT_GROUP)),
                        highlighted: ig_inst.highlighted,
                        width: 290.0,
                        on_toggle: combo_msg_toggle(COMBO_SLOT_INPUT_GROUP),
                        field_id: crate::fields_bridge::fid(crate::FocusedField::Combobox(
                            COMBO_SLOT_INPUT_GROUP,
                        )),
                        on_input_click: combo_msg_focus(COMBO_SLOT_INPUT_GROUP),
                        on_clear: combo_msg_clear(COMBO_SLOT_INPUT_GROUP),
                        on_dismiss: combo_msg_dismiss(COMBO_SLOT_INPUT_GROUP),
                    ),
                    Combobox(
                        Self::framework_options(COMBO_SLOT_INPUT_GROUP),
                        Some(0),
                        "",
                        leading_addon: "pkg",
                        placeholder: "Framework",
                        width: 240.0,
                    ),
                ],
            )
        );
        let sec_ig = self.combobox_section(
            arena,
            ANCHOR_COMBO_INPUT_GRP,
            "Input Group",
            "Embed a leading GPU icon via .leading_icon(...) or text prefix badge via .leading_addon(...).",
            ig_body,
        );

        // 12. RTL
        let rtl_inst = &fd.combos[COMBO_SLOT_RTL as usize];
        let rtl_body = ui!(arena, t =>
            Column(
                items_end,
                gap: t.space.sm,
                children: [
                    Combobox(
                        Self::framework_options(COMBO_SLOT_RTL),
                        rtl_inst.selected,
                        rtl_inst.query.as_str(),
                        placeholder: "اختر إطار العمل...",
                        empty_message: "لا توجد نتائج.",
                        show_clear: true,
                        direction: ComboboxDirection::Rtl,
                        open: rtl_inst.open,
                        focused: self.focused_field == Some(FocusedField::Combobox(COMBO_SLOT_RTL)),
                        highlighted: rtl_inst.highlighted,
                        width: 290.0,
                        on_toggle: combo_msg_toggle(COMBO_SLOT_RTL),
                        field_id: crate::fields_bridge::fid(crate::FocusedField::Combobox(COMBO_SLOT_RTL)),
                        on_input_click: combo_msg_focus(COMBO_SLOT_RTL),
                        on_clear: combo_msg_clear(COMBO_SLOT_RTL),
                        on_dismiss: combo_msg_dismiss(COMBO_SLOT_RTL),
                    ),
                    Text(
                        "ComboboxDirection::Rtl mirrors trigger controls, item alignment, and check indicators.",
                        color: c.text_muted,
                        size: 11.0,
                        family: Mono,
                    ),
                ],
            )
        );
        let sec_rtl = self.combobox_section(
            arena,
            ANCHOR_COMBO_RTL,
            "RTL",
            "Right-to-left Combobox layout with mirrored chevron/clear controls and left-positioned check icons.",
            rtl_body,
        );

        vec![
            sec_invalid,
            sec_disabled,
            sec_auto_hi,
            sec_popup,
            sec_ig,
            sec_rtl,
        ]
    }
}
