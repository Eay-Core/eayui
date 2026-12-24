//! Variant frames under each productivity-pack component page.

use crate::DocsApp;
use crate::catalog::ComponentId;
use eayui_components::{
    CircularProgress, ControlSize, CopyButton, DiffKind, DiffViewer, Image, ImagePhase, LogLevel,
    LogLine, LogViewer, Notice, NotificationCenter, NumberInput, PropertyInspector, RangeSlider,
    SplitButton, SplitItem, StatusBar, TimePicker, line_diff, ui,
};
use eayui_core::{EayTheme, ImageFit, ImageId, NodeId, UiArena};

const DEMO_IMAGE: ImageId = ImageId(0x1A6E_0001);

impl DocsApp {
    pub(super) fn examples_productivity(
        &self,
        arena: &mut UiArena,
        id: ComponentId,
    ) -> Vec<NodeId> {
        let t = &self.theme;
        let p = &self.preview.pack;
        match id {
            ComponentId::RangeSlider => self.range_variants(arena, t, p),
            ComponentId::NumberInput => self.number_variants(arena, t, p),
            ComponentId::TimePicker => self.time_variants(arena, t, p),
            ComponentId::Image => self.image_variants(arena, t, p),
            ComponentId::CircularProgress => self.progress_variants(arena, t, p),
            ComponentId::StatusBar => self.status_variants(arena, t, p),
            ComponentId::LogViewer => self.log_variants(arena, t),
            ComponentId::DiffViewer => self.diff_variants(arena, t),
            ComponentId::SplitButton => self.split_variants(arena, t, p),
            ComponentId::PropertyInspector => self.inspector_variants(arena, t, p),
            ComponentId::CopyButton => self.copy_variants(arena, t, p),
            ComponentId::NotificationCenter => self.notice_variants(arena, t, p),
            _ => Vec::new(),
        }
    }

    fn range_variants(
        &self,
        arena: &mut UiArena,
        t: &EayTheme,
        p: &crate::previews::ProductivityDemoState,
    ) -> Vec<NodeId> {
        let live = |arena: &mut UiArena, size: ControlSize, label: &str| {
            ui!(arena, t =>
                RangeSlider(
                    p.range_low,
                    p.range_high,
                    0.0,
                    100.0,
                    size: size,
                    width: 300.0,
                    label: label,
                    on_slide: crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::Range)),
                )
            )
        };
        let sizes = ui!(arena, t =>
            Column(
                gap: t.space.md,
                children: [
                    live(arena, ControlSize::Sm, "Small"),
                    live(arena, ControlSize::Md, "Medium"),
                    live(arena, ControlSize::Lg, "Large"),
                ],
            )
        );
        let stepped = ui!(arena, t =>
            RangeSlider(
                p.range_low,
                p.range_high,
                0.0,
                100.0,
                step: 10.0,
                width: 300.0,
                label: "Step 10",
                on_slide: crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::RangeStep)),
            )
        );
        let quiet = ui!(arena, t =>
            RangeSlider(10.0, 40.0, 0.0, 100.0, width: 300.0, show_value: false)
        );
        let disabled = ui!(arena, t =>
            RangeSlider(30.0, 70.0, 0.0, 100.0, width: 300.0, label: "Locked", disabled: true)
        );
        let spans = ui!(arena, t =>
            Column(
                gap: t.space.md,
                children: [
                    RangeSlider(42.0, 58.0, 0.0, 100.0, width: 300.0, label: "Tight span"),
                    RangeSlider(5.0, 95.0, 0.0, 100.0, width: 300.0, label: "Wide span"),
                    RangeSlider(
                        25.0,
                        75.0,
                        0.0,
                        100.0,
                        width: 300.0,
                        label: "Focused",
                        focused: true,
                    ),
                ],
            )
        );
        vec![
            self.example_frame(
                arena,
                "Sizes",
                "Sm, Md, and Lg thumbs share one range.",
                sizes,
            ),
            self.example_frame(
                arena,
                "Stepped",
                "Drag snaps the shared range to multiples of 10.",
                stepped,
            ),
            self.example_frame(arena, "No readout", "Track only.", quiet),
            self.example_frame(
                arena,
                "Tight, wide, focused",
                "Static spans beside a keyboard-focus ring.",
                spans,
            ),
            self.example_frame(arena, "Disabled", "Drag is ignored.", disabled),
        ]
    }

    fn number_variants(
        &self,
        arena: &mut UiArena,
        t: &EayTheme,
        p: &crate::previews::ProductivityDemoState,
    ) -> Vec<NodeId> {
        let col = ui!(arena, t =>
            Column(
                gap: t.space.md,
                children: [
                    NumberInput::currency(p.amount)
                        .on_decrement(crate::Msg::Demo(crate::DemoMsg::Pack(
                            crate::PackMsg::NumDec,
                        )))
                        .on_increment(crate::Msg::Demo(crate::DemoMsg::Pack(
                            crate::PackMsg::NumInc,
                        ))),
                    NumberInput(18.5, decimals: 1, suffix: "%", range: (0.0, 100.0)),
                    NumberInput(16.0, decimals: 0, suffix: "ms", range: (1.0, 1000.0)),
                    NumberInput(1250.0, grouping: true),
                    NumberInput(
                        0.0,
                        range: (0.0, 10.0),
                        on_decrement: crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::NumDec)),
                    ),
                ],
            )
        );
        vec![self.example_frame(
            arena,
            "Currency, percent, unit, grouped, at min",
            "Step buttons hide at the bound. Currency is the $ preset.",
            col,
        )]
    }

    fn time_variants(
        &self,
        arena: &mut UiArena,
        t: &EayTheme,
        p: &crate::previews::ProductivityDemoState,
    ) -> Vec<NodeId> {
        let col = ui!(arena, t =>
            Column(
                gap: t.space.md,
                children: [
                    TimePicker(
                        p.hour,
                        p.minute,
                        hour_12: true,
                        on_toggle_period: crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::Period)),
                    ),
                    TimePicker(p.hour, p.minute),
                    TimePicker(0, 0, hour_12: true),
                    TimePicker(12, 0, hour_12: true),
                ],
            )
        );
        vec![self.example_frame(
            arena,
            "12-hour, 24-hour, midnight, noon",
            "Storage stays 0–23. AM/PM flips by 12 hours.",
            col,
        )]
    }

    fn image_variants(
        &self,
        arena: &mut UiArena,
        t: &EayTheme,
        p: &crate::previews::ProductivityDemoState,
    ) -> Vec<NodeId> {
        arena.images.ensure_with(DEMO_IMAGE, || {
            let (w, h) = (48u32, 48u32);
            let mut pixels = Vec::with_capacity((w * h * 4) as usize);
            for y in 0..h {
                for x in 0..w {
                    pixels.extend_from_slice(&[(x * 5) as u8, 40, (y * 5) as u8, 255]);
                }
            }
            (w, h, pixels)
        });
        let phase = match p.image_phase % 3 {
            1 => ImagePhase::Loading,
            2 => ImagePhase::Error,
            _ => ImagePhase::Ready,
        };
        let row = ui!(arena, t =>
            Row(
                gap: t.space.md,
                children: [
                    Image(
                        DEMO_IMAGE,
                        size: (120.0, 80.0),
                        fit: ImageFit::Cover,
                        phase: phase,
                        on_click: crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::Image)),
                    ),
                    Image(
                        DEMO_IMAGE,
                        size: (120.0, 80.0),
                        fit: ImageFit::Contain,
                        phase: ImagePhase::Ready,
                    ),
                    Image(DEMO_IMAGE, size: (120.0, 80.0), phase: ImagePhase::Loading),
                    Image(DEMO_IMAGE, size: (120.0, 80.0), phase: ImagePhase::Error, alt: "Failed"),
                ],
            )
        );
        vec![self.example_frame(
            arena,
            "Cover, contain, loading, error",
            "Click the first frame to cycle ready / loading / error.",
            row,
        )]
    }

    fn progress_variants(
        &self,
        arena: &mut UiArena,
        t: &EayTheme,
        p: &crate::previews::ProductivityDemoState,
    ) -> Vec<NodeId> {
        let ring = |arena: &mut UiArena, v: f32, size: f32, label: bool| {
            ui!(arena, t =>
                CircularProgress(v, size: size, show_label: label)
            )
        };
        let row = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.lg,
                children: [
                    ring(arena, 0.0, 48.0, true),
                    ring(arena, 0.25, 48.0, true),
                    ring(arena, p.progress, 64.0, true),
                    ring(arena, 1.0, 48.0, true),
                    ring(arena, p.progress, 48.0, false),
                ],
            )
        );
        vec![self.example_frame(
            arena,
            "Empty, quarter, live, full, no label",
            "The live ring tracks the buttons in the preview above.",
            row,
        )]
    }

    fn status_variants(
        &self,
        arena: &mut UiArena,
        t: &EayTheme,
        p: &crate::previews::ProductivityDemoState,
    ) -> Vec<NodeId> {
        let labels = ["Synced", "Syncing", "Offline"];
        let col = ui!(arena, t =>
            Column(
                w_full,
                gap: t.space.md,
                children: [
                    StatusBar(
                        item: ("main", None::<eayui_core::Action>),
                        trailing: (
                            labels[p.status_idx as usize % 3],
                            Some(eayui_core::Action::from(crate::Msg::Demo(
                                crate::DemoMsg::Pack(crate::PackMsg::Status),
                            ))),
                        ),
                    ),
                    StatusBar(
                        item: ("release", None::<eayui_core::Action>),
                        item: ("wasm", None::<eayui_core::Action>),
                        trailing: ("Building", None::<eayui_core::Action>),
                        trailing: ("120 FPS", None::<eayui_core::Action>),
                    ),
                ],
            )
        );
        vec![self.example_frame(
            arena,
            "Clickable status and a dense bar",
            "Click the trailing status to cycle Synced / Syncing / Offline.",
            col,
        )]
    }

    fn log_variants(&self, arena: &mut UiArena, t: &EayTheme) -> Vec<NodeId> {
        let lines = [
            LogLine::new(LogLevel::Info, "frame ready"),
            LogLine::new(LogLevel::Warn, "overflow"),
            LogLine::new(LogLevel::Error, "shader failed"),
        ];
        let col = ui!(arena, t =>
            Column(
                w: 360.0,
                gap: t.space.sm,
                children: [
                    LogViewer(lines.clone(), height: 88.0),
                    LogViewer(lines.clone(), filter: LogLevel::Error, height: 64.0),
                    LogViewer(lines, query: "overflow", height: 64.0),
                ],
            )
        );
        vec![self.example_frame(
            arena,
            "All, errors only, search",
            "The preview button cycles the same filter on the stage.",
            col,
        )]
    }

    fn diff_variants(&self, arena: &mut UiArena, t: &EayTheme) -> Vec<NodeId> {
        let col = ui!(arena, t =>
            Column(
                w: 320.0,
                gap: t.space.md,
                children: [
                    DiffViewer(line_diff("draw(old);\n", "draw(next);\n")),
                    DiffViewer(
                        [
                            (DiffKind::Context, "fn main() {"),
                            (DiffKind::Add, "    run();"),
                            (DiffKind::Context, "}"),
                        ],
                    ),
                ],
            )
        );
        vec![self.example_frame(
            arena,
            "Line edit and insertion",
            "line_diff pairs changed lines. Add rows are highlighted.",
            col,
        )]
    }

    fn split_variants(
        &self,
        arena: &mut UiArena,
        t: &EayTheme,
        p: &crate::previews::ProductivityDemoState,
    ) -> Vec<NodeId> {
        let labels = ["Staging", "Prod", "Rollback"];
        let row = ui!(arena, t =>
            Row(
                gap: t.space.xl,
                items_start,
                children: [
                    SplitButton(
                        labels[p.split_choice as usize % 3],
                        crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::Split)),
                        on_toggle: crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::Split)),
                        open: p.split_open,
                        item: SplitItem::new(
                            "Staging",
                            crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::SplitItem(1))),
                        ),
                        item: SplitItem::new(
                            "Prod",
                            crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::SplitItem(2))),
                        ),
                        item: SplitItem::new(
                            "Rollback",
                            crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::SplitItem(3))),
                        ),
                    ),
                    SplitButton(
                        "Deploy",
                        crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::Split)),
                        open: true,
                        item: SplitItem::new(
                            "Staging",
                            crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::SplitItem(1))),
                        ),
                        item: SplitItem::new(
                            "Prod",
                            crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::SplitItem(2))),
                        ),
                        item: SplitItem::new(
                            "Rollback",
                            crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::SplitItem(3))),
                        ),
                    ),
                ],
            )
        );
        vec![self.example_frame(
            arena,
            "Closed and open",
            "The preview menu uses the live open flag.",
            row,
        )]
    }

    fn inspector_variants(
        &self,
        arena: &mut UiArena,
        t: &EayTheme,
        p: &crate::previews::ProductivityDemoState,
    ) -> Vec<NodeId> {
        let opacity = ui!(arena, t =>
            NumberInput(p.progress as f64 * 100.0, decimals: 0, suffix: "%")
        );
        let budget = NumberInput::currency(p.amount).build(arena, t);
        let panel = ui!(arena, t =>
            PropertyInspector(width: 300.0, row: ("Opacity", opacity), row: ("Budget", budget))
        );
        vec![self.example_frame(
            arena,
            "Two rows",
            "Each control is a normal widget placed in the value column.",
            panel,
        )]
    }

    fn copy_variants(
        &self,
        arena: &mut UiArena,
        t: &EayTheme,
        p: &crate::previews::ProductivityDemoState,
    ) -> Vec<NodeId> {
        let row = ui!(arena, t =>
            Row(
                gap: t.space.md,
                children: [
                    CopyButton(
                        "Copy",
                        crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::Copy)),
                    ),
                    CopyButton(
                        "Copy",
                        crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::Copy)),
                        copied: true,
                    ),
                    CopyButton(
                        "Copy token",
                        crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::Copy)),
                        copied: p.copied,
                    ),
                ],
            )
        );
        vec![self.example_frame(
            arena,
            "Idle, copied, live",
            "Click the live button to flip the check.",
            row,
        )]
    }

    fn notice_variants(
        &self,
        arena: &mut UiArena,
        t: &EayTheme,
        p: &crate::previews::ProductivityDemoState,
    ) -> Vec<NodeId> {
        let row = ui!(arena, t =>
            Row(
                gap: t.space.md,
                items_start,
                children: [
                    NotificationCenter(
                        [
                            Notice::new(
                                "Build",
                                "GPU bundle ready",
                                !p.notice_read,
                                crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::Notice)),
                            ),
                            Notice::new(
                                "Sync",
                                "Theme tokens saved",
                                false,
                                crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::Notice)),
                            ),
                        ],
                    ),
                    NotificationCenter(
                        [
                            Notice::new(
                                "Alert",
                                "Shader failed",
                                true,
                                crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::Notice)),
                            ),
                            Notice::new(
                                "Review",
                                "Two comments",
                                true,
                                crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::Notice)),
                            ),
                        ],
                    ),
                ],
            )
        );
        vec![self.example_frame(
            arena,
            "Mixed and all unread",
            "Click a row in the mixed list to toggle the accent dot.",
            row,
        )]
    }
}
