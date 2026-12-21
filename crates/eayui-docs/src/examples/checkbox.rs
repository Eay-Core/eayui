//! Complete shadcn Base-Nova Checkbox documentation sections for `/docs/components/checkbox`.

use crate::DocsApp;
use crate::anchors::{
    ANCHOR_CB_BASIC, ANCHOR_CB_CHECKED, ANCHOR_CB_DESCRIPTION, ANCHOR_CB_DISABLED, ANCHOR_CB_GROUP,
    ANCHOR_CB_INVALID, ANCHOR_CB_RTL, ANCHOR_CB_TABLE,
};
use crate::previews::{ACT_CB_DESC, PreviewState};
use eayui_components::{
    Badge, BadgeTone, Checkbox, CheckboxDirection, CheckboxState, ControlSize, Separator,
};
use eayui_core::{
    AccessRole, Accessible, EayTheme, NodeId, UiArena, div, text, text_medium, text_mono,
};

/// Builds the main shadcn Base-Nova `checkbox-demo` hero preview.
pub(crate) fn build_checkbox_hero_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &PreviewState,
) -> NodeId {
    let fd = &state.forms_demo;
    let cb1 = Checkbox::from_bool(fd.cb_demo_terms)
        .label("Accept terms and conditions")
        .size(state.size)
        .state(state.control_state)
        .invalid(state.input_invalid)
        .on_click(crate::Msg::Demo(crate::DemoMsg::Cb(
            crate::CbMsg::DemoTerms,
        )))
        .build(arena, theme);
    let cb2 = Checkbox::from_bool(fd.cb_demo_desc)
        .label("Accept terms and conditions")
        .description("By clicking this checkbox, you agree to the terms.")
        .size(state.size)
        .state(state.control_state)
        .invalid(state.input_invalid)
        .on_click(crate::Msg::Demo(crate::DemoMsg::Cb(crate::CbMsg::DemoDesc)))
        .build(arena, theme);
    let cb3 = Checkbox::from_bool(false)
        .label("Enable notifications")
        .size(state.size)
        .disabled(true)
        .build(arena, theme);
    let cb4 = Checkbox::from_bool(fd.cb_demo_card)
        .label("Enable notifications")
        .description("You can enable or disable notifications at any time.")
        .size(state.size)
        .state(state.control_state)
        .invalid(state.input_invalid)
        .card(true)
        .full_width(true)
        .on_click(crate::Msg::Demo(crate::DemoMsg::Cb(crate::CbMsg::DemoCard)))
        .build(arena, theme);
    div()
        .col()
        .w(380.0)
        .gap(theme.space.sm)
        .children([cb1, cb2, cb3, cb4])
        .build(arena)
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
        let frame = self.example_frame(arena, title, desc, body);
        div()
            .col()
            .w_full()
            .anchor(anchor)
            .child(frame)
            .build(arena)
    }

    pub(super) fn examples_checkbox(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let fd = &self.preview.forms_demo;

        // 1. Checked State (Controlled + Tri-state)
        let controlled = Checkbox::from_bool(fd.cb_controlled)
            .label("Sync workspace theme across devices")
            .on_click(crate::Msg::Demo(crate::DemoMsg::Cb(
                crate::CbMsg::Controlled,
            )))
            .build(arena, t);
        let tri = Checkbox::new(self.preview.checkbox_state)
            .label(match self.preview.checkbox_state {
                CheckboxState::Unchecked => "Tri-state: Unchecked (click to cycle)",
                CheckboxState::Checked => "Tri-state: Checked (click to cycle)",
                CheckboxState::Indeterminate => "Tri-state: Indeterminate (click to cycle)",
            })
            .on_click(crate::Msg::Preview(crate::PreviewMsg::Checkbox))
            .build(arena, t);
        let status_badge = Badge::new(if fd.cb_controlled {
            "checked: true"
        } else {
            "checked: false"
        })
        .tone(if fd.cb_controlled {
            BadgeTone::Success
        } else {
            BadgeTone::Neutral
        })
        .build(arena, t);
        let checked_body = div()
            .col()
            .w(380.0)
            .gap(t.space.sm)
            .children([controlled, tri, status_badge])
            .build(arena);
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
        let inv_node = if is_inv {
            inv_cb
                .error("Required: click the checkbox to clear the invalid state.")
                .build(arena, t)
        } else {
            inv_cb.build(arena, t)
        };
        let inv_body = div().col().w(380.0).child(inv_node).build(arena);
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

        // 4. Description
        let desc_plain = Checkbox::from_bool(fd.cb_desc)
            .label("Accept terms and conditions")
            .description("By clicking this checkbox, you agree to the terms and conditions.")
            .on_click(crate::Msg::Demo(crate::DemoMsg::Cb(crate::CbMsg::Desc)))
            .build(arena, t);
        let desc_card = Checkbox::from_bool(fd.cb_desc)
            .label("Enable notifications")
            .description("You can enable or disable notifications at any time.")
            .card(true)
            .full_width(true)
            .anim_id(ACT_CB_DESC + 500)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Cb(crate::CbMsg::Desc)))
            .build(arena, t);
        let desc_body = div()
            .col()
            .w(400.0)
            .gap(t.space.md)
            .children([desc_plain, desc_card])
            .build(arena);
        let sec_desc = self.checkbox_section(
            arena,
            ANCHOR_CB_DESCRIPTION,
            "Description",
            "Add helper text via .description(...) and optional smooth highlight card container via .card(true).",
            desc_body,
        );

        // 5. Disabled
        let dis_off = Checkbox::from_bool(false)
            .label("Enable notifications")
            .description("Managed by your workspace administrator.")
            .disabled(true)
            .build(arena, t);
        let dis_on = Checkbox::from_bool(true)
            .label("Hardware GPU acceleration")
            .description("Always enabled on supported wgpu adapters.")
            .disabled(true)
            .build(arena, t);
        let dis_body = div()
            .col()
            .w(380.0)
            .gap(t.space.sm)
            .children([dis_off, dis_on])
            .build(arena);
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
        let mut grp_nodes = vec![
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .children([
                    text_medium(
                        arena,
                        "Show these items on the desktop:",
                        c.text,
                        t.type_scale.small,
                    ),
                    Badge::new(format!("{selected_cnt}/4 selected"))
                        .tone(BadgeTone::Accent)
                        .build(arena, t),
                ])
                .build(arena),
            text(
                arena,
                "Select the items you want to show on the desktop.",
                c.text_muted,
                t.type_scale.caption,
            ),
        ];
        for (idx, lbl) in group_labels.iter().enumerate() {
            grp_nodes.push(
                Checkbox::from_bool(fd.cb_group[idx])
                    .label(*lbl)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Demo(crate::DemoMsg::Cb(crate::CbMsg::Group(
                        idx,
                    ))))
                    .build(arena, t),
            );
        }
        let grp_body = div()
            .col()
            .w(380.0)
            .gap(t.space.xs)
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children(grp_nodes)
            .build(arena);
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

        // 8. RTL
        let rtl_1 = Checkbox::from_bool(fd.cb_rtl[0])
            .label("قبول الشروط والأحكام")
            .direction(CheckboxDirection::Rtl)
            .full_width(true)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Cb(
                crate::demo_msg::CbMsg::Rtl(0),
            )))
            .build(arena, t);
        let rtl_2 = Checkbox::from_bool(fd.cb_rtl[1])
            .label("تفعيل الإشعارات الفورية")
            .description("يمكنك تفعيل أو إيقاف الإشعارات في أي وقت.")
            .direction(CheckboxDirection::Rtl)
            .card(true)
            .full_width(true)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Cb(crate::CbMsg::Rtl(1))))
            .build(arena, t);
        let rtl_note = text_mono(
            arena,
            "CheckboxDirection::Rtl places the box at inline-start (right) and right-aligns label & description.",
            c.text_muted,
            11.0,
        );
        let rtl_body = div()
            .col()
            .w(400.0)
            .items_end()
            .gap(t.space.sm)
            .children([rtl_1, rtl_2, rtl_note])
            .build(arena);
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

        let hdr_cb = Checkbox::new(header_state)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Cb(crate::CbMsg::TableAll)))
            .build(arena, t);
        let header = div()
            .row()
            .w_full()
            .items_center()
            .gap(t.space.sm)
            .px(t.space.md)
            .py(t.space.sm)
            .bg(c.elevated)
            .children([
                hdr_cb,
                div()
                    .row()
                    .w(130.0)
                    .child(text_medium(
                        arena,
                        "Name",
                        c.text_muted,
                        t.type_scale.caption,
                    ))
                    .build(arena),
                div()
                    .row()
                    .grow(1.0)
                    .child(text_medium(
                        arena,
                        "Email",
                        c.text_muted,
                        t.type_scale.caption,
                    ))
                    .build(arena),
                div()
                    .row()
                    .w(80.0)
                    .justify_end()
                    .child(text_medium(
                        arena,
                        "Role",
                        c.text_muted,
                        t.type_scale.caption,
                    ))
                    .build(arena),
            ])
            .build(arena);

        let mut rows = vec![header, Separator::horizontal().build(arena, t)];
        for (idx, (name, email, role)) in members.iter().enumerate() {
            let active = sel[idx];
            let cb = Checkbox::from_bool(active)
                .size(ControlSize::Sm)
                .on_click(crate::Msg::Demo(crate::DemoMsg::Cb(
                    crate::CbMsg::TableRow(idx),
                )))
                .build(arena, t);
            let row_bg = if active {
                c.accent.with_alpha(0.08)
            } else {
                c.surface
            };
            let row = div()
                .row()
                .w_full()
                .items_center()
                .gap(t.space.sm)
                .px(t.space.md)
                .py(8.0)
                .bg(row_bg)
                .hover_bg(c.hover.with_alpha(0.45))
                .on_click(crate::Msg::Demo(crate::DemoMsg::Cb(
                    crate::CbMsg::TableRow(idx),
                )))
                .accessible(
                    Accessible::new(AccessRole::Row, format!("{name}, {role}")).selected(active),
                )
                .children([
                    cb,
                    div()
                        .row()
                        .w(130.0)
                        .child(text_medium(arena, *name, c.text, t.type_scale.small))
                        .build(arena),
                    div()
                        .row()
                        .grow(1.0)
                        .child(text(arena, *email, c.text_muted, t.type_scale.small))
                        .build(arena),
                    div()
                        .row()
                        .w(80.0)
                        .justify_end()
                        .child(Badge::new(*role).tone(BadgeTone::Neutral).build(arena, t))
                        .build(arena),
                ])
                .build(arena);
            rows.push(row);
            if idx + 1 < members.len() {
                rows.push(Separator::horizontal().build(arena, t));
            }
        }

        let footer = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(t.space.md)
            .py(t.space.xs)
            .bg(c.elevated)
            .children([
                text(
                    arena,
                    format!("{sel_count} of 4 row(s) selected."),
                    c.text_muted,
                    t.type_scale.caption,
                ),
                text(
                    arena,
                    match header_state {
                        CheckboxState::Checked => "Header: Checked",
                        CheckboxState::Indeterminate => "Header: Indeterminate",
                        CheckboxState::Unchecked => "Header: Unchecked",
                    },
                    c.text_muted,
                    t.type_scale.caption,
                ),
            ])
            .build(arena);
        rows.push(Separator::horizontal().build(arena, t));
        rows.push(footer);

        div()
            .col()
            .w(500.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .clip()
            .children(rows)
            .build(arena)
    }
}
