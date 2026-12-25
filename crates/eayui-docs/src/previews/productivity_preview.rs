//! Live previews and input handlers for the productivity pack.

use crate::DocsApp;
use crate::catalog::ComponentId;
use crate::previews::{
    ACT_PACK_COPY, ACT_PACK_HOUR_DN, ACT_PACK_HOUR_UP, ACT_PACK_IMAGE, ACT_PACK_LOG,
    ACT_PACK_MIN_DN, ACT_PACK_MIN_UP, ACT_PACK_NOTICE, ACT_PACK_NUM_DEC, ACT_PACK_NUM_INC,
    ACT_PACK_PERIOD, ACT_PACK_PROG_DEC, ACT_PACK_PROG_INC, ACT_PACK_RANGE, ACT_PACK_RANGE_STEP,
    ACT_PACK_SPLIT, ACT_PACK_SPLIT_ITEM, ACT_PACK_STATUS, PreviewState,
};
use eayui_components::{
    Button, ButtonVariant, CircularProgress, ControlSize, CopyButton, DiffKind, DiffViewer, Image,
    ImagePhase, LogLevel, LogLine, LogViewer, Notice, NotificationCenter, NumberInput,
    PropertyInspector, RangeSlider, SplitButton, SplitItem, StatusBar, TimePicker, clamp_number,
    range_high_from_ratio, range_low_from_ratio, range_targets_high, step_clock, ui,
};
use eayui_core::{ActionId, EayTheme, ImageFit, ImageId, NodeId, UiArena};

const DEMO_IMAGE: ImageId = ImageId(0x1A6E_0001);
const SPLIT: [&str; 3] = ["Staging", "Prod", "Rollback"];
const STATUS: [&str; 3] = ["Synced", "Syncing", "Offline"];

fn ensure_demo_image(arena: &mut UiArena) {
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
}

fn sample_logs() -> [LogLine<'static>; 4] {
    [
        LogLine::new(LogLevel::Debug, "shader cache hit"),
        LogLine::new(LogLevel::Info, "frame 120 ready"),
        LogLine::new(LogLevel::Warn, "layout overflow 2px"),
        LogLine::new(LogLevel::Error, "shader failed to link"),
    ]
}

/// Builds the interactive stage preview for a productivity-pack component.
pub fn build_productivity_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    id: ComponentId,
    state: &PreviewState,
) -> Option<NodeId> {
    let p = &state.pack;
    let node = match id {
        ComponentId::RangeSlider => ui!(arena, theme =>
            RangeSlider(
                p.range_low,
                p.range_high,
                0.0,
                100.0,
                width: 320.0,
                label: "Price range",
                on_slide: crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::Range)),
            )
        ),
        ComponentId::NumberInput => ui!(arena, theme =>
            NumberInput(
                p.amount,
                prefix: "$",
                decimals: 2,
                grouping: true,
                range: (0.0, 50_000.0),
                step: 50.0,
                on_decrement: crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::NumDec)),
                on_increment: crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::NumInc)),
            )
        ),
        ComponentId::TimePicker => ui!(arena, theme =>
            TimePicker(
                p.hour,
                p.minute,
                hour_12: true,
                on_hour: (
                    crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::HourDn)),
                    crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::HourUp)),
                ),
                on_minute: (
                    crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::MinDn)),
                    crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::MinUp)),
                ),
                on_toggle_period: crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::Period)),
            )
        ),
        ComponentId::Image => {
            ensure_demo_image(arena);
            let phase = match p.image_phase % 3 {
                1 => ImagePhase::Loading,
                2 => ImagePhase::Error,
                _ => ImagePhase::Ready,
            };
            ui!(arena, theme =>
                Column(
                    items_center,
                    gap: theme.space.sm,
                    children: [
                        Image(
                            DEMO_IMAGE,
                            size: (160.0, 120.0),
                            fit: ImageFit::Cover,
                            phase: phase,
                            alt: "Portrait unavailable",
                            on_click: crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::Image)),
                        ),
                        Button(
                            "Cycle",
                            variant: ButtonVariant::Ghost,
                            size: ControlSize::Sm,
                            on_click: crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::Image)),
                        ),
                    ],
                )
            )
        }
        ComponentId::CircularProgress => ui!(arena, theme =>
            Row(
                items_center,
                gap: theme.space.md,
                children: [
                    Button(
                        "−",
                        variant: ButtonVariant::Outline,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::ProgDec)),
                    ),
                    CircularProgress(p.progress, size: 72.0),
                    Button(
                        "+",
                        variant: ButtonVariant::Outline,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::ProgInc)),
                    ),
                ],
            )
        ),
        ComponentId::StatusBar => ui!(arena, theme =>
            StatusBar(
                item: ("main", None::<eayui_core::Action>),
                item: ("eayui", None::<eayui_core::Action>),
                trailing: (
                    STATUS[p.status_idx as usize % 3],
                    Some(eayui_core::Action::from(crate::Msg::Demo(
                        crate::DemoMsg::Pack(crate::PackMsg::Status),
                    ))),
                ),
                trailing: ("60 FPS", None::<eayui_core::Action>),
            )
        ),
        ComponentId::LogViewer => {
            let mut view = LogViewer::new(sample_logs()).height(140.0);
            view = match p.log_filter % 4 {
                1 => view.filter(LogLevel::Info),
                2 => view.filter(LogLevel::Warn),
                3 => view.filter(LogLevel::Error),
                _ => view,
            };
            ui!(arena, theme =>
                Column(
                    w: 360.0,
                    gap: theme.space.sm,
                    children: [
                        Button(
                            "Filter level",
                            variant: ButtonVariant::Ghost,
                            size: ControlSize::Sm,
                            on_click: crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::Log)),
                        ),
                        view,
                    ],
                )
            )
        }
        ComponentId::DiffViewer => ui!(arena, theme =>
            DiffViewer(
                [
                    (DiffKind::Context, "fn frame() {"),
                    (DiffKind::Remove, "    draw(old);"),
                    (DiffKind::Add, "    draw(next);"),
                    (DiffKind::Context, "}"),
                ],
            )
        ),
        ComponentId::SplitButton => {
            let item = |i: usize| {
                let pick = crate::PackMsg::SplitItem(i);
                SplitItem::new(SPLIT[i], crate::Msg::Demo(crate::DemoMsg::Pack(pick)))
            };
            ui!(arena, theme =>
                SplitButton(
                    SPLIT[p.split_choice as usize % 3],
                    crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::Split)),
                    open: p.split_open,
                    on_toggle: crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::Split)),
                    item: item(0),
                    item: item(1),
                    item: item(2),
                )
            )
        }
        ComponentId::PropertyInspector => {
            let amount = ui!(arena, theme =>
                NumberInput(
                    p.amount,
                    prefix: "$",
                    decimals: 0,
                    grouping: true,
                    on_decrement: crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::NumDec)),
                    on_increment: crate::Msg::Demo(crate::DemoMsg::Pack(crate::PackMsg::NumInc)),
                )
            );
            let ring = ui!(arena, theme =>
                CircularProgress(p.progress, size: 36.0, show_label: false)
            );
            ui!(arena, theme =>
                PropertyInspector(width: 320.0, row: ("Budget", amount), row: ("Load", ring))
            )
        }
        ComponentId::CopyButton => ui!(arena, theme =>
            CopyButton(
                "Copy token",
                crate::Msg::Demo(crate::DemoMsg::Pack(crate::demo_msg::PackMsg::Copy)),
                copied: p.copied,
            )
        ),
        ComponentId::NotificationCenter => ui!(arena, theme =>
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
            )
        ),
        _ => return None,
    };
    Some(node)
}

impl DocsApp {
    pub(crate) fn handle_pack_action(&mut self, action_id: ActionId) -> bool {
        let p = &mut self.preview.pack;
        match action_id {
            ACT_PACK_NUM_DEC => p.amount = clamp_number(p.amount - 50.0, 0.0, 50_000.0, 50.0),
            ACT_PACK_NUM_INC => p.amount = clamp_number(p.amount + 50.0, 0.0, 50_000.0, 50.0),
            ACT_PACK_HOUR_DN => p.hour = step_clock(p.hour, -1, 24),
            ACT_PACK_HOUR_UP => p.hour = step_clock(p.hour, 1, 24),
            ACT_PACK_MIN_DN => p.minute = step_clock(p.minute, -1, 60),
            ACT_PACK_MIN_UP => p.minute = step_clock(p.minute, 1, 60),
            ACT_PACK_PERIOD => p.hour = step_clock(p.hour, 12, 24),
            ACT_PACK_IMAGE => p.image_phase = (p.image_phase + 1) % 3,
            ACT_PACK_PROG_DEC => p.progress = (p.progress - 0.1).clamp(0.0, 1.0),
            ACT_PACK_PROG_INC => p.progress = (p.progress + 0.1).clamp(0.0, 1.0),
            ACT_PACK_SPLIT => p.split_open = !p.split_open,
            id if (ACT_PACK_SPLIT_ITEM..ACT_PACK_SPLIT_ITEM + 3).contains(&id) => {
                p.split_choice = (id - ACT_PACK_SPLIT_ITEM) as u8;
                p.split_open = false;
            }
            ACT_PACK_COPY => p.copied = !p.copied,
            ACT_PACK_LOG => p.log_filter = (p.log_filter + 1) % 4,
            ACT_PACK_NOTICE => p.notice_read = !p.notice_read,
            ACT_PACK_STATUS => p.status_idx = (p.status_idx + 1) % 3,
            _ => return false,
        }
        true
    }

    pub(crate) fn handle_pack_drag(&mut self, action_id: ActionId, ratio_x: f32) -> bool {
        let step = match action_id {
            ACT_PACK_RANGE => None,
            ACT_PACK_RANGE_STEP => Some(10.0),
            _ => return false,
        };
        let p = &mut self.preview.pack;
        let high = match p.range_high_thumb {
            Some(flag) => flag,
            None => range_targets_high(ratio_x, p.range_low, p.range_high, 0.0, 100.0),
        };
        p.range_high_thumb = Some(high);
        if high {
            p.range_high = range_high_from_ratio(ratio_x, p.range_low, 0.0, 100.0, step);
        } else {
            p.range_low = range_low_from_ratio(ratio_x, p.range_high, 0.0, 100.0, step);
        }
        true
    }
}
