//! Complete shadcn Base-Nova Label documentation sections for `/docs/components/label`.

use crate::anchors::{
    ACT_SELECT_COMPONENT_BASE, ANCHOR_LABEL_CALLOUT, ANCHOR_LABEL_FIELD, ANCHOR_LABEL_RTL,
    ANCHOR_LABEL_STATES,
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
    Separator, TextArea, TextInput,
};
use eayui_core::{EayTheme, NodeId, UiArena, div, text, text_mono, text_semibold};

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

    // 1. Classic shadcn `label-demo`: Checkbox + linked Label (`html_for`)
    let cb = Checkbox::from_bool(fd.label_demo_terms)
        .on_click(crate::Msg::Demo(crate::DemoMsg::Label(
            crate::LabelMsg::DemoTerms,
        )))
        .build(arena, theme);
    let terms_lbl = Label::new("Accept terms and conditions")
        .html_for(crate::Msg::Demo(crate::DemoMsg::Label(
            crate::LabelMsg::DemoTerms,
        )))
        .no_wrap(true)
        .build(arena, theme);
    let terms_badge = Badge::new(if fd.label_demo_terms {
        "Accepted"
    } else {
        "Unchecked"
    })
    .tone(if fd.label_demo_terms {
        BadgeTone::Success
    } else {
        BadgeTone::Neutral
    })
    .build(arena, theme);
    let terms_row = div()
        .row()
        .wrap()
        .items_center()
        .gap(theme.space.sm)
        .children([cb, terms_lbl, terms_badge])
        .build(arena);

    let hint = text(
        arena,
        "Click the label text itself — Label::html_for(action) forwards clicks to the associated control.",
        c.text_muted,
        theme.type_scale.caption,
    );

    // 2. Usage snippet paired preview (`<Label htmlFor="email">Your email address</Label>`)
    let email_act = crate::Msg::Demo(crate::DemoMsg::Label(crate::LabelMsg::Focus(
        LABEL_FIELD_EMAIL as usize,
    )));
    let email_lbl = Label::new("Your email address")
        .html_for(email_act)
        .required(true)
        .build(arena, theme);
    let email_input = TextInput::new(&fd.label_inputs[LABEL_FIELD_EMAIL as usize])
        .placeholder("name@example.com")
        .focused(fd.label_email_focused)
        .width(panel_w)
        .field_id(crate::fields_bridge::fid(crate::FocusedField::LabelField(
            LABEL_FIELD_EMAIL,
        )))
        .on_click(email_act)
        .build(arena, theme);
    let email_field = Field::new([email_lbl, email_input]).build(arena, theme);

    div()
        .col()
        .w(panel_w)
        .gap(theme.space.md)
        .children([terms_row, email_field, hint])
        .build(arena)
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
        let frame = self.example_frame(arena, title, desc, body);
        div()
            .col()
            .w_full()
            .anchor(anchor)
            .child(frame)
            .build(arena)
    }

    pub(super) fn examples_label(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let fd = &self.preview.forms_demo;
        let card_w = (arena.viewport_width - 140.0).clamp(260.0, 440.0);

        // 1. Base-Nova Callout recommending Field / FormField
        let field_doc_act =
            ACT_SELECT_COMPONENT_BASE + catalog::index_of(ComponentId::FormField) as u64;
        let callout = AlertBanner::new(
            "Use Field for complete form controls",
            "For form fields, use Field (or FormField) which combines FieldLabel, FieldDescription, and FieldError with automatic invalid tinting and RTL alignment.",
        )
        .tone(BadgeTone::Accent)
        .build(arena, t);
        let open_field_btn = Button::new("Open FormField Documentation")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .trailing_icon(IconKind::ArrowRight)
            .on_click(field_doc_act)
            .build(arena, t);
        let callout_body = div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .children([callout, open_field_btn])
            .build(arena);
        let sec_callout = self.label_section(
            arena,
            ANCHOR_LABEL_CALLOUT,
            "Form Field Guidance",
            "Standalone Label handles single control labeling; compose Field + FieldLabel + FieldDescription + FieldError for full form ergonomics.",
            callout_body,
        );

        // 2. Label in Field (`field-demo` — Interactive Payment Method form)
        let sec_field = self.build_label_in_field_section(arena, card_w);

        // 3. States & Composition (Required, Optional, Disabled, Invalid, Leading Icon)
        let st_req = Field::new([
            FieldLabel::new("Workspace slug")
                .required(true)
                .html_for(crate::Msg::Demo(crate::DemoMsg::Label(
                    crate::LabelMsg::Focus(LABEL_FIELD_EMAIL as usize),
                )))
                .build(arena, t),
            FieldDescription::new("Required indicator renders a semantic danger `*`.")
                .build(arena, t),
        ])
        .build(arena, t);
        let st_opt = Field::new([
            Label::new("Company website")
                .optional(true)
                .leading_icon(IconKind::Sparkles)
                .build(arena, t),
            FieldDescription::new("Leading icon + muted `(optional)` cue.").build(arena, t),
        ])
        .build(arena, t);
        let st_dis = Field::new([
            Label::new("Organization ID (read-only)")
                .disabled(true)
                .html_for(crate::Msg::Demo(crate::DemoMsg::Label(
                    crate::LabelMsg::DemoTerms,
                )))
                .build(arena, t),
            TextInput::new("org_eayui_9f2a")
                .disabled(true)
                .width(card_w)
                .build(arena, t),
        ])
        .build(arena, t);
        let st_inv = Field::new([
            FieldLabel::new("API Signing Key")
                .required(true)
                .invalid(true)
                .build(arena, t),
            TextInput::new("sk_short")
                .invalid(true)
                .width(card_w)
                .build(arena, t),
            FieldError::new("Key must be at least 32 characters long.").build(arena, t),
        ])
        .build(arena, t);
        let states_body = div()
            .col()
            .w(card_w)
            .gap(t.space.md)
            .children([st_req, st_opt, st_dis, st_inv])
            .build(arena);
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
        let rtl_cb = Checkbox::from_bool(fd.label_rtl_terms)
            .direction(CheckboxDirection::Rtl)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Label(
                crate::LabelMsg::RtlTerms,
            )))
            .build(arena, t);
        let rtl_terms_lbl = Label::new("Accept terms and conditions (RTL)")
            .direction(LabelDirection::Rtl)
            .required(true)
            .html_for(crate::Msg::Demo(crate::DemoMsg::Label(
                crate::LabelMsg::RtlTerms,
            )))
            .no_wrap(true)
            .build(arena, t);
        let rtl_terms_row = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_end()
            .gap(t.space.sm)
            .children([rtl_terms_lbl, rtl_cb])
            .build(arena);

        let rtl_email_field = Field::new([
            FieldLabel::new("Your email address (RTL)")
                .required(true)
                .direction(LabelDirection::Rtl)
                .html_for(rtl_email_act)
                .build(arena, t),
            TextInput::new(&fd.label_inputs[LABEL_FIELD_RTL_EMAIL as usize])
                .placeholder("user@example.com")
                .focused(rtl_email_focused)
                .width(card_w)
                .field_id(crate::fields_bridge::fid(crate::FocusedField::LabelField(LABEL_FIELD_RTL_EMAIL)))
                .on_click(rtl_email_act)
                .build(arena, t),
            FieldDescription::new(
                "LabelDirection::Rtl aligns labels to inline-start on the right and mirrors icons & asterisks.",
            )
            .build(arena, t),
        ])
        .direction(LabelDirection::Rtl)
        .build(arena, t);

        let rtl_note = text_mono(
            arena,
            "Field::new([...]).direction(LabelDirection::Rtl)",
            c.text_muted,
            11.0,
        );
        let rtl_body = div()
            .col()
            .w(card_w)
            .items_end()
            .gap(t.space.md)
            .children([rtl_terms_row, rtl_email_field, rtl_note])
            .build(arena);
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
        let name_input = TextInput::new(name_val)
            .placeholder("Evil Rabbit")
            .focused(self.focused_field == Some(FocusedField::LabelField(LABEL_FIELD_CARD_NAME)))
            .invalid(name_err)
            .width(inner_w)
            .field_id(crate::fields_bridge::fid(crate::FocusedField::LabelField(
                LABEL_FIELD_CARD_NAME,
            )))
            .on_click(name_act)
            .build(arena, t);
        let mut name_slots = vec![
            FieldLabel::new("Name on Card")
                .required(true)
                .invalid(name_err)
                .html_for(name_act)
                .build(arena, t),
            name_input,
        ];
        if name_err {
            name_slots.push(FieldError::new("Enter the cardholder name.").build(arena, t));
        }
        let f_name = Field::new(name_slots).build(arena, t);

        // Card Number
        let num_act = crate::Msg::Demo(crate::DemoMsg::Label(crate::LabelMsg::Focus(
            LABEL_FIELD_CARD_NUM as usize,
        )));
        let num_input = TextInput::new(num_val)
            .placeholder("1234 5678 9012 3456")
            .focused(self.focused_field == Some(FocusedField::LabelField(LABEL_FIELD_CARD_NUM)))
            .invalid(num_err)
            .width(inner_w)
            .field_id(crate::fields_bridge::fid(crate::FocusedField::LabelField(
                LABEL_FIELD_CARD_NUM,
            )))
            .on_click(num_act)
            .build(arena, t);
        let mut num_slots = vec![
            FieldLabel::new("Card Number")
                .required(true)
                .invalid(num_err)
                .html_for(num_act)
                .build(arena, t),
            num_input,
            FieldDescription::new("Enter your 16-digit card number").build(arena, t),
        ];
        if num_err {
            num_slots.push(
                FieldError::new("Card number must contain at least 12 digits.").build(arena, t),
            );
        }
        let f_num = Field::new(num_slots).build(arena, t);

        // Expiry Month / Year / CVV responsive row
        let month_btn = Button::new(format!("Month: {}", MONTHS[fd.label_field_month]))
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .trailing_icon(IconKind::ChevronDown)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Label(
                crate::LabelMsg::FieldMonthNext,
            )))
            .build(arena, t);
        let f_month = div()
            .col()
            .gap(4.0)
            .children([
                FieldLabel::new("Month")
                    .html_for(crate::Msg::Demo(crate::DemoMsg::Label(
                        crate::LabelMsg::FieldMonthNext,
                    )))
                    .build(arena, t),
                month_btn,
            ])
            .build(arena);

        let year_btn = Button::new(format!("Year: {}", YEARS[fd.label_field_year]))
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .trailing_icon(IconKind::ChevronDown)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Label(
                crate::LabelMsg::FieldYearNext,
            )))
            .build(arena, t);
        let f_year = div()
            .col()
            .gap(4.0)
            .children([
                FieldLabel::new("Year")
                    .html_for(crate::Msg::Demo(crate::DemoMsg::Label(
                        crate::LabelMsg::FieldYearNext,
                    )))
                    .build(arena, t),
                year_btn,
            ])
            .build(arena);

        let cvv_act = crate::Msg::Demo(crate::DemoMsg::Label(crate::LabelMsg::Focus(
            LABEL_FIELD_CVV as usize,
        )));
        let cvv_input = TextInput::new(cvv_val)
            .placeholder("123")
            .size(ControlSize::Sm)
            .focused(self.focused_field == Some(FocusedField::LabelField(LABEL_FIELD_CVV)))
            .invalid(cvv_err)
            .width(86.0)
            .field_id(crate::fields_bridge::fid(crate::FocusedField::LabelField(
                LABEL_FIELD_CVV,
            )))
            .on_click(cvv_act)
            .build(arena, t);
        let f_cvv = div()
            .col()
            .gap(4.0)
            .children([
                FieldLabel::new("CVV")
                    .required(true)
                    .invalid(cvv_err)
                    .html_for(cvv_act)
                    .build(arena, t),
                cvv_input,
            ])
            .build(arena);

        let expiry_row = div()
            .row()
            .wrap()
            .w_full()
            .items_end()
            .gap(t.space.sm)
            .children([f_month, f_year, f_cvv])
            .build(arena);

        // Billing Address section
        let sep_billing = Separator::horizontal().build(arena, t);
        let billing_hdr = text_semibold(arena, "Billing Address", c.text, t.type_scale.small);
        let billing_sub = text(
            arena,
            "The billing address associated with your payment method",
            c.text_muted,
            t.type_scale.caption,
        );
        let same_cb = Checkbox::from_bool(fd.label_field_same_addr)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Label(
                crate::LabelMsg::FieldSameAddr,
            )))
            .build(arena, t);
        let same_lbl = Label::new("Same as shipping address")
            .html_for(crate::Msg::Demo(crate::DemoMsg::Label(
                crate::LabelMsg::FieldSameAddr,
            )))
            .no_wrap(true)
            .build(arena, t);
        let same_row = div()
            .row()
            .wrap()
            .items_center()
            .gap(t.space.sm)
            .children([same_cb, same_lbl])
            .build(arena);

        // Comments field
        let sep_comments = Separator::horizontal().build(arena, t);
        let comments_act = crate::Msg::Demo(crate::DemoMsg::Label(crate::LabelMsg::Focus(
            LABEL_FIELD_COMMENTS as usize,
        )));
        let comments_area = TextArea::new(comments_val)
            .placeholder("Add any additional comments")
            .min_rows(3)
            .width(inner_w)
            .focused(self.focused_field == Some(FocusedField::LabelField(LABEL_FIELD_COMMENTS)))
            .field_id(crate::fields_bridge::fid(crate::FocusedField::LabelField(
                LABEL_FIELD_COMMENTS,
            )))
            .on_click(comments_act)
            .build(arena, t);
        let f_comments = Field::new([
            FieldLabel::new("Comments")
                .optional(true)
                .html_for(comments_act)
                .build(arena, t),
            comments_area,
        ])
        .build(arena, t);

        // Submit & Cancel action row
        let submit_btn = Button::new("Submit")
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Label(
                crate::LabelMsg::FieldSubmit,
            )))
            .build(arena, t);
        let cancel_btn = Button::new("Cancel")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Label(
                crate::LabelMsg::FieldReset,
            )))
            .build(arena, t);
        let mut actions = vec![submit_btn, cancel_btn];
        if all_valid {
            actions.push(
                Badge::new("Payment details verified")
                    .tone(BadgeTone::Success)
                    .build(arena, t),
            );
        } else if fd.label_field_submitted {
            actions.push(
                Badge::new("Fix highlighted fields")
                    .tone(BadgeTone::Danger)
                    .build(arena, t),
            );
        }
        let action_row = div()
            .row()
            .wrap()
            .items_center()
            .gap(t.space.sm)
            .children(actions)
            .build(arena);

        let form_card = Card::new("Payment Method")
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
            ])
            .build(arena, t);

        let wrapped = div().col().w(card_w).child(form_card).build(arena);
        self.label_section(
            arena,
            ANCHOR_LABEL_FIELD,
            "Label in Field",
            "Click any FieldLabel to focus its input, type to edit, cycle Month/Year, toggle billing address, or press Submit to test live FieldError validation.",
            wrapped,
        )
    }
}
