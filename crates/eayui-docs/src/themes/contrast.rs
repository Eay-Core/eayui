//! Interactive WCAG 2.1 Contrast Ratio Checker & Automated Token Pair Audit on `/themes`.

use crate::DocsApp;
use eayui_components::{Badge, BadgeTone, Button, ButtonSize, ButtonVariant, Separator};
use eayui_core::theme::contrast::contrast_ratio;
use eayui_core::{
    NodeId, Rgba, UiArena, div, text, text_bold, text_medium, text_mono, text_semibold,
};

const FG_LABELS: [&str; 6] = [
    "text",
    "text_secondary",
    "text_muted",
    "on_accent",
    "accent",
    "danger",
];
const BG_LABELS: [&str; 5] = ["canvas", "surface", "elevated", "accent", "danger"];

fn wcag_grade(ratio: f32) -> (&'static str, BadgeTone) {
    if ratio >= 7.0 {
        ("AAA", BadgeTone::Success)
    } else if ratio >= 4.5 {
        ("AA", BadgeTone::Success)
    } else if ratio >= 3.0 {
        ("AA Large", BadgeTone::Warning)
    } else {
        ("Fail", BadgeTone::Danger)
    }
}

impl DocsApp {
    /// Renders the live WCAG 2.1 Contrast Audit & Interactive Foreground/Background Inspector.
    pub(super) fn render_wcag_contrast_checker(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let ts = &self.theme_studio;

        let fg_colors: [Rgba; 6] = [
            c.text,
            c.text_secondary,
            c.text_muted,
            c.on_accent,
            c.accent,
            c.danger,
        ];
        let bg_colors: [Rgba; 5] = [c.canvas, c.surface, c.elevated, c.accent, c.danger];

        let audit_pairs: [(&str, Rgba, Rgba, f32); 6] = [
            ("text / canvas", c.text, c.canvas, 4.5),
            ("text / surface", c.text, c.surface, 4.5),
            ("text_muted / surface", c.text_muted, c.surface, 4.5),
            ("on_accent / accent", c.on_accent, c.accent, 4.5),
            ("accent / canvas", c.accent, c.canvas, 3.0),
            ("danger / canvas", c.danger, c.canvas, 3.0),
        ];

        let pass_count = audit_pairs
            .iter()
            .filter(|&&(_, fg, bg, min_r)| contrast_ratio(fg, bg) >= min_r)
            .count();

        let header = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .children([
                div()
                    .col()
                    .gap(2.0)
                    .children([
                        text_semibold(arena, "WCAG 2.1 Contrast Checker", c.text, t.type_scale.heading),
                        text(
                            arena,
                            "Live relative-luminance audit across active theme tokens plus an interactive foreground/background pair tester.",
                            c.text_muted,
                            t.type_scale.small,
                        ),
                    ])
                    .build(arena),
                Badge::new(format!("{pass_count}/{} Core Pairs Pass", audit_pairs.len()))
                    .tone(if pass_count == audit_pairs.len() {
                        BadgeTone::Success
                    } else {
                        BadgeTone::Warning
                    })
                    .build(arena, t),
            ])
            .build(arena);

        // Automated 6-pair audit cards
        let mut audit_cards = Vec::with_capacity(audit_pairs.len());
        for &(pair_name, fg, bg, min_r) in &audit_pairs {
            let ratio = contrast_ratio(fg, bg);
            let (grade, tone) = wcag_grade(ratio);
            let specimen = div()
                .row()
                .w(44.0)
                .h(32.0)
                .shrink_0()
                .items_center()
                .justify_center()
                .bg(bg)
                .border(1.0, c.border_strong)
                .rounded(t.radius.sm)
                .child(text_bold(arena, "Aa", fg, 14.0))
                .build(arena);
            let info = div()
                .col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .children([
                    text_mono(arena, pair_name, c.text, 11.5),
                    text(
                        arena,
                        format!("{ratio:.2}:1  (target >= {min_r:.1}:1)"),
                        c.text_muted,
                        11.0,
                    ),
                ])
                .build(arena);
            let badge = Badge::new(grade).tone(tone).build(arena, t);
            audit_cards.push(
                div()
                    .row()
                    .grow(1.0)
                    .min_w(220.0)
                    .items_center()
                    .gap(10.0)
                    .p(10.0)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .rounded(t.radius.md)
                    .children([specimen, info, badge])
                    .build(arena),
            );
        }
        let audit_grid = div()
            .row()
            .wrap()
            .w_full()
            .gap(8.0)
            .children(audit_cards)
            .build(arena);

        // Interactive Custom Pair Tester
        let fg_idx = ts.wcag_fg_idx.min(FG_LABELS.len() - 1);
        let bg_idx = ts.wcag_bg_idx.min(BG_LABELS.len() - 1);
        let sel_fg = fg_colors[fg_idx];
        let sel_bg = bg_colors[bg_idx];
        let sel_ratio = contrast_ratio(sel_fg, sel_bg);
        let (sel_grade, sel_tone) = wcag_grade(sel_ratio);

        let fg_btns: Vec<NodeId> = FG_LABELS
            .iter()
            .enumerate()
            .map(|(i, &lbl)| {
                Button::new(lbl)
                    .variant(if fg_idx == i {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::from(
                        crate::page_msg::MiscPageMsg::ThWcagFgBase((i as u64) as usize),
                    ))
                    .build(arena, t)
            })
            .collect();
        let bg_btns: Vec<NodeId> = BG_LABELS
            .iter()
            .enumerate()
            .map(|(i, &lbl)| {
                Button::new(lbl)
                    .variant(if bg_idx == i {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::from(
                        crate::page_msg::MiscPageMsg::ThWcagBgBase((i as u64) as usize),
                    ))
                    .build(arena, t)
            })
            .collect();

        let picker_row = |arena: &mut UiArena, lbl: &str, btns: Vec<NodeId>| {
            div()
                .row()
                .wrap()
                .w_full()
                .items_center()
                .gap(8.0)
                .children([
                    div()
                        .w(88.0)
                        .shrink_0()
                        .child(text_medium(arena, lbl, c.text_muted, t.type_scale.caption))
                        .build(arena),
                    div().row().wrap().gap(5.0).children(btns).build(arena),
                ])
                .build(arena)
        };

        let live_sample = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(12.0)
            .p(14.0)
            .bg(sel_bg)
            .border(1.0, c.border_strong)
            .rounded(t.radius.md)
            .children([
                div()
                    .col()
                    .gap(4.0)
                    .children([
                        text_bold(
                            arena,
                            format!(
                                "{} on {} — The quick brown fox",
                                FG_LABELS[fg_idx], BG_LABELS[bg_idx]
                            ),
                            sel_fg,
                            16.0,
                        ),
                        text(
                            arena,
                            "14px body sample verifying real-time GPU text readability against the selected surface token.",
                            sel_fg,
                            13.0,
                        ),
                    ])
                    .build(arena),
                div()
                    .col()
                    .items_end()
                    .gap(4.0)
                    .children([
                        text_bold(arena, format!("{sel_ratio:.2} : 1"), sel_fg, 22.0),
                        div()
                            .row()
                            .gap(4.0)
                            .children([
                                Badge::new(format!("Grade: {sel_grade}"))
                                    .tone(sel_tone)
                                    .build(arena, t),
                                Badge::new(if sel_ratio >= 4.5 {
                                    "Normal AA Pass"
                                } else {
                                    "Normal AA Fail"
                                })
                                .tone(if sel_ratio >= 4.5 {
                                    BadgeTone::Success
                                } else {
                                    BadgeTone::Danger
                                })
                                .build(arena, t),
                                Badge::new(if sel_ratio >= 3.0 {
                                    "UI / Large Pass"
                                } else {
                                    "UI / Large Fail"
                                })
                                .tone(if sel_ratio >= 3.0 {
                                    BadgeTone::Success
                                } else {
                                    BadgeTone::Danger
                                })
                                .build(arena, t),
                            ])
                            .build(arena),
                    ])
                    .build(arena),
            ])
            .build(arena);

        let inspector = div()
            .col()
            .w_full()
            .gap(10.0)
            .p(14.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                text_semibold(
                    arena,
                    "Interactive Token Pair Inspector",
                    c.text,
                    t.type_scale.small,
                ),
                Separator::horizontal().build(arena, t),
                picker_row(arena, "Foreground", fg_btns),
                picker_row(arena, "Background", bg_btns),
                live_sample,
            ])
            .build(arena);

        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children([header, audit_grid, inspector])
            .build(arena)
    }
}
