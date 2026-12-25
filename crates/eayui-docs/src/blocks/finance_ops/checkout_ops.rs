//! Finance, Checkout & Data Operations blocks (`checkout-01`, `data-ops-01`).

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{ask, ask_each, asked, key, pick, put, set, set_each};
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, Button, ButtonVariant, CURRENCIES,
    ControlSize, CsvViewer, CurrencyInput, GanttBoard, GanttTask, GanttTaskTone, IconKind,
    PhoneInput, QrCode, Separator, SignaturePad, Spreadsheet, Status, StatusKind, Toast, ToastTone,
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
        // Any change after signing off needs a new settlement.
        let amount_field = key(16, 3);
        if let Some(currency) = asked(arena, 16, 4, CURRENCIES.len()) {
            put(arena, 16, 0, currency);
            put(arena, 16, 2, 0);
        }
        // The chips under the amount: +100, +1,000, x2 and Clear.
        if let Some(chip) = asked(arena, 16, 5, 4) {
            let (amount, _) = arena.auto_field(amount_field, "199.00", None);
            let amount: f64 = amount.replace(',', "").parse().unwrap_or(0.0);
            let amount = [amount + 100.0, amount + 1000.0, amount * 2.0, 0.0][chip];
            arena.forget_auto_state(amount_field..amount_field + 1);
            arena.auto_field(amount_field, &format!("{amount:.2}"), None);
            put(arena, 16, 2, 0);
        }
        if asked(arena, 16, 6, 1).is_some() {
            put(arena, 16, 1, 0);
            put(arena, 16, 2, 0);
        }
        let currency = pick(arena, 16, 0, CURRENCIES.len(), 0);
        let signed = pick(arena, 16, 1, 2, 1) == 1;
        let settled = pick(arena, 16, 2, 2, 0) == 1;
        let country = pick(arena, 16, 7, 5, 0);
        let (amount, _) = arena.auto_field(amount_field, "199.00", None);
        let preview_w = self.block_preview_width(arena, 16, max_w);
        let wide = preview_w >= 740.0;

        let ccy_code = CURRENCIES[currency].code;

        let qr_payload = format!("eaypay://inv/2026-0842?amount={}&ccy={ccy_code}", amount);
        let qr_key = ((currency as u64) << 16)
            ^ amount
                .bytes()
                .fold(0u64, |a, x| a.wrapping_mul(31).wrapping_add(x as u64));

        let strokes = if signed {
            sample_signature_strokes()
        } else {
            Vec::new()
        };
        let sig_w = if wide {
            ((preview_w - 64.0) * 0.48).clamp(260.0, 460.0)
        } else {
            (preview_w - 40.0).clamp(260.0, 460.0)
        };

        let toast_box = arena.collapsible_box(0xB16_0002, settled, |arena| {
            ui!(arena, t =>
                Toast(
                    "Settlement Confirmed",
                    "Digital signature attached and payment receipt dispatched.",
                    tone: ToastTone::Success,
                )
            )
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
                            Text(
                                "Enterprise Invoice #2026-0842",
                                size: t.type_scale.label,
                                weight: SemiBold,
                            ),
                            Badge(ccy_code, tone: BadgeTone::Accent),
                        ],
                    ),
                    CurrencyInput(
                        amount.as_str(),
                        currency,
                        label: "Invoice Settlement Amount",
                        field_id: amount_field,
                        on_currency: ask_each(16, 4),
                        on_quick: ask_each(16, 5),
                    ),
                    PhoneInput(
                        "81299004411",
                        country,
                        label: "Billing SMS Confirmation",
                        on_toggle_dropdown: set(16, 7, (country + 1) % 5),
                    ),
                    Separator::horizontal(),
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        children: [
                            Text("Status", color: c.text_muted, size: t.type_scale.caption),
                            Status(
                                if signed { "Signature Verified" } else { "Signature Required" },
                                if signed { StatusKind::Online } else { StatusKind::Offline },
                            ),
                        ],
                    ),
                    Button(
                        if settled {
                            "Invoice Settled & Signed"
                        } else {
                            "Authorize & Settle Invoice"
                        },
                        leading_icon: IconKind::Check,
                        variant: ButtonVariant::Primary,
                        full_width: true,
                        on_click: set(16, 2, usize::from(signed)),
                    ),
                    if let Some(tb) = toast_box {
                        tb
                    }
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
                            AnimatedSwitcher(
                                0xB16_0001,
                                qr_key,
                                QrCode(
                                    qr_payload.as_str(),
                                    size: 136.0,
                                    rounded_modules: true,
                                    label: "Instant Pay QR",
                                    caption: format!("{ccy_code} {} · Zero-fee", amount),
                                ),
                                preset: AnimatePreset::Fade,
                                motion: t.motion,
                            ),
                            Column(
                                grow: 1.0,
                                gap: 4.0,
                                children: [
                                    Text(
                                        "Scan to Settle Instantly",
                                        size: t.type_scale.small,
                                        weight: SemiBold,
                                    ),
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
                    SignaturePad(
                        &strokes,
                        size: (sig_w, 150.0),
                        on_actions: (ask(16, 6, 0), ask(16, 6, 0), set(16, 1, 1)),
                    ),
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
        let cell = pick(arena, 17, 1, 16, 5);
        let task = pick(arena, 17, 2, 5, 1);
        // How far each task is, in percent; "Advance" starts a finished one again.
        let done = [100, 72, 45, 20, 0];
        let done: [usize; 5] = std::array::from_fn(|i| pick(arena, 17, 3 + i as u64, 101, done[i]));
        let next = if done[task] > 90 { 15 } else { done[task] + 15 };
        let advance = set(17, 3 + task as u64, next);
        let preview_w = self.block_preview_width(arena, 17, max_w);
        let view = pick(arena, 17, 0, 3, 0) % 3;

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
        let sheet = ui!(arena, t =>
            Spreadsheet(&rows, active_cell: (cell / 4, cell % 4), on_cell_click: set_each(17, 1))
        );

        let csv = ui!(arena, t => CsvViewer(OPS_CSV, filename: "cluster_telemetry.csv"));

        let p = [
            arena
                .animate_spring(0xB17_0010, done[0] as f32 / 100.0)
                .clamp(0.0, 1.0),
            arena
                .animate_spring(0xB17_0011, done[1] as f32 / 100.0)
                .clamp(0.0, 1.0),
            arena
                .animate_spring(0xB17_0012, done[2] as f32 / 100.0)
                .clamp(0.0, 1.0),
            arena
                .animate_spring(0xB17_0013, done[3] as f32 / 100.0)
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
        let gantt = ui!(arena, t =>
            GanttBoard(
                "eayui v0.15 Release Timeline",
                &tasks,
                total_days: 20,
                today_day: 9.5,
                selected: Some(task.min(4)),
                on_select: set_each(17, 2),
                on_advance_progress: advance,
            )
        );

        let preview = ui!(arena, t =>
            Column(
                w_full,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                clip,
                children: [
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
                                    for (i, lbl) in ["All Views", "Sheet & CSV", "Gantt Roadmap"]
                                        .into_iter()
                                        .enumerate()
                                    {
                                        Button(
                                            lbl,
                                            variant: if view == i {
                                                ButtonVariant::Primary
                                            } else {
                                                ButtonVariant::Outline
                                            },
                                            size: ControlSize::Sm,
                                            on_click: set(17, 0, i),
                                        )
                                    }
                                ],
                            ),
                            Button(
                                "Advance Task +15%",
                                leading_icon: IconKind::Zap,
                                variant: ButtonVariant::Outline,
                                size: ControlSize::Sm,
                                on_click: advance,
                            ),
                        ],
                    ),
                    AnimatedSwitcher(
                        0xB17_0001,
                        view as u64,
                        Column(
                            w_full,
                            gap: 12.0,
                            p: 14.0,
                            children: [
                                match view {
                                    1 => {
                                        sheet,
                                        csv,
                                    }
                                    2 => gantt,
                                    _ => {
                                        sheet,
                                        gantt,
                                        csv,
                                    }
                                }
                            ],
                        ),
                        preset: AnimatePreset::SlideUp,
                        distance: 8.0,
                        motion: t.motion,
                    ),
                ],
            )
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 17,
                slug: "data-ops-01",
                title: "Data Ops, Spreadsheet & Release Gantt",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }
}
