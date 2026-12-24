//! Ready-to-copy `ui!` macro and classic Builder snippets for all 19 `/blocks` templates.

use super::snippets_builder::BLOCK_BUILDER_SNIPPETS;
use crate::code_syntax::CodeSyntax;

/// Returns the formatted Rust snippet for block `index` in the active `syntax`.
pub(crate) fn block_snippet(index: usize, syntax: CodeSyntax) -> &'static str {
    if let Some(code) = super::sidebar::snippet(index, syntax)
        .or_else(|| super::showcase::snippet(index, syntax))
        .or_else(|| super::device_mockups::snippet(index, syntax))
        .or_else(|| super::timeline::snippet(index, syntax))
        .or_else(|| super::navbar::snippet(index, syntax))
        .or_else(|| super::sections::snippet(index, syntax))
        .or_else(|| super::everyday::snippet(index, syntax))
    {
        return code;
    }
    let idx = index.min(BLOCK_UI_SNIPPETS.len() - 1);
    match syntax {
        CodeSyntax::UiMacro => BLOCK_UI_SNIPPETS[idx],
        CodeSyntax::Builder => BLOCK_BUILDER_SNIPPETS[idx],
    }
}

/// Declarative `ui!(arena, theme => ...)` snippets for all 22 showcase blocks.
pub(super) const BLOCK_UI_SNIPPETS: [&str; 22] = [
    // 0: dashboard-01
    r#"use eayui_components::{
    AppShell, Badge, BadgeTone, Button, ButtonVariant, Chart, ControlSize, DataTable,
    IconKind, LayoutGrid, Navbar, Sidebar, StatTile, Status, StatusKind, UserTile, ui,
};

let kpi_grid = LayoutGrid::responsive(avail_w, 160.0, 4, [
    ui!(arena, theme => StatTile("Total Revenue", "$45,231.89", tag: ("+12.5%", BadgeTone::Success))),
    ui!(arena, theme => StatTile("New Customers", "1,234", tag: ("-4.2%", BadgeTone::Warning))),
    ui!(arena, theme => StatTile("Active Accounts", "45,678", tag: ("+18.4%", BadgeTone::Success))),
    ui!(arena, theme => StatTile("Growth Rate", "4.8%", tag: ("Steady", BadgeTone::Accent))),
]).gap(theme.space.sm);

let shell = ui!(arena, theme =>
    AppShell(
        Sidebar(
            groups,
            collapsed: sidebar_collapsed,
            header: Button("Quick Create", leading_icon: IconKind::Plus, full_width: true, on_click: ACT_CREATE),
            footer: UserTile("nannndev", subtitle: "github.com/Eay-Core/eayui"),
        ),
        Navbar(
            on_toggle_sidebar: ACT_TOGGLE_SIDEBAR,
            left: [Text("Dashboard", weight: SemiBold)],
            right: [Status("Live GPU", kind: StatusKind::Online), Button("Export", variant: ButtonVariant::Outline, size: ControlSize::Sm)],
        ),
        Column(
            w_full,
            gap: 14.0,
            p: 16.0,
            children: [kpi_grid, area_chart_card, filter_bar, data_table],
        ),
    )
);"#,
    // 1: sidebar-07
    r#"use eayui_components::{
    AppShell, AvatarStatus, Badge, BadgeTone, Breadcrumb, BreadcrumbItem,
    Navbar, Sidebar, SidebarGroup, SidebarItem, UserTile, ui,
};

let shell = ui!(arena, theme =>
    AppShell(
        Sidebar(
            groups,
            collapsed: is_collapsed,
            header: UserTile("Acme Inc", subtitle: "Enterprise", status: AvatarStatus::Online),
            footer: UserTile("nannndev", subtitle: "github.com/Eay-Core/eayui", status: AvatarStatus::Online),
        ),
        Navbar(
            on_toggle_sidebar: ACT_TOGGLE_RAIL,
            left: [
                Breadcrumb([
                    BreadcrumbItem::link("Workspace", ACT_ROOT),
                    BreadcrumbItem::current(active_section),
                ]),
            ],
            right: [Badge(if is_collapsed { "Icon Rail" } else { "Expanded" }, tone: BadgeTone::Accent)],
        ),
        workspace_canvas,
    )
);"#,
    // 2: login-04
    r#"use eayui_components::{
    Button, ButtonVariant, Checkbox, ControlSize, FormField, IconKind,
    InputOtp, Separator, TextInput, Toast, ToastTone, ui,
};

let auth_panel = ui!(arena, theme =>
    Column(
        grow: 1.0,
        basis_0,
        gap: 12.0,
        p: 24.0,
        bg: theme.colors.surface,
        children: [
            Row(
                wrap,
                gap: 4.0,
                p: 3.0,
                bg: theme.colors.elevated,
                border: (1.0, theme.colors.border),
                rounded: theme.radius.md,
                children: [
                    for (i, lbl) in ["Sign In", "Create Account", "2FA Verify"].into_iter().enumerate() {
                        Button(
                            lbl,
                            variant: if mode == i { ButtonVariant::Primary } else { ButtonVariant::Ghost },
                            size: ControlSize::Sm,
                            on_click: ACT_AUTH_MODE_BASE + i as u64,
                        )
                    }
                ],
            ),
            Text(title, size: theme.type_scale.heading, weight: SemiBold),
            match mode {
                2 => FormField("Authenticator Code", InputOtp("482910", 6, separator_after: Some(3))),
                _ => {
                    FormField("Email", TextInput(email, placeholder: "name@example.com"), required: true),
                    FormField("Password", TextInput(password, placeholder: "Password"), required: true),
                }
            }
            Checkbox(remember, label: "Trust this device for 30 days", size: ControlSize::Sm, on_click: ACT_REMEMBER),
            Button("Continue", variant: ButtonVariant::Primary, full_width: true, on_click: ACT_SUBMIT),
            Separator::horizontal(),
            Button("Continue with GitHub", variant: ButtonVariant::Outline, full_width: true, on_click: ACT_OAUTH),
            if let Some(msg) = status_msg {
                Toast("Authentication", msg, tone: ToastTone::Success)
            }
        ],
    )
);"#,
    // 3: chat-01
    r#"use eayui_components::{
    AppShell, Attachment, Badge, BadgeTone, Button, ButtonVariant, ChatBubble,
    ChatMessage, ChatRole, ChipItem, Chips, ControlSize, IconKind, InputPrompt,
    Navbar, Sidebar, Status, StatusKind, ui,
};

let chat_workspace = ui!(arena, theme =>
    AppShell(
        Sidebar(
            thread_groups,
            header: Button("New Chat", leading_icon: IconKind::Plus, full_width: true, on_click: ACT_NEW_CHAT),
        ),
        Navbar(
            left: [Text(active_thread_title, weight: SemiBold), Badge("Streaming", tone: BadgeTone::Accent)],
            right: [Status("Connected", kind: StatusKind::Online)],
        ),
        Column(
            w_full,
            gap: 12.0,
            p: 16.0,
            children: [
                for msg in messages {
                    ChatBubble(msg)
                }
                Chips(quick_replies, on_select: ACT_QUICK_REPLY_BASE),
                InputPrompt(draft, placeholder: "Ask eayui anything...", on_submit: ACT_SEND),
            ],
        ),
    )
);"#,
    // 4: settings-01
    r#"use eayui_components::{
    Button, ButtonVariant, ControlSize, FormField, RadioGroup, RadioItem,
    Separator, Switch, TextInput, Toast, ToastTone, ui,
};

let settings_view = ui!(arena, theme =>
    Row(
        w_full,
        bg: theme.colors.surface,
        border: (1.0, theme.colors.border),
        rounded: theme.radius.lg,
        children: [
            Column(
                w: 200.0,
                gap: 4.0,
                p: 12.0,
                children: [
                    for (i, tab) in ["Profile", "GPU Renderer", "Shortcuts", "Notifications"].into_iter().enumerate() {
                        Button(
                            tab,
                            variant: if active_tab == i { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                            size: ControlSize::Sm,
                            full_width: true,
                            on_click: ACT_TAB_BASE + i as u64,
                        )
                    }
                ],
            ),
            Column(
                grow: 1.0,
                gap: 14.0,
                p: 20.0,
                children: [
                    Text("GPU Renderer", size: theme.type_scale.heading, weight: SemiBold),
                    Switch("Hardware VSync (120Hz)", vsync_enabled, on_click: ACT_VSYNC),
                    RadioGroup(backend_options, selected_backend, on_select: ACT_BACKEND_BASE),
                    Separator::horizontal(),
                    Button("Save Preferences", variant: ButtonVariant::Primary, on_click: ACT_SAVE),
                ],
            ),
        ],
    )
);"#,
    // 5: kanban-01
    r#"use eayui_components::{
    Avatar, Badge, BadgeTone, Button, ButtonVariant, ControlSize,
    IconKind, LayoutGrid, ProgressBar, ui,
};

let columns = ["Backlog", "In Progress", "Done"].into_iter().enumerate().map(|(col_idx, title)| {
    ui!(arena, theme =>
        Column(
            gap: 10.0,
            p: 12.0,
            bg: theme.colors.elevated,
            border: (1.0, theme.colors.border),
            rounded: theme.radius.lg,
            children: [
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    children: [
                        Text(title, weight: SemiBold),
                        Badge(format!("{}", count_for(col_idx)), tone: BadgeTone::Neutral),
                    ],
                ),
                for task in tasks_in(col_idx) {
                    Column(
                        w_full,
                        gap: 8.0,
                        p: 12.0,
                        bg: theme.colors.surface,
                        border: (1.0, theme.colors.border),
                        rounded: theme.radius.md,
                        children: [
                            Text(task.title, weight: Medium),
                            ProgressBar(180.0, task.progress),
                            Row(
                                w_full,
                                items_center,
                                justify_between,
                                children: [
                                    Avatar(task.assignee),
                                    Badge(task.tag, tone: BadgeTone::Accent),
                                ],
                            ),
                        ],
                    )
                }
            ],
        )
    )
}).collect::<Vec<_>>();

let board = LayoutGrid::responsive(avail_w, 260.0, 3, columns)
    .gap(theme.space.md)
    .build(arena, theme);"#,
    // 6: pricing-01
    r#"use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, Icon, IconKind,
    LayoutGrid, Switch, ui,
};

let price = arena.animate_spring(PRICE_KEY, if annual { 23.0 } else { 29.0 });

let pricing_section = ui!(arena, theme =>
    Column(
        w_full,
        gap: 16.0,
        children: [
            Row(
                items_center,
                gap: 10.0,
                children: [
                    Switch("Annual Billing", annual, on_click: ACT_TOGGLE_BILLING),
                    Badge("Save 20%", tone: BadgeTone::Success),
                ],
            ),
            LayoutGrid::responsive(avail_w, 220.0, 3, tier_cards).gap(theme.space.md),
        ],
    )
);"#,
    // 7: booking-01
    r#"use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, Calendar, ControlSize,
    Separator, Toast, ToastTone, ui,
};

let booking_card = ui!(arena, theme =>
    Row(
        wrap,
        w_full,
        gap: 20.0,
        p: 20.0,
        bg: theme.colors.surface,
        border: (1.0, theme.colors.border),
        rounded: theme.radius.lg,
        children: [
            Calendar(year, month, selected_day: Some(day), booked_days: [5, 6, 12]),
            Column(
                grow: 1.0,
                gap: 10.0,
                children: [
                    Text("Available Time Slots", weight: SemiBold),
                    for (i, slot) in ["09:00", "10:30", "13:00", "15:30"].into_iter().enumerate() {
                        Button(
                            slot,
                            variant: if active_slot == i { ButtonVariant::Primary } else { ButtonVariant::Outline },
                            size: ControlSize::Sm,
                            full_width: true,
                            on_click: ACT_SLOT_BASE + i as u64,
                        )
                    }
                    Separator::horizontal(),
                    Button("Confirm Meeting", variant: ButtonVariant::Primary, full_width: true, on_click: ACT_CONFIRM),
                ],
            ),
        ],
    )
);"#,
    // 8: footer-01
    r#"use eayui_components::{Badge, BadgeTone, LayoutGrid, Separator, ui};

let footer = ui!(arena, theme =>
    Column(
        w_full,
        gap: 20.0,
        p: 24.0,
        bg: theme.colors.surface,
        border: (1.0, theme.colors.border),
        rounded: theme.radius.lg,
        children: [
            LayoutGrid::responsive(avail_w, 180.0, 4, [
                ui!(arena, theme => Column(gap: 6.0, children: [
                    Text("eayui", weight: SemiBold),
                    Text("Pure Rust GPU-accelerated UI toolkit.", color: theme.colors.text_muted),
                    Badge("v0.52", tone: BadgeTone::Accent),
                ])),
                docs_column,
                engine_column,
                ecosystem_column,
            ]).gap(theme.space.lg),
            Separator::horizontal(),
            Text("Built with wgpu, Taffy & SDF shaders.", color: theme.colors.text_muted),
        ],
    )
);"#,
    // 9: media-feed-01
    r#"use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize,
    MasonryGrid, Positioned, SliverAppBar, Stack, ui,
};

let media_feed = ui!(arena, theme =>
    SliverAppBar(
        "Discover GPU UI",
        SCROLL_FEED,
        [
            ui!(arena, theme => Row(
                wrap,
                gap: 6.0,
                children: [
                    for (i, tag) in ["All", "Shaders", "Motion", "Layouts"].into_iter().enumerate() {
                        Button(
                            tag,
                            variant: if active_filter == i { ButtonVariant::Primary } else { ButtonVariant::Ghost },
                            size: ControlSize::Sm,
                            on_click: ACT_FILTER_BASE + i as u64,
                        )
                    }
                ],
            )),
            ui!(arena, theme => MasonryGrid(3, masonry_cards)),
        ],
    )
);"#,
    // 10: inbox-01
    r#"use eayui_components::{
    BottomNavItem, BottomNavStyle, BottomNavigationBar, Dismissible,
    RefreshIndicator, ui,
};

let mobile_inbox = ui!(arena, theme =>
    Column(
        w_full,
        gap: 12.0,
        children: [
            RefreshIndicator(
                SCROLL_INBOX,
                refresh_state,
                [
                    for row in inbox_rows {
                        Dismissible(row.id, row.content, on_archive: row.archive_act, on_delete: row.delete_act)
                    }
                ],
            ),
            BottomNavigationBar(
                tabs,
                active_tab,
                style: BottomNavStyle::FloatingPill,
                on_select: ACT_INBOX_TAB_BASE,
            ),
        ],
    )
);"#,
    // 11: onboarding-01
    r#"use eayui_components::{
    FloatingActionButton, IconKind, PageView, TagInput, ui,
};

let onboarding = ui!(arena, theme =>
    Column(
        w_full,
        gap: 14.0,
        children: [
            PageView(steps, active_step, ACT_PREV, ACT_NEXT),
            TagInput(tags, draft_tag, suggestions: ["rust", "wgpu", "wasm", "sdf"]),
            FloatingActionButton::extended(IconKind::Sparkles, "Quick Jump", ACT_FAB),
        ],
    )
);"#,
    // 12: priority-01
    r#"use eayui_components::{
    ExpansionTile, NavigationRail, ReorderableListView, ui,
};

let priority_view = ui!(arena, theme =>
    Row(
        w_full,
        gap: 14.0,
        children: [
            NavigationRail(destinations, selected_dest, extended: rail_extended, on_select: ACT_RAIL_BASE),
            Column(
                grow: 1.0,
                gap: 10.0,
                children: [
                    ReorderableListView(priority_items),
                    for tile in backlog_sections {
                        ExpansionTile(tile.title, tile.expanded, tile.toggle_act, child: tile.body)
                    }
                ],
            ),
        ],
    )
);"#,
    // 13: ide-01
    r#"use eayui_components::{CodeEditor, JsonViewer, Terminal, TerminalLine, ui};

let editor = CodeEditor::new(source).filename("main.rs").language("rust").build(arena, theme);
let term = Terminal::new("cargo xtask check", [TerminalLine::command("cargo xtask check")])
    .cwd("~/eayui")
    .build(arena, theme);
let inspector = JsonViewer::new(payload_json).title("api_response.json").build(arena, theme);

let ide = ui!(arena, theme =>
    Row(w_full, gap: 12.0, children: [
        Column(grow: 1.35, basis_0, gap: 10.0, children: [editor, term]),
        Column(grow: 1.0, basis_0, child: inspector),
    ])
);"#,
    // 14: workflow-01
    r#"use eayui_components::{ChainOfThought, ChainStep, FlowEdge, FlowEditor, FlowNode, JsonViewer, ui};

let graph = FlowEditor::new(&nodes, &edges).selected(Some(sel)).size(560.0, 268.0).build(arena, theme);
let trace = ChainOfThought::new("Executed pipeline in 3 steps")
    .open(trace_open)
    .on_toggle(ACT_TRACE_TOGGLE)
    .step(ChainStep::new("Verified cargo clippy + unit tests").badge("0 warnings"))
    .build(arena, theme);
let payload = JsonViewer::new(node_json).title("selected_node.json").build(arena, theme);

let studio = ui!(arena, theme =>
    Row(w_full, gap: 12.0, children: [graph, Column(grow: 1.0, gap: 10.0, children: [trace, payload])])
);"#,
    // 15: studio-01
    r#"use eayui_components::{AudioPlayer, CropAspect, ImageCompare, ImageCropper, VideoPlayer, ui};

let video = VideoPlayer::new("Launch Film", 184.0).poster(poster_id).playing(playing).build(arena, theme);
let audio = AudioPlayer::new("Narration Stem", 184.0).playing(playing).build(arena, theme);
let compare = ImageCompare::new(raw_id, graded_id).split(split).labels("RAW", "LUT").build(arena, theme);
let crop = ImageCropper::new(thumb_id).aspect(CropAspect::Ratio16x9).build(arena, theme);

let studio = ui!(arena, theme =>
    Row(w_full, gap: 12.0, children: [
        Column(grow: 1.0, gap: 12.0, children: [video, audio]),
        Column(grow: 1.0, gap: 12.0, children: [compare, crop]),
    ])
);"#,
    // 16: checkout-01
    r#"use eayui_components::{CurrencyInput, PhoneInput, QrCode, SignaturePad, ui};

let amount = CurrencyInput::new(&amount_str, ccy_idx).label("Invoice Amount").build(arena, theme);
let phone = PhoneInput::new(&digits, country_idx).label("Billing SMS").build(arena, theme);
let qr = QrCode::new(&pay_uri).size(136.0).rounded_modules(true).build(arena, theme);
let sig = SignaturePad::new(&strokes).size(360.0, 150.0).build(arena, theme);

let checkout = ui!(arena, theme =>
    Row(w_full, gap: 18.0, children: [
        Column(grow: 1.0, gap: 12.0, children: [amount, phone]),
        Column(grow: 1.0, gap: 12.0, children: [qr, sig]),
    ])
);"#,
    // 17: data-ops-01
    r#"use eayui_components::{CsvViewer, GanttBoard, Spreadsheet, ui};

let sheet = Spreadsheet::new(&rows).active_cell(row, col).build(arena, theme);
let gantt = GanttBoard::new("v0.15 Release Timeline", &tasks).total_days(20).build(arena, theme);
let csv = CsvViewer::new(telemetry_csv).filename("cluster_telemetry.csv").build(arena, theme);

let ops = ui!(arena, theme =>
    Column(w_full, gap: 12.0, children: [sheet, gantt, csv])
);"#,
    // 18: dock-01
    r#"use eayui_components::{CodeEditor, DockPane, DockPanel, Terminal, TreeView};
use eayui_core::AUTO_ACTION;

// Panes resize by dragging, collapse from the top bar and remember their size.
// Below 768px the side panes slide over the editor as drawers.
let dock = DockPanel::new("eayui workspace", "main.rs", editor)
    .left_pane(DockPane::new("Explorer", true, 220.0, file_tree, AUTO_ACTION))
    .right_pane(DockPane::new("Outline", true, 240.0, outline, AUTO_ACTION))
    .bottom_pane(DockPane::new("Terminal", true, 140.0, terminal, AUTO_ACTION))
    .height(460.0)
    .status("main · rust-analyzer ready")
    .build(arena, theme);"#,
    // 19: glass-01
    r#"use eayui_components::{LiquidGlass, Slider, Switch, ui};
use eayui_core::{BoxDecoration, div};

// Any container becomes glass; components take it through `.decoration`.
const GLASS: LiquidGlass = LiquidGlass::REGULAR.dark(true);

let tile = div().col().p(14.0).gap(10.0).rounded(22.0)
    .liquid_glass(GLASS)
    .children([wifi_row, Slider::new(0.7, 0.0, 1.0).build(arena, theme)])
    .build(arena);

let scene = ui!(arena, theme =>
    Column(w_full, p: 18.0, gap: 18.0, children: [menu_bar, cards, dock])
);"#,
    // 20: analytics-01
    r#"use eayui_components::{DataTable, QueryBuilder, QueryCombinator, QueryOperator, QueryRule, Sparkline, ui};

let rules = [
    QueryRule::new("plan", QueryOperator::Equals, "enterprise"),
    QueryRule::new("mrr", QueryOperator::GreaterThan, "4000"),
];
let qb = QueryBuilder::new(QueryCombinator::All, &rules)
    .title("Live Revenue Segment Filter")
    .match_count(matched.len())
    .on_toggle_combinator(ACT_TOGGLE_COMB)
    .on_cycle_op(|i| Msg::CycleOp(i))
    .build(arena, theme);

let console = ui!(arena, theme =>
    Column(w_full, p: 14.0, gap: 12.0, children: [kpis, qb, table])
);"#,
    // 21: review-01
    r#"use eayui_components::{CodeDiff, CodeDiffMode, JsonNode, JsonTree, ui};

let diff = CodeDiff::new(before_src, after_src)
    .file_path("src/glass_shader.wgsl")
    .mode(CodeDiffMode::Split)
    .on_mode_actions(ACT_UNIFIED, ACT_SPLIT)
    .on_copy_patch(ACT_COPY_PATCH, copied_patch)
    .build(arena, theme);
let tree = JsonTree::new(&manifest)
    .title("ast_checks.json")
    .expanded_mask(mask)
    .on_toggle(|i| Msg::JsonToggle(i))
    .build(arena, theme);

let workbench = ui!(arena, theme =>
    Row(w_full, gap: 12.0, children: [diff, tree])
);"#,
];
