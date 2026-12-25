//! Interactive shadcn Base-Nova documentation page for [`Field`]
//! (`ComponentId::FormField`, routes `#/docs/components/form-field` & `#/docs/components/field`).

use crate::DocsApp;
use crate::anchors::*;
use crate::previews::PreviewState;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, Checkbox, ControlSize, ControlState, Field,
    FieldDescription, FieldGroup, FieldLabel, FieldLegend, FieldOrientation, FieldSeparator,
    FieldSet, Select, SelectOption, Slider, TextArea, TextInput, ui,
};
use eayui_core::{EayTheme, NodeId, UiArena};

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

    let pay_legend = ui!(arena, theme => FieldLegend("Payment Method"));
    let pay_desc = ui!(arena, theme =>
        FieldDescription("All transactions are secure and encrypted")
    );

    let name_lbl = ui!(arena, theme =>
        FieldLabel(
            "Name on Card",
            html_for: crate::Msg::Demo(crate::DemoMsg::Ft(crate::demo_msg::FtMsg::Focus(0))),
            required: true,
        )
    );
    let name_in = ui!(arena, theme =>
        TextInput(
            &ft.hero_card_name,
            placeholder: "Evil Rabbit",
            focused: ft.focused_slot == Some(0),
            field_id: crate::fields_bridge::fid(crate::FocusedField::FtField(0)),
            on_click: crate::Msg::Demo(crate::DemoMsg::Ft(crate::demo_msg::FtMsg::Focus(0))),
        )
    );
    let name_field = ui!(arena, theme => Field([name_lbl, name_in]));

    let num_lbl = ui!(arena, theme =>
        FieldLabel(
            "Card Number",
            html_for: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(1))),
            required: true,
        )
    );
    let num_in = ui!(arena, theme =>
        TextInput(
            &ft.hero_card_number,
            placeholder: "1234 5678 9012 3411",
            focused: ft.focused_slot == Some(1),
            field_id: crate::fields_bridge::fid(crate::FocusedField::FtField(1)),
            on_click: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(1))),
        )
    );
    let num_desc = ui!(arena, theme => FieldDescription("Enter your 16-digit card number"));
    let num_field = ui!(arena, theme => Field([num_lbl, num_in, num_desc]));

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
    let m_lbl = ui!(arena, theme => FieldLabel("Month"));
    let m_sel = ui!(arena, theme =>
        Select(
            m_opts,
            Some(ft.hero_month_idx),
            placeholder: "MM",
            open: ft.hero_month_open,
            size: ControlSize::Sm,
            on_toggle: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::HeroMonthToggle)),
        )
    );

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
    let y_lbl = ui!(arena, theme => FieldLabel("Year"));
    let y_sel = ui!(arena, theme =>
        Select(
            y_opts,
            Some(ft.hero_year_idx),
            placeholder: "YYYY",
            open: ft.hero_year_open,
            size: ControlSize::Sm,
            on_toggle: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::HeroYearToggle)),
        )
    );

    let cvv_lbl = ui!(arena, theme =>
        FieldLabel("CVV", html_for: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(2))))
    );
    let cvv_in = ui!(arena, theme =>
        TextInput(
            &ft.hero_cvv,
            placeholder: "123",
            size: ControlSize::Sm,
            focused: ft.focused_slot == Some(2),
            field_id: crate::fields_bridge::fid(crate::FocusedField::FtField(2)),
            on_click: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(2))),
        )
    );

    let exp_row = ui!(arena, theme =>
        Row(
            w_full,
            items_start,
            gap: theme.space.sm,
            children: [
                Column(grow: 1.0, min_w: 90.0, child: Field([m_lbl, m_sel])),
                Column(grow: 1.0, min_w: 100.0, child: Field([y_lbl, y_sel])),
                Column(grow: 1.0, min_w: 80.0, child: Field([cvv_lbl, cvv_in])),
            ],
        )
    );

    let pay_grp = ui!(arena, theme => FieldGroup([name_field, num_field, exp_row]));
    let pay_set = ui!(arena, theme => FieldSet([pay_legend, pay_desc, pay_grp]));

    let sep1 = ui!(arena, theme => FieldSeparator());

    let bill_legend = ui!(arena, theme => FieldLegend("Billing Address"));
    let bill_desc = ui!(arena, theme =>
        FieldDescription("The billing address associated with your payment method")
    );
    let same_cb = Checkbox::from_bool(ft.hero_billing_same)
        .label("Same as shipping address")
        .on_click(crate::Msg::Demo(crate::DemoMsg::Ft(
            crate::FtMsg::HeroBillingSame,
        )))
        .build(arena, theme);
    let bill_field = ui!(arena, theme =>
        Field([same_cb], orientation: FieldOrientation::Horizontal)
    );
    let bill_set = ui!(arena, theme => FieldSet([bill_legend, bill_desc, bill_field]));

    let sep2 = ui!(arena, theme => FieldSeparator());

    let comm_lbl = ui!(arena, theme =>
        FieldLabel(
            "Comments",
            optional: true,
            html_for: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(3))),
        )
    );
    let comm_area = ui!(arena, theme =>
        TextArea(
            &ft.hero_comments,
            placeholder: "Add any additional comments",
            min_rows: 2,
            state: ControlState { focused: ft.focused_slot == Some(3), disabled: false, },
            field_id: crate::fields_bridge::fid(crate::FocusedField::FtField(3)),
            on_click: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(3))),
        )
    );
    let comm_field = ui!(arena, theme => Field([comm_lbl, comm_area]));
    let btn_row = ui!(arena, theme =>
        Row(
            items_center,
            wrap,
            gap: theme.space.sm,
            children: [
                Button(
                    "Submit",
                    variant: ButtonVariant::Primary,
                    size: ControlSize::Sm,
                    on_click: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::HeroSubmit)),
                ),
                Button(
                    "Cancel",
                    variant: ButtonVariant::Outline,
                    size: ControlSize::Sm,
                    on_click: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::HeroCancel)),
                ),
                if let Some(msg) = ft.hero_status {
                    Badge(msg, tone: BadgeTone::Success)
                }
            ],
        )
    );

    ui!(arena, theme =>
        Column(
            w_full,
            max_w: 460.0,
            p: theme.space.lg,
            bg: c.surface,
            border: (1.0, c.border),
            rounded: theme.radius.lg,
            child: FieldGroup([pay_set, sep1, bill_set, sep2, comm_field, btn_row]),
        )
    )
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
        let box_node = ui!(arena, t =>
            Column(
                w_full,
                gap: 4.0,
                p: t.space.md,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.md,
                children: [
                    for line in tree_lines {
                        Text(line, color: c.text, size: t.type_scale.caption)
                    }
                    Text(
                        "Tip: Pair Field with FieldSet + FieldLegend for semantic grouping, and use FieldLabel::choice_card for selectable card options.",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                        weight: Medium,
                    ),
                ],
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_FIELD_COMPOSITION,
                child: self.example_frame(
                    arena,
                    "Composition & Anatomy",
                    "Field is designed to compose cleanly with every input primitive in eayui-components.",
                    box_node,
                ),
            )
        )
    }

    fn field_sec_input(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let ft = &self.preview.ft;
        let lbl = ui!(arena, t =>
            FieldLabel(
                "Username",
                html_for: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(4))),
            )
        );
        let inp = ui!(arena, t =>
            TextInput(
                &ft.demo_username,
                placeholder: "Max Leiter",
                focused: ft.focused_slot == Some(4),
                field_id: crate::fields_bridge::fid(crate::FocusedField::FtField(4)),
                on_click: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(4))),
            )
        );
        let desc = ui!(arena, t => FieldDescription("Choose a unique username for your account."));
        let stage = ui!(arena, t => Column(w_full, max_w: 380.0, child: Field([lbl, inp, desc])));
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_FIELD_INPUT,
                child: self.example_frame(
                    arena,
                    "Input",
                    "Standard vertical Field with clickable FieldLabel, live TextInput, and FieldDescription.",
                    stage,
                ),
            )
        )
    }

    fn field_sec_textarea(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let ft = &self.preview.ft;
        let lbl = ui!(arena, t =>
            FieldLabel(
                "Feedback",
                html_for: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(5))),
            )
        );
        let area = ui!(arena, t =>
            TextArea(
                &ft.demo_feedback,
                placeholder: "Your feedback helps us improve...",
                min_rows: 3,
                state: ControlState { focused: ft.focused_slot == Some(5), disabled: false, },
                field_id: crate::fields_bridge::fid(crate::FocusedField::FtField(5)),
                on_click: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(5))),
            )
        );
        let desc = ui!(arena, t => FieldDescription("Share your thoughts about our service."));
        let stage = ui!(arena, t => Column(w_full, max_w: 380.0, child: Field([lbl, area, desc])));
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_FIELD_TEXTAREA,
                child: self.example_frame(
                    arena,
                    "Textarea",
                    "Multi-line TextArea wrapped in a Field with label focus activation and helper text.",
                    stage,
                ),
            )
        )
    }

    fn field_sec_select(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let ft = &self.preview.ft;
        let lbl = ui!(arena, t => FieldLabel("Department"));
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
        let sel = ui!(arena, t =>
            Select(
                opts,
                ft.demo_dept_idx,
                placeholder: "Choose department",
                open: ft.demo_dept_open,
                on_toggle: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::SelectToggle)),
            )
        );
        let desc = ui!(arena, t => FieldDescription("Select your department or area of work."));
        let stage = ui!(arena, t => Column(w_full, max_w: 380.0, child: Field([lbl, sel, desc])));
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_FIELD_SELECT,
                child: self.example_frame(
                arena,
                "Select",
                "Field composed with an interactive Select dropdown and contextual helper copy.",
                stage,
                ),
            )
        )
    }

    fn field_sec_slider(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let ft = &self.preview.ft;
        let lbl = ui!(arena, t => FieldLabel("Price Range"));
        let desc = ui!(arena, t =>
            FieldDescription(
                format!("Set your budget target (${:.0} — drag or click track).", ft.demo_budget),
            )
        );
        let slider = ui!(arena, t =>
            Slider(
                ft.demo_budget,
                100.0,
                1000.0,
                step: 25.0,
                width: 340.0,
                on_change: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::SliderDrag)),
            )
        );
        let stage = ui!(arena, t =>
            Column(w_full, max_w: 380.0, child: Field([lbl, desc, slider]))
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_FIELD_SLIDER,
                child: self.example_frame(
                    arena,
                    "Slider",
                    "Continuous GPU Slider paired with live FieldDescription value formatting.",
                    stage,
                ),
            )
        )
    }

    fn field_sec_fieldset(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let ft = &self.preview.ft;
        let legend = ui!(arena, t => FieldLegend("Address Information"));
        let desc = ui!(arena, t => FieldDescription("We need your address to deliver your order."));

        let st_lbl = ui!(arena, t =>
            FieldLabel(
                "Street Address",
                html_for: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(6))),
            )
        );
        let st_in = ui!(arena, t =>
            TextInput(
                &ft.demo_street,
                placeholder: "123 Main St",
                focused: ft.focused_slot == Some(6),
                field_id: crate::fields_bridge::fid(crate::FocusedField::FtField(6)),
                on_click: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(6))),
            )
        );
        let st_field = ui!(arena, t => Field([st_lbl, st_in]));

        let city_lbl = ui!(arena, t =>
            FieldLabel(
                "City",
                html_for: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(7))),
            )
        );
        let city_in = ui!(arena, t =>
            TextInput(
                &ft.demo_city,
                placeholder: "New York",
                focused: ft.focused_slot == Some(7),
                field_id: crate::fields_bridge::fid(crate::FocusedField::FtField(7)),
                on_click: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(7))),
            )
        );

        let zip_lbl = ui!(arena, t =>
            FieldLabel(
                "Postal Code",
                html_for: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(8))),
            )
        );
        let zip_in = ui!(arena, t =>
            TextInput(
                &ft.demo_zip,
                placeholder: "90502",
                focused: ft.focused_slot == Some(8),
                field_id: crate::fields_bridge::fid(crate::FocusedField::FtField(8)),
                on_click: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(8))),
            )
        );

        let pair = ui!(arena, t =>
            Row(
                w_full,
                gap: t.space.sm,
                children: [
                    Column(grow: 1.0, child: Field([city_lbl, city_in])),
                    Column(grow: 1.0, child: Field([zip_lbl, zip_in])),
                ],
            )
        );

        let grp = ui!(arena, t => FieldGroup([st_field, pair]));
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
                anchor: ANCHOR_FIELD_FIELDSET,
                child: self.example_frame(
                    arena,
                    "Fieldset",
                    "Group related inputs inside FieldSet with FieldLegend and multi-column FieldGroup rows.",
                    stage,
                ),
            )
        )
    }
}
