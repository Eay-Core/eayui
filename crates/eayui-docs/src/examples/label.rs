//! Complete shadcn Base-Nova Label documentation sections for `/docs/components/label`.

use crate::anchors::{
    ANCHOR_LABEL_CALLOUT, ANCHOR_LABEL_FIELD, ANCHOR_LABEL_RTL, ANCHOR_LABEL_STATES,
};
use crate::catalog::{self, ComponentId};
use crate::previews::{
    LABEL_FIELD_CARD_NAME, LABEL_FIELD_CARD_NUM, LABEL_FIELD_COMMENTS, LABEL_FIELD_CVV,
    LABEL_FIELD_EMAIL, LABEL_FIELD_RTL_EMAIL, PreviewState,
};
use crate::{DocsApp, FocusedField};
use eayui_components::{
    AlertBanner, Badge, BadgeTone, Button, ButtonVariant, Card, Checkbox, CheckboxDirection,
    ControlSize, Field, FieldDescription, FieldError, FieldLabel, IconKind, Label, LabelDirection,
    Separator, TextArea, TextInput, ui,
};
use eayui_core::{EayTheme, NodeId, UiArena};

const MONTHS: [&str; 12] = [
    "01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11", "12",
];
const YEARS: [&str; 5] = ["2026", "2027", "2028", "2029", "2030"];

/// Builds the main Base-Nova `label-demo` hero preview:
/// an accessible Checkbox + clickable `Label::html_for(...)` pair plus a focus-linked Email input.
pub(crate) fn build_label_hero_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &PreviewState,
) -> NodeId {
    let fd = &state.forms_demo;
    let c = &theme.colors;
    let panel_w = (arena.viewport_width - 140.0).clamp(240.0, 380.0);

    // 2. Usage snippet paired preview (`<Label htmlFor="email">Your email address</Label>`)
    let email_act = crate::Msg::Demo(crate::DemoMsg::Label(crate::LabelMsg::Focus(
        LABEL_FIELD_EMAIL as usize,
    )));
    let email_lbl = ui!(arena, theme =>
        Label("Your email address", html_for: email_act, required: true)
    );
    let email_input = ui!(arena, theme =>
        TextInput(
            &fd.label_inputs[LABEL_FIELD_EMAIL as usize],
            placeholder: "name@example.com",
            focused: fd.label_email_focused,
            width: panel_w,
            field_id: crate::fields_bridge::fid(crate::FocusedField::LabelField(LABEL_FIELD_EMAIL)),
            on_click: email_act,
        )
    );

    ui!(arena, theme =>
        Column(
            w: panel_w,
            gap: theme.space.md,
            children: [
                Row(
                    wrap,
                    items_center,
                    gap: theme.space.sm,
                    children: [
                        // 1. Classic shadcn `label-demo`: Checkbox + linked Label (`html_for`)
                        Checkbox::from_bool(fd.label_demo_terms).on_click(crate::Msg::Demo(
                            crate::DemoMsg::Label(crate::LabelMsg::DemoTerms),
                        )),
                        Label(
                            "Accept terms and conditions",
                            html_for: crate::Msg::Demo(crate::DemoMsg::Label(crate::LabelMsg::DemoTerms)),
                            no_wrap: true,
                        ),
                        Badge(
                            if fd.label_demo_terms { "Accepted" } else { "Unchecked" },
                            tone: if fd.label_demo_terms {
                                BadgeTone::Success
                            } else {
                                BadgeTone::Neutral
                            },
                        ),
                    ],
                ),
                Field([email_lbl, email_input]),
                Text(
                    "Click the label text itself — Label::html_for(action) forwards clicks to the associated control.",
                    color: c.text_muted,
                    size: theme.type_scale.caption,
                ),
            ],
        )
    )
}

impl DocsApp {
    fn label_section(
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

    pub(super) fn examples_label(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let fd = &self.preview.forms_demo;
        let card_w = (arena.viewport_width - 140.0).clamp(260.0, 440.0);

        // 1. Base-Nova Callout recommending Field / FormField
        let field_doc_act = crate::Msg::SelectComponent(catalog::index_of(ComponentId::FormField));
        let callout_body = ui!(arena, t =>
            Column(
                w_full,
                gap: t.space.sm,
                children: [
                    AlertBanner(
                        "Use Field for complete form controls",
                        "For form fields, use Field (or FormField) which combines FieldLabel, FieldDescription, and FieldError with automatic invalid tinting and RTL alignment.",
                        tone: BadgeTone::Accent,
                    ),
                    Button(
                        "Open FormField Documentation",
                        variant: ButtonVariant::Outline,
                        size: ControlSize::Sm,
                        trailing_icon: IconKind::ArrowRight,
                        on_click: field_doc_act,
                    ),
                ],
            )
        );
        let sec_callout = self.label_section(
            arena,
            ANCHOR_LABEL_CALLOUT,
            "Form Field Guidance",
            "Standalone Label handles single control labeling; compose Field + FieldLabel + FieldDescription + FieldError for full form ergonomics.",
            callout_body,
        );

        // 2. Label in Field (`field-demo` — Interactive Payment Method form)
        let sec_field = self.build_label_in_field_section(arena, card_w);
        let states_body = ui!(arena, t =>
            Column(
                w: card_w,
                gap: t.space.md,
                children: [
                    // 3. States & Composition (Required, Optional, Disabled, Invalid, Leading Icon)
                    Field(
                        [
                            FieldLabel(
                                "Workspace slug",
                                required: true,
                                html_for: crate::Msg::Demo(crate::DemoMsg::Label(crate::LabelMsg::Focus(
                                    LABEL_FIELD_EMAIL as usize,
                                ))),
                            ),
                            FieldDescription("Required indicator renders a semantic danger `*`."),
                        ],
                    ),
                    Field(
                        [
                            Label(
                                "Company website",
                                optional: true,
                                leading_icon: IconKind::Sparkles,
                            ),
                            FieldDescription("Leading icon + muted `(optional)` cue."),
                        ],
                    ),
                    Field(
                        [
                            Label(
                                "Organization ID (read-only)",
                                disabled: true,
                                html_for: crate::Msg::Demo(crate::DemoMsg::Label(
                                    crate::LabelMsg::DemoTerms,
                                )),
                            ),
                            TextInput("org_eayui_9f2a", disabled: true, width: card_w),
                        ],
                    ),
                    Field(
                        [
                            FieldLabel("API Signing Key", required: true, invalid: true),
                            TextInput("sk_short", invalid: true, width: card_w),
                            FieldError("Key must be at least 32 characters long."),
                        ],
                    ),
                ],
            )
        );
        let sec_states = self.label_section(
            arena,
            ANCHOR_LABEL_STATES,
            "States & Modifiers",
            "Supports required (`*`), optional hints, leading GPU icons, disabled click suppression, and invalid (`aria-invalid`) error styling.",
            states_body,
        );

        // 4. RTL (`label-rtl`)
        let rtl_email_act = crate::Msg::Demo(crate::DemoMsg::Label(crate::LabelMsg::Focus(
            LABEL_FIELD_RTL_EMAIL as usize,
        )));
        let rtl_email_focused =
            self.focused_field == Some(FocusedField::LabelField(LABEL_FIELD_RTL_EMAIL));
        let rtl_body = ui!(arena, t =>
            Column(
                w: card_w,
                items_end,
                gap: t.space.md,
                children: [
                    Row(
                        wrap,
                        w_full,
                        items_center,
                        justify_end,
                        gap: t.space.sm,
                        children: [
                            Label(
                                "Accept terms and conditions (RTL)",
                                direction: LabelDirection::Rtl,
                                required: true,
                                html_for: crate::Msg::Demo(crate::DemoMsg::Label(
                                    crate::LabelMsg::RtlTerms,
                                )),
                                no_wrap: true,
                            ),
                            Checkbox::from_bool(fd.label_rtl_terms)
                                .direction(CheckboxDirection::Rtl)
                                .on_click(crate::Msg::Demo(crate::DemoMsg::Label(
                                    crate::LabelMsg::RtlTerms,
                                ))),
                        ],
                    ),
                    Field(
                        [
                            FieldLabel(
                                "Your email address (RTL)",
                                required: true,
                                direction: LabelDirection::Rtl,
                                html_for: rtl_email_act,
                            ),
                            TextInput(
                                &fd.label_inputs[LABEL_FIELD_RTL_EMAIL as usize],
                                placeholder: "user@example.com",
                                focused: rtl_email_focused,
                                width: card_w,
                                field_id: crate::fields_bridge::fid(crate::FocusedField::LabelField(
                                    LABEL_FIELD_RTL_EMAIL,
                                )),
                                on_click: rtl_email_act,
                            ),
                            FieldDescription(
                                "LabelDirection::Rtl aligns labels to inline-start on the right and mirrors icons & asterisks.",
                            ),
                        ],
                        direction: LabelDirection::Rtl,
                    ),
                    Text(
                        "Field::new([...]).direction(LabelDirection::Rtl)",
                        color: c.text_muted,
                        size: 11.0,
                        family: Mono,
                    ),
                ],
            )
        );
        let sec_rtl = self.label_section(
            arena,
            ANCHOR_LABEL_RTL,
            "RTL",
            "Right-to-left label and field layout with mirrored indicator placement and right-aligned control pairing.",
            rtl_body,
        );

        vec![sec_callout, sec_field, sec_states, sec_rtl]
    }

    fn build_label_in_field_section(&self, arena: &mut UiArena, card_w: f32) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let fd = &self.preview.forms_demo;
        let inner_w = (card_w - 32.0).max(220.0);

        let name_val = &fd.label_inputs[LABEL_FIELD_CARD_NAME as usize];
        let num_val = &fd.label_inputs[LABEL_FIELD_CARD_NUM as usize];
        let cvv_val = &fd.label_inputs[LABEL_FIELD_CVV as usize];
        let comments_val = &fd.label_inputs[LABEL_FIELD_COMMENTS as usize];

        let digits_count = num_val.chars().filter(|ch| ch.is_ascii_digit()).count();
        let name_err = fd.label_field_submitted && name_val.trim().is_empty();
        let num_err = fd.label_field_submitted && digits_count < 12;
        let cvv_err = fd.label_field_submitted && cvv_val.trim().len() < 3;
        let all_valid = fd.label_field_submitted && !name_err && !num_err && !cvv_err;

        // Name on Card
        let name_act = crate::Msg::Demo(crate::DemoMsg::Label(crate::LabelMsg::Focus(
            LABEL_FIELD_CARD_NAME as usize,
        )));
        let name_input = ui!(arena, t =>
            TextInput(
                name_val,
                placeholder: "Evil Rabbit",
                focused: self.focused_field == Some(FocusedField::LabelField(LABEL_FIELD_CARD_NAME)),
                invalid: name_err,
                width: inner_w,
                field_id: crate::fields_bridge::fid(crate::FocusedField::LabelField(
                    LABEL_FIELD_CARD_NAME,
                )),
                on_click: name_act,
            )
        );
        let mut name_slots = vec![
            ui!(arena, t =>
                FieldLabel("Name on Card", required: true, invalid: name_err, html_for: name_act)
            ),
            name_input,
        ];
        if name_err {
            name_slots.push(ui!(arena, t => FieldError("Enter the cardholder name.")));
        }
        let f_name = ui!(arena, t => Field(name_slots));

        // Card Number
        let num_act = crate::Msg::Demo(crate::DemoMsg::Label(crate::LabelMsg::Focus(
            LABEL_FIELD_CARD_NUM as usize,
        )));
        let num_input = ui!(arena, t =>
            TextInput(
                num_val,
                placeholder: "1234 5678 9012 3456",
                focused: self.focused_field == Some(FocusedField::LabelField(LABEL_FIELD_CARD_NUM)),
                invalid: num_err,
                width: inner_w,
                field_id: crate::fields_bridge::fid(crate::FocusedField::LabelField(LABEL_FIELD_CARD_NUM)),
                on_click: num_act,
            )
        );
        let mut num_slots = vec![
            ui!(arena, t =>
                FieldLabel("Card Number", required: true, invalid: num_err, html_for: num_act)
            ),
            num_input,
            ui!(arena, t => FieldDescription("Enter your 16-digit card number")),
        ];
        if num_err {
            num_slots.push(ui!(arena, t =>
                FieldError("Card number must contain at least 12 digits.")
            ));
        }
        let f_num = ui!(arena, t => Field(num_slots));

        let cvv_act = crate::Msg::Demo(crate::DemoMsg::Label(crate::LabelMsg::Focus(
            LABEL_FIELD_CVV as usize,
        )));

        let expiry_row = ui!(arena, t =>
            Row(
                wrap,
                w_full,
                items_end,
                gap: t.space.sm,
                children: [
                    Column(
                        gap: 4.0,
                        children: [
                            FieldLabel(
                                "Month",
                                html_for: crate::Msg::Demo(crate::DemoMsg::Label(
                                    crate::LabelMsg::FieldMonthNext,
                                )),
                            ),
                            // Expiry Month / Year / CVV responsive row
                            Button(
                                format!("Month: {}", MONTHS[fd.label_field_month]),
                                variant: ButtonVariant::Outline,
                                size: ControlSize::Sm,
                                trailing_icon: IconKind::ChevronDown,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Label(
                                    crate::LabelMsg::FieldMonthNext,
                                )),
                            ),
                        ],
                    ),
                    Column(
                        gap: 4.0,
                        children: [
                            FieldLabel(
                                "Year",
                                html_for: crate::Msg::Demo(crate::DemoMsg::Label(
                                    crate::LabelMsg::FieldYearNext,
                                )),
                            ),
                            Button(
                                format!("Year: {}", YEARS[fd.label_field_year]),
                                variant: ButtonVariant::Outline,
                                size: ControlSize::Sm,
                                trailing_icon: IconKind::ChevronDown,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Label(
                                    crate::LabelMsg::FieldYearNext,
                                )),
                            ),
                        ],
                    ),
                    Column(
                        gap: 4.0,
                        children: [
                            FieldLabel("CVV", required: true, invalid: cvv_err, html_for: cvv_act),
                            TextInput(
                                cvv_val,
                                placeholder: "123",
                                size: ControlSize::Sm,
                                focused: self.focused_field
                                    == Some(FocusedField::LabelField(LABEL_FIELD_CVV)),
                                invalid: cvv_err,
                                width: 86.0,
                                field_id: crate::fields_bridge::fid(crate::FocusedField::LabelField(
                                    LABEL_FIELD_CVV,
                                )),
                                on_click: cvv_act,
                            ),
                        ],
                    ),
                ],
            )
        );

        // Billing Address section
        let sep_billing = Separator::horizontal().build(arena, t);
        let billing_hdr = ui!(arena, t =>
            Text("Billing Address", color: c.text, size: t.type_scale.small, weight: SemiBold)
        );
        let billing_sub = ui!(arena, t =>
            Text(
                "The billing address associated with your payment method",
                color: c.text_muted,
                size: t.type_scale.caption,
            )
        );
        let same_row = ui!(arena, t =>
            Row(
                wrap,
                items_center,
                gap: t.space.sm,
                children: [
                    Checkbox::from_bool(fd.label_field_same_addr).on_click(crate::Msg::Demo(
                        crate::DemoMsg::Label(crate::LabelMsg::FieldSameAddr),
                    )),
                    Label(
                        "Same as shipping address",
                        html_for: crate::Msg::Demo(crate::DemoMsg::Label(crate::LabelMsg::FieldSameAddr)),
                        no_wrap: true,
                    ),
                ],
            )
        );

        // Comments field
        let sep_comments = Separator::horizontal().build(arena, t);
        let comments_act = crate::Msg::Demo(crate::DemoMsg::Label(crate::LabelMsg::Focus(
            LABEL_FIELD_COMMENTS as usize,
        )));
        let f_comments = ui!(arena, t =>
            Field(
                [
                    FieldLabel("Comments", optional: true, html_for: comments_act),
                    TextArea(
                        comments_val,
                        placeholder: "Add any additional comments",
                        min_rows: 3,
                        width: inner_w,
                        focused: self.focused_field
                            == Some(FocusedField::LabelField(LABEL_FIELD_COMMENTS)),
                        field_id: crate::fields_bridge::fid(crate::FocusedField::LabelField(
                            LABEL_FIELD_COMMENTS,
                        )),
                        on_click: comments_act,
                    ),
                ],
            )
        );
        let action_row = ui!(arena, t =>
            Row(
                wrap,
                items_center,
                gap: t.space.sm,
                children: [
                    // Submit & Cancel action row
                    Button(
                        "Submit",
                        variant: ButtonVariant::Primary,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Demo(crate::DemoMsg::Label(crate::LabelMsg::FieldSubmit)),
                    ),
                    Button(
                        "Cancel",
                        variant: ButtonVariant::Outline,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Demo(crate::DemoMsg::Label(crate::LabelMsg::FieldReset)),
                    ),
                    if all_valid {
                        Badge("Payment details verified", tone: BadgeTone::Success)
                    } else if fd.label_field_submitted {
                        Badge("Fix highlighted fields", tone: BadgeTone::Danger)
                    }
                ],
            )
        );

        let wrapped = ui!(arena, t =>
            Column(
                w: card_w,
                child: Card::new("Payment Method")
                    .subtitle("All transactions are secure and encrypted")
                    .children([
                        f_name,
                        f_num,
                        expiry_row,
                        sep_billing,
                        billing_hdr,
                        billing_sub,
                        same_row,
                        sep_comments,
                        f_comments,
                        action_row,
                    ]),
            )
        );
        self.label_section(
            arena,
            ANCHOR_LABEL_FIELD,
            "Label in Field",
            "Click any FieldLabel to focus its input, type to edit, cycle Month/Year, toggle billing address, or press Submit to test live FieldError validation.",
            wrapped,
        )
    }
}
