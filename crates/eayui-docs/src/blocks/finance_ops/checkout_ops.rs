//! Finance, Checkout & Data Operations blocks (`checkout-01`, `data-ops-01`).

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, Button, ButtonVariant, ControlSize,
    CsvViewer, CurrencyInput, GanttBoard, GanttTask, GanttTaskTone, IconKind, PhoneInput, QrCode,
    Separator, SignaturePad, Spreadsheet, Status, StatusKind, Toast, ToastTone,
    sample_signature_strokes, ui,
};
use eayui_core::{NodeId, UiArena};

const OPS_CSV: &str = "service,region,p99_ms,rps,healthy
gpu-renderer,us-east-1,4.2,18400,true
layout-taffy,ap-east-1,2.1,26900,true
wasm-bridge,eu-west-1,3.5,21300,true";

impl DocsApp {
    /// Renders `checkout-01`: Multi-Currency Checkout & Contract Sign-Off combining
    /// `CurrencyInput`, `PhoneInput`, `QrCode`, and `SignaturePad`.
    pub(crate) fn render_block_checkout_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let b = &self.blocks;
        let preview_w = self.block_preview_width(arena, 16, max_w);
        let wide = preview_w >= 740.0;

        let ccy_codes = ["USD", "EUR", "JPY", "IDR"];
        let ccy_code = ccy_codes[b.chk_ccy_idx % ccy_codes.len()];

        let curr_input = CurrencyInput::new(b.chk_amount.as_str(), b.chk_ccy_idx)
            .label("Invoice Settlement Amount")
            .on_currency_base(eayui_core::indexed(|i| {
                crate::Msg::Block(crate::BlockMsg::Explorer(
                    crate::block_msg::ExplorerBlockMsg::BlocksChkCcyBase(i),
                ))
            }))
            .on_quick_base(eayui_core::indexed(|i| {
                crate::Msg::Block(crate::BlockMsg::Explorer(
                    crate::block_msg::ExplorerBlockMsg::BlocksChkQuickBase(i),
                ))
            }))
            .build(arena, t);

        let phone_input = PhoneInput::new("81299004411", b.auth_phone_country)
            .label("Billing SMS Confirmation")
            .on_toggle_dropdown(crate::Msg::Block(crate::BlockMsg::Explorer(
                crate::block_msg::ExplorerBlockMsg::BlocksAuthPhoneCountry,
            )))
            .build(arena, t);

        let qr_payload = format!(
            "eaypay://inv/2026-0842?amount={}&ccy={ccy_code}",
            b.chk_amount
        );
        let qr_raw = QrCode::new(qr_payload.as_str())
            .size(136.0)
            .rounded_modules(true)
            .label("Instant Pay QR")
            .caption(format!("{ccy_code} {} · Zero-fee", b.chk_amount))
            .build(arena, t);
        let qr_key = ((b.chk_ccy_idx as u64) << 16)
            ^ b.chk_amount
                .bytes()
                .fold(0u64, |a, x| a.wrapping_mul(31).wrapping_add(x as u64));
        let qr = AnimatedSwitcher::new(0xB16_0001, qr_key, qr_raw)
            .preset(AnimatePreset::Fade)
            .motion(t.motion)
            .build(arena);

        let strokes = if b.chk_signed {
            sample_signature_strokes()
        } else {
            Vec::new()
        };
        let sig_w = if wide {
            ((preview_w - 64.0) * 0.48).clamp(260.0, 460.0)
        } else {
            (preview_w - 40.0).clamp(260.0, 460.0)
        };
        let sig = SignaturePad::new(&strokes)
            .size(sig_w, 150.0)
            .on_actions(
                crate::Msg::Block(crate::BlockMsg::Explorer(
                    crate::block_msg::ExplorerBlockMsg::BlocksChkSignClear,
                )),
                crate::Msg::Block(crate::BlockMsg::Explorer(
                    crate::block_msg::ExplorerBlockMsg::BlocksChkSignClear,
                )),
                crate::Msg::Block(crate::BlockMsg::Explorer(
                    crate::block_msg::ExplorerBlockMsg::BlocksChkSignSample,
                )),
            )
            .build(arena, t);

        let toast_box = arena.collapsible_box(0xB16_0002, b.chk_submitted, |arena| {
            Toast::new(
                "Settlement Confirmed",
                "Digital signature attached and payment receipt dispatched.",
            )
            .tone(ToastTone::Success)
            .build(arena, t)
        });

        let left_form = ui!(arena, t =>
            Column(
                grow: 1.0,
                basis_0,
                gap: 12.0,
                children: [
                    Row(
                        items_center,
                        justify_between,
                        children: [
                            Text("Enterprise Invoice #2026-0842", size: t.type_scale.label, weight: SemiBold),
                            Badge(ccy_code, tone: BadgeTone::Accent),
                        ],
                    ),
                    curr_input,
                    phone_input,
                    Separator::horizontal(),
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        children: [
                            Text("Status", color: c.text_muted, size: t.type_scale.caption),
                            Status(
                                if b.chk_signed { "Signature Verified" } else { "Signature Required" },
                                if b.chk_signed { StatusKind::Online } else { StatusKind::Offline },
                            ),
                        ],
                    ),
                    Button(
                        if b.chk_submitted { "Invoice Settled & Signed" } else { "Authorize & Settle Invoice" },
                        leading_icon: IconKind::Check,
                        variant: ButtonVariant::Primary,
                        full_width: true,
                        on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksChkSubmit),
                    ),
                    if let Some(tb) = toast_box { tb }
                ],
            )
        );

        let right_sign = ui!(arena, t =>
            Column(
                grow: 1.0,
                basis_0,
                gap: 12.0,
                children: [
                    Row(
                        w_full,
                        wrap,
                        items_center,
                        justify_between,
                        gap: 10.0,
                        p: 12.0,
                        bg: c.elevated,
                        border: (1.0, c.border),
                        rounded: t.radius.md,
                        children: [
                            qr,
                            Column(
                                grow: 1.0,
                                gap: 4.0,
                                children: [
                                    Text("Scan to Settle Instantly", size: t.type_scale.small, weight: SemiBold),
                                    Text(
                                        "QR payload updates live whenever currency or amount changes.",
                                        color: c.text_muted,
                                        size: t.type_scale.caption,
                                    ),
                                    Badge("Reed-Solomon ECC", tone: BadgeTone::Neutral),
                                ],
                            ),
                        ],
                    ),
                    Text("Authorized Signatory", size: t.type_scale.small, weight: Medium),
                    sig,
                ],
            )
        );

        let preview = ui!(arena, t =>
            if wide {
                Row(
                    w_full,
                    gap: 18.0,
                    p: 18.0,
                    bg: c.surface,
                    border: (1.0, c.border),
                    rounded: t.radius.lg,
                    children: [left_form, right_sign],
                )
            } else {
                Column(
                    w_full,
                    gap: 16.0,
                    p: 16.0,
                    bg: c.surface,
                    border: (1.0, c.border),
                    rounded: t.radius.lg,
                    children: [left_form, right_sign],
                )
            }
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 16,
                slug: "checkout-01",
                title: "Multi-Currency Checkout & Contract Sign-Off",
                description: "Locale-aware CurrencyInput and PhoneInput synced with a live QrCode invoice and SignaturePad approval.",
                code: "",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }

    /// Renders `data-ops-01`: Data Ops, Spreadsheet & Release Gantt combining
    /// `Spreadsheet` (with live formulas), `CsvViewer`, and `GanttBoard`.
    pub(crate) fn render_block_data_ops_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let b = &self.blocks;
        let preview_w = self.block_preview_width(arena, 17, max_w);
        let view = b.ops_view % 3;

        let rows: Vec<Vec<String>> = vec![
            vec![
                "Quarter".into(),
                "GPU Seats".into(),
                "ARR ($k)".into(),
                "Target".into(),
            ],
            vec![
                "Q1 2026".into(),
                "420".into(),
                "185".into(),
                "=B2*0.5".into(),
            ],
            vec![
                "Q2 2026".into(),
                "680".into(),
                "290".into(),
                "=B3*0.5".into(),
            ],
            vec![
                "Total".into(),
                "=SUM(B2:B3)".into(),
                "=SUM(C2:C3)".into(),
                "=AVERAGE(C2:C3)".into(),
            ],
        ];
        let sheet = Spreadsheet::new(&rows)
            .active_cell(b.ops_cell_row, b.ops_cell_col)
            .on_cell_click_base(eayui_core::indexed(|i| {
                crate::Msg::Block(crate::BlockMsg::Explorer(
                    crate::block_msg::ExplorerBlockMsg::BlocksOpsCellBase(i),
                ))
            }))
            .build(arena, t);

        let csv = CsvViewer::new(OPS_CSV)
            .filename("cluster_telemetry.csv")
            .build(arena, t);

        let p = [
            arena
                .animate_spring(0xB17_0010, b.ops_gantt_progress[0])
                .clamp(0.0, 1.0),
            arena
                .animate_spring(0xB17_0011, b.ops_gantt_progress[1])
                .clamp(0.0, 1.0),
            arena
                .animate_spring(0xB17_0012, b.ops_gantt_progress[2])
                .clamp(0.0, 1.0),
            arena
                .animate_spring(0xB17_0013, b.ops_gantt_progress[3])
                .clamp(0.0, 1.0),
        ];
        let tasks = [
            GanttTask::new("CORE-1", "GPU Text & Caret Engine", "Core", 0.0, 5.0)
                .progress(p[0])
                .tone(GanttTaskTone::Success),
            GanttTask::new("UI-14", "Media & DevTools Pack", "UI", 4.0, 7.0)
                .progress(p[1])
                .tone(GanttTaskTone::Accent)
                .depends_on("CORE-1"),
            GanttTask::new("OPS-3", "Spreadsheet Formula Eval", "Data", 7.0, 6.0)
                .progress(p[2])
                .tone(GanttTaskTone::Warning)
                .depends_on("UI-14"),
            GanttTask::new("QA-09", "WASM Parity & 600 LOC", "QA", 12.0, 5.0)
                .progress(p[3])
                .tone(GanttTaskTone::Danger)
                .depends_on("OPS-3"),
            GanttTask::new("v0.15", "Public Crate Release", "Ship", 17.5, 1.0)
                .milestone(true)
                .tone(GanttTaskTone::Success),
        ];
        let gantt = GanttBoard::new("eayui v0.15 Release Timeline", &tasks)
            .total_days(20)
            .today_day(9.5)
            .selected(Some(b.ops_gantt_sel.min(4)))
            .on_select_base(eayui_core::indexed(|i| {
                crate::Msg::Block(crate::BlockMsg::Explorer(
                    crate::block_msg::ExplorerBlockMsg::BlocksOpsGanttSelBase(i),
                ))
            }))
            .on_advance_progress(crate::Msg::Block(crate::BlockMsg::Explorer(
                crate::block_msg::ExplorerBlockMsg::BlocksOpsGanttAdvance,
            )))
            .build(arena, t);

        let top_bar = ui!(arena, t =>
            Row(
                w_full,
                wrap,
                items_center,
                justify_between,
                gap: 8.0,
                px: 14.0,
                py: 10.0,
                bg: c.elevated,
                border_bottom: (1.0, c.border),
                children: [
                    Row(
                        wrap,
                        items_center,
                        gap: 6.0,
                        children: [
                            Badge("Data Ops", tone: BadgeTone::Accent),
                            for (i, lbl) in ["All Views", "Sheet & CSV", "Gantt Roadmap"].into_iter().enumerate() {
                                Button(
                                    lbl,
                                    variant: if view == i { ButtonVariant::Primary } else { ButtonVariant::Outline },
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksOpsViewBase((i as u64) as usize)),
                                )
                            }
                        ],
                    ),
                    Button(
                        "Advance Task +15%",
                        leading_icon: IconKind::Zap,
                        variant: ButtonVariant::Outline,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksOpsGanttAdvance),
                    ),
                ],
            )
        );

        let body_raw = ui!(arena, t =>
            Column(
                w_full,
                gap: 12.0,
                p: 14.0,
                children: [
                    match view {
                        1 => { sheet, csv }
                        2 => { gantt }
                        _ => { sheet, gantt, csv }
                    }
                ],
            )
        );
        let body = AnimatedSwitcher::new(0xB17_0001, view as u64, body_raw)
            .preset(AnimatePreset::SlideUp)
            .distance(8.0)
            .motion(t.motion)
            .build(arena);

        let preview = ui!(arena, t =>
            Column(
                w_full,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                clip,
                children: [top_bar, body],
            )
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 17,
                slug: "data-ops-01",
                title: "Data Ops, Spreadsheet & Release Gantt",
                description: "Formula-evaluating Spreadsheet, auto-parsed CsvViewer, and interactive GanttBoard milestone timeline.",
                code: "",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }
}
