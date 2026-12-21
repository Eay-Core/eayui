//! Interactive showcase examples for `/docs/components/popover` featuring smooth
//! 120 FPS GPU spring entrance/exit animations, Start/Center/End alignment, live
//! interactive form inputs, and RTL mirroring.

use crate::DocsApp;
use crate::anchors::*;
use crate::previews::*;
use eayui_components::{
    Button, ButtonVariant, CodeBlock, ControlSize, Popover, PopoverAlign, PopoverContent,
    PopoverDescription, PopoverDirection, PopoverHeader, PopoverTitle, PopoverTrigger,
};
use eayui_core::{AccessRole, Accessible, EayTheme, NodeId, UiArena, div, text, text_medium};

const ANIM_POP_HERO: u64 = 0x504F_0001;
const ANIM_POP_BASIC: u64 = 0x504F_0002;
const ANIM_POP_ALIGN_BASE: u64 = 0x504F_0010;
const ANIM_POP_FORM: u64 = 0x504F_0020;
const ANIM_POP_RTL: u64 = 0x504F_0030;

fn dim_input_row(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: &str,
    value: &str,
    focused: bool,
    on_click: impl Into<eayui_core::Action>,
    rtl: bool,
) -> NodeId {
    let c = &theme.colors;
    let lbl = div()
        .w(88.0)
        .shrink_0()
        .child(text_medium(arena, label, c.text, theme.type_scale.caption))
        .build(arena);

    let mut val_parts = Vec::with_capacity(2);
    val_parts.push(text(arena, value, c.text, theme.type_scale.small));
    if focused {
        val_parts.push(div().w(2.0).h(13.0).bg(c.accent).rounded(1.0).build(arena));
    }

    let field = div()
        .row()
        .grow(1.0)
        .min_w(0.0)
        .h(30.0)
        .items_center()
        .gap(2.0)
        .px(8.0)
        .bg(c.surface)
        .border(
            if focused { 1.5 } else { 1.0 },
            if focused { c.accent } else { c.border_strong },
        )
        .rounded(theme.radius.sm)
        .on_click(on_click)
        .accessible(Accessible::new(AccessRole::TextInput, label).value(value))
        .children(val_parts)
        .build(arena);

    let children = if rtl { [field, lbl] } else { [lbl, field] };
    div()
        .row()
        .w_full()
        .items_center()
        .gap(8.0)
        .children(children)
        .build(arena)
}

/// Hero preview for `/docs/components/popover` (Dimensions popover with smooth GPU spring).
pub(crate) fn build_popover_hero_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &PreviewState,
) -> NodeId {
    let q = &state.qpn;
    let trig = PopoverTrigger::new(
        Button::new("Open popover")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Pop(
                crate::PopMsg::HeroToggle,
            )))
            .build(arena, theme),
    )
    .build();

    let header = PopoverHeader::new([
        PopoverTitle::new("Dimensions").build(arena, theme),
        PopoverDescription::new("Set the dimensions for the layer.").build(arena, theme),
    ])
    .build(arena);

    let labels = ["Width", "Max. width", "Height", "Max. height"];
    let rows: Vec<NodeId> = labels
        .iter()
        .enumerate()
        .map(|(i, lbl)| {
            dim_input_row(
                arena,
                theme,
                lbl,
                &q.pop_dim_values[i],
                q.focused_slot == Some(i as u8),
                crate::Msg::Demo(crate::DemoMsg::Pop(crate::PopMsg::DimFocus(i))),
                false,
            )
        })
        .collect();
    let grid = div().col().w_full().gap(6.0).children(rows).build(arena);

    let content = PopoverContent::new([header, grid]).build(arena);
    let pop = Popover::new(trig, content)
        .open(q.pop_hero_open)
        .align(PopoverAlign::Center)
        .width(300.0)
        .anim_id(ANIM_POP_HERO)
        .on_dismiss(crate::Msg::Demo(crate::DemoMsg::Pop(
            crate::PopMsg::HeroDismiss,
        )))
        .build(arena, theme);

    div()
        .col()
        .w_full()
        .min_h(260.0)
        .items_center()
        .justify_start()
        .py(8.0)
        .child(pop)
        .build(arena)
}

impl DocsApp {
    /// Scrollable shadcn Base-Nova examples for `/docs/components/popover`.
    pub(crate) fn examples_popover(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let q = &self.preview.qpn;

        // 1. Composition
        let comp_code = CodeBlock::new(
            "Popover::new(PopoverTrigger::new(btn).build(), content)\n    .open(is_open)\n    .align(PopoverAlign::Center)\n    .anim_id(ANIM_POP)\n    .on_dismiss(ACT_DISMISS)\n    .build(arena, theme)",
        )
        .filename("popover_composition.rs")
        .language("rust")
        .build(arena, t);
        let s_comp = div()
            .anchor(ANCHOR_POP_COMPOSITION)
            .col()
            .w_full()
            .child(self.example_frame(
                arena,
                "Composition",
                "Compose Popover with PopoverTrigger, PopoverContent, PopoverHeader, PopoverTitle, and PopoverDescription. Add .anim_id(...) for 120 FPS GPU spring entrance & exit.",
                comp_code,
            ))
            .build(arena);

        // 2. Basic
        let basic_trig = Button::new("Open Popover")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Pop(
                crate::PopMsg::BasicToggle,
            )))
            .build(arena, t);
        let basic_body = PopoverContent::new([PopoverHeader::new([
            PopoverTitle::new("Dimensions").build(arena, t),
            PopoverDescription::new("Set the dimensions for the layer.").build(arena, t),
        ])
        .build(arena)])
        .build(arena);
        let basic_pop = Popover::new(basic_trig, basic_body)
            .open(q.pop_basic_open)
            .align(PopoverAlign::Start)
            .width(260.0)
            .anim_id(ANIM_POP_BASIC)
            .on_dismiss(crate::Msg::Demo(crate::DemoMsg::Pop(
                crate::PopMsg::BasicDismiss,
            )))
            .build(arena, t);
        let basic_stage = div()
            .col()
            .w_full()
            .min_h(130.0)
            .items_center()
            .child(basic_pop)
            .build(arena);
        let s_basic = div()
            .anchor(ANCHOR_POP_BASIC)
            .col()
            .w_full()
            .child(self.example_frame(
                arena,
                "Basic",
                "A smooth spring-animated popover with PopoverHeader, PopoverTitle, and PopoverDescription.",
                basic_stage,
            ))
            .build(arena);

        // 3. Align (Start, Center, End)
        let aligns = [
            ("Start", PopoverAlign::Start, "Aligned to inline-start."),
            ("Center", PopoverAlign::Center, "Centered beneath trigger."),
            ("End", PopoverAlign::End, "Aligned to inline-end."),
        ];
        let align_nodes: Vec<NodeId> = aligns
            .iter()
            .enumerate()
            .map(|(idx, (lbl, align, desc))| {
                let trig = Button::new(*lbl)
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Demo(crate::DemoMsg::Pop(crate::PopMsg::Align(
                        idx,
                    ))))
                    .build(arena, t);
                let body = PopoverContent::new([PopoverHeader::new([
                    PopoverTitle::new(format!("Align: {lbl}")).build(arena, t),
                    PopoverDescription::new(*desc).build(arena, t),
                ])
                .build(arena)])
                .build(arena);
                Popover::new(trig, body)
                    .open(q.pop_align_open == Some(idx))
                    .align(*align)
                    .width(210.0)
                    .anim_id(ANIM_POP_ALIGN_BASE + idx as u64)
                    .on_dismiss(crate::Msg::Demo(crate::DemoMsg::Pop(
                        crate::PopMsg::AlignDismiss,
                    )))
                    .build(arena, t)
            })
            .collect();
        let align_stage = div()
            .row()
            .wrap()
            .w_full()
            .min_h(140.0)
            .justify_center()
            .items_start()
            .gap(16.0)
            .children(align_nodes)
            .build(arena);
        let s_align = div()
            .anchor(ANCHOR_POP_ALIGN)
            .col()
            .w_full()
            .child(self.example_frame(
                arena,
                "Align",
                "Use .align(PopoverAlign::Start | Center | End) to align the floating surface relative to its trigger.",
                align_stage,
            ))
            .build(arena);

        // 4. With Form
        let form_trig = Button::new("Open Popover")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Pop(
                crate::PopMsg::FormToggle,
            )))
            .build(arena, t);
        let form_hdr = PopoverHeader::new([
            PopoverTitle::new("Dimensions").build(arena, t),
            PopoverDescription::new("Click any field below and type to edit live.").build(arena, t),
        ])
        .build(arena);
        let form_labels = ["Width", "Max. width", "Height", "Max. height"];
        let form_rows: Vec<NodeId> = form_labels
            .iter()
            .enumerate()
            .map(|(i, lbl)| {
                dim_input_row(
                    arena,
                    t,
                    lbl,
                    &q.pop_form_values[i],
                    q.focused_slot == Some(4 + i as u8),
                    crate::Msg::Demo(crate::DemoMsg::Pop(crate::PopMsg::FormFocus(i))),
                    false,
                )
            })
            .collect();
        let form_body = PopoverContent::new([
            form_hdr,
            div()
                .col()
                .w_full()
                .gap(6.0)
                .children(form_rows)
                .build(arena),
        ])
        .build(arena);
        let form_pop = Popover::new(form_trig, form_body)
            .open(q.pop_form_open)
            .align(PopoverAlign::Start)
            .width(300.0)
            .anim_id(ANIM_POP_FORM)
            .on_dismiss(crate::Msg::Demo(crate::DemoMsg::Pop(
                crate::PopMsg::FormDismiss,
            )))
            .build(arena, t);
        let form_stage = div()
            .col()
            .w_full()
            .min_h(160.0)
            .items_center()
            .child(form_pop)
            .build(arena);
        let s_form = div()
            .anchor(ANCHOR_POP_FORM)
            .col()
            .w_full()
            .child(self.example_frame(
                arena,
                "With Form",
                "A popover housing interactive form inputs with live focus ring and keyboard editing.",
                form_stage,
            ))
            .build(arena);

        // 5. RTL
        let rtl_trig = Button::new("Open Popover (RTL)")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Pop(
                crate::PopMsg::RtlToggle,
            )))
            .build(arena, t);
        let rtl_hdr = PopoverHeader::new([
            PopoverTitle::new("Dimensions [dir=\"rtl\"]").build(arena, t),
            PopoverDescription::new("Header alignment and inline-start anchor mirror cleanly.")
                .build(arena, t),
        ])
        .rtl(true)
        .build(arena);
        let rtl_row = dim_input_row(
            arena,
            t,
            "Width",
            "100%",
            false,
            crate::Msg::Demo(crate::DemoMsg::Pop(crate::PopMsg::RtlToggle)),
            true,
        );
        let rtl_body = PopoverContent::new([rtl_hdr, rtl_row])
            .rtl(true)
            .build(arena);
        let rtl_pop = Popover::new(rtl_trig, rtl_body)
            .open(q.pop_rtl_open)
            .align(PopoverAlign::Start)
            .direction(PopoverDirection::Rtl)
            .width(290.0)
            .anim_id(ANIM_POP_RTL)
            .on_dismiss(crate::Msg::Demo(crate::DemoMsg::Pop(
                crate::PopMsg::RtlDismiss,
            )))
            .build(arena, t);
        let rtl_stage = div()
            .col()
            .w_full()
            .min_h(150.0)
            .items_center()
            .child(rtl_pop)
            .build(arena);
        let s_rtl = div()
            .anchor(ANCHOR_POP_RTL)
            .col()
            .w_full()
            .child(self.example_frame(
                arena,
                "RTL",
                "Use .direction(PopoverDirection::Rtl) to mirror inline alignment and header flow.",
                rtl_stage,
            ))
            .build(arena);

        vec![s_comp, s_basic, s_align, s_form, s_rtl]
    }
}
