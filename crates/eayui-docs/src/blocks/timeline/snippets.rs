//! Copyable `ui!` Macro and Builder Rust snippets for all 70 Timeline blocks (`100..=169`).

use crate::code_syntax::CodeSyntax;

/// Returns a tailored Rust code snippet for any Timeline block (`100..=169`).
pub(super) fn timeline_snippet(index: usize, syntax: CodeSyntax) -> Option<&'static str> {
    let pair = match index {
        100..=113 => (RAILS_UI, RAILS_BUILDER),
        114..=128 => (LAYOUT_UI, LAYOUT_BUILDER),
        129..=140 => (HORIZ_UI, HORIZ_BUILDER),
        141..=155 => (INTERACTIVE_UI, INTERACTIVE_BUILDER),
        156..=169 => (DEV_TRUST_UI, DEV_TRUST_BUILDER),
        _ => return None,
    };
    Some(match syntax {
        CodeSyntax::UiMacro => pair.0,
        CodeSyntax::Builder => pair.1,
    })
}

const RAILS_UI: &str = r#"use eayui_components::{Badge, BadgeTone, Icon, IconKind, ui};

let timeline = ui!(arena, theme =>
    Column(
        w_full,
        p: 16.0,
        bg: theme.colors.surface,
        border: (1.0, theme.colors.border),
        rounded: theme.radius.lg,
        children: [
            for (i, ev) in events.iter().enumerate() {
                Row(
                    w_full,
                    gap: 12.0,
                    children: [
                        Column(w: 24.0, items_center, children: [
                            Div(w: 12.0, h: 12.0, rounded: 99.0, bg: theme.colors.accent),
                            if i + 1 < events.len() {
                                Div(w: 2.0, grow: 1.0, min_h: 26.0, bg: theme.colors.border)
                            }
                        ]),
                        Column(grow: 1.0, pb: 16.0, gap: 4.0, children: [
                            Row(w_full, justify_between, children: [
                                Text(ev.title, weight: SemiBold),
                                Badge(ev.tag, tone: BadgeTone::Accent),
                            ]),
                            Text(ev.desc, color: theme.colors.text_muted),
                        ]),
                    ],
                )
            }
        ],
    )
);"#;

const RAILS_BUILDER: &str = r#"use eayui_components::{Badge, BadgeTone};
use eayui_core::{div, text, text_semibold};

let row = div()
    .row()
    .w_full()
    .gap(12.0)
    .children([
        div()
            .col()
            .w(24.0)
            .items_center()
            .children([
                div().w(12.0).h(12.0).rounded(99.0).bg(theme.colors.accent).build(arena),
                div().w(2.0).grow(1.0).min_h(26.0).bg(theme.colors.border).build(arena),
            ])
            .build(arena),
        div()
            .col()
            .grow(1.0)
            .pb(16.0)
            .gap(4.0)
            .children([
                text_semibold(arena, "GPU SDF pipeline verified", theme.colors.text, 13.5),
                text(arena, "Passed 120Hz frame budget.", theme.colors.text_muted, 12.0),
                Badge::new("Engine").tone(BadgeTone::Accent).build(arena, theme),
            ])
            .build(arena),
    ])
    .build(arena);"#;

const LAYOUT_UI: &str = r#"use eayui_components::{AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, ui};

let alternating_row = ui!(arena, theme =>
    Row(
        w_full,
        items_stretch,
        gap: 12.0,
        children: [
            Column(grow: 1.0, basis_0, p: 12.0, bg: theme.colors.surface, rounded: theme.radius.md, children: [
                Text(item.title, weight: SemiBold),
                Text(item.body, color: theme.colors.text_muted),
            ]),
            Column(w: 24.0, items_center, children: [
                Div(w: 12.0, h: 12.0, rounded: 99.0, bg: theme.colors.accent),
                Div(w: 2.0, grow: 1.0, bg: theme.colors.border),
            ]),
            Column(grow: 1.0, basis_0, items_center, justify_center, children: [
                Badge(item.when, tone: BadgeTone::Accent),
            ]),
        ],
    )
);"#;

const LAYOUT_BUILDER: &str = r#"use eayui_components::{Badge, BadgeTone};
use eayui_core::{div, text, text_semibold};

let split = div()
    .row()
    .w_full()
    .gap(12.0)
    .children([
        div().col().grow(1.0).basis_0().p(12.0).bg(theme.colors.surface).rounded(theme.radius.md)
            .child(text_semibold(arena, "Core SDF GPU Engine", theme.colors.text, 13.0))
            .build(arena),
        div().col().w(24.0).items_center()
            .child(div().w(12.0).h(12.0).rounded(99.0).bg(theme.colors.accent).build(arena))
            .build(arena),
        div().row().grow(1.0).basis_0().items_center().justify_center()
            .child(Badge::new("Q1 · 2025").tone(BadgeTone::Accent).build(arena, theme))
            .build(arena),
    ])
    .build(arena);"#;

const HORIZ_UI: &str = r#"use eayui_components::{Button, ButtonVariant, ControlSize, ProgressBar, ui};

let ratio = arena.animate_spring(KEY_STEP, active_step as f32 / 4.0);

let stepper = ui!(arena, theme =>
    Column(
        w_full,
        gap: 12.0,
        p: 16.0,
        children: [
            Row(w_full, gap: 8.0, children: [
                for (i, stage) in stages.iter().enumerate() {
                    Column(grow: 1.0, items_center, gap: 6.0, children: [
                        Div(w: 26.0, h: 26.0, rounded: 99.0, bg: if i <= active_step { theme.colors.accent } else { theme.colors.elevated }),
                        Text(stage.name, weight: SemiBold),
                    ])
                }
            ]),
            ProgressBar(360.0, ratio),
        ],
    )
);"#;

const HORIZ_BUILDER: &str = r#"use eayui_components::ProgressBar;
use eayui_core::div;

let ratio = arena.animate_spring(KEY_STEP, active_step as f32 / 4.0);
let axis = div()
    .col()
    .w_full()
    .gap(12.0)
    .p(16.0)
    .child(ProgressBar::new(360.0, ratio).build(arena, theme))
    .build(arena);"#;

const INTERACTIVE_UI: &str = r#"use eayui_components::{Badge, BadgeTone, Icon, IconKind, ui};

let thread = arena.collapsible_box(THREAD_KEY, is_open, |arena| {
    ui!(arena, theme =>
        Column(ml: 14.0, pl: 12.0, py: 8.0, border_left: (2.0, theme.colors.accent), children: [
            Text("Nested sub-events expand smoothly with GPU spring physics.", color: theme.colors.text_secondary),
        ])
    )
});"#;

const INTERACTIVE_BUILDER: &str = r#"use eayui_core::{div, text};

if let Some(drawer) = arena.collapsible_box(THREAD_KEY, is_open, |arena| {
    div()
        .col()
        .ml(14.0)
        .pl(12.0)
        .py(8.0)
        .border_left(2.0, theme.colors.accent)
        .child(text(arena, "Nested sub-events expand smoothly.", theme.colors.text_secondary, 12.0))
        .build(arena)
}) {
    rows.push(drawer);
}"#;

const DEV_TRUST_UI: &str = r#"use eayui_components::{Badge, BadgeTone, ProgressBar, Status, StatusKind, ui};

let ops_log = ui!(arena, theme =>
    Column(
        w_full,
        gap: 10.0,
        p: 16.0,
        children: [
            Row(w_full, items_center, justify_between, children: [
                Text("Production Deploy History", weight: SemiBold),
                Status("Telemetry Live", kind: StatusKind::Online),
            ]),
            ProgressBar(360.0, progress),
            for entry in entries {
                Row(w_full, justify_between, p: 11.0, bg: theme.colors.surface, rounded: theme.radius.md, children: [
                    Text(entry.message, weight: SemiBold),
                    Badge(entry.tag, tone: BadgeTone::Success),
                ])
            }
        ],
    )
);"#;

const DEV_TRUST_BUILDER: &str = r#"use eayui_components::{Badge, BadgeTone, ProgressBar, Status, StatusKind};
use eayui_core::{div, text_semibold};

let ops = div()
    .col()
    .w_full()
    .gap(10.0)
    .p(16.0)
    .children([
        Status::new("Telemetry Live").kind(StatusKind::Online).build(arena, theme),
        ProgressBar::new(360.0, 0.75).build(arena, theme),
        div()
            .row()
            .w_full()
            .justify_between()
            .p(11.0)
            .bg(theme.colors.surface)
            .rounded(theme.radius.md)
            .children([
                text_semibold(arena, "v0.52 promoted to edge", theme.colors.text, 12.5),
                Badge::new("Passed").tone(BadgeTone::Success).build(arena, theme),
            ])
            .build(arena),
    ])
    .build(arena);"#;
