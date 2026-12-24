//! Interactive showcase examples for `/docs/components/popover` featuring smooth
//! 120 FPS GPU spring entrance/exit animations, Start/Center/End alignment, live
//! interactive form inputs, and RTL mirroring.

use crate::DocsApp;
use crate::anchors::*;
use crate::previews::*;
use eayui_components::{
    Button, ButtonVariant, CodeBlock, ControlSize, Popover, PopoverAlign, PopoverContent,
    PopoverDescription, PopoverDirection, PopoverHeader, PopoverTitle, PopoverTrigger, ui,
};
use eayui_core::{AccessRole, Accessible, EayTheme, NodeId, UiArena};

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
    let lbl = ui!(arena, theme =>
        Container(
            w: 88.0,
            shrink_0,
            child: Text(label, color: c.text, size: theme.type_scale.caption, weight: Medium),
        )
    );

    let field = ui!(arena, theme =>
        Row(
            grow: 1.0,
            min_w: 0.0,
            h: 30.0,
            items_center,
            gap: 2.0,
            px: 8.0,
            bg: c.surface,
            border: (
                if focused { 1.5 } else { 1.0 },
                if focused { c.accent } else { c.border_strong },
            ),
            rounded: theme.radius.sm,
            on_click: on_click,
            accessible: Accessible::new(AccessRole::TextInput, label).value(value),
            children: [
                Text(value, color: c.text, size: theme.type_scale.small),
                if focused {
                    Container(w: 2.0, h: 13.0, bg: c.accent, rounded: 1.0)
                }
            ],
        )
    );

    let children = if rtl { [field, lbl] } else { [lbl, field] };
    ui!(arena, theme => Row(w_full, items_center, gap: 8.0, children: [..children]))
}

/// Hero preview for `/docs/components/popover` (Dimensions popover with smooth GPU spring).
pub(crate) fn build_popover_hero_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &PreviewState,
) -> NodeId {
    let q = &state.qpn;
    let trig = PopoverTrigger::new(ui!(arena, theme =>
        Button(
            "Open popover",
            variant: ButtonVariant::Outline,
            size: ControlSize::Sm,
            on_click: crate::Msg::Demo(crate::DemoMsg::Pop(crate::PopMsg::HeroToggle)),
        )
    ))
    .build();

    let header = ui!(arena, theme =>
        PopoverHeader(
            [
                PopoverTitle("Dimensions"),
                PopoverDescription("Set the dimensions for the layer."),
            ],
        )
    );

    let labels = ["Width", "Max. width", "Height", "Max. height"];
    let grid = ui!(arena, theme =>
        Column(
            w_full,
            gap: 6.0,
            children: [
                for (i, lbl) in labels.iter().enumerate() {
                    dim_input_row(
                        arena,
                        theme,
                        lbl,
                        &q.pop_dim_values[i],
                        q.focused_slot == Some(i as u8),
                        crate::Msg::Demo(crate::DemoMsg::Pop(crate::PopMsg::DimFocus(i))),
                        false,
                    )
                }
            ],
        )
    );

    ui!(arena, theme =>
        Column(
            w_full,
            min_h: 260.0,
            items_center,
            justify_start,
            py: 8.0,
            child: Popover(
                trig,
                PopoverContent([header, grid]),
                open: q.pop_hero_open,
                align: PopoverAlign::Center,
                width: 300.0,
                anim_id: ANIM_POP_HERO,
                on_dismiss: crate::Msg::Demo(crate::DemoMsg::Pop(crate::PopMsg::HeroDismiss)),
            ),
        )
    )
}

impl DocsApp {
    /// Scrollable shadcn Base-Nova examples for `/docs/components/popover`.
    pub(crate) fn examples_popover(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let q = &self.preview.qpn;

        // 1. Composition
        let comp_code = ui!(arena, t =>
            CodeBlock(
                "Popover::new(PopoverTrigger::new(btn).build(), content)\n    .open(is_open)\n    .align(PopoverAlign::Center)\n    .anim_id(ANIM_POP)\n    .on_dismiss(ACT_DISMISS)\n    .build(arena, theme)",
                filename: "popover_composition.rs",
                language: "rust",
            )
        );
        let s_comp = ui!(arena, t =>
            Column(
                anchor: ANCHOR_POP_COMPOSITION,
                w_full,
                child: self.example_frame(
                    arena,
                    "Composition",
                    "Compose Popover with PopoverTrigger, PopoverContent, PopoverHeader, PopoverTitle, and PopoverDescription. Add .anim_id(...) for 120 FPS GPU spring entrance & exit.",
                    comp_code,
                ),
            )
        );

        // 2. Basic
        let basic_trig = ui!(arena, t =>
            Button(
                "Open Popover",
                variant: ButtonVariant::Outline,
                size: ControlSize::Sm,
                on_click: crate::Msg::Demo(crate::DemoMsg::Pop(crate::PopMsg::BasicToggle)),
            )
        );
        let basic_stage = ui!(arena, t =>
            Column(
                w_full,
                min_h: 130.0,
                items_center,
                child: Popover(
                    basic_trig,
                    PopoverContent(
                        [
                            PopoverHeader(
                                [
                                    PopoverTitle("Dimensions"),
                                    PopoverDescription("Set the dimensions for the layer."),
                                ],
                            ),
                        ],
                    ),
                    open: q.pop_basic_open,
                    align: PopoverAlign::Start,
                    width: 260.0,
                    anim_id: ANIM_POP_BASIC,
                    on_dismiss: crate::Msg::Demo(crate::DemoMsg::Pop(crate::PopMsg::BasicDismiss)),
                ),
            )
        );
        let s_basic = ui!(arena, t =>
            Column(
                anchor: ANCHOR_POP_BASIC,
                w_full,
                child: self.example_frame(
                    arena,
                    "Basic",
                    "A smooth spring-animated popover with PopoverHeader, PopoverTitle, and PopoverDescription.",
                    basic_stage,
                ),
            )
        );

        // 3. Align (Start, Center, End)
        let aligns = [
            ("Start", PopoverAlign::Start, "Aligned to inline-start."),
            ("Center", PopoverAlign::Center, "Centered beneath trigger."),
            ("End", PopoverAlign::End, "Aligned to inline-end."),
        ];
        let align_stage = ui!(arena, t =>
            Row(
                wrap,
                w_full,
                min_h: 140.0,
                justify_center,
                items_start,
                gap: 16.0,
                children: [
                    for (idx, (lbl, align, desc)) in aligns.iter().enumerate() {
                        Popover(
                            Button(
                                *lbl,
                                variant: ButtonVariant::Outline,
                                size: ControlSize::Sm,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Pop(crate::PopMsg::Align(idx))),
                            ),
                            PopoverContent(
                                [
                                    PopoverHeader(
                                        [
                                            PopoverTitle(format!("Align: {lbl}")),
                                            PopoverDescription(*desc),
                                        ],
                                    ),
                                ],
                            ),
                            open: q.pop_align_open == Some(idx),
                            align: *align,
                            width: 210.0,
                            anim_id: ANIM_POP_ALIGN_BASE + idx as u64,
                            on_dismiss: crate::Msg::Demo(crate::DemoMsg::Pop(crate::PopMsg::AlignDismiss)),
                        )
                    }
                ],
            )
        );
        let s_align = ui!(arena, t =>
            Column(
                anchor: ANCHOR_POP_ALIGN,
                w_full,
                child: self.example_frame(
                    arena,
                    "Align",
                    "Use .align(PopoverAlign::Start | Center | End) to align the floating surface relative to its trigger.",
                    align_stage,
                ),
            )
        );

        // 4. With Form
        let form_trig = ui!(arena, t =>
            Button(
                "Open Popover",
                variant: ButtonVariant::Outline,
                size: ControlSize::Sm,
                on_click: crate::Msg::Demo(crate::DemoMsg::Pop(crate::PopMsg::FormToggle)),
            )
        );
        let form_labels = ["Width", "Max. width", "Height", "Max. height"];
        let form_stage = ui!(arena, t =>
            Column(
                w_full,
                min_h: 160.0,
                items_center,
                child: Popover(
                    form_trig,
                    PopoverContent(
                        [
                            PopoverHeader(
                                [
                                    PopoverTitle("Dimensions"),
                                    PopoverDescription(
                                        "Click any field below and type to edit live.",
                                    ),
                                ],
                            ),
                            Column(
                                w_full,
                                gap: 6.0,
                                children: [
                                    for (i, lbl) in form_labels.iter().enumerate() {
                                        dim_input_row(
                                            arena,
                                            t,
                                            lbl,
                                            &q.pop_form_values[i],
                                            q.focused_slot == Some(4 + i as u8),
                                            crate::Msg::Demo(crate::DemoMsg::Pop(
                                                crate::PopMsg::FormFocus(i),
                                            )),
                                            false,
                                        )
                                    }
                                ],
                            ),
                        ],
                    ),
                    open: q.pop_form_open,
                    align: PopoverAlign::Start,
                    width: 300.0,
                    anim_id: ANIM_POP_FORM,
                    on_dismiss: crate::Msg::Demo(crate::DemoMsg::Pop(crate::PopMsg::FormDismiss)),
                ),
            )
        );
        let s_form = ui!(arena, t =>
            Column(
                anchor: ANCHOR_POP_FORM,
                w_full,
                child: self.example_frame(
                    arena,
                    "With Form",
                    "A popover housing interactive form inputs with live focus ring and keyboard editing.",
                    form_stage,
                ),
            )
        );

        // 5. RTL
        let rtl_trig = ui!(arena, t =>
            Button(
                "Open Popover (RTL)",
                variant: ButtonVariant::Outline,
                size: ControlSize::Sm,
                on_click: crate::Msg::Demo(crate::DemoMsg::Pop(crate::PopMsg::RtlToggle)),
            )
        );
        let rtl_hdr = ui!(arena, t =>
            PopoverHeader(
                [
                    PopoverTitle("Dimensions [dir=\"rtl\"]"),
                    PopoverDescription("Header alignment and inline-start anchor mirror cleanly."),
                ],
                rtl: true,
            )
        );
        let rtl_row = dim_input_row(
            arena,
            t,
            "Width",
            "100%",
            false,
            crate::Msg::Demo(crate::DemoMsg::Pop(crate::PopMsg::RtlToggle)),
            true,
        );
        let rtl_stage = ui!(arena, t =>
            Column(
                w_full,
                min_h: 150.0,
                items_center,
                child: Popover(
                    rtl_trig,
                    PopoverContent([rtl_hdr, rtl_row], rtl: true),
                    open: q.pop_rtl_open,
                    align: PopoverAlign::Start,
                    direction: PopoverDirection::Rtl,
                    width: 290.0,
                    anim_id: ANIM_POP_RTL,
                    on_dismiss: crate::Msg::Demo(crate::DemoMsg::Pop(crate::PopMsg::RtlDismiss)),
                ),
            )
        );
        let s_rtl = ui!(arena, t =>
            Column(
                anchor: ANCHOR_POP_RTL,
                w_full,
                child: self.example_frame(
                arena,
                "RTL",
                "Use .direction(PopoverDirection::Rtl) to mirror inline alignment and header flow.",
                rtl_stage,
                ),
            )
        );

        vec![s_comp, s_basic, s_align, s_form, s_rtl]
    }
}
