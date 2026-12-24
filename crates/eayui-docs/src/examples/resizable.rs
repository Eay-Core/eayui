use crate::DocsApp;
use crate::anchors::{
    ANCHOR_RESIZABLE_COMPOSITION, ANCHOR_RESIZABLE_HANDLE, ANCHOR_RESIZABLE_RTL,
    ANCHOR_RESIZABLE_VERTICAL,
};
use crate::previews::PreviewState;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, RESIZABLE_HANDLE_THIN, Resizable,
    ResizableDirection, compute_split_sizes, ui,
};
use eayui_core::{EayTheme, NodeId, UiArena};

/// Builds a centered panel label with its live percentage readout.
fn pane_label(arena: &mut UiArena, theme: &EayTheme, title: &str, pct: i32, muted: bool) -> NodeId {
    let c = &theme.colors;
    let title_color = if muted { c.text_secondary } else { c.text };
    ui!(arena, theme =>
        Column(
            items_center,
            justify_center,
            gap: 4.0,
            children: [
                Text(title, color: title_color, size: theme.type_scale.small, weight: SemiBold),
                Text(
                    format!("{pct}%"),
                    color: c.text_muted,
                    size: theme.type_scale.caption,
                    family: Mono,
                ),
            ],
        )
    )
}

/// Builds the iconic nested 3-pane `Resizable` preview (`One` | `Two` / `Three`).
pub(crate) fn build_resizable_demo(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &PreviewState,
    stage_w: f32,
) -> NodeId {
    let c = &theme.colors;
    let total_w = stage_w.clamp(380.0, 520.0);
    let total_h = 216.0;

    let h_ratio = state.resizable_ratio.clamp(0.15, 0.85);
    let v_ratio = state.resizable_nested_ratio.clamp(0.15, 0.85);
    let h_pct = (h_ratio * 100.0).round() as i32;
    let v_pct = (v_ratio * 100.0).round() as i32;

    let (_, right_w) = compute_split_sizes(total_w, h_ratio, RESIZABLE_HANDLE_THIN);

    let pane_one = pane_label(arena, theme, "One", h_pct, false);
    let pane_two = pane_label(arena, theme, "Two", v_pct, false);
    let pane_three = pane_label(arena, theme, "Three", 100 - v_pct, true);

    ui!(arena, theme =>
        Column(
            items_center,
            gap: theme.space.sm,
            children: [
                Resizable(
                    total_w,
                    total_h,
                    h_ratio,
                    pane_one,
                    Resizable(
                        right_w,
                        total_h,
                        v_ratio,
                        pane_two,
                        pane_three,
                        orientation: ResizableDirection::Vertical,
                        bordered: false,
                        on_drag: crate::Msg::Demo(crate::DemoMsg::Resizable(crate::ResizableMsg::DemoV)),
                        active_drag: state.resizable_dragging
                            == Some(
                                eayui_core::Action::from(crate::Msg::Demo(
                                    crate::DemoMsg::Resizable(crate::ResizableMsg::DemoV),
                                ))
                                .id(),
                            ),
                    ),
                    orientation: ResizableDirection::Horizontal,
                    padded: false,
                    on_drag: crate::Msg::Demo(crate::DemoMsg::Resizable(crate::ResizableMsg::DemoH)),
                    active_drag: state.resizable_dragging
                        == Some(
                            eayui_core::Action::from(crate::Msg::Demo(crate::DemoMsg::Resizable(
                                crate::ResizableMsg::DemoH,
                            )))
                            .id(),
                        ),
                ),
                Row(
                    w: total_w,
                    items_center,
                    justify_between,
                    gap: theme.space.sm,
                    children: [
                        Text(
                            format!(
                                "H: {h_pct}% / {}%  |  V: {v_pct}% / {}%",
                                100 - h_pct,
                                100 - v_pct
                            ),
                            color: c.text_muted,
                            size: theme.type_scale.caption,
                            family: Mono,
                        ),
                        Button(
                            "Reset",
                            variant: ButtonVariant::Outline,
                            size: ControlSize::Sm,
                            on_click: crate::Msg::Demo(crate::DemoMsg::Resizable(
                                crate::ResizableMsg::DemoReset,
                            )),
                        ),
                    ],
                ),
            ],
        )
    )
}

impl DocsApp {
    /// Builds the Composition, Vertical, Handle, and RTL examples for `Resizable`.
    pub(crate) fn examples_resizable(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let stage_w = 460.0;

        // 1. Composition anatomy
        let parts: [(&str, &str); 5] = [
            (
                "ResizablePanelGroup",
                "Resizable::new(w, h, ratio, first, second).orientation(...)",
            ),
            (
                "ResizablePanel",
                "Any NodeId child or a nested Resizable with .bordered(false)",
            ),
            (
                "ResizableHandle",
                "Built-in live drag divider with optional .with_handle(true)",
            ),
            (
                "Live Drag Callback",
                ".on_drag(ACT_DRAG) + .active_drag(is_dragging) for 120 FPS resize",
            ),
            (
                "RTL Mirroring",
                ".rtl(true) mirrors visual panel order and 1.0 - ratio_x drag",
            ),
        ];
        let comp_body = ui!(arena, t =>
            Column(
                w_full,
                gap: t.space.xs,
                children: [
                    for (part, desc) in parts.iter() {
                        Row(
                            w_full,
                            items_center,
                            justify_between,
                            gap: t.space.md,
                            px: t.space.sm,
                            py: t.space.xs,
                            bg: c.surface,
                            border: (1.0, c.border),
                            rounded: t.radius.sm,
                            children: [
                                Text(
                                    *part,
                                    color: c.text,
                                    size: t.type_scale.caption,
                                    family: Mono,
                                ),
                                Text(*desc, color: c.text_muted, size: t.type_scale.caption),
                            ],
                        )
                    }
                ],
            )
        );
        let comp_sec = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_RESIZABLE_COMPOSITION,
                child: self.example_frame(
                arena,
                "Composition",
                "Built for react-resizable-panels v4 parity with orientation, handle grip, nested groups, and live pointer drag.",
                comp_body,
                ),
            )
        );

        // 2. Vertical example
        let v_ratio = self.preview.resizable_vert_ratio.clamp(0.15, 0.85);
        let v_pct = (v_ratio * 100.0).round() as i32;
        let v_header = pane_label(arena, t, "Header", v_pct, false);
        let v_content = pane_label(arena, t, "Content", 100 - v_pct, true);
        let vert_widget = ui!(arena, t =>
            Resizable(
                stage_w,
                200.0,
                v_ratio,
                v_header,
                v_content,
                orientation: ResizableDirection::Vertical,
                on_drag: crate::Msg::Demo(crate::DemoMsg::Resizable(crate::ResizableMsg::VertDrag)),
                active_drag: self.preview.resizable_dragging
                    == Some(
                        eayui_core::Action::from(crate::Msg::Demo(crate::DemoMsg::Resizable(
                            crate::ResizableMsg::VertDrag,
                        )))
                        .id(),
                    ),
            )
        );
        let vert_sec = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_RESIZABLE_VERTICAL,
                child: self.example_frame(
                    arena,
                    "Vertical",
                    "Use orientation(ResizableDirection::Vertical) to stack panels top-to-bottom. Drag the horizontal divider up or down.",
                    vert_widget,
                ),
            )
        );

        // 3. Handle example
        let h_ratio = self.preview.resizable_handle_ratio.clamp(0.15, 0.85);
        let h_pct = (h_ratio * 100.0).round() as i32;
        let h_sidebar = pane_label(arena, t, "Sidebar", h_pct, false);
        let h_content = pane_label(arena, t, "Content", 100 - h_pct, true);
        let handle_widget = ui!(arena, t =>
            Resizable(
                stage_w,
                180.0,
                h_ratio,
                h_sidebar,
                h_content,
                orientation: ResizableDirection::Horizontal,
                with_handle: true,
                on_drag: crate::Msg::Demo(crate::DemoMsg::Resizable(crate::ResizableMsg::HandleDrag)),
                active_drag: self.preview.resizable_dragging
                    == Some(
                        eayui_core::Action::from(crate::Msg::Demo(crate::DemoMsg::Resizable(
                            crate::ResizableMsg::HandleDrag,
                        )))
                        .id(),
                    ),
            )
        );
        let handle_sec = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_RESIZABLE_HANDLE,
                child: self.example_frame(
                    arena,
                    "Handle",
                    "Set with_handle(true) to display a raised pure-GPU SDF 6-dot grip pill along the divider track.",
                    handle_widget,
                ),
            )
        );

        // 4. RTL example
        let r_ratio = self.preview.resizable_rtl_ratio.clamp(0.15, 0.85);
        let r_pct = (r_ratio * 100.0).round() as i32;
        let rtl_first = pane_label(arena, t, "Sidebar (Start)", r_pct, false);
        let rtl_second = pane_label(arena, t, "Content (End)", 100 - r_pct, true);
        let rtl_body = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.sm,
                children: [
                    Row(
                        w: stage_w,
                        items_center,
                        justify_between,
                        children: [
                            Text(
                                "Start pane anchors right; drag left to expand Start",
                                color: c.text_muted,
                                size: t.type_scale.caption,
                                weight: Medium,
                            ),
                            Badge("dir=\"rtl\"", tone: BadgeTone::Neutral),
                        ],
                    ),
                    Resizable(
                        stage_w,
                        180.0,
                        r_ratio,
                        rtl_first,
                        rtl_second,
                        orientation: ResizableDirection::Horizontal,
                        with_handle: true,
                        rtl: true,
                        on_drag: crate::Msg::Demo(crate::DemoMsg::Resizable(
                            crate::ResizableMsg::RtlDrag,
                        )),
                        active_drag: self.preview.resizable_dragging
                            == Some(
                                eayui_core::Action::from(crate::Msg::Demo(
                                    crate::DemoMsg::Resizable(crate::ResizableMsg::RtlDrag),
                                ))
                                .id(),
                            ),
                    ),
                ],
            )
        );
        let rtl_sec = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_RESIZABLE_RTL,
                child: self.example_frame(
                    arena,
                    "RTL",
                    "Right-to-left panel ordering mirrors primary and secondary panes with inverted horizontal drag ratios.",
                    rtl_body,
                ),
            )
        );

        vec![comp_sec, vert_sec, handle_sec, rtl_sec]
    }
}
