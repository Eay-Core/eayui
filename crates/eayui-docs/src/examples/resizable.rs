use crate::DocsApp;
use crate::anchors::{
    ANCHOR_RESIZABLE_COMPOSITION, ANCHOR_RESIZABLE_HANDLE, ANCHOR_RESIZABLE_RTL,
    ANCHOR_RESIZABLE_VERTICAL,
};
use crate::previews::PreviewState;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, RESIZABLE_HANDLE_THIN, Resizable,
    ResizableDirection, compute_split_sizes,
};
use eayui_core::{EayTheme, NodeId, UiArena, div, text, text_medium, text_mono, text_semibold};

/// Builds a centered panel label with its live percentage readout.
fn pane_label(arena: &mut UiArena, theme: &EayTheme, title: &str, pct: i32, muted: bool) -> NodeId {
    let c = &theme.colors;
    let title_color = if muted { c.text_secondary } else { c.text };
    div()
        .col()
        .items_center()
        .justify_center()
        .gap(4.0)
        .children([
            text_semibold(arena, title, title_color, theme.type_scale.small),
            text_mono(
                arena,
                format!("{pct}%"),
                c.text_muted,
                theme.type_scale.caption,
            ),
        ])
        .build(arena)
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

    let nested_right = Resizable::new(right_w, total_h, v_ratio, pane_two, pane_three)
        .orientation(ResizableDirection::Vertical)
        .bordered(false)
        .on_drag(crate::Msg::Demo(crate::DemoMsg::Resizable(
            crate::ResizableMsg::DemoV,
        )))
        .active_drag(
            state.resizable_dragging
                == Some(
                    eayui_core::Action::from(crate::Msg::Demo(crate::DemoMsg::Resizable(
                        crate::ResizableMsg::DemoV,
                    )))
                    .id(),
                ),
        )
        .build(arena, theme);

    let panel_group = Resizable::new(total_w, total_h, h_ratio, pane_one, nested_right)
        .orientation(ResizableDirection::Horizontal)
        .padded(false)
        .on_drag(crate::Msg::Demo(crate::DemoMsg::Resizable(
            crate::ResizableMsg::DemoH,
        )))
        .active_drag(
            state.resizable_dragging
                == Some(
                    eayui_core::Action::from(crate::Msg::Demo(crate::DemoMsg::Resizable(
                        crate::ResizableMsg::DemoH,
                    )))
                    .id(),
                ),
        )
        .build(arena, theme);

    let summary = text_mono(
        arena,
        format!(
            "H: {h_pct}% / {}%  |  V: {v_pct}% / {}%",
            100 - h_pct,
            100 - v_pct
        ),
        c.text_muted,
        theme.type_scale.caption,
    );
    let reset_btn = Button::new("Reset")
        .variant(ButtonVariant::Outline)
        .size(ControlSize::Sm)
        .on_click(crate::Msg::Demo(crate::DemoMsg::Resizable(
            crate::ResizableMsg::DemoReset,
        )))
        .build(arena, theme);

    let footer = div()
        .row()
        .w(total_w)
        .items_center()
        .justify_between()
        .gap(theme.space.sm)
        .children([summary, reset_btn])
        .build(arena);

    div()
        .col()
        .items_center()
        .gap(theme.space.sm)
        .children([panel_group, footer])
        .build(arena)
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
        let comp_rows: Vec<NodeId> = parts
            .iter()
            .map(|(part, desc)| {
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(t.space.md)
                    .px(t.space.sm)
                    .py(t.space.xs)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .rounded(t.radius.sm)
                    .children([
                        text_mono(arena, *part, c.text, t.type_scale.caption),
                        text(arena, *desc, c.text_muted, t.type_scale.caption),
                    ])
                    .build(arena)
            })
            .collect();
        let comp_body = div()
            .col()
            .w_full()
            .gap(t.space.xs)
            .children(comp_rows)
            .build(arena);
        let comp_card = self.example_frame(
            arena,
            "Composition",
            "Built for react-resizable-panels v4 parity with orientation, handle grip, nested groups, and live pointer drag.",
            comp_body,
        );
        let comp_sec = div()
            .col()
            .w_full()
            .anchor(ANCHOR_RESIZABLE_COMPOSITION)
            .child(comp_card)
            .build(arena);

        // 2. Vertical example
        let v_ratio = self.preview.resizable_vert_ratio.clamp(0.15, 0.85);
        let v_pct = (v_ratio * 100.0).round() as i32;
        let v_header = pane_label(arena, t, "Header", v_pct, false);
        let v_content = pane_label(arena, t, "Content", 100 - v_pct, true);
        let vert_widget = Resizable::new(stage_w, 200.0, v_ratio, v_header, v_content)
            .orientation(ResizableDirection::Vertical)
            .on_drag(crate::Msg::Demo(crate::DemoMsg::Resizable(
                crate::ResizableMsg::VertDrag,
            )))
            .active_drag(
                self.preview.resizable_dragging
                    == Some(
                        eayui_core::Action::from(crate::Msg::Demo(crate::DemoMsg::Resizable(
                            crate::ResizableMsg::VertDrag,
                        )))
                        .id(),
                    ),
            )
            .build(arena, t);
        let vert_card = self.example_frame(
            arena,
            "Vertical",
            "Use orientation(ResizableDirection::Vertical) to stack panels top-to-bottom. Drag the horizontal divider up or down.",
            vert_widget,
        );
        let vert_sec = div()
            .col()
            .w_full()
            .anchor(ANCHOR_RESIZABLE_VERTICAL)
            .child(vert_card)
            .build(arena);

        // 3. Handle example
        let h_ratio = self.preview.resizable_handle_ratio.clamp(0.15, 0.85);
        let h_pct = (h_ratio * 100.0).round() as i32;
        let h_sidebar = pane_label(arena, t, "Sidebar", h_pct, false);
        let h_content = pane_label(arena, t, "Content", 100 - h_pct, true);
        let handle_widget = Resizable::new(stage_w, 180.0, h_ratio, h_sidebar, h_content)
            .orientation(ResizableDirection::Horizontal)
            .with_handle(true)
            .on_drag(crate::Msg::Demo(crate::DemoMsg::Resizable(
                crate::ResizableMsg::HandleDrag,
            )))
            .active_drag(
                self.preview.resizable_dragging
                    == Some(
                        eayui_core::Action::from(crate::Msg::Demo(crate::DemoMsg::Resizable(
                            crate::ResizableMsg::HandleDrag,
                        )))
                        .id(),
                    ),
            )
            .build(arena, t);
        let handle_card = self.example_frame(
            arena,
            "Handle",
            "Set with_handle(true) to display a raised pure-GPU SDF 6-dot grip pill along the divider track.",
            handle_widget,
        );
        let handle_sec = div()
            .col()
            .w_full()
            .anchor(ANCHOR_RESIZABLE_HANDLE)
            .child(handle_card)
            .build(arena);

        // 4. RTL example
        let r_ratio = self.preview.resizable_rtl_ratio.clamp(0.15, 0.85);
        let r_pct = (r_ratio * 100.0).round() as i32;
        let rtl_badge = Badge::new("dir=\"rtl\"")
            .tone(BadgeTone::Neutral)
            .build(arena, t);
        let rtl_note = text_medium(
            arena,
            "Start pane anchors right; drag left to expand Start",
            c.text_muted,
            t.type_scale.caption,
        );
        let rtl_bar = div()
            .row()
            .w(stage_w)
            .items_center()
            .justify_between()
            .children([rtl_note, rtl_badge])
            .build(arena);
        let rtl_first = pane_label(arena, t, "Sidebar (Start)", r_pct, false);
        let rtl_second = pane_label(arena, t, "Content (End)", 100 - r_pct, true);
        let rtl_widget = Resizable::new(stage_w, 180.0, r_ratio, rtl_first, rtl_second)
            .orientation(ResizableDirection::Horizontal)
            .with_handle(true)
            .rtl(true)
            .on_drag(crate::Msg::Demo(crate::DemoMsg::Resizable(
                crate::ResizableMsg::RtlDrag,
            )))
            .active_drag(
                self.preview.resizable_dragging
                    == Some(
                        eayui_core::Action::from(crate::Msg::Demo(crate::DemoMsg::Resizable(
                            crate::ResizableMsg::RtlDrag,
                        )))
                        .id(),
                    ),
            )
            .build(arena, t);
        let rtl_body = div()
            .col()
            .items_center()
            .gap(t.space.sm)
            .children([rtl_bar, rtl_widget])
            .build(arena);
        let rtl_card = self.example_frame(
            arena,
            "RTL",
            "Right-to-left panel ordering mirrors primary and secondary panes with inverted horizontal drag ratios.",
            rtl_body,
        );
        let rtl_sec = div()
            .col()
            .w_full()
            .anchor(ANCHOR_RESIZABLE_RTL)
            .child(rtl_card)
            .build(arena);

        vec![comp_sec, vert_sec, handle_sec, rtl_sec]
    }
}
