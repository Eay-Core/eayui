//! Classic Rust Builder snippets for all 13 `/blocks` templates.

/// Classic Rust Builder equivalents for all 13 showcase blocks.
pub(super) const BLOCK_BUILDER_SNIPPETS: [&str; 13] = [
    // 0: dashboard-01
    r#"use eayui_components::{AppShell, LayoutGrid, Navbar, Sidebar, StatTile};
use eayui_core::div;

let sidebar = Sidebar::new(groups)
    .collapsed(sidebar_collapsed)
    .header(quick_create_btn)
    .footer(user_tile)
    .build(arena, theme);
let navbar = Navbar::new()
    .on_toggle_sidebar(ACT_TOGGLE_SIDEBAR)
    .left([title])
    .right([status_badge, export_btn])
    .build(arena, theme);
let content = div()
    .col()
    .w_full()
    .gap(14.0)
    .p(16.0)
    .children([kpi_grid, area_chart_card, filter_bar, data_table])
    .build(arena);
let shell = AppShell::new(sidebar, navbar, content).build(arena, theme);"#,
    // 1: sidebar-07
    r#"use eayui_components::{AppShell, Navbar, Sidebar};

let sidebar = Sidebar::new(groups)
    .collapsed(is_collapsed)
    .header(workspace_tile)
    .footer(user_tile)
    .build(arena, theme);
let navbar = Navbar::new()
    .on_toggle_sidebar(ACT_TOGGLE_RAIL)
    .left([breadcrumb])
    .right([mode_badge])
    .build(arena, theme);
let shell = AppShell::new(sidebar, navbar, workspace_canvas).build(arena, theme);"#,
    // 2: login-04
    r#"use eayui_components::{Button, ButtonVariant, Checkbox, FormField, Separator, TextInput};
use eayui_core::div;

let email_field = FormField::new("Email", TextInput::new(email).placeholder("name@example.com").build(arena, theme))
    .required(true)
    .build(arena, theme);
let auth_panel = div()
    .col()
    .grow(1.0)
    .gap(12.0)
    .p(24.0)
    .bg(theme.colors.surface)
    .children([
        mode_switcher,
        email_field,
        password_field,
        Checkbox::new(remember).label("Trust this device for 30 days").on_click(ACT_REMEMBER).build(arena, theme),
        Button::new("Continue").variant(ButtonVariant::Primary).full_width(true).on_click(ACT_SUBMIT).build(arena, theme),
        Separator::horizontal().build(arena, theme),
        Button::new("Continue with GitHub").variant(ButtonVariant::Outline).full_width(true).on_click(ACT_OAUTH).build(arena, theme),
    ])
    .build(arena);"#,
    // 3: chat-01
    r#"use eayui_components::{AppShell, Chips, InputPrompt, Navbar, Sidebar};
use eayui_core::div;

let body = div()
    .col()
    .w_full()
    .gap(12.0)
    .p(16.0)
    .children([messages_col, Chips::new(quick_replies).build(arena, theme), InputPrompt::new(draft).build(arena, theme)])
    .build(arena);
let chat_workspace = AppShell::new(thread_sidebar, status_navbar, body).build(arena, theme);"#,
    // 4: settings-01
    r#"use eayui_components::{Button, ButtonVariant, RadioGroup, Separator, Switch};
use eayui_core::div;

let settings_view = div()
    .row()
    .w_full()
    .bg(theme.colors.surface)
    .border(1.0, theme.colors.border)
    .rounded(theme.radius.lg)
    .children([
        settings_sidebar,
        div()
            .col()
            .grow(1.0)
            .gap(14.0)
            .p(20.0)
            .children([
                Switch::new("Hardware VSync (120Hz)", vsync_enabled).on_click(ACT_VSYNC).build(arena, theme),
                RadioGroup::new(backend_options, selected_backend).on_select(ACT_BACKEND_BASE).build(arena, theme),
                Separator::horizontal().build(arena, theme),
                Button::new("Save Preferences").variant(ButtonVariant::Primary).on_click(ACT_SAVE).build(arena, theme),
            ])
            .build(arena),
    ])
    .build(arena);"#,
    // 5: kanban-01
    r#"use eayui_components::LayoutGrid;

let board = LayoutGrid::responsive(avail_w, 260.0, 3, [backlog_col, wip_col, done_col])
    .gap(theme.space.md)
    .build(arena, theme);"#,
    // 6: pricing-01
    r#"use eayui_components::{Badge, BadgeTone, LayoutGrid, Switch};
use eayui_core::div;

let price = arena.animate_spring(PRICE_KEY, if annual { 23.0 } else { 29.0 });
let pricing_section = div()
    .col()
    .w_full()
    .gap(16.0)
    .children([
        Switch::new("Annual Billing", annual).on_click(ACT_TOGGLE_BILLING).build(arena, theme),
        LayoutGrid::responsive(avail_w, 220.0, 3, tier_cards).gap(theme.space.md).build(arena, theme),
    ])
    .build(arena);"#,
    // 7: booking-01
    r#"use eayui_components::{Button, ButtonVariant, Calendar};
use eayui_core::div;

let booking_card = div()
    .row()
    .wrap()
    .w_full()
    .gap(20.0)
    .p(20.0)
    .bg(theme.colors.surface)
    .border(1.0, theme.colors.border)
    .rounded(theme.radius.lg)
    .children([
        Calendar::new(year, month).selected_day(Some(day)).booked_days([5, 6, 12]).build(arena, theme),
        slots_and_confirm_panel,
    ])
    .build(arena);"#,
    // 8: footer-01
    r#"use eayui_components::{LayoutGrid, Separator};
use eayui_core::div;

let footer = div()
    .col()
    .w_full()
    .gap(20.0)
    .p(24.0)
    .bg(theme.colors.surface)
    .border(1.0, theme.colors.border)
    .rounded(theme.radius.lg)
    .children([
        LayoutGrid::responsive(avail_w, 180.0, 4, [brand_col, docs_col, engine_col, ecosystem_col])
            .gap(theme.space.lg)
            .build(arena, theme),
        Separator::horizontal().build(arena, theme),
        copyright_line,
    ])
    .build(arena);"#,
    // 9: media-feed-01
    r#"use eayui_components::{MasonryGrid, SliverAppBar};

let feed = SliverAppBar::new(
    "Discover GPU UI",
    SCROLL_FEED,
    [filter_row, MasonryGrid::new(3, masonry_cards).build(arena, theme)],
)
.build(arena, theme);"#,
    // 10: inbox-01
    r#"use eayui_components::{BottomNavStyle, BottomNavigationBar, RefreshIndicator};
use eayui_core::div;

let mobile_inbox = div()
    .col()
    .w_full()
    .gap(12.0)
    .children([
        RefreshIndicator::new(SCROLL_INBOX, refresh_state, dismissible_rows).build(arena, theme),
        BottomNavigationBar::new(tabs, active_tab).style(BottomNavStyle::FloatingPill).build(arena, theme),
    ])
    .build(arena);"#,
    // 11: onboarding-01
    r#"use eayui_components::{FloatingActionButton, IconKind, PageView, TagInput};
use eayui_core::div;

let onboarding = div()
    .col()
    .w_full()
    .gap(14.0)
    .children([
        PageView::new(steps, active_step, ACT_PREV, ACT_NEXT).build(arena, theme),
        TagInput::new(tags, draft_tag).build(arena, theme),
        FloatingActionButton::extended(IconKind::Sparkles, "Quick Jump", ACT_FAB).build(arena, theme),
    ])
    .build(arena);"#,
    // 12: priority-01
    r#"use eayui_components::{NavigationRail, ReorderableListView};
use eayui_core::div;

let priority_view = div()
    .row()
    .w_full()
    .gap(14.0)
    .children([
        NavigationRail::new(destinations, selected_dest).extended(rail_extended).build(arena, theme),
        ReorderableListView::new(priority_items).build(arena, theme),
    ])
    .build(arena);"#,
];
