//! Curated, idiomatic `ui!(arena, theme => ...)` examples for complex / multi-part components.

use crate::catalog::ComponentId;

/// Returns a hand-crafted `ui!(arena, theme => ...)` example for components whose idiomatic
/// macro usage composes multiple widgets or non-`::new` constructors.
pub(crate) fn curated_ui_example(id: ComponentId) -> Option<&'static str> {
    Some(match id {
        ComponentId::Canvas => {
            r#"ui!(arena, theme =>
    Column(
        gap: 12.0,
        items_center,
        children: [
            Canvas(
                160.0,
                160.0,
                paint: |p| {
                    let c = (80.0, 80.0);
                    p.arc(c, 64.0, 54.0, 0.0, std::f32::consts::TAU, theme.colors.border);
                    p.arc(c, 64.0, 54.0, -std::f32::consts::FRAC_PI_2, 4.2, theme.colors.accent);
                    p.dashed_line((20.0, 80.0), (140.0, 80.0), 1.2, 4.0, theme.colors.text_muted);
                    p.triangle((80.0, 26.0), (74.0, 38.0), (86.0, 38.0), theme.colors.text);
                },
            ),
            Text("Custom GPU Canvas", color: theme.colors.text_muted),
        ],
    )
)"#
        }
        ComponentId::BoxDecoration => {
            r#"ui!(arena, theme =>
    Column(
        gap: 12.0,
        children: [
            Container(
                w: 280.0,
                h: 140.0,
                p: 16.0,
                decoration: BoxDecoration::new()
                    .gradient(Gradient::linear_3(135.0, indigo, violet, pink))
                    .border_radius(BorderRadius::only(20.0, 6.0, 20.0, 6.0))
                    .border(BorderSides::dashed(1.5, white_40, 6.0, 4.0))
                    .shadow(BoxShadow::new(0.0, 12.0, 28.0, -4.0, shadow_col))
                    .outline(Outline::new(2.0, 3.0, ring_col)),
                child: Text("Decorated Surface", weight: SemiBold),
            ),
            Button(
                "Deploy Shader",
                variant: ButtonVariant::Primary,
                decoration: BoxDecoration::new()
                    .gradient(Gradient::linear(120.0, sky, indigo))
                    .border_radius(BorderRadius::all(999.0)),
                on_click: ACT_DEPLOY,
            ),
        ],
    )
)"#
        }
        ComponentId::Button => {
            r#"ui!(arena, theme =>
    Row(
        gap: 8.0,
        items_center,
        children: [
            Button(
                "Deploy",
                variant: ButtonVariant::Primary,
                leading_icon: IconKind::Sparkles,
                size: ControlSize::Md,
                on_click: ACT_DEPLOY,
            ),
            Button(
                "Cancel",
                variant: ButtonVariant::Outline,
                size: ControlSize::Md,
                on_click: ACT_CANCEL,
            ),
        ],
    )
)"#
        }
        ComponentId::Card => {
            r#"ui!(arena, theme =>
    Card(
        "GPU Telemetry",
        subtitle: "Live instanced SDF frame metrics",
        action: Badge("120 FPS", tone: BadgeTone::Success),
        children: [
            Text("Sub-millisecond layout and instanced rendering.", color: theme.colors.text_muted),
        ],
        footer: Button("Inspect", variant: ButtonVariant::Outline, size: ControlSize::Sm, on_click: ACT_INSPECT),
    )
)"#
        }
        ComponentId::Badge => {
            r#"ui!(arena, theme =>
    Row(
        gap: 8.0,
        children: [
            Badge("Neutral"),
            Badge("Active", tone: BadgeTone::Accent),
            Badge("Healthy", tone: BadgeTone::Success),
            Badge("Degraded", tone: BadgeTone::Warning),
        ],
    )
)"#
        }
        ComponentId::StatTile => {
            r#"ui!(arena, theme =>
    StatTile(
        "Monthly Revenue",
        "$45,231.89",
        tag: ("+12.5%", BadgeTone::Success),
    )
)"#
        }
        ComponentId::AlertBanner => {
            r#"ui!(arena, theme =>
    AlertBanner(
        "Deployment Ready",
        "Release WASM bundle verified with zero shader warnings.",
        tone: BadgeTone::Success,
    )
)"#
        }
        ComponentId::Toast => {
            r#"ui!(arena, theme =>
    Toast(
        "Changes Saved",
        "Your workspace theme preferences have been synced.",
        tone: ToastTone::Success,
        on_dismiss: ACT_DISMISS_TOAST,
    )
)"#
        }
        ComponentId::TextInput => {
            r#"ui!(arena, theme =>
    TextInput(
        email,
        label: "Work Email",
        placeholder: "ada@eay.core",
        hint: "We will send your API token here.",
        // Built-in editing; edits arrive in `EayApp::on_field_change(FIELD_EMAIL, text)`.
        field_id: FIELD_EMAIL,
    )
)"#
        }
        ComponentId::FormField => {
            r#"ui!(arena, theme =>
    FormField(
        "API Endpoint",
        TextInput(url, placeholder: "https://github.com/Eay-Core/eayui"),
        description: "Used for real-time GPU telemetry streaming.",
        required: true,
    )
)"#
        }
        ComponentId::Separator => {
            r#"ui!(arena, theme =>
    Column(
        gap: 8.0,
        children: [
            Text("Section A", weight: SemiBold),
            Separator::horizontal(),
            Text("Section B", color: theme.colors.text_muted),
        ],
    )
)"#
        }
        ComponentId::Modal => {
            r#"ui!(arena, theme =>
    Modal(
        "Publish Release",
        ACT_DISMISS,
        description: "Push v0.52.0 build artifacts to production?",
        children: [
            Text("All 106 components and WGSL shaders passed checks."),
        ],
        footer_actions: [
            Button("Cancel", variant: ButtonVariant::Outline, on_click: ACT_DISMISS),
            Button("Publish", variant: ButtonVariant::Primary, on_click: ACT_CONFIRM),
        ],
    )
)"#
        }
        ComponentId::InputGroup => {
            r#"ui!(arena, theme =>
    InputGroup(
        InputGroupInput(query, placeholder: "Search components..."),
        addon: InputGroupAddon::single(
            ui!(arena, theme => Icon(IconKind::Search, size: 14.0))
        ),
        addon: InputGroupAddon::single(
            ui!(arena, theme => InputGroupText("106 results"))
        ).align(InputGroupAlign::InlineEnd),
    )
)"#
        }
        ComponentId::Item => {
            r#"ui!(arena, theme =>
    Item(
        variant: ItemVariant::Outline,
        media: ItemMedia::icon(IconKind::Info),
        content: ItemContent([
            ItemTitle("GPU Engine Ready"),
            ItemDescription("WebGPU + WebGL2 fallback active."),
        ]),
        actions: ItemActions([
            Button("Open", variant: ButtonVariant::Outline, size: ControlSize::Sm, on_click: ACT_OPEN),
        ]),
    )
)"#
        }
        ComponentId::Chart => {
            r#"let pal = chart_blue_palette();
let config = ChartConfig::new([
    ChartConfigEntry::new("desktop", "Desktop", pal[2]),
    ChartConfigEntry::new("mobile", "Mobile", pal[0]),
]);
ui!(arena, theme =>
    Chart::multi_series(
        ["Jan", "Feb", "Mar", "Apr", "May", "Jun"],
        [
            config.series("desktop", theme, [186.0, 305.0, 237.0, 73.0, 209.0, 214.0]),
            config.series("mobile", theme, [80.0, 200.0, 120.0, 190.0, 130.0, 140.0]),
        ],
    )
    .kind(ChartKind::GroupedBar)
    .legend_bottom(true)
    .size(440.0, 160.0)
)"#
        }
        ComponentId::LayoutGrid => {
            r#"ui!(arena, theme =>
    LayoutGrid::responsive(
        viewport_w,
        220.0,
        3,
        [
            ui!(arena, theme => StatTile("Revenue", "$45.2K", tag: ("+12%", BadgeTone::Success))),
            ui!(arena, theme => StatTile("Users", "12,840", tag: ("+8%", BadgeTone::Accent))),
            ui!(arena, theme => StatTile("Latency", "0.8ms", tag: ("120 FPS", BadgeTone::Success))),
        ],
    )
    .gap(theme.space.md)
)"#
        }
        ComponentId::ListView => {
            r#"ui!(arena, theme =>
    ListView::separated(rows)
        .height(220.0)
        .scroll_id(SCROLL_LIST)
)"#
        }
        ComponentId::GridView => {
            r#"ui!(arena, theme =>
    GridView::extent(140.0, tiles)
        .width(460.0)
        .height(220.0)
        .spacing(10.0)
        .scroll_id(SCROLL_GRID)
)"#
        }
        ComponentId::AppShell => {
            r#"ui!(arena, theme =>
    AppShell(
        sidebar,
        Navbar(
            on_toggle_sidebar: ACT_TOGGLE,
            left: [Text("Workspace", weight: SemiBold)],
            right: [Button("Deploy", variant: ButtonVariant::Primary, size: ControlSize::Sm)],
        ),
        content,
    )
)"#
        }
        _ => return None,
    })
}
