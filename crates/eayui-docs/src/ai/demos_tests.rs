//! Interactive demo and Rust code snippet for `Test Results`.

use crate::DocsApp;
use eayui_components::{
    Button, ButtonVariant, CodeBlock, ControlSize, Icon, IconKind, Separator, Spinner,
};
use eayui_core::{
    ActionId, Easing, EayTheme, NodeId, UiArena, div, text_mono, text_no_wrap, text_semibold,
};

struct TestCase {
    name: &'static str,
    ms: &'static str,
    passed: bool,
    err: Option<&'static str>,
}

const SUITE_A: [TestCase; 3] = [
    TestCase {
        name: "calendar_auto_fits_height",
        ms: "4ms",
        passed: true,
        err: None,
    },
    TestCase {
        name: "smooth_pan_stays_in_bounds",
        ms: "6ms",
        passed: true,
        err: None,
    },
    TestCase {
        name: "palette_color_override",
        ms: "3ms",
        passed: true,
        err: None,
    },
];

const SUITE_B: [TestCase; 3] = [
    TestCase {
        name: "catalog_slugs_unique",
        ms: "2ms",
        passed: true,
        err: None,
    },
    TestCase {
        name: "parse_hash_preserves_query",
        ms: "9ms",
        passed: false,
        err: Some("expected \"/ai?tab=code\", got \"/ai\" at crates/eayui-docs/src/lib.rs:218"),
    },
    TestCase {
        name: "prompt_submit_clears_draft",
        ms: "1ms",
        passed: true,
        err: None,
    },
];

/// Code snippet displayed under the `Code` tab for `Test Results`.
pub(super) fn test_results_code(arena: &mut UiArena, t: &EayTheme) -> NodeId {
    CodeBlock::new(
        "// Test Results card with summary progress bar, filter pills, and collapsible suites\n\
         let summary = div().row().w_full().justify_between().items_center()\n\
             .children([pass_fail_counts, filter_pills]).build(arena);\n\
         \n\
         if let Some(cases) = arena.collapsible_box(suite_key, open, |a| {\n\
             div().col().gap(2.0).children(filtered_cases).build(a)\n\
         }) { suite_kids.push(cases); }",
    )
    .filename("test_results.rs")
    .language("rust")
    .build(arena, t)
}

/// Renders the interactive `Test Results` demo with pass/fail filters, suites, and failure detail.
pub(super) fn render_test_results(app: &DocsApp, arena: &mut UiArena, t: &EayTheme) -> NodeId {
    let c = &t.colors;
    let st = &app.ai_demo;
    let run_key = 0x7E57_0000_0000 ^ st.test_gen;
    let prog = arena.animate_tween_from(run_key, 0.0, 1.0, 1.2, Easing::EaseOut);
    let running = prog < 0.95;

    let filters = ["All (6)", "Failed (1)", "Passed (5)"];
    let filter_pills: Vec<NodeId> = filters
        .iter()
        .enumerate()
        .map(|(i, &lbl)| {
            let active = st.test_filter as usize == i;
            let txt = text_mono(
                arena,
                lbl,
                if active { c.on_accent } else { c.text_muted },
                10.5,
            );
            div()
                .px(8.0)
                .py(3.0)
                .rounded(t.radius.full)
                .bg(if active { c.accent } else { c.elevated })
                .hover_bg(if active { c.accent } else { c.hover })
                .on_click(crate::Msg::Page(crate::PageMsg::Ai(
                    crate::page_msg::AiPageMsg::AiTestFilterBase((i as ActionId) as usize),
                )))
                .child(text_no_wrap(arena, txt))
                .build(arena)
        })
        .collect();

    let bar_w = 548.0 * prog;
    let pass_w = bar_w * (5.0 / 6.0);
    let fail_w = bar_w * (1.0 / 6.0);
    let ratio_bar = div()
        .row()
        .w_full()
        .h(4.0)
        .rounded(2.0)
        .bg(c.border)
        .clip()
        .children([
            div().w(pass_w).h(4.0).bg(c.success).build(arena),
            div().w(fail_w).h(4.0).bg(c.danger).build(arena),
        ])
        .build(arena);

    let summary = div()
        .col()
        .w_full()
        .gap(8.0)
        .p(12.0)
        .children([
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(8.0)
                .children([
                    div()
                        .row()
                        .items_center()
                        .gap(8.0)
                        .children([
                            if running {
                                Spinner::new().size(12.0).color(c.accent).build(arena, t)
                            } else {
                                Icon::new(IconKind::AlertTriangle)
                                    .size(13.0)
                                    .color(c.danger)
                                    .build(arena, t)
                            },
                            text_semibold(arena, "5 passed, 1 failed", c.text, t.type_scale.small),
                            text_mono(arena, "25ms", c.text_muted, 10.5),
                        ])
                        .build(arena),
                    div().row().gap(4.0).children(filter_pills).build(arena),
                ])
                .build(arena),
            ratio_bar,
        ])
        .build(arena);

    let render_suite = |arena: &mut UiArena, idx: usize, name: &str, cases: &[TestCase]| {
        let open = (st.test_suites_open & (1 << idx)) != 0;
        let chev = if open {
            IconKind::ChevronDown
        } else {
            IconKind::ChevronRight
        };
        let fails = cases.iter().filter(|x| !x.passed).count();
        let head = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(12.0)
            .py(8.0)
            .hover_bg(c.hover)
            .on_click(crate::Msg::Page(crate::PageMsg::Ai(
                crate::page_msg::AiPageMsg::AiTestSuiteBase((idx as ActionId) as usize),
            )))
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(7.0)
                    .children([
                        Icon::new(chev)
                            .size(11.0)
                            .color(c.text_muted)
                            .build(arena, t),
                        text_mono(arena, name, c.text, 11.5),
                    ])
                    .build(arena),
                text_mono(
                    arena,
                    if fails > 0 {
                        format!("{fails} failed")
                    } else {
                        format!("{} passed", cases.len())
                    },
                    if fails > 0 { c.danger } else { c.success },
                    10.5,
                ),
            ])
            .build(arena);

        let mut skids = vec![head];
        if let Some(body) = arena.collapsible_box(0x7E57_5000 ^ idx as u64, open, |arena| {
            let mut rows = Vec::new();
            for tc in cases {
                let keep = match st.test_filter {
                    1 => !tc.passed,
                    2 => tc.passed,
                    _ => true,
                };
                if !keep {
                    continue;
                }
                let ic = if tc.passed {
                    Icon::new(IconKind::Check)
                        .size(11.0)
                        .color(c.success)
                        .build(arena, t)
                } else {
                    Icon::new(IconKind::Close)
                        .size(11.0)
                        .color(c.danger)
                        .build(arena, t)
                };
                let mut r = div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(8.0)
                    .px(12.0)
                    .py(5.0)
                    .rounded(t.radius.sm)
                    .bg(if tc.passed {
                        c.surface
                    } else {
                        c.danger.with_alpha(0.08)
                    })
                    .hover_bg(c.hover)
                    .children([
                        ic,
                        text_mono(
                            arena,
                            tc.name,
                            if tc.passed { c.text_secondary } else { c.text },
                            11.0,
                        ),
                        div().grow(1.0).build(arena),
                        text_mono(arena, tc.ms, c.text_muted, 10.0),
                    ]);
                if !tc.passed {
                    r = r.on_click(crate::Msg::Page(crate::PageMsg::Ai(
                        crate::page_msg::AiPageMsg::AiTestFailDetail,
                    )));
                }
                rows.push(r.build(arena));
                if let Some(err) = tc.err
                    && let Some(err_box) =
                        arena.collapsible_box(0x7E57_FA11, st.test_fail_detail, |arena| {
                            div()
                                .w_full()
                                .ml(22.0)
                                .px(10.0)
                                .py(6.0)
                                .rounded(t.radius.sm)
                                .bg(c.canvas)
                                .border(1.0, c.danger.with_alpha(0.35))
                                .child(text_mono(arena, err, c.danger, 10.5))
                                .build(arena)
                        })
                {
                    rows.push(err_box);
                }
            }
            if rows.is_empty() {
                rows.push(
                    div()
                        .px(16.0)
                        .py(4.0)
                        .child(text_mono(
                            arena,
                            "No tests match filter",
                            c.text_muted,
                            10.5,
                        ))
                        .build(arena),
                );
            }
            div()
                .col()
                .w_full()
                .gap(2.0)
                .px(8.0)
                .pb(8.0)
                .children(rows)
                .build(arena)
        }) {
            skids.push(body);
        }
        div().col().w_full().children(skids).build(arena)
    };

    let suite_a = render_suite(arena, 0, "viz::calendar", &SUITE_A);
    let suite_b = render_suite(arena, 1, "docs::ai_actions", &SUITE_B);

    div()
        .col()
        .w_full()
        .max_w(580.0)
        .gap(10.0)
        .children([
            div()
                .col()
                .w_full()
                .bg(c.surface)
                .border(1.0, c.border)
                .rounded(12.0)
                .children([
                    summary,
                    Separator::horizontal().build(arena, t),
                    suite_a,
                    Separator::horizontal().build(arena, t),
                    suite_b,
                ])
                .build(arena),
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .children([
                    Button::new(if running {
                        "Running..."
                    } else {
                        "Re-run suite"
                    })
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Page(crate::PageMsg::Ai(
                        crate::page_msg::AiPageMsg::AiTestRerun,
                    )))
                    .build(arena, t),
                    text_mono(
                        arena,
                        "click failed test to toggle assertion",
                        c.text_muted,
                        10.5,
                    ),
                ])
                .build(arena),
        ])
        .build(arena)
}
