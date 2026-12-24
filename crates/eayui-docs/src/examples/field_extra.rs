//! Second half of the interactive shadcn Base-Nova `Field` documentation page:
//! Checkbox, Radio, Switch, Choice Card, Field Group, RTL, Responsive Layout, Validation & Errors.

use crate::DocsApp;
use crate::anchors::*;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, Checkbox, ControlSize, Field, FieldContent,
    FieldDescription, FieldError, FieldGroup, FieldLabel, FieldLegend, FieldLegendVariant,
    FieldOrientation, FieldSeparator, FieldSet, FieldTitle, Icon, IconKind, LabelDirection,
    RadioGroup, RadioItem, RadioOrientation, Switch, SwitchDirection, TextInput, ui,
};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    pub(super) fn examples_field_extra(&self, arena: &mut UiArena) -> Vec<NodeId> {
        vec![
            self.field_sec_checkbox(arena),
            self.field_sec_radio(arena),
            self.field_sec_switch(arena),
            self.field_sec_choice_card(arena),
            self.field_sec_group(arena),
            self.field_sec_rtl(arena),
            self.field_sec_responsive(arena),
            self.field_sec_validation(arena),
        ]
    }

    fn field_sec_checkbox(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let ft = &self.preview.ft;
        let legend = ui!(arena, t =>
            FieldLegend("Show these items on the desktop", variant: FieldLegendVariant::Label)
        );
        let desc = ui!(arena, t =>
            FieldDescription("Select the items you want to show on the desktop.")
        );
        let labels = ["Hard disks", "External disks", "Connected servers"];
        let mut items = Vec::with_capacity(3);
        for (i, name) in labels.iter().enumerate() {
            let cb = Checkbox::from_bool(ft.demo_cbs[i])
                .label(*name)
                .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Cb(i))))
                .build(arena, t);
            items.push(ui!(arena, t => Field([cb], orientation: FieldOrientation::Horizontal)));
        }
        let grp = ui!(arena, t => FieldGroup(items, gap: t.space.sm));
        let stage = ui!(arena, t =>
            Column(
                w_full,
                max_w: 380.0,
                child: FieldSet([legend, desc, grp]),
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_FIELD_CHECKBOX,
                child: self.example_frame(
                arena,
                "Checkbox",
                "Group checkboxes inside FieldSet + FieldLegend(Label) with horizontal Field rows.",
                stage,
                ),
            )
        )
    }

    fn field_sec_radio(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let ft = &self.preview.ft;
        let legend = ui!(arena, t =>
            FieldLegend("Subscription Plan", variant: FieldLegendVariant::Label)
        );
        let desc = ui!(arena, t =>
            FieldDescription("Yearly and lifetime plans offer significant savings.")
        );
        let rg = ui!(arena, t =>
            RadioGroup(
                [
                    RadioItem::new(
                        "Monthly ($9.99/month)",
                        crate::Msg::Demo(crate::DemoMsg::Ft(crate::demo_msg::FtMsg::Radio(0))),
                    ),
                    RadioItem::new(
                        "Yearly ($99.99/year)",
                        crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Radio(1))),
                    ),
                    RadioItem::new(
                        "Lifetime ($299.99)",
                        crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Radio(2))),
                    ),
                ],
                Some(ft.demo_radio),
                orientation: RadioOrientation::Vertical,
            )
        );
        let stage = ui!(arena, t =>
            Column(
                w_full,
                max_w: 380.0,
                child: FieldSet([legend, desc, rg]),
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_FIELD_RADIO,
                child: self.example_frame(
                arena,
                "Radio",
                "Semantic FieldSet wrapping a RadioGroup with accessible legend and description.",
                stage,
                ),
            )
        )
    }

    fn field_sec_switch(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let ft = &self.preview.ft;
        let lbl = ui!(arena, t =>
            FieldLabel(
                "Multi-factor authentication",
                html_for: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Switch2fa)),
            )
        );
        let desc = ui!(arena, t =>
            FieldDescription(
                "Enable multi-factor authentication to add an extra layer of security.",
            )
        );
        let content = ui!(arena, t => FieldContent([lbl, desc]));
        let sw = ui!(arena, t =>
            Switch(
                "",
                ft.demo_2fa,
                on_click: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Switch2fa)),
            )
        );
        let stage = ui!(arena, t =>
            Column(
                w_full,
                max_w: 420.0,
                child: Field([content, sw], orientation: FieldOrientation::Horizontal),
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_FIELD_SWITCH,
                child: self.example_frame(
                    arena,
                    "Switch",
                    "Horizontal Field pairing FieldContent (label + description) with a trailing Switch.",
                    stage,
                ),
            )
        )
    }

    fn field_sec_choice_card(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let ft = &self.preview.ft;
        let legend = ui!(arena, t => FieldLegend("Compute Environment"));
        let desc = ui!(arena, t =>
            FieldDescription("Select the compute environment for your cluster.")
        );

        let options = [
            (
                "Kubernetes",
                "Run GPU workloads on a K8s configured cluster.",
            ),
            (
                "Virtual Machine",
                "Access a VM configured cluster to run GPU workloads.",
            ),
        ];
        let mut cards = Vec::with_capacity(2);
        for (i, (title_str, desc_str)) in options.iter().enumerate() {
            let selected = ft.demo_choice_card == i;
            let title = ui!(arena, t => FieldTitle(*title_str));
            let sub = ui!(arena, t => FieldDescription(*desc_str));
            let content = ui!(arena, t => FieldContent([title, sub]));
            let dot = if selected {
                ui!(arena, t => Icon(IconKind::Check, size: 14.0, color: c.accent))
            } else {
                ui!(arena, t =>
                    Container(
                        w: 14.0,
                        h: 14.0,
                        rounded: t.radius.full,
                        border: (1.0, c.border_strong),
                    )
                )
            };
            let row_field = ui!(arena, t =>
                Field([content, dot], orientation: FieldOrientation::Horizontal)
            );
            cards.push(
                FieldLabel::choice_card(
                    row_field,
                    selected,
                    crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::ChoiceCard(i))),
                )
                .build(arena, t),
            );
        }
        let grp = ui!(arena, t => FieldGroup(cards, gap: t.space.sm));
        let stage = ui!(arena, t =>
            Column(
                w_full,
                max_w: 420.0,
                child: FieldSet([legend, desc, grp]),
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_FIELD_CHOICE_CARD,
                child: self.example_frame(
                    arena,
                    "Choice Card",
                    "Wrap a horizontal Field inside FieldLabel::choice_card for clickable card-style radio selection.",
                    stage,
                ),
            )
        )
    }

    fn field_sec_group(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let ft = &self.preview.ft;
        let cb0 = Checkbox::from_bool(ft.demo_group_cbs[0])
            .label("Responses — notify when someone replies")
            .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(
                crate::demo_msg::FtMsg::GroupCb(0),
            )))
            .build(arena, t);
        let cb1 = Checkbox::from_bool(ft.demo_group_cbs[1])
            .label("Push notifications — real-time desktop alerts")
            .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::GroupCb(
                1,
            ))))
            .build(arena, t);
        let sep = FieldSeparator::with_label("Or continue with email").build(arena, t);
        let em_lbl = ui!(arena, t =>
            FieldLabel(
                "Digest Email",
                html_for: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(9))),
            )
        );
        let em_in = ui!(arena, t =>
            TextInput(
                &ft.demo_group_email,
                placeholder: "alex@example.com",
                focused: ft.focused_slot == Some(9),
                field_id: crate::fields_bridge::fid(crate::FocusedField::FtField(9)),
                on_click: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(9))),
            )
        );
        let em_field = ui!(arena, t => Field([em_lbl, em_in]));
        let stage = ui!(arena, t =>
            Column(
                w_full,
                max_w: 420.0,
                child: FieldGroup([cb0, cb1, sep, em_field]),
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_FIELD_GROUP,
                child: self.example_frame(
                    arena,
                    "Field Group & Separator",
                    "Stack related fields inside FieldGroup and divide sections with inline FieldSeparator labels.",
                    stage,
                ),
            )
        )
    }

    fn field_sec_rtl(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let ft = &self.preview.ft;
        let legend = ui!(arena, t => FieldLegend("إعدادات الملف الشخصي"));
        let lbl = ui!(arena, t =>
            FieldLabel(
                "الاسم الكامل",
                required: true,
                direction: LabelDirection::Rtl,
                html_for: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(10))),
            )
        );
        let inp = ui!(arena, t =>
            TextInput(
                &ft.demo_rtl_name,
                focused: ft.focused_slot == Some(10),
                field_id: crate::fields_bridge::fid(crate::FocusedField::FtField(10)),
                on_click: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(10))),
            )
        );
        let f1 = ui!(arena, t => Field([lbl, inp], direction: LabelDirection::Rtl));

        let sw_title = ui!(arena, t => FieldTitle("تنبيهات البريد الإلكتروني"));
        let sw_desc = ui!(arena, t => FieldDescription("استلم إشعارات فورية عند تحديث الطلبات."));
        let sw_content = ui!(arena, t =>
            FieldContent([sw_title, sw_desc], direction: LabelDirection::Rtl)
        );
        let sw = ui!(arena, t =>
            Switch(
                "",
                ft.demo_rtl_notify,
                direction: SwitchDirection::Rtl,
                on_click: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::RtlSwitch)),
            )
        );
        let f2 = ui!(arena, t =>
            Field(
                [sw_content, sw],
                orientation: FieldOrientation::Horizontal,
                direction: LabelDirection::Rtl,
            )
        );
        let stage = ui!(arena, t =>
            Column(
                w_full,
                max_w: 420.0,
                child: FieldSet([legend, f1, f2], direction: LabelDirection::Rtl),
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_FIELD_RTL,
                child: self.example_frame(
                    arena,
                    "RTL",
                    "Right-to-left Arabic FieldSet mirroring inline alignment, required asterisks, and switch placement.",
                    stage,
                ),
            )
        )
    }

    fn field_sec_responsive(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let ft = &self.preview.ft;
        let orient = match ft.demo_resp_orient {
            0 => FieldOrientation::Vertical,
            1 => FieldOrientation::Horizontal,
            _ => FieldOrientation::Responsive,
        };
        let names = ["Vertical", "Horizontal", "Responsive"];

        let lbl = ui!(arena, t =>
            FieldLabel(
                "Display Name",
                html_for: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(11))),
            )
        );
        let desc = ui!(arena, t => FieldDescription("Shown on invoices and emails."));
        let content = ui!(arena, t => FieldContent([lbl, desc]));
        let inp_wrap = ui!(arena, t =>
            Column(
                w: 200.0,
                shrink_0,
                child: TextInput(
                    &ft.demo_resp_name,
                    focused: ft.focused_slot == Some(11),
                    field_id: crate::fields_bridge::fid(crate::FocusedField::FtField(11)),
                    on_click: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(11))),
                ),
            )
        );
        let body = ui!(arena, t =>
            Column(
                w_full,
                items_center,
                gap: t.space.md,
                children: [
                    Row(
                        wrap,
                        gap: t.space.xs,
                        children: [
                            for (i, n) in names.iter().enumerate() {
                                Button(
                                    *n,
                                    variant: if ft.demo_resp_orient == i {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Outline
                                    },
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Ft(
                                        crate::FtMsg::RespOrient(i),
                                    )),
                                )
                            }
                            Button(
                                if ft.demo_resp_wide {
                                    "Container: Wide (520px)"
                                } else {
                                    "Container: Narrow (280px)"
                                },
                                variant: ButtonVariant::Secondary,
                                size: ControlSize::Sm,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Ft(
                                    crate::FtMsg::RespWidthToggle,
                                )),
                            ),
                        ],
                    ),
                    Column(
                        w_full,
                        max_w: if ft.demo_resp_wide { 520.0 } else { 280.0 },
                        p: t.space.md,
                        bg: c.surface,
                        border: (1.0, c.border),
                        rounded: t.radius.md,
                        child: Field(
                            [content, inp_wrap],
                            orientation: orient,
                            responsive_horizontal: ft.demo_resp_wide,
                        ),
                    ),
                ],
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_FIELD_RESPONSIVE,
                child: self.example_frame(
                arena,
                "Responsive Layout",
                "Toggle Vertical, Horizontal, and container-aware Responsive orientations live.",
                body,
                ),
            )
        )
    }

    fn field_sec_validation(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let ft = &self.preview.ft;
        let is_invalid = ft.demo_val_mode != 2;
        let mode_label = match ft.demo_val_mode {
            0 => "Mode: Single Error (click to cycle)",
            1 => "Mode: Multiple Errors (click to cycle)",
            _ => "Mode: Valid (click to cycle)",
        };

        let lbl = ui!(arena, t =>
            FieldLabel(
                "Work Email",
                required: true,
                invalid: is_invalid,
                html_for: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(12))),
            )
        );
        let inp = ui!(arena, t =>
            TextInput(
                &ft.demo_val_email,
                placeholder: "you@company.com",
                focused: ft.focused_slot == Some(12),
                invalid: is_invalid,
                field_id: crate::fields_bridge::fid(crate::FocusedField::FtField(12)),
                on_click: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(12))),
            )
        );
        let feedback = match ft.demo_val_mode {
            0 => ui!(arena, t => FieldError("Enter a valid email address.")),
            1 => FieldError::list([
                "Email must include an '@' symbol.",
                "Domain must contain a top-level suffix (e.g. .com).",
            ])
            .build(arena, t),
            _ => ui!(arena, t => Badge("Email looks valid", tone: BadgeTone::Success)),
        };
        let stage = ui!(arena, t =>
            Column(
                w_full,
                max_w: 420.0,
                gap: t.space.md,
                children: [
                    Button(
                        mode_label,
                        variant: ButtonVariant::Outline,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::ValModeCycle)),
                    ),
                    Field([lbl, inp, feedback], invalid: is_invalid),
                    Text(
                        "Accessibility: FieldLabel forwards clicks via html_for(ActionId), FieldError announces single or deduplicated error arrays, and FieldSet + FieldLegend group related controls.",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                    ),
                ],
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_FIELD_VALIDATION,
                child: self.example_frame(
                    arena,
                    "Validation, Errors & Accessibility",
                    "FieldError renders either a single error string or a deduplicated multi-error list.",
                    stage,
                ),
            )
        )
    }
}
