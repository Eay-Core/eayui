//! Interactive shadcn Base-Nova documentation page for [`Field`]
//! (`ComponentId::FormField`, routes `#/docs/components/form-field` & `#/docs/components/field`).

use crate::DocsApp;
use crate::anchors::*;
use crate::previews::PreviewState;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, Checkbox, ControlSize, ControlState, Field,
    FieldDescription, FieldGroup, FieldLabel, FieldLegend, FieldOrientation, FieldSeparator,
    FieldSet, Select, SelectOption, Slider, TextArea, TextInput,
};
use eayui_core::{EayTheme, NodeId, UiArena, div, text, text_medium};

const MONTHS: [&str; 6] = ["01", "03", "06", "09", "11", "12"];
const YEARS: [&str; 5] = ["2026", "2027", "2028", "2029", "2030"];
const DEPTS: [&str; 5] = [
    "Engineering",
    "Design",
    "Marketing",
    "Sales",
    "Customer Support",
];

/// Builds the Base-Nova Payment Method / Billing Address / Comments hero form preview.
pub(crate) fn build_field_hero_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &PreviewState,
) -> NodeId {
    let ft = &state.ft;
    let c = &theme.colors;

    let pay_legend = FieldLegend::new("Payment Method").build(arena, theme);
    let pay_desc =
        FieldDescription::new("All transactions are secure and encrypted").build(arena, theme);

    let name_lbl = FieldLabel::new("Name on Card")
        .html_for(crate::Msg::Demo(crate::DemoMsg::Ft(
            crate::demo_msg::FtMsg::Focus(0),
        )))
        .required(true)
        .build(arena, theme);
    let name_in = TextInput::new(&ft.hero_card_name)
        .placeholder("Evil Rabbit")
        .focused(ft.focused_slot == Some(0))
        .field_id(crate::fields_bridge::fid(crate::FocusedField::FtField(0)))
        .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(
            crate::demo_msg::FtMsg::Focus(0),
        )))
        .build(arena, theme);
    let name_field = Field::new([name_lbl, name_in]).build(arena, theme);

    let num_lbl = FieldLabel::new("Card Number")
        .html_for(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(1))))
        .required(true)
        .build(arena, theme);
    let num_in = TextInput::new(&ft.hero_card_number)
        .placeholder("1234 5678 9012 3411")
        .focused(ft.focused_slot == Some(1))
        .field_id(crate::fields_bridge::fid(crate::FocusedField::FtField(1)))
        .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(1))))
        .build(arena, theme);
    let num_desc = FieldDescription::new("Enter your 16-digit card number").build(arena, theme);
    let num_field = Field::new([num_lbl, num_in, num_desc]).build(arena, theme);

    let m_opts: Vec<SelectOption<'_>> = MONTHS
        .iter()
        .enumerate()
        .map(|(i, m)| {
            SelectOption::new(
                *m,
                crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::HeroMonthOpt(i))),
            )
        })
        .collect();
    let m_lbl = FieldLabel::new("Month").build(arena, theme);
    let m_sel = Select::new(m_opts, Some(ft.hero_month_idx))
        .placeholder("MM")
        .open(ft.hero_month_open)
        .size(ControlSize::Sm)
        .on_toggle(crate::Msg::Demo(crate::DemoMsg::Ft(
            crate::FtMsg::HeroMonthToggle,
        )))
        .build(arena, theme);
    let m_field = div()
        .col()
        .grow(1.0)
        .min_w(90.0)
        .child(Field::new([m_lbl, m_sel]).build(arena, theme))
        .build(arena);

    let y_opts: Vec<SelectOption<'_>> = YEARS
        .iter()
        .enumerate()
        .map(|(i, y)| {
            SelectOption::new(
                *y,
                crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::HeroYearOpt(i))),
            )
        })
        .collect();
    let y_lbl = FieldLabel::new("Year").build(arena, theme);
    let y_sel = Select::new(y_opts, Some(ft.hero_year_idx))
        .placeholder("YYYY")
        .open(ft.hero_year_open)
        .size(ControlSize::Sm)
        .on_toggle(crate::Msg::Demo(crate::DemoMsg::Ft(
            crate::FtMsg::HeroYearToggle,
        )))
        .build(arena, theme);
    let y_field = div()
        .col()
        .grow(1.0)
        .min_w(100.0)
        .child(Field::new([y_lbl, y_sel]).build(arena, theme))
        .build(arena);

    let cvv_lbl = FieldLabel::new("CVV")
        .html_for(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(2))))
        .build(arena, theme);
    let cvv_in = TextInput::new(&ft.hero_cvv)
        .placeholder("123")
        .size(ControlSize::Sm)
        .focused(ft.focused_slot == Some(2))
        .field_id(crate::fields_bridge::fid(crate::FocusedField::FtField(2)))
        .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(2))))
        .build(arena, theme);
    let cvv_field = div()
        .col()
        .grow(1.0)
        .min_w(80.0)
        .child(Field::new([cvv_lbl, cvv_in]).build(arena, theme))
        .build(arena);

    let exp_row = div()
        .row()
        .w_full()
        .items_start()
        .gap(theme.space.sm)
        .children([m_field, y_field, cvv_field])
        .build(arena);

    let pay_grp = FieldGroup::new([name_field, num_field, exp_row]).build(arena, theme);
    let pay_set = FieldSet::new([pay_legend, pay_desc, pay_grp]).build(arena, theme);

    let sep1 = FieldSeparator::new().build(arena, theme);

    let bill_legend = FieldLegend::new("Billing Address").build(arena, theme);
    let bill_desc =
        FieldDescription::new("The billing address associated with your payment method")
            .build(arena, theme);
    let same_cb = Checkbox::from_bool(ft.hero_billing_same)
        .label("Same as shipping address")
        .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(
            crate::FtMsg::HeroBillingSame,
        )))
        .build(arena, theme);
    let bill_field = Field::new([same_cb])
        .orientation(FieldOrientation::Horizontal)
        .build(arena, theme);
    let bill_set = FieldSet::new([bill_legend, bill_desc, bill_field]).build(arena, theme);

    let sep2 = FieldSeparator::new().build(arena, theme);

    let comm_lbl = FieldLabel::new("Comments")
        .optional(true)
        .html_for(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(3))))
        .build(arena, theme);
    let comm_area = TextArea::new(&ft.hero_comments)
        .placeholder("Add any additional comments")
        .min_rows(2)
        .state(ControlState {
            focused: ft.focused_slot == Some(3),
            disabled: false,
        })
        .field_id(crate::fields_bridge::fid(crate::FocusedField::FtField(3)))
        .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(3))))
        .build(arena, theme);
    let comm_field = Field::new([comm_lbl, comm_area]).build(arena, theme);

    let submit = Button::new("Submit")
        .variant(ButtonVariant::Primary)
        .size(ControlSize::Sm)
        .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(
            crate::FtMsg::HeroSubmit,
        )))
        .build(arena, theme);
    let cancel = Button::new("Cancel")
        .variant(ButtonVariant::Outline)
        .size(ControlSize::Sm)
        .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(
            crate::FtMsg::HeroCancel,
        )))
        .build(arena, theme);
    let mut actions = vec![submit, cancel];
    if let Some(msg) = ft.hero_status {
        actions.push(Badge::new(msg).tone(BadgeTone::Success).build(arena, theme));
    }
    let btn_row = div()
        .row()
        .items_center()
        .wrap()
        .gap(theme.space.sm)
        .children(actions)
        .build(arena);

    let form =
        FieldGroup::new([pay_set, sep1, bill_set, sep2, comm_field, btn_row]).build(arena, theme);

    div()
        .col()
        .w_full()
        .max_w(460.0)
        .p(theme.space.lg)
        .bg(c.surface)
        .border(1.0, c.border)
        .rounded(theme.radius.lg)
        .child(form)
        .build(arena)
}

impl DocsApp {
    pub(super) fn examples_field(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let mut cards = vec![
            self.field_sec_composition(arena),
            self.field_sec_input(arena),
            self.field_sec_textarea(arena),
            self.field_sec_select(arena),
            self.field_sec_slider(arena),
            self.field_sec_fieldset(arena),
        ];
        cards.extend(self.examples_field_extra(arena));
        cards
    }

    fn field_sec_composition(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let tree_lines = [
            "FieldSet",
            "├── FieldLegend (Legend | Label)",
            "├── FieldDescription",
            "└── FieldGroup",
            "    ├── Field (Vertical | Horizontal | Responsive)",
            "    │   ├── FieldLabel  (or FieldLabel::choice_card)",
            "    │   ├── FieldContent -> FieldTitle + FieldDescription",
            "    │   ├── [Input / TextArea / Select / Slider / Switch / Checkbox / RadioGroup]",
            "    │   └── FieldError  (single message or FieldError::list)",
            "    └── FieldSeparator (hairline or inline label)",
        ];
        let mut rows = Vec::with_capacity(tree_lines.len() + 1);
        for line in tree_lines {
            rows.push(text(arena, line, c.text, t.type_scale.caption));
        }
        let note = text_medium(
            arena,
            "Tip: Pair Field with FieldSet + FieldLegend for semantic grouping, and use FieldLabel::choice_card for selectable card options.",
            c.text_muted,
            t.type_scale.caption,
        );
        rows.push(note);
        let box_node = div()
            .col()
            .w_full()
            .gap(4.0)
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children(rows)
            .build(arena);
        let framed = self.example_frame(
            arena,
            "Composition & Anatomy",
            "Field is designed to compose cleanly with every input primitive in eayui-components.",
            box_node,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_FIELD_COMPOSITION)
            .child(framed)
            .build(arena)
    }

    fn field_sec_input(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let ft = &self.preview.ft;
        let lbl = FieldLabel::new("Username")
            .html_for(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(4))))
            .build(arena, t);
        let inp = TextInput::new(&ft.demo_username)
            .placeholder("Max Leiter")
            .focused(ft.focused_slot == Some(4))
            .field_id(crate::fields_bridge::fid(crate::FocusedField::FtField(4)))
            .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(4))))
            .build(arena, t);
        let desc =
            FieldDescription::new("Choose a unique username for your account.").build(arena, t);
        let field = Field::new([lbl, inp, desc]).build(arena, t);
        let stage = div().col().w_full().max_w(380.0).child(field).build(arena);
        let framed = self.example_frame(
            arena,
            "Input",
            "Standard vertical Field with clickable FieldLabel, live TextInput, and FieldDescription.",
            stage,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_FIELD_INPUT)
            .child(framed)
            .build(arena)
    }

    fn field_sec_textarea(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let ft = &self.preview.ft;
        let lbl = FieldLabel::new("Feedback")
            .html_for(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(5))))
            .build(arena, t);
        let area = TextArea::new(&ft.demo_feedback)
            .placeholder("Your feedback helps us improve...")
            .min_rows(3)
            .state(ControlState {
                focused: ft.focused_slot == Some(5),
                disabled: false,
            })
            .field_id(crate::fields_bridge::fid(crate::FocusedField::FtField(5)))
            .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(5))))
            .build(arena, t);
        let desc = FieldDescription::new("Share your thoughts about our service.").build(arena, t);
        let field = Field::new([lbl, area, desc]).build(arena, t);
        let stage = div().col().w_full().max_w(380.0).child(field).build(arena);
        let framed = self.example_frame(
            arena,
            "Textarea",
            "Multi-line TextArea wrapped in a Field with label focus activation and helper text.",
            stage,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_FIELD_TEXTAREA)
            .child(framed)
            .build(arena)
    }

    fn field_sec_select(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let ft = &self.preview.ft;
        let lbl = FieldLabel::new("Department").build(arena, t);
        let opts: Vec<SelectOption<'_>> = DEPTS
            .iter()
            .enumerate()
            .map(|(i, d)| {
                SelectOption::new(
                    *d,
                    crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::SelectOpt(i))),
                )
            })
            .collect();
        let sel = Select::new(opts, ft.demo_dept_idx)
            .placeholder("Choose department")
            .open(ft.demo_dept_open)
            .on_toggle(crate::Msg::Demo(crate::DemoMsg::Ft(
                crate::FtMsg::SelectToggle,
            )))
            .build(arena, t);
        let desc = FieldDescription::new("Select your department or area of work.").build(arena, t);
        let field = Field::new([lbl, sel, desc]).build(arena, t);
        let stage = div().col().w_full().max_w(380.0).child(field).build(arena);
        let framed = self.example_frame(
            arena,
            "Select",
            "Field composed with an interactive Select dropdown and contextual helper copy.",
            stage,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_FIELD_SELECT)
            .child(framed)
            .build(arena)
    }

    fn field_sec_slider(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let ft = &self.preview.ft;
        let lbl = FieldLabel::new("Price Range").build(arena, t);
        let desc = FieldDescription::new(format!(
            "Set your budget target (${:.0} — drag or click track).",
            ft.demo_budget
        ))
        .build(arena, t);
        let slider = Slider::new(ft.demo_budget, 100.0, 1000.0)
            .step(25.0)
            .width(340.0)
            .on_change(crate::Msg::Demo(crate::DemoMsg::Ft(
                crate::FtMsg::SliderDrag,
            )))
            .build(arena, t);
        let field = Field::new([lbl, desc, slider]).build(arena, t);
        let stage = div().col().w_full().max_w(380.0).child(field).build(arena);
        let framed = self.example_frame(
            arena,
            "Slider",
            "Continuous GPU Slider paired with live FieldDescription value formatting.",
            stage,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_FIELD_SLIDER)
            .child(framed)
            .build(arena)
    }

    fn field_sec_fieldset(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let ft = &self.preview.ft;
        let legend = FieldLegend::new("Address Information").build(arena, t);
        let desc =
            FieldDescription::new("We need your address to deliver your order.").build(arena, t);

        let st_lbl = FieldLabel::new("Street Address")
            .html_for(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(6))))
            .build(arena, t);
        let st_in = TextInput::new(&ft.demo_street)
            .placeholder("123 Main St")
            .focused(ft.focused_slot == Some(6))
            .field_id(crate::fields_bridge::fid(crate::FocusedField::FtField(6)))
            .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(6))))
            .build(arena, t);
        let st_field = Field::new([st_lbl, st_in]).build(arena, t);

        let city_lbl = FieldLabel::new("City")
            .html_for(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(7))))
            .build(arena, t);
        let city_in = TextInput::new(&ft.demo_city)
            .placeholder("New York")
            .focused(ft.focused_slot == Some(7))
            .field_id(crate::fields_bridge::fid(crate::FocusedField::FtField(7)))
            .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(7))))
            .build(arena, t);
        let city_wrap = div()
            .col()
            .grow(1.0)
            .child(Field::new([city_lbl, city_in]).build(arena, t))
            .build(arena);

        let zip_lbl = FieldLabel::new("Postal Code")
            .html_for(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(8))))
            .build(arena, t);
        let zip_in = TextInput::new(&ft.demo_zip)
            .placeholder("90502")
            .focused(ft.focused_slot == Some(8))
            .field_id(crate::fields_bridge::fid(crate::FocusedField::FtField(8)))
            .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(8))))
            .build(arena, t);
        let zip_wrap = div()
            .col()
            .grow(1.0)
            .child(Field::new([zip_lbl, zip_in]).build(arena, t))
            .build(arena);

        let pair = div()
            .row()
            .w_full()
            .gap(t.space.sm)
            .children([city_wrap, zip_wrap])
            .build(arena);

        let grp = FieldGroup::new([st_field, pair]).build(arena, t);
        let fs = FieldSet::new([legend, desc, grp]).build(arena, t);
        let stage = div().col().w_full().max_w(420.0).child(fs).build(arena);
        let framed = self.example_frame(
            arena,
            "Fieldset",
            "Group related inputs inside FieldSet with FieldLegend and multi-column FieldGroup rows.",
            stage,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_FIELD_FIELDSET)
            .child(framed)
            .build(arena)
    }
}
