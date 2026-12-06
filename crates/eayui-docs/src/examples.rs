//! Scroll-down "Examples & Variants" sections for `/docs/components/<slug>`,
//! mirroring `v3.shadcn.com` per-component variant showcases in 100% Pure Rust GPU.

use crate::DocsApp;
use crate::catalog::ComponentId;
use crate::previews::{ACT_PREVIEW_PRIMARY, ACT_PREVIEW_SECONDARY, ACT_PREVIEW_TABS_BASE};
use eayui_components::{
    AlertBanner, Avatar, AvatarShape, AvatarStatus, Badge, BadgeTone, Button, ButtonStyle,
    ButtonVariant, Card, Chart, ChartFillPattern, ChartKind, ChartPoint, ControlSize, DataTable,
    Empty, FormField, IconKind, InputGroup, Kbd, ProgressBar, Separator, Sidebar, SidebarGroup,
    SidebarItem, SidebarSubItem, Spinner, Switch, TableColumn, TableRow, TextInput, ToggleGroup,
    ToggleGroupItem, UserTile,
};
use eayui_core::{NodeId, Rgba, UiArena, div, text, text_medium, text_semibold};

impl DocsApp {
    /// Builds the scrollable "Examples & Variants" showcase section for `id`.
    pub(crate) fn render_component_examples(&self, arena: &mut UiArena, id: ComponentId) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let hdr = text_semibold(arena, "Examples & Variants", c.text, t.type_scale.heading);
        let sep = Separator::horizontal().build(arena, t);

        let cards = match id {
            ComponentId::Button => self.examples_button(arena),
            ComponentId::Badge => self.examples_badge(arena),
            ComponentId::AlertBanner => self.examples_alert(arena),
            ComponentId::Avatar => self.examples_avatar(arena),
            ComponentId::TextInput | ComponentId::TextArea => self.examples_inputs(arena),
            ComponentId::Card => self.examples_card(arena),
            ComponentId::Tabs => self.examples_tabs(arena),
            ComponentId::Chart => self.examples_chart(arena),
            ComponentId::DataTable => self.examples_data_table(arena),
            ComponentId::Sidebar => self.examples_sidebar(arena),
            _ => self.examples_generic(arena),
        };

        let mut children = Vec::with_capacity(cards.len() + 2);
        children.push(hdr);
        children.push(sep);
        children.extend(cards);

        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children(children)
            .build(arena)
    }

    fn example_frame(&self, arena: &mut UiArena, title: &str, desc: &str, body: NodeId) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let stage = div()
            .row()
            .w_full()
            .items_center()
            .justify_center()
            .p(t.space.lg)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .child(body)
            .build(arena);

        div()
            .col()
            .w_full()
            .gap(t.space.xs)
            .children([
                text_medium(arena, title, c.text, t.type_scale.small),
                text(arena, desc, c.text_muted, t.type_scale.caption),
                stage,
            ])
            .build(arena)
    }

    fn examples_button(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;

        let variants_row = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([
                Button::new("Primary")
                    .variant(ButtonVariant::Primary)
                    .on_click(ACT_PREVIEW_PRIMARY)
                    .build(arena, t),
                Button::new("Secondary")
                    .variant(ButtonVariant::Secondary)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Button::new("Outline")
                    .variant(ButtonVariant::Outline)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Button::new("Ghost")
                    .variant(ButtonVariant::Ghost)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Button::new("Link")
                    .variant(ButtonVariant::Link)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Button::new("Destructive")
                    .variant(ButtonVariant::Danger)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
            ])
            .build(arena);

        let icons_row = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([
                Button::new("New Project")
                    .variant(ButtonVariant::Primary)
                    .leading_icon(IconKind::Plus)
                    .on_click(ACT_PREVIEW_PRIMARY)
                    .build(arena, t),
                Button::new("Copy Link")
                    .variant(ButtonVariant::Outline)
                    .leading_icon(IconKind::Copy)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Button::new("Continue")
                    .variant(ButtonVariant::Secondary)
                    .trailing_icon(IconKind::ChevronRight)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Button::new("")
                    .variant(ButtonVariant::Outline)
                    .leading_icon(IconKind::Search)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
            ])
            .build(arena);

        let loading_row = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([
                Button::new("Please wait")
                    .variant(ButtonVariant::Primary)
                    .loading(true)
                    .build(arena, t),
                Button::new("Syncing...")
                    .variant(ButtonVariant::Outline)
                    .loading(true)
                    .build(arena, t),
                Button::new("Disabled")
                    .variant(ButtonVariant::Secondary)
                    .disabled(true)
                    .build(arena, t),
            ])
            .build(arena);

        let sizes_row = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([
                Button::new("Small")
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Outline)
                    .build(arena, t),
                Button::new("Default (Md)")
                    .size(ControlSize::Md)
                    .variant(ButtonVariant::Outline)
                    .build(arena, t),
                Button::new("Large")
                    .size(ControlSize::Lg)
                    .variant(ButtonVariant::Outline)
                    .build(arena, t),
                Button::new("Custom Pill")
                    .style(ButtonStyle {
                        bg: Some(Rgba::hex(0x8B5CF6)),
                        fg: Some(Rgba::hex(0xFFFFFF)),
                        radius: Some(99.0),
                        ..Default::default()
                    })
                    .build(arena, t),
            ])
            .build(arena);

        vec![
            self.example_frame(
                arena,
                "All Variants",
                "Primary, Secondary, Outline, Ghost, Link, and Destructive weights.",
                variants_row,
            ),
            self.example_frame(
                arena,
                "With Icons & Icon-Only",
                "Compose GPU IconKind glyphs at leading or trailing positions.",
                icons_row,
            ),
            self.example_frame(
                arena,
                "Loading & Disabled States",
                "Composes animated GPU Spinner + automatic click suppression.",
                loading_row,
            ),
            self.example_frame(
                arena,
                "Sizes & Per-Instance Style Override",
                "ControlSize tiers (Sm, Md, Lg) plus custom ButtonStyle overrides.",
                sizes_row,
            ),
        ]
    }

    fn examples_badge(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let tones = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([
                Badge::new("Neutral")
                    .tone(BadgeTone::Neutral)
                    .build(arena, t),
                Badge::new("Accent").tone(BadgeTone::Accent).build(arena, t),
                Badge::new("Success")
                    .tone(BadgeTone::Success)
                    .build(arena, t),
                Badge::new("Warning")
                    .tone(BadgeTone::Warning)
                    .build(arena, t),
                Badge::new("Danger").tone(BadgeTone::Danger).build(arena, t),
            ])
            .build(arena);

        let kbds = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([
                Kbd::new("Cmd+K").build(arena, t),
                Kbd::new("Shift").build(arena, t),
                Kbd::new("Esc").build(arena, t),
                Kbd::new("Enter").build(arena, t),
            ])
            .build(arena);

        vec![
            self.example_frame(
                arena,
                "Semantic Tones",
                "Status badges derived from theme semantic color roles.",
                tones,
            ),
            self.example_frame(
                arena,
                "Keyboard Shortcut Keycaps (Kbd)",
                "Monospace shortcut indicators for command palettes and toolbars.",
                kbds,
            ),
        ]
    }

    fn examples_alert(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let stack = div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .children([
                AlertBanner::new(
                    "Heads up!",
                    "You can add components with cargo add eayui-components.",
                )
                .tone(BadgeTone::Accent)
                .build(arena, t),
                AlertBanner::new(
                    "Build Passed",
                    "All 151 workspace tests passed with 0 clippy warnings.",
                )
                .tone(BadgeTone::Success)
                .build(arena, t),
                AlertBanner::new(
                    "Deprecation Notice",
                    "Legacy raw action hover is replaced by per-NodeId tracking.",
                )
                .tone(BadgeTone::Warning)
                .build(arena, t),
                AlertBanner::new(
                    "Error",
                    "Your session expired. Please re-authenticate to continue.",
                )
                .tone(BadgeTone::Danger)
                .build(arena, t),
            ])
            .build(arena);

        vec![self.example_frame(
            arena,
            "All Semantic Callout Variants",
            "Accent, Success, Warning, and Danger alert banners.",
            stack,
        )]
    }

    fn examples_avatar(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let sizes = div()
            .row()
            .items_center()
            .gap(t.space.md)
            .children([
                Avatar::new("Ada Lovelace")
                    .size(ControlSize::Sm)
                    .status(AvatarStatus::Online)
                    .build(arena, t),
                Avatar::new("Grace Hopper")
                    .size(ControlSize::Md)
                    .status(AvatarStatus::Away)
                    .build(arena, t),
                Avatar::new("Linus Torvalds")
                    .size(ControlSize::Lg)
                    .shape(AvatarShape::RoundedSquare)
                    .status(AvatarStatus::Busy)
                    .build(arena, t),
                Avatar::new("Rustacean")
                    .size(ControlSize::Md)
                    .status(AvatarStatus::Offline)
                    .build(arena, t),
            ])
            .build(arena);

        let tile = div()
            .w(240.0)
            .child(
                UserTile::new("shadcn")
                    .subtitle("m@example.com")
                    .status(AvatarStatus::Online)
                    .bordered(true)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
            )
            .build(arena);

        vec![
            self.example_frame(
                arena,
                "Sizes, Shapes & Presence Dots",
                "Sm/Md/Lg, Circle vs RoundedSquare, Online/Away/Busy/Offline.",
                sizes,
            ),
            self.example_frame(
                arena,
                "UserTile Composition",
                "Sidebar/header profile tile pairing Avatar, display name, and email.",
                tile,
            ),
        ]
    }

    fn examples_inputs(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let url_in = TextInput::new("eayui.dev")
            .placeholder("example.com")
            .build(arena, t);
        let url_grp = InputGroup::new(url_in)
            .leading_text("https://")
            .trailing(Kbd::new("Enter").build(arena, t))
            .width(360.0)
            .build(arena, t);

        let search_in = TextInput::new("")
            .placeholder("Search 49 components...")
            .build(arena, t);
        let search_grp = InputGroup::new(search_in)
            .leading_icon(IconKind::Search)
            .trailing(
                Button::new("Go")
                    .size(ControlSize::Sm)
                    .variant(ButtonVariant::Primary)
                    .build(arena, t),
            )
            .width(360.0)
            .build(arena, t);

        let invalid_in = TextInput::new("invalid-email")
            .invalid(true)
            .build(arena, t);
        let field = FormField::new("Workspace Email", invalid_in)
            .required(true)
            .error("Please enter a valid email address.")
            .build(arena, t);

        let field_wrap = div().w(360.0).child(field).build(arena);

        vec![
            self.example_frame(
                arena,
                "InputGroup with Prefix & Kbd Addon",
                "Leading text addon and trailing keyboard hint.",
                url_grp,
            ),
            self.example_frame(
                arena,
                "InputGroup with Icon & Inline Action Button",
                "Search icon + embedded primary action button.",
                search_grp,
            ),
            self.example_frame(
                arena,
                "FormField Validation Error State",
                "Structured label, required indicator, invalid input, and error message.",
                field_wrap,
            ),
        ]
    }

    fn examples_card(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let empty = Empty::new("No deployments yet")
            .description("Push a commit to main to trigger your first GPU WASM release.")
            .icon(IconKind::Plus)
            .actions([
                Button::new("Create Release")
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Sm)
                    .on_click(ACT_PREVIEW_PRIMARY)
                    .build(arena, t),
                Button::new("Read Docs")
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
            ])
            .build(arena, t);

        vec![self.example_frame(
            arena,
            "Empty State Card (Empty)",
            "Structured shadcn Empty state with icon emblem, description, and CTA buttons.",
            empty,
        )]
    }

    fn examples_tabs(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let tg = ToggleGroup::new([
            ToggleGroupItem::new("Day", self.preview.active_tab == 0, ACT_PREVIEW_TABS_BASE)
                .icon(IconKind::Grid),
            ToggleGroupItem::new(
                "Week",
                self.preview.active_tab == 1,
                ACT_PREVIEW_TABS_BASE + 1,
            ),
            ToggleGroupItem::new(
                "Month",
                self.preview.active_tab == 2,
                ACT_PREVIEW_TABS_BASE + 2,
            ),
        ])
        .build(arena, t);

        vec![self.example_frame(
            arena,
            "ToggleGroup Segmented Control",
            "Use ToggleGroup for 2–7 mutually exclusive or multi-select options.",
            tg,
        )]
    }

    fn examples_chart(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let pts = [
            ChartPoint::new("Q1", 64.0),
            ChartPoint::new("Q2", 92.0),
            ChartPoint::new("Q3", 78.0),
            ChartPoint::new("Q4", 118.0),
        ];
        let striped = Chart::new(pts.clone())
            .kind(ChartKind::Bar)
            .pattern(ChartFillPattern::Striped)
            .size(210.0, 90.0)
            .title("Striped Pattern")
            .build(arena, t);
        let dotted = Chart::new(pts)
            .kind(ChartKind::Bar)
            .pattern(ChartFillPattern::Dotted)
            .color(c.success)
            .size(210.0, 90.0)
            .title("Dotted Pattern")
            .build(arena, t);
        let pair = div()
            .row()
            .gap(t.space.md)
            .children([striped, dotted])
            .build(arena);

        let wave = Chart::new([
            ChartPoint::new("M", 30.0),
            ChartPoint::new("T", 80.0),
            ChartPoint::new("W", 55.0),
            ChartPoint::new("T", 95.0),
            ChartPoint::new("F", 70.0),
        ])
        .kind(ChartKind::Wave)
        .size(430.0, 95.0)
        .title("Wave Signal Curve")
        .build(arena, t);

        vec![
            self.example_frame(
                arena,
                "Custom Bar Patterns (Striped & Dotted)",
                "Apply ChartFillPattern::Solid, Striped, Dotted, or Gradient.",
                pair,
            ),
            self.example_frame(
                arena,
                "Wave Chart Variant",
                "Smooth cosine-interpolated wave curve with translucent wash.",
                wave,
            ),
        ]
    }

    fn examples_data_table(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let empty_tbl = DataTable::new(
            [
                TableColumn::new("Invoice").width(110.0),
                TableColumn::new("Status"),
                TableColumn::new("Amount"),
            ],
            Vec::<TableRow<'_>>::new(),
        )
        .empty_message("No matching invoices found.")
        .build(arena, t);

        let tbl_wrap = div().w_full().child(empty_tbl).build(arena);
        vec![self.example_frame(
            arena,
            "Empty State Variant",
            "Graceful centered empty message when filters return zero rows.",
            tbl_wrap,
        )]
    }

    fn examples_sidebar(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let collapsed = Sidebar::new([SidebarGroup::new(
            "Platform",
            [
                SidebarItem::new("Dashboard", true, ACT_PREVIEW_SECONDARY).icon(IconKind::Grid),
                SidebarItem::new("Search", false, ACT_PREVIEW_SECONDARY).icon(IconKind::Search),
                SidebarItem::new("Docs", false, ACT_PREVIEW_SECONDARY).icon(IconKind::Copy),
            ],
        )])
        .collapsed(true)
        .footer(
            UserTile::new("shadcn")
                .compact(true)
                .status(AvatarStatus::Online)
                .build(arena, t),
        )
        .build(arena, t);

        let nested = Sidebar::new([SidebarGroup::new(
            "Workspace",
            [SidebarItem::new("Playground", true, ACT_PREVIEW_SECONDARY)
                .icon(IconKind::Grid)
                .expanded(true)
                .children([
                    SidebarSubItem::new("History", true, ACT_PREVIEW_SECONDARY),
                    SidebarSubItem::new("Starred", false, ACT_PREVIEW_SECONDARY),
                ])],
        )])
        .width(210.0)
        .build(arena, t);

        let pair = div()
            .row()
            .items_start()
            .gap(t.space.lg)
            .children([collapsed, nested])
            .build(arena);

        vec![self.example_frame(
            arena,
            "Icon-Rail vs Nested Tree Sidebar",
            "Side-by-side comparison of collapsed icon mode and expanded nested children.",
            pair,
        )]
    }

    fn examples_generic(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let row = div()
            .row()
            .items_center()
            .gap(t.space.md)
            .children([
                Spinner::new().size(18.0).build(arena, t),
                Switch::new("Enabled", true).build(arena, t),
                Kbd::new("Cmd+K").build(arena, t),
                ProgressBar::new(140.0, 0.65).build(arena, t),
            ])
            .build(arena);

        let card = Card::new("Composable Rust Primitives")
            .subtitle("Every component accepts theme tokens and per-instance *Style overrides.")
            .children([row])
            .build(arena, t);

        vec![self.example_frame(
            arena,
            "Composition & Theme Integration",
            "Combines cleanly with Spinner, Switch, Kbd, and ProgressBar.",
            card,
        )]
    }
}
