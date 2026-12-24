//! Complete shadcn Base-Nova Checkbox documentation sections for `/docs/components/checkbox`.

use crate::DocsApp;
use crate::anchors::{
    ANCHOR_CB_BASIC, ANCHOR_CB_CHECKED, ANCHOR_CB_DESCRIPTION, ANCHOR_CB_DISABLED, ANCHOR_CB_GROUP,
    ANCHOR_CB_INVALID, ANCHOR_CB_RTL, ANCHOR_CB_TABLE,
};
use crate::previews::{ACT_CB_DESC, PreviewState};
use eayui_components::{
    Badge, BadgeTone, Checkbox, CheckboxDirection, CheckboxState, ControlSize, Separator, ui,
};
use eayui_core::{AccessRole, Accessible, EayTheme, NodeId, UiArena};

/// Builds the main shadcn Base-Nova `checkbox-demo` hero preview.
pub(crate) fn build_checkbox_hero_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &PreviewState,
) -> NodeId {
    let fd = &state.forms_demo;
    ui!(arena, theme =>
        Column(
            w: 380.0,
            gap: theme.space.sm,
            children: [
                Checkbox::from_bool(fd.cb_demo_terms)
                    .label("Accept terms and conditions")
                    .size(state.size)
                    .state(state.control_state)
                    .invalid(state.input_invalid)
                    .on_click(crate::Msg::Demo(crate::DemoMsg::Cb(
                        crate::CbMsg::DemoTerms,
                    ))),
                Checkbox::from_bool(fd.cb_demo_desc)
                    .label("Accept terms and conditions")
                    .description("By clicking this checkbox, you agree to the terms.")
                    .size(state.size)
                    .state(state.control_state)
                    .invalid(state.input_invalid)
                    .on_click(crate::Msg::Demo(crate::DemoMsg::Cb(crate::CbMsg::DemoDesc))),
                Checkbox::from_bool(false)
                    .label("Enable notifications")
                    .size(state.size)
                    .disabled(true),
                Checkbox::from_bool(fd.cb_demo_card)
                    .label("Enable notifications")
                    .description("You can enable or disable notifications at any time.")
                    .size(state.size)
                    .state(state.control_state)
                    .invalid(state.input_invalid)
                    .card(true)
                    .full_width(true)
                    .on_click(crate::Msg::Demo(crate::DemoMsg::Cb(crate::CbMsg::DemoCard))),
            ],
        )
    )
}

impl DocsApp {
    fn checkbox_section(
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

    pub(super) fn examples_checkbox(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let fd = &self.preview.forms_demo;
        let checked_body = ui!(arena, t =>
            Column(
                w: 380.0,
                gap: t.space.sm,
                children: [
                    // 1. Checked State (Controlled + Tri-state)
                    Checkbox::from_bool(fd.cb_controlled)
                        .label("Sync workspace theme across devices")
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Cb(
                            crate::CbMsg::Controlled,
                        ))),
                    Checkbox(
                        self.preview.checkbox_state,
                        label: match self.preview.checkbox_state {
                            CheckboxState::Unchecked => "Tri-state: Unchecked (click to cycle)",
                            CheckboxState::Checked => "Tri-state: Checked (click to cycle)",
                            CheckboxState::Indeterminate => {
                                "Tri-state: Indeterminate (click to cycle)"
                            }
                        },
                        on_click: crate::Msg::Preview(crate::PreviewMsg::Checkbox),
                    ),
                    Badge(
                        if fd.cb_controlled { "checked: true" } else { "checked: false" },
                        tone: if fd.cb_controlled {
                            BadgeTone::Success
                        } else {
                            BadgeTone::Neutral
                        },
                    ),
                ],
            )
        );
        let sec_checked = self.checkbox_section(
            arena,
            ANCHOR_CB_CHECKED,
            "Checked State",
            "Control checked state cleanly via Checkbox::from_bool(checked) or tri-state Checkbox::new(CheckboxState) with spring fill & checkmark transitions.",
            checked_body,
        );

        // 2. Invalid State
        let is_inv = !fd.cb_invalid_accepted;
        let inv_cb = Checkbox::from_bool(fd.cb_invalid_accepted)
            .label("Accept terms and conditions")
            .description("You must accept the privacy terms before creating an account.")
            .invalid(is_inv)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Cb(crate::CbMsg::Invalid)));
        let inv_body = ui!(arena, t =>
            Column(
                w: 380.0,
                child: if is_inv {
                    inv_cb.error("Required: click the checkbox to clear the invalid state.")
                } else {
                    inv_cb
                },
            )
        );
        let sec_invalid = self.checkbox_section(
            arena,
            ANCHOR_CB_INVALID,
            "Invalid State",
            "Use .invalid(true) or .error(\"...\") to apply destructive border, label tint, and validation copy.",
            inv_body,
        );

        // 3. Basic
        let basic_cb = Checkbox::from_bool(fd.cb_basic)
            .label("Accept terms and conditions")
            .on_click(crate::Msg::Demo(crate::DemoMsg::Cb(crate::CbMsg::Basic)))
            .build(arena, t);
        let sec_basic = self.checkbox_section(
            arena,
            ANCHOR_CB_BASIC,
            "Basic",
            "Pair Checkbox with a crisp inline label for standard single-line boolean preferences.",
            basic_cb,
        );
        let desc_body = ui!(arena, t =>
            Column(
                w: 400.0,
                gap: t.space.md,
                children: [
                    // 4. Description
                    Checkbox::from_bool(fd.cb_desc)
                        .label("Accept terms and conditions")
                        .description(
                            "By clicking this checkbox, you agree to the terms and conditions.",
                        )
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Cb(crate::CbMsg::Desc))),
                    Checkbox::from_bool(fd.cb_desc)
                        .label("Enable notifications")
                        .description("You can enable or disable notifications at any time.")
                        .card(true)
                        .full_width(true)
                        .anim_id(ACT_CB_DESC + 500)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Cb(crate::CbMsg::Desc))),
                ],
            )
        );
        let sec_desc = self.checkbox_section(
            arena,
            ANCHOR_CB_DESCRIPTION,
            "Description",
            "Add helper text via .description(...) and optional smooth highlight card container via .card(true).",
            desc_body,
        );
        let dis_body = ui!(arena, t =>
            Column(
                w: 380.0,
                gap: t.space.sm,
                children: [
                    // 5. Disabled
                    Checkbox::from_bool(false)
                        .label("Enable notifications")
                        .description("Managed by your workspace administrator.")
                        .disabled(true),
                    Checkbox::from_bool(true)
                        .label("Hardware GPU acceleration")
                        .description("Always enabled on supported wgpu adapters.")
                        .disabled(true),
                ],
            )
        );
        let sec_disabled = self.checkbox_section(
            arena,
            ANCHOR_CB_DISABLED,
            "Disabled",
            "Use .disabled(true) to mute visual contrast and suppress pointer actions.",
            dis_body,
        );

        // 6. Group
        let group_labels = [
            "Hard disks",
            "External disks",
            "CDs, DVDs, and iPods",
            "Connected servers",
        ];
        let selected_cnt = fd.cb_group.iter().filter(|&&v| v).count();
        let grp_body = ui!(arena, t =>
            Column(
                w: 380.0,
                gap: t.space.xs,
                p: t.space.md,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.md,
                children: [
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        children: [
                            Text(
                                "Show these items on the desktop:",
                                color: c.text,
                                size: t.type_scale.small,
                                weight: Medium,
                            ),
                            Badge(format!("{selected_cnt}/4 selected"), tone: BadgeTone::Accent),
                        ],
                    ),
                    Text(
                        "Select the items you want to show on the desktop.",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                    ),
                    for (idx, lbl) in group_labels.iter().enumerate() {
                        Checkbox::from_bool(fd.cb_group[idx])
                            .label(*lbl)
                            .size(ControlSize::Sm)
                            .on_click(crate::Msg::Demo(crate::DemoMsg::Cb(crate::CbMsg::Group(
                                idx,
                            ))))
                    }
                ],
            )
        );
        let sec_group = self.checkbox_section(
            arena,
            ANCHOR_CB_GROUP,
            "Group",
            "Compose multiple Checkbox fields into a coordinated list with live selection tracking.",
            grp_body,
        );

        // 7. Table (Tri-state Select-All header + interactive rows)
        let table_body = self.build_checkbox_table_demo(arena);
        let sec_table = self.checkbox_section(
            arena,
            ANCHOR_CB_TABLE,
            "Table",
            "Pair CheckboxState::from_selection_slice(...) in a table header with per-row checkboxes for smooth tri-state Select-All behavior.",
            table_body,
        );
        let rtl_body = ui!(arena, t =>
            Column(
                w: 400.0,
                items_end,
                gap: t.space.sm,
                children: [
                    // 8. RTL
                    Checkbox::from_bool(fd.cb_rtl[0])
                        .label("قبول الشروط والأحكام")
                        .direction(CheckboxDirection::Rtl)
                        .full_width(true)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Cb(
                            crate::demo_msg::CbMsg::Rtl(0),
                        ))),
                    Checkbox::from_bool(fd.cb_rtl[1])
                        .label("تفعيل الإشعارات الفورية")
                        .description("يمكنك تفعيل أو إيقاف الإشعارات في أي وقت.")
                        .direction(CheckboxDirection::Rtl)
                        .card(true)
                        .full_width(true)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Cb(crate::CbMsg::Rtl(1)))),
                    Text(
                        "CheckboxDirection::Rtl places the box at inline-start (right) and right-aligns label & description.",
                        color: c.text_muted,
                        size: 11.0,
                        family: Mono,
                    ),
                ],
            )
        );
        let sec_rtl = self.checkbox_section(
            arena,
            ANCHOR_CB_RTL,
            "RTL",
            "Right-to-left Checkbox alignment with mirrored box placement and spring-animated card highlight.",
            rtl_body,
        );

        vec![
            sec_checked,
            sec_invalid,
            sec_basic,
            sec_desc,
            sec_disabled,
            sec_group,
            sec_table,
            sec_rtl,
        ]
    }

    fn build_checkbox_table_demo(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let sel = &self.preview.forms_demo.cb_table_rows;
        let header_state = CheckboxState::from_selection_slice(sel);
        let sel_count = sel.iter().filter(|&&v| v).count();

        let members = [
            ("Sarah Chen", "sarah.chen@example.com", "Admin"),
            ("Marcus Rodriguez", "marcus.r@example.com", "Developer"),
            ("Priya Patel", "priya.patel@example.com", "Designer"),
            ("David Kim", "david.kim@example.com", "Maintainer"),
        ];

        ui!(arena, t =>
            Column(
                w: 500.0,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.md,
                clip,
                children: [
                    Row(
                        w_full,
                        items_center,
                        gap: t.space.sm,
                        px: t.space.md,
                        py: t.space.sm,
                        bg: c.elevated,
                        children: [
                            Checkbox(
                                header_state,
                                size: ControlSize::Sm,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Cb(crate::CbMsg::TableAll)),
                            ),
                            Row(
                                w: 130.0,
                                child: Text(
                                    "Name",
                                    color: c.text_muted,
                                    size: t.type_scale.caption,
                                    weight: Medium,
                                ),
                            ),
                            Row(
                                grow: 1.0,
                                child: Text(
                                    "Email",
                                    color: c.text_muted,
                                    size: t.type_scale.caption,
                                    weight: Medium,
                                ),
                            ),
                            Row(
                                w: 80.0,
                                justify_end,
                                child: Text(
                                    "Role",
                                    color: c.text_muted,
                                    size: t.type_scale.caption,
                                    weight: Medium,
                                ),
                            ),
                        ],
                    ),
                    Separator::horizontal(),
                    for (idx, (name, email, role)) in members.iter().enumerate() {
                        let active = sel[idx];
                        let row_bg = if active { c.accent.with_alpha(0.08) } else { c.surface };
                        let row = ui!(arena, t =>
                            Row(
                                w_full,
                                items_center,
                                gap: t.space.sm,
                                px: t.space.md,
                                py: 8.0,
                                bg: row_bg,
                                hover_bg: c.hover.with_alpha(0.45),
                                on_click: crate::Msg::Demo(crate::DemoMsg::Cb(crate::CbMsg::TableRow(
                                    idx,
                                ))),
                                accessible: Accessible::new(AccessRole::Row, format!("{name}, {role}"))
                                    .selected(active),
                                children: [
                                    Checkbox::from_bool(active).size(ControlSize::Sm).on_click(
                                        crate::Msg::Demo(crate::DemoMsg::Cb(
                                            crate::CbMsg::TableRow(idx),
                                        )),
                                    ),
                                    Row(
                                        w: 130.0,
                                        child: Text(
                                            *name,
                                            color: c.text,
                                            size: t.type_scale.small,
                                            weight: Medium,
                                        ),
                                    ),
                                    Row(
                                        grow: 1.0,
                                        child: Text(
                                            *email,
                                            color: c.text_muted,
                                            size: t.type_scale.small,
                                        ),
                                    ),
                                    Row(
                                        w: 80.0,
                                        justify_end,
                                        child: Badge(*role, tone: BadgeTone::Neutral),
                                    ),
                                ],
                            )
                        );
                        row,
                        if idx + 1 < members.len() {
                            Separator::horizontal()
                        }
                    }
                    Separator::horizontal(),
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        px: t.space.md,
                        py: t.space.xs,
                        bg: c.elevated,
                        children: [
                            Text(
                                format!("{sel_count} of 4 row(s) selected."),
                                color: c.text_muted,
                                size: t.type_scale.caption,
                            ),
                            Text(
                                match header_state {
                                    CheckboxState::Checked => "Header: Checked",
                                    CheckboxState::Indeterminate => "Header: Indeterminate",
                                    CheckboxState::Unchecked => "Header: Unchecked",
                                },
                                color: c.text_muted,
                                size: t.type_scale.caption,
                            ),
                        ],
                    ),
                ],
            )
        )
    }
}
