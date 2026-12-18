//! Copy-ready `ui!` macro and classic Builder snippets for showcase blocks `30..=62`.

use crate::code_syntax::CodeSyntax;

/// Returns the Rust snippet for showcase block `index` (`30..=62`) in the active `syntax`.
#[must_use]
pub(super) fn snippet(index: usize, syntax: CodeSyntax) -> Option<&'static str> {
    if !(30..=62).contains(&index) {
        return None;
    }
    let idx = index - 30;
    Some(match syntax {
        CodeSyntax::UiMacro => UI_SNIPPETS[idx],
        CodeSyntax::Builder => BUILDER_SNIPPETS[idx],
    })
}

const UI_SNIPPETS: [&str; 33] = [
    // 30: about-statement
    r#"use eayui_components::{Badge, BadgeTone, ui};
let about = ui!(arena, theme => Column(w_full, gap: 20.0, p: 28.0, bg: theme.colors.canvas, border: (1.0, theme.colors.border), rounded: theme.radius.lg, children: [
    Badge("Manifesto", tone: BadgeTone::Neutral),
    Text("An interface should outlast its first frame.", size: 28.0, weight: SemiBold),
    Row(wrap, w_full, gap: 12.0, children: commitment_pillars),
]));"#,
    // 31: about-team
    r#"use eayui_components::{Avatar, ui};
let directory = ui!(arena, theme => Column(w_full, gap: 16.0, p: 22.0, bg: theme.colors.canvas, children: [
    Row(w_full, justify_between, items_center, children: [Text("Built by systems engineers", weight: SemiBold), dept_filter_pills]),
    Row(wrap, w_full, gap: 10.0, children: member_cards),
]));"#,
    // 32: hero-centered
    r#"use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, IconKind, ui};
let hero = ui!(arena, theme => Column(w_full, items_center, gap: 18.0, p: 28.0, bg: theme.colors.canvas, children: [
    Badge("v0.18.0 · Liquid Glass + 63 Blocks", tone: BadgeTone::Accent),
    Text("Build GPU-native UI in pure Rust.", size: 28.0, weight: SemiBold),
    Row(gap: 10.0, children: [Button("Get Started", variant: ButtonVariant::Primary, leading_icon: IconKind::Rocket), cargo_copy_pill]),
    Row(wrap, w_full, gap: 10.0, children: trust_metrics),
]));"#,
    // 33: hero-split
    r#"use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, ui};
let hero = ui!(arena, theme => Row(wrap, w_full, items_center, gap: 20.0, p: 24.0, bg: theme.colors.canvas, children: [
    Column(grow: 1.1, basis_0, gap: 14.0, children: [Badge("GPU Instanced", tone: BadgeTone::Accent), Text("Ship desktop & web from one crate.", size: 22.0, weight: SemiBold), cta_row]),
    Column(grow: 1.0, basis_0, gap: 12.0, p: 16.0, bg: theme.colors.surface, rounded: theme.radius.lg, children: [feature_tabs, preview_body]),
]));"#,
    // 34: cta-split
    r#"use eayui_components::{Button, ButtonVariant, ControlSize, ui};
let cta = ui!(arena, theme => Row(wrap, w_full, items_center, justify_between, gap: 16.0, p: 24.0, bg: theme.colors.surface, border: (1.0, theme.colors.border_strong), rounded: theme.radius.lg, children: [
    Column(gap: 8.0, children: [Text("Ready to render at 120 FPS?", size: 19.0, weight: SemiBold), target_pills]),
    Column(gap: 8.0, children: [install_cmd_box, Button("Copy Install Command", variant: ButtonVariant::Primary, size: ControlSize::Sm)]),
]));"#,
    // 35: cta-newsletter
    r#"use eayui_components::{Button, ButtonVariant, ControlSize, Icon, IconKind, ui};
let cta = ui!(arena, theme => Column(w_full, items_center, gap: 14.0, p: 26.0, bg: theme.colors.canvas, rounded: theme.radius.lg, children: [
    Icon(IconKind::Mail, size: 22.0, color: theme.colors.accent),
    Text("Follow every crate release & shader note", size: 18.0, weight: SemiBold),
    Row(gap: 8.0, children: [email_input, Button("Subscribe", variant: ButtonVariant::Primary, size: ControlSize::Sm)]),
]));"#,
    // 36: features-bento
    r#"use eayui_components::{Badge, BadgeTone, ui};
let bento = ui!(arena, theme => Column(w_full, gap: 16.0, p: 22.0, bg: theme.colors.canvas, children: [
    Row(w_full, justify_between, items_center, children: [Text("Engineered for zero-jank UI", weight: SemiBold), category_pills]),
    Row(wrap, w_full, gap: 10.0, children: feature_bento_cards),
]));"#,
    // 37: features-tabs
    r#"use eayui_components::{Badge, BadgeTone, ui};
let tabs = ui!(arena, theme => Row(wrap, w_full, gap: 16.0, p: 22.0, bg: theme.colors.canvas, children: [
    Column(grow: 1.0, basis_0, gap: 8.0, children: tab_selector_rows),
    Column(grow: 1.3, basis_0, gap: 12.0, p: 18.0, bg: theme.colors.surface, rounded: theme.radius.md, children: [active_spec_badge, spec_copy, code_preview]),
]));"#,
    // 38: faq-accordion
    r#"use eayui_components::{Icon, IconKind, ui};
let faq = ui!(arena, theme => Column(w_full, gap: 10.0, p: 22.0, bg: theme.colors.canvas, children: [
    Text("Frequently Asked Questions", size: 18.0, weight: SemiBold),
    Column(w_full, gap: 8.0, children: accordion_rows),
]));"#,
    // 39: faq-two-col
    r#"use eayui_components::{Button, ButtonVariant, ControlSize, ui};
let faq = ui!(arena, theme => Column(w_full, gap: 16.0, p: 22.0, bg: theme.colors.canvas, children: [
    Row(w_full, justify_between, items_center, children: [Text("Support & Licensing FAQ", weight: SemiBold), topic_pills]),
    Row(wrap, w_full, gap: 10.0, children: qa_cards),
]));"#,
    // 40: navbar-saas
    r#"use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, ControlSize, ui};
let nav = ui!(arena, theme => Row(wrap, w_full, items_center, justify_between, gap: 12.0, px: 16.0, py: 12.0, bg: theme.colors.surface, border: (1.0, theme.colors.border), rounded: theme.radius.lg, children: [
    brand_mark, nav_route_pills, Row(gap: 8.0, children: [Button("Sign In", variant: ButtonVariant::Ghost, size: ControlSize::Sm), Button("Start Free", variant: ButtonVariant::Primary, size: ControlSize::Sm)]),
]));"#,
    // 41: navbar-floating
    r#"use eayui_components::{Button, ButtonVariant, ControlSize, IconKind, ui};
let pill = ui!(arena, theme => Row(items_center, justify_between, gap: 12.0, px: 16.0, py: 9.0, bg: theme.colors.surface, border: (1.0, theme.colors.border_strong), rounded: theme.radius.full, children: [
    brand_logo, floating_links, Button("Search ⌘K", variant: ButtonVariant::Outline, size: ControlSize::Sm, leading_icon: IconKind::Search),
]));"#,
    // 42: banner-announcement
    r#"use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, ControlSize, ui};
let banner = ui!(arena, theme => Row(wrap, w_full, items_center, justify_between, gap: 10.0, px: 16.0, py: 11.0, bg: theme.colors.surface, border: (1.0, theme.colors.border_strong), rounded: theme.radius.md, children: [
    Row(items_center, gap: 8.0, children: [Badge("NEW", tone: BadgeTone::Accent), Text("eayui v0.18 ships 28 alphabetical /blocks categories.")]),
    Row(gap: 6.0, children: [Button("Release Notes", variant: ButtonVariant::Outline, size: ControlSize::Sm), dismiss_btn]),
]));"#,
    // 43: banner-cookie
    r#"use eayui_components::{Button, ButtonVariant, ControlSize, ui};
let consent = ui!(arena, theme => Column(w_full, gap: 12.0, p: 18.0, bg: theme.colors.surface, border: (1.0, theme.colors.border_strong), rounded: theme.radius.lg, children: [
    Text("Privacy & Telemetry Preferences", weight: SemiBold),
    analytics_switch, crash_reports_switch,
    Row(gap: 8.0, children: [Button("Save Preferences", variant: ButtonVariant::Primary, size: ControlSize::Sm), Button("Essential Only", variant: ButtonVariant::Outline, size: ControlSize::Sm)]),
]));"#,
    // 44: footer-minimal
    r#"use eayui_components::{Badge, BadgeTone, ui};
let footer = ui!(arena, theme => Row(wrap, w_full, items_center, justify_between, gap: 12.0, px: 20.0, py: 14.0, bg: theme.colors.surface, border: (1.0, theme.colors.border), rounded: theme.radius.lg, children: [
    Row(items_center, gap: 8.0, children: [Text("eayui", weight: SemiBold), Badge("All Systems Operational", tone: BadgeTone::Success)]),
    footer_link_pills,
]));"#,
    // 45: command-launcher
    r#"use eayui_components::{Badge, BadgeTone, Icon, IconKind, ui};
let palette = ui!(arena, theme => Column(w_full, gap: 12.0, p: 20.0, bg: theme.colors.canvas, rounded: theme.radius.lg, children: [
    Row(w_full, justify_between, items_center, px: 12.0, py: 10.0, bg: theme.colors.surface, rounded: theme.radius.md, children: [search_prompt, group_pills]),
    Column(w_full, gap: 6.0, children: command_rows),
]));"#,
    // 46: command-search
    r#"use eayui_components::{Badge, BadgeTone, Icon, IconKind, ui};
let search = ui!(arena, theme => Column(w_full, gap: 14.0, p: 20.0, bg: theme.colors.canvas, rounded: theme.radius.lg, children: [
    Row(w_full, justify_between, items_center, children: [Text("Search workspace", weight: SemiBold), scope_pills]),
    Row(wrap, w_full, gap: 12.0, children: [hit_list_col, live_preview_card]),
]));"#,
    // 47: stats-kpi-grid
    r#"use eayui_components::ui;
let stats = ui!(arena, theme => Column(w_full, gap: 14.0, p: 20.0, bg: theme.colors.canvas, rounded: theme.radius.lg, children: [
    Row(w_full, justify_between, items_center, children: [Text("Platform Growth Telemetry", weight: SemiBold), timeframe_pills]),
    Row(wrap, w_full, gap: 10.0, children: kpi_cards),
]));"#,
    // 48: stats-funnel
    r#"use eayui_components::ui;
let funnel = ui!(arena, theme => Column(w_full, gap: 16.0, p: 22.0, bg: theme.colors.canvas, rounded: theme.radius.lg, children: [
    Row(w_full, justify_between, items_center, children: [Text("Developer Activation Funnel", weight: SemiBold), channel_pills]),
    Column(w_full, gap: 12.0, children: funnel_stage_bars),
]));"#,
    // 49: pricing-comparison
    r#"use eayui_components::ui;
let matrix = ui!(arena, theme => Column(w_full, gap: 14.0, p: 20.0, bg: theme.colors.canvas, rounded: theme.radius.lg, children: [
    Row(w_full, justify_between, items_center, children: [Text("Compare Plans & Capabilities", weight: SemiBold), annual_toggle]),
    Column(w_full, bg: theme.colors.surface, border: (1.0, theme.colors.border), rounded: theme.radius.md, children: [header_row, feature_rows]),
]));"#,
    // 50: billing-usage
    r#"use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, ControlSize, ui};
let billing = ui!(arena, theme => Column(w_full, gap: 14.0, p: 20.0, bg: theme.colors.canvas, rounded: theme.radius.lg, children: [
    Row(w_full, justify_between, items_center, children: [plan_heading, Button("Auto-Scale: On", variant: ButtonVariant::Primary, size: ControlSize::Sm)]),
    Row(wrap, w_full, gap: 10.0, children: usage_meter_cards),
    Column(w_full, gap: 6.0, children: invoice_rows),
]));"#,
    // 51: ai-prompt-studio
    r#"use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, ControlSize, IconKind, ui};
let studio = ui!(arena, theme => Column(w_full, gap: 14.0, p: 20.0, bg: theme.colors.canvas, rounded: theme.radius.lg, children: [
    Row(w_full, justify_between, items_center, children: [model_badge, model_selector_pills]),
    prompt_box, stream_switch,
    Row(w_full, justify_between, items_center, children: [token_readout, Button("Run Prompt", variant: ButtonVariant::Primary, size: ControlSize::Sm, leading_icon: IconKind::Send)]),
    output_panel,
]));"#,
    // 52: auth-magic-link
    r#"use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, ControlSize, ui};
let auth = ui!(arena, theme => Column(w_full, max_w: 420.0, gap: 14.0, p: 24.0, bg: theme.colors.surface, border: (1.0, theme.colors.border_strong), rounded: theme.radius.lg, children: [
    Text("Passwordless Sign In", size: 17.0, weight: SemiBold),
    method_tabs, credential_input,
    Button("Email One-Time Sign-In Link", variant: ButtonVariant::Primary, size: ControlSize::Md, full_width: true),
]));"#,
    // 53: dashboard-monitoring
    r#"use eayui_components::{Badge, BadgeTone, ui};
let monitor = ui!(arena, theme => Column(w_full, gap: 14.0, p: 20.0, bg: theme.colors.canvas, rounded: theme.radius.lg, children: [
    Row(w_full, justify_between, items_center, children: [Text("Cluster Health", weight: SemiBold), region_pills]),
    Row(wrap, w_full, gap: 10.0, children: slo_metrics),
    Column(w_full, gap: 6.0, children: service_status_rows),
]));"#,
    // 54: settings-api-keys
    r#"use eayui_components::{Button, ButtonVariant, ControlSize, IconKind, ui};
let security = ui!(arena, theme => Column(w_full, gap: 14.0, p: 20.0, bg: theme.colors.canvas, rounded: theme.radius.lg, children: [
    Row(w_full, justify_between, items_center, children: [Text("API Keys & Signing Secrets", weight: SemiBold), Button("Reveal Tokens", variant: ButtonVariant::Outline, size: ControlSize::Sm, leading_icon: IconKind::KeyRound)]),
    Column(w_full, gap: 8.0, children: token_rows),
    webhook_switch, ip_allowlist_switch,
]));"#,
    // 55: onboarding-checklist
    r#"use eayui_components::{Badge, BadgeTone, ui};
let checklist = ui!(arena, theme => Column(w_full, gap: 14.0, p: 20.0, bg: theme.colors.canvas, rounded: theme.radius.lg, children: [
    Row(w_full, justify_between, items_center, children: [Text("Workspace Quickstart Checklist", weight: SemiBold), Badge("2/5 Complete", tone: BadgeTone::Accent)]),
    progress_track,
    Column(w_full, gap: 6.0, children: step_check_rows),
]));"#,
    // 56: calendar-agenda
    r#"use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, ControlSize, ui};
let agenda = ui!(arena, theme => Column(w_full, gap: 14.0, p: 20.0, bg: theme.colors.canvas, rounded: theme.radius.lg, children: [
    Row(w_full, justify_between, items_center, children: [Text("December 2026 · Team Schedule", weight: SemiBold), Badge("UTC+7", tone: BadgeTone::Neutral)]),
    Row(wrap, w_full, gap: 8.0, children: weekday_strip),
    Column(w_full, gap: 8.0, children: meeting_rsvp_rows),
]));"#,
    // 57: chat-support
    r#"use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, ControlSize, ui};
let inbox = ui!(arena, theme => Row(wrap, w_full, gap: 12.0, p: 18.0, bg: theme.colors.canvas, rounded: theme.radius.lg, children: [
    Column(grow: 1.0, basis_0, gap: 8.0, children: thread_list),
    Column(grow: 1.4, basis_0, gap: 12.0, p: 16.0, bg: theme.colors.surface, rounded: theme.radius.md, children: [thread_header, customer_msg, suggested_reply]),
]));"#,
    // 58: glass-control-center
    r#"use eayui_components::{LiquidGlass, ui};
const GLASS: LiquidGlass = LiquidGlass::REGULAR.dark(true);
let tile = div().row().p(14.0).rounded(20.0).liquid_glass(GLASS).children([icon_badge, labels]).build(arena);
let center = ui!(arena, theme => Column(w_full, gap: 12.0, p: 20.0, children: [Row(wrap, w_full, gap: 10.0, children: glass_tiles), now_playing_glass_bar]));"#,
    // 59: empty-project
    r#"use eayui_components::{Button, ButtonVariant, ControlSize, IconKind, ui};
let empty = ui!(arena, theme => Column(w_full, items_center, gap: 14.0, p: 32.0, bg: theme.colors.canvas, rounded: theme.radius.lg, children: [
    folder_icon_tile, Text("No workspaces yet", size: 18.0, weight: SemiBold),
    template_pills,
    Row(gap: 8.0, children: [Button("Create Workspace", variant: ButtonVariant::Primary, size: ControlSize::Sm, leading_icon: IconKind::Rocket), Button("Import Repository", variant: ButtonVariant::Outline, size: ControlSize::Sm)]),
]));"#,
    // 60: empty-search
    r#"use eayui_components::{Button, ButtonVariant, ControlSize, Icon, IconKind, ui};
let empty = ui!(arena, theme => Column(w_full, items_center, gap: 12.0, p: 30.0, bg: theme.colors.canvas, rounded: theme.radius.lg, children: [
    Icon(IconKind::Search, size: 24.0, color: theme.colors.text_muted),
    Text("No blocks match your query", size: 17.0, weight: SemiBold),
    suggested_tag_pills,
    Button("Reset All Filters", variant: ButtonVariant::Primary, size: ControlSize::Sm),
]));"#,
    // 61: testimonials-grid
    r#"use eayui_components::ui;
let wall = ui!(arena, theme => Column(w_full, gap: 16.0, p: 22.0, bg: theme.colors.canvas, rounded: theme.radius.lg, children: [
    Row(w_full, justify_between, items_center, children: [Text("Loved by Rust UI teams", weight: SemiBold), role_filter_pills]),
    Row(wrap, w_full, gap: 10.0, children: quote_cards),
]));"#,
    // 62: testimonials-spotlight
    r#"use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, ControlSize, ui};
let spotlight = ui!(arena, theme => Column(w_full, items_center, gap: 16.0, p: 28.0, bg: theme.colors.canvas, rounded: theme.radius.lg, children: [
    Badge(active_metric, tone: BadgeTone::Accent),
    Text(active_quote, size: 17.0, weight: SemiBold),
    Row(gap: 8.0, children: [author_meta, Button("Next Story", variant: ButtonVariant::Outline, size: ControlSize::Sm)]),
]));"#,
];

const BUILDER_SNIPPETS: [&str; 33] = [
    // 30: about-statement
    r#"let about = div().col().w_full().gap(22.0).p(28.0)
    .bg(theme.colors.canvas).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([badge_row, headline_block, pillars_row]).build(arena);"#,
    // 31: about-team
    r#"let team = div().col().w_full().gap(16.0).p(22.0)
    .bg(theme.colors.canvas).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([header_with_dept_filters, div().row().wrap().gap(10.0).children(cards).build(arena)])
    .build(arena);"#,
    // 32: hero-centered
    r#"let hero = div().col().w_full().items_center().gap(18.0).p(28.0)
    .bg(theme.colors.canvas).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([release_badge, headline, subtitle, cta_and_cargo_pill, metrics_strip]).build(arena);"#,
    // 33: hero-split
    r#"let hero = div().row().wrap().w_full().items_center().gap(20.0).p(24.0)
    .bg(theme.colors.canvas).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([left_pitch_col, right_tabbed_preview]).build(arena);"#,
    // 34: cta-split
    r#"let cta = div().row().wrap().w_full().items_center().justify_between().gap(16.0).p(24.0)
    .bg(theme.colors.surface).border(1.0, theme.colors.border_strong).rounded(theme.radius.lg)
    .children([pitch_and_target_pills, cmd_copy_stack]).build(arena);"#,
    // 35: cta-newsletter
    r#"let newsletter = div().col().w_full().items_center().gap(14.0).p(26.0)
    .bg(theme.colors.canvas).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([mail_icon, heading, cadence_pills, input_and_submit_row]).build(arena);"#,
    // 36: features-bento
    r#"let bento = div().col().w_full().gap(16.0).p(22.0)
    .bg(theme.colors.canvas).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([header_bar, div().row().wrap().gap(10.0).children(feature_cards).build(arena)])
    .build(arena);"#,
    // 37: features-tabs
    r#"let feature_tabs = div().row().wrap().w_full().gap(16.0).p(22.0)
    .bg(theme.colors.canvas).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([tab_list_col, spec_detail_card]).build(arena);"#,
    // 38: faq-accordion
    r#"let faq = div().col().w_full().gap(10.0).p(22.0)
    .bg(theme.colors.canvas).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([heading, div().col().gap(8.0).children(accordion_items).build(arena)]).build(arena);"#,
    // 39: faq-two-col
    r#"let faq = div().col().w_full().gap(16.0).p(22.0)
    .bg(theme.colors.canvas).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([topic_header, div().row().wrap().gap(10.0).children(qa_cards).build(arena)]).build(arena);"#,
    // 40: navbar-saas
    r#"let navbar = div().row().wrap().w_full().items_center().justify_between().gap(12.0).px(16.0).py(12.0)
    .bg(theme.colors.surface).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([brand_cluster, route_pills, auth_actions]).build(arena);"#,
    // 41: navbar-floating
    r#"let floating = div().row().items_center().justify_between().gap(12.0).px(16.0).py(9.0)
    .bg(theme.colors.surface).border(1.0, theme.colors.border_strong).rounded(theme.radius.full)
    .children([brand, nav_links, quick_search_btn]).build(arena);"#,
    // 42: banner-announcement
    r#"let banner = div().row().wrap().w_full().items_center().justify_between().gap(10.0).px(16.0).py(11.0)
    .bg(theme.colors.surface).border(1.0, theme.colors.border_strong).rounded(theme.radius.md)
    .children([badge_and_copy, release_and_dismiss_btns]).build(arena);"#,
    // 43: banner-cookie
    r#"let consent = div().col().w_full().gap(12.0).p(18.0)
    .bg(theme.colors.surface).border(1.0, theme.colors.border_strong).rounded(theme.radius.lg)
    .children([heading, analytics_row, telemetry_row, action_buttons]).build(arena);"#,
    // 44: footer-minimal
    r#"let footer = div().row().wrap().w_full().items_center().justify_between().gap(12.0).px(20.0).py(14.0)
    .bg(theme.colors.surface).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([brand_and_status, link_pills]).build(arena);"#,
    // 45: command-launcher
    r#"let launcher = div().col().w_full().gap(12.0).p(20.0)
    .bg(theme.colors.canvas).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([search_header, div().col().gap(6.0).children(command_rows).build(arena)]).build(arena);"#,
    // 46: command-search
    r#"let search = div().col().w_full().gap(14.0).p(20.0)
    .bg(theme.colors.canvas).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([scope_header, div().row().wrap().gap(12.0).children([results_col, preview_pane]).build(arena)])
    .build(arena);"#,
    // 47: stats-kpi-grid
    r#"let kpis = div().col().w_full().gap(14.0).p(20.0)
    .bg(theme.colors.canvas).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([range_header, div().row().wrap().gap(10.0).children(metric_cards).build(arena)]).build(arena);"#,
    // 48: stats-funnel
    r#"let funnel = div().col().w_full().gap(16.0).p(22.0)
    .bg(theme.colors.canvas).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([channel_header, div().col().gap(12.0).children(stage_bars).build(arena)]).build(arena);"#,
    // 49: pricing-comparison
    r#"let table = div().col().w_full().gap(14.0).p(20.0)
    .bg(theme.colors.canvas).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([billing_toggle_bar, comparison_surface]).build(arena);"#,
    // 50: billing-usage
    r#"let billing = div().col().w_full().gap(14.0).p(20.0)
    .bg(theme.colors.canvas).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([plan_header, usage_meters_row, invoice_list_col]).build(arena);"#,
    // 51: ai-prompt-studio
    r#"let studio = div().col().w_full().gap(14.0).p(20.0)
    .bg(theme.colors.canvas).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([model_bar, prompt_surface, stream_switch, run_row, output_surface]).build(arena);"#,
    // 52: auth-magic-link
    r#"let card = div().col().w_full().max_w(420.0).gap(14.0).p(24.0)
    .bg(theme.colors.surface).border(1.0, theme.colors.border_strong).rounded(theme.radius.lg)
    .children([title_row, method_pills, input_or_passkey, submit_btn, status_note]).build(arena);"#,
    // 53: dashboard-monitoring
    r#"let monitor = div().col().w_full().gap(14.0).p(20.0)
    .bg(theme.colors.canvas).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([region_header, slo_cards_row, service_rows_col]).build(arena);"#,
    // 54: settings-api-keys
    r#"let keys = div().col().w_full().gap(14.0).p(20.0)
    .bg(theme.colors.canvas).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([keys_header, token_rows_col, webhook_switch, ip_allow_switch]).build(arena);"#,
    // 55: onboarding-checklist
    r#"let checklist = div().col().w_full().gap(14.0).p(20.0)
    .bg(theme.colors.canvas).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([progress_header, progress_bar, check_rows_col]).build(arena);"#,
    // 56: calendar-agenda
    r#"let agenda = div().col().w_full().gap(14.0).p(20.0)
    .bg(theme.colors.canvas).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([month_header, day_strip_row, event_rows_col]).build(arena);"#,
    // 57: chat-support
    r#"let support = div().row().wrap().w_full().gap(12.0).p(18.0)
    .bg(theme.colors.canvas).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([thread_list_col, conversation_detail_pane]).build(arena);"#,
    // 58: glass-control-center
    r#"let glass = LiquidGlass::REGULAR.dark(true);
let center = div().col().w_full().min_h(260.0).clip().rounded(theme.radius.lg)
    .children([dusk_wallpaper, div().col().p(20.0).gap(12.0).z_index(10).children([glass_tiles_row, now_playing_glass]).build(arena)])
    .build(arena);"#,
    // 59: empty-project
    r#"let empty = div().col().w_full().items_center().gap(14.0).p(32.0)
    .bg(theme.colors.canvas).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([icon_box, heading, subtitle, template_pills, cta_buttons]).build(arena);"#,
    // 60: empty-search
    r#"let empty = div().col().w_full().items_center().gap(12.0).p(30.0)
    .bg(theme.colors.canvas).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([search_icon, heading, subtitle, suggested_tags, reset_btn]).build(arena);"#,
    // 61: testimonials-grid
    r#"let wall = div().col().w_full().gap(16.0).p(22.0)
    .bg(theme.colors.canvas).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([filter_header, div().row().wrap().gap(10.0).children(quote_cards).build(arena)]).build(arena);"#,
    // 62: testimonials-spotlight
    r#"let spotlight = div().col().w_full().items_center().gap(16.0).p(28.0)
    .bg(theme.colors.canvas).border(1.0, theme.colors.border).rounded(theme.radius.lg)
    .children([metric_badge, quote_text, author_and_next_row]).build(arena);"#,
];
