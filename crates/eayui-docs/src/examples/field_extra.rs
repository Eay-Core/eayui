//! Second half of the interactive shadcn Base-Nova `Field` documentation page:
//! Checkbox, Radio, Switch, Choice Card, Field Group, RTL, Responsive Layout, Validation & Errors.

use crate::DocsApp;
use crate::anchors::*;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, Checkbox, ControlSize, Field, FieldContent,
    FieldDescription, FieldError, FieldGroup, FieldLabel, FieldLegend, FieldLegendVariant,
    FieldOrientation, FieldSeparator, FieldSet, FieldTitle, Icon, IconKind, LabelDirection,
    RadioGroup, RadioItem, RadioOrientation, Switch, SwitchDirection, TextInput,
};
use eayui_core::{NodeId, UiArena, div, text};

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
        let legend = FieldLegend::new("Show these items on the desktop")
            .variant(FieldLegendVariant::Label)
            .build(arena, t);
        let desc = FieldDescription::new("Select the items you want to show on the desktop.")
            .build(arena, t);
        let labels = ["Hard disks", "External disks", "Connected servers"];
        let mut items = Vec::with_capacity(3);
        for (i, name) in labels.iter().enumerate() {
            let cb = Checkbox::from_bool(ft.demo_cbs[i])
                .label(*name)
                .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Cb(i))))
                .build(arena, t);
            items.push(
                Field::new([cb])
                    .orientation(FieldOrientation::Horizontal)
                    .build(arena, t),
            );
        }
        let grp = FieldGroup::new(items).gap(t.space.sm).build(arena, t);
        let fs = FieldSet::new([legend, desc, grp]).build(arena, t);
        let stage = div().col().w_full().max_w(380.0).child(fs).build(arena);
        let framed = self.example_frame(
            arena,
            "Checkbox",
            "Group checkboxes inside FieldSet + FieldLegend(Label) with horizontal Field rows.",
            stage,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_FIELD_CHECKBOX)
            .child(framed)
            .build(arena)
    }

    fn field_sec_radio(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let ft = &self.preview.ft;
        let legend = FieldLegend::new("Subscription Plan")
            .variant(FieldLegendVariant::Label)
            .build(arena, t);
        let desc = FieldDescription::new("Yearly and lifetime plans offer significant savings.")
            .build(arena, t);
        let rg = RadioGroup::new(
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
        )
        .orientation(RadioOrientation::Vertical)
        .build(arena, t);
        let fs = FieldSet::new([legend, desc, rg]).build(arena, t);
        let stage = div().col().w_full().max_w(380.0).child(fs).build(arena);
        let framed = self.example_frame(
            arena,
            "Radio",
            "Semantic FieldSet wrapping a RadioGroup with accessible legend and description.",
            stage,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_FIELD_RADIO)
            .child(framed)
            .build(arena)
    }

    fn field_sec_switch(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let ft = &self.preview.ft;
        let lbl = FieldLabel::new("Multi-factor authentication")
            .html_for(crate::Msg::Demo(crate::DemoMsg::Ft(
                crate::FtMsg::Switch2fa,
            )))
            .build(arena, t);
        let desc = FieldDescription::new(
            "Enable multi-factor authentication to add an extra layer of security.",
        )
        .build(arena, t);
        let content = FieldContent::new([lbl, desc]).build(arena, t);
        let sw = Switch::new("", ft.demo_2fa)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(
                crate::FtMsg::Switch2fa,
            )))
            .build(arena, t);
        let field = Field::new([content, sw])
            .orientation(FieldOrientation::Horizontal)
            .build(arena, t);
        let stage = div().col().w_full().max_w(420.0).child(field).build(arena);
        let framed = self.example_frame(
            arena,
            "Switch",
            "Horizontal Field pairing FieldContent (label + description) with a trailing Switch.",
            stage,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_FIELD_SWITCH)
            .child(framed)
            .build(arena)
    }

    fn field_sec_choice_card(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let ft = &self.preview.ft;
        let legend = FieldLegend::new("Compute Environment").build(arena, t);
        let desc = FieldDescription::new("Select the compute environment for your cluster.")
            .build(arena, t);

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
            let title = FieldTitle::new(*title_str).build(arena, t);
            let sub = FieldDescription::new(*desc_str).build(arena, t);
            let content = FieldContent::new([title, sub]).build(arena, t);
            let dot = if selected {
                Icon::new(IconKind::Check)
                    .size(14.0)
                    .color(c.accent)
                    .build(arena, t)
            } else {
                div()
                    .w(14.0)
                    .h(14.0)
                    .rounded(t.radius.full)
                    .border(1.0, c.border_strong)
                    .build(arena)
            };
            let row_field = Field::new([content, dot])
                .orientation(FieldOrientation::Horizontal)
                .build(arena, t);
            cards.push(
                FieldLabel::choice_card(
                    row_field,
                    selected,
                    crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::ChoiceCard(i))),
                )
                .build(arena, t),
            );
        }
        let grp = FieldGroup::new(cards).gap(t.space.sm).build(arena, t);
        let fs = FieldSet::new([legend, desc, grp]).build(arena, t);
        let stage = div().col().w_full().max_w(420.0).child(fs).build(arena);
        let framed = self.example_frame(
            arena,
            "Choice Card",
            "Wrap a horizontal Field inside FieldLabel::choice_card for clickable card-style radio selection.",
            stage,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_FIELD_CHOICE_CARD)
            .child(framed)
            .build(arena)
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
        let em_lbl = FieldLabel::new("Digest Email")
            .html_for(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(9))))
            .build(arena, t);
        let em_in = TextInput::new(&ft.demo_group_email)
            .placeholder("alex@example.com")
            .focused(ft.focused_slot == Some(9))
            .field_id(crate::fields_bridge::fid(crate::FocusedField::FtField(9)))
            .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(9))))
            .build(arena, t);
        let em_field = Field::new([em_lbl, em_in]).build(arena, t);

        let grp = FieldGroup::new([cb0, cb1, sep, em_field]).build(arena, t);
        let stage = div().col().w_full().max_w(420.0).child(grp).build(arena);
        let framed = self.example_frame(
            arena,
            "Field Group & Separator",
            "Stack related fields inside FieldGroup and divide sections with inline FieldSeparator labels.",
            stage,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_FIELD_GROUP)
            .child(framed)
            .build(arena)
    }

    fn field_sec_rtl(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let ft = &self.preview.ft;
        let legend = FieldLegend::new("إعدادات الملف الشخصي").build(arena, t);
        let lbl = FieldLabel::new("الاسم الكامل")
            .required(true)
            .direction(LabelDirection::Rtl)
            .html_for(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(
                10,
            ))))
            .build(arena, t);
        let inp = TextInput::new(&ft.demo_rtl_name)
            .focused(ft.focused_slot == Some(10))
            .field_id(crate::fields_bridge::fid(crate::FocusedField::FtField(10)))
            .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(
                10,
            ))))
            .build(arena, t);
        let f1 = Field::new([lbl, inp])
            .direction(LabelDirection::Rtl)
            .build(arena, t);

        let sw_title = FieldTitle::new("تنبيهات البريد الإلكتروني").build(arena, t);
        let sw_desc =
            FieldDescription::new("استلم إشعارات فورية عند تحديث الطلبات.").build(arena, t);
        let sw_content = FieldContent::new([sw_title, sw_desc])
            .direction(LabelDirection::Rtl)
            .build(arena, t);
        let sw = Switch::new("", ft.demo_rtl_notify)
            .direction(SwitchDirection::Rtl)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(
                crate::FtMsg::RtlSwitch,
            )))
            .build(arena, t);
        let f2 = Field::new([sw_content, sw])
            .orientation(FieldOrientation::Horizontal)
            .direction(LabelDirection::Rtl)
            .build(arena, t);

        let fs = FieldSet::new([legend, f1, f2])
            .direction(LabelDirection::Rtl)
            .build(arena, t);
        let stage = div().col().w_full().max_w(420.0).child(fs).build(arena);
        let framed = self.example_frame(
            arena,
            "RTL",
            "Right-to-left Arabic FieldSet mirroring inline alignment, required asterisks, and switch placement.",
            stage,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_FIELD_RTL)
            .child(framed)
            .build(arena)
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
        let mut ctrls = Vec::with_capacity(4);
        for (i, n) in names.iter().enumerate() {
            ctrls.push(
                Button::new(*n)
                    .variant(if ft.demo_resp_orient == i {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(
                        crate::FtMsg::RespOrient(i),
                    )))
                    .build(arena, t),
            );
        }
        ctrls.push(
            Button::new(if ft.demo_resp_wide {
                "Container: Wide (520px)"
            } else {
                "Container: Narrow (280px)"
            })
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(
                crate::FtMsg::RespWidthToggle,
            )))
            .build(arena, t),
        );
        let bar = div()
            .row()
            .wrap()
            .gap(t.space.xs)
            .children(ctrls)
            .build(arena);

        let lbl = FieldLabel::new("Display Name")
            .html_for(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(
                11,
            ))))
            .build(arena, t);
        let desc = FieldDescription::new("Shown on invoices and emails.").build(arena, t);
        let content = FieldContent::new([lbl, desc]).build(arena, t);
        let inp = TextInput::new(&ft.demo_resp_name)
            .focused(ft.focused_slot == Some(11))
            .field_id(crate::fields_bridge::fid(crate::FocusedField::FtField(11)))
            .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(
                11,
            ))))
            .build(arena, t);
        let inp_wrap = div().col().w(200.0).shrink_0().child(inp).build(arena);
        let field = Field::new([content, inp_wrap])
            .orientation(orient)
            .responsive_horizontal(ft.demo_resp_wide)
            .build(arena, t);
        let preview_box = div()
            .col()
            .w_full()
            .max_w(if ft.demo_resp_wide { 520.0 } else { 280.0 })
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .child(field)
            .build(arena);
        let body = div()
            .col()
            .w_full()
            .items_center()
            .gap(t.space.md)
            .children([bar, preview_box])
            .build(arena);
        let framed = self.example_frame(
            arena,
            "Responsive Layout",
            "Toggle Vertical, Horizontal, and container-aware Responsive orientations live.",
            body,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_FIELD_RESPONSIVE)
            .child(framed)
            .build(arena)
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
        let toggle = Button::new(mode_label)
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(
                crate::FtMsg::ValModeCycle,
            )))
            .build(arena, t);

        let lbl = FieldLabel::new("Work Email")
            .required(true)
            .invalid(is_invalid)
            .html_for(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(
                12,
            ))))
            .build(arena, t);
        let inp = TextInput::new(&ft.demo_val_email)
            .placeholder("you@company.com")
            .focused(ft.focused_slot == Some(12))
            .invalid(is_invalid)
            .field_id(crate::fields_bridge::fid(crate::FocusedField::FtField(12)))
            .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(
                12,
            ))))
            .build(arena, t);
        let feedback = match ft.demo_val_mode {
            0 => FieldError::new("Enter a valid email address.").build(arena, t),
            1 => FieldError::list([
                "Email must include an '@' symbol.",
                "Domain must contain a top-level suffix (e.g. .com).",
            ])
            .build(arena, t),
            _ => Badge::new("Email looks valid")
                .tone(BadgeTone::Success)
                .build(arena, t),
        };
        let field = Field::new([lbl, inp, feedback])
            .invalid(is_invalid)
            .build(arena, t);
        let a11y_note = text(
            arena,
            "Accessibility: FieldLabel forwards clicks via html_for(ActionId), FieldError announces single or deduplicated error arrays, and FieldSet + FieldLegend group related controls.",
            c.text_muted,
            t.type_scale.caption,
        );
        let stage = div()
            .col()
            .w_full()
            .max_w(420.0)
            .gap(t.space.md)
            .children([toggle, field, a11y_note])
            .build(arena);
        let framed = self.example_frame(
            arena,
            "Validation, Errors & Accessibility",
            "FieldError renders either a single error string or a deduplicated multi-error list.",
            stage,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_FIELD_VALIDATION)
            .child(framed)
            .build(arena)
    }
}
