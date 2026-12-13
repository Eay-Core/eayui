//! Page bodies for the complete starter — prefer `ui!` over Builder chains.

use eayui_components::{
    AlertBanner, Badge, BadgeTone, BadgeVariant, Button, ButtonVariant, Card, ControlSize,
    ProgressBar, Select, SelectOption, StatTile, Switch, TextInput, ui,
};
use eayui_core::{EayTheme, NodeId, UiArena};

use crate::{
    ACT_BUMP_PROGRESS, ACT_FOCUS_EMAIL, ACT_FOCUS_PASSWORD, ACT_SAVE, ACT_SELECT_DISMISS,
    ACT_SELECT_OPT_BASE, ACT_SELECT_TOGGLE, ACT_TOGGLE_NOTIFS, ACT_TOGGLE_SHOW_PW, DemoApp,
    FocusField,
};

pub(crate) fn dashboard(app: &DemoApp, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
    let t = theme;
    let c = &t.colors;
    let pct = (app.progress * 100.0) as u32;

    ui!(arena, t =>
        Column(
            w_full,
            gap: t.space.lg,
            children: [
                Text(
                    "Tab / Shift+Tab moves focus · Enter activates · sidebar for Account / Feedback.",
                    color: c.text_muted,
                    size: t.type_scale.small,
                ),
                Row(
                    wrap,
                    gap: t.space.md,
                    children: [
                        StatTile("FPS", "120", tag: ("live", BadgeTone::Success)),
                        StatTile("Components", "118", tag: ("stable", BadgeTone::Accent)),
                        StatTile("Targets", "2", tag: ("native+wasm", BadgeTone::Neutral)),
                    ],
                ),
                Row(
                    gap: t.space.sm,
                    children: [
                        Badge("Solid", tone: BadgeTone::Accent, variant: BadgeVariant::Solid),
                        Badge("Soft", tone: BadgeTone::Success, variant: BadgeVariant::Soft),
                        Badge("Outline", tone: BadgeTone::Danger, variant: BadgeVariant::Outline),
                    ],
                ),
                Card(
                    "Pipeline",
                    subtitle: format!("{pct}% determinate · indeterminate below"),
                    children: [
                        ProgressBar(420.0, app.progress),
                        Text("Indeterminate", color: c.text_secondary, size: t.type_scale.small, weight: Medium),
                        ProgressBar(420.0, 0.0, indeterminate: true),
                        Button(
                            "Advance pipeline",
                            variant: ButtonVariant::Primary,
                            size: ControlSize::Sm,
                            on_click: ACT_BUMP_PROGRESS,
                        ),
                    ],
                ),
            ],
        )
    )
}

pub(crate) fn account(app: &DemoApp, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
    let t = theme;
    let regions = [
        "us-east-1",
        "us-west-2",
        "eu-central-1",
        "eu-west-1",
        "ap-southeast-1",
        "ap-northeast-1",
        "sa-east-1",
        "af-south-1",
    ]
    .into_iter()
    .enumerate()
    .map(|(i, label)| SelectOption::new(label, ACT_SELECT_OPT_BASE + i as u64));

    ui!(arena, t =>
        Card(
            "Account",
            subtitle: "Tab focuses controls · Enter activates · type in fields · Esc clears · Select scrolls",
            children: [
                if app.saved_flash {
                    AlertBanner(
                        "Saved",
                        "Account settings updated in local demo state.",
                        tone: BadgeTone::Success,
                    )
                }
                TextInput(
                    app.email.as_str(),
                    label: "Work email",
                    placeholder: "name@company.com",
                    focused: app.focus == FocusField::Email,
                    on_click: ACT_FOCUS_EMAIL,
                ),
                TextInput(
                    app.password.as_str(),
                    label: "Password",
                    placeholder: "••••••••",
                    password: !app.show_password,
                    focused: app.focus == FocusField::Password,
                    on_click: ACT_FOCUS_PASSWORD,
                ),
                Switch("Show password", app.show_password, on_click: ACT_TOGGLE_SHOW_PW),
                TextInput(
                    "org_eay_core",
                    label: "Organization ID",
                    read_only: true,
                    hint: "Read-only field",
                ),
                Select(
                    regions,
                    app.region,
                    label: "Deployment region",
                    placeholder: "Pick a region…",
                    invalid: app.region.is_none(),
                    open: app.select_open,
                    on_toggle: ACT_SELECT_TOGGLE,
                    on_dismiss: ACT_SELECT_DISMISS,
                ),
                Button("Save changes", variant: ButtonVariant::Primary, on_click: ACT_SAVE),
            ],
        )
    )
}

pub(crate) fn feedback(app: &DemoApp, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
    let t = theme;
    let (banner_title, banner_body, banner_tone) = if app.notifs {
        (
            "Notifications on",
            "Product updates will be delivered to your work email.",
            BadgeTone::Accent,
        )
    } else {
        (
            "Notifications off",
            "You will only receive security-critical messages.",
            BadgeTone::Warning,
        )
    };

    ui!(arena, t =>
        Card(
            "Preferences",
            subtitle: "Toggle state drives the banner tone below",
            children: [
                Switch("Email notifications", app.notifs, on_click: ACT_TOGGLE_NOTIFS),
                AlertBanner(banner_title, banner_body, tone: banner_tone),
            ],
        )
    )
}
