mod theme_lab;

use eayui_components::{
    AlertBanner, Badge, BadgeTone, BarList, BarListItem, Button, ButtonStyle, ButtonVariant, Card,
    CommandItem, CommandPalette, ControlSize, Image, ProgressBar, SplitDrawer, StatTile, Switch,
    Tabs, TextInput, TreemapCanvas, TreemapItem, TreemapTone, VirtualList, filter_commands, ui,
};
use eayui_core::app::{EayApp, run_app};
use eayui_core::{
    ColorRole, EayError, EayTheme, ImageId, Message, NodeId, UiArena, decode_rgba8, div, text,
};
use winit::keyboard::{ModifiersState, NamedKey};

/// Everything that can happen in the showcase.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(crate) enum Msg {
    IncProgress,
    ResetProgress,
    ToggleSafeMode,
    ToggleAutoHash,
    FocusInput,
    CycleTheme,
    OpenDrawer,
    CloseDrawer,
    OpenPalette,
    ClosePalette,
    /// Show the gallery tab at this index.
    Tab(usize),
    /// Apply the theme preset at this index.
    Theme(usize),
    /// Select the treemap tile at this index.
    Treemap(usize),
    /// The ghost demo button; it only counts the event.
    DemoGhost,
    /// The protected demo button; it only counts the event.
    DemoProtected,
}

impl Message for Msg {}

/// Width of the scan progress bar; matches the default text input width.
const PROGRESS_W: f32 = 320.0;
/// Visible height of the scroll demo before content clips.
const SCROLL_BOX_H: f32 = 120.0;

/// A named theme the showcase can switch to.
struct NamedTheme {
    name: &'static str,
    theme: EayTheme,
}

/// Themes the showcase exposes in the Theme Lab (`Dark`, `Light`, `Cobalt`).
fn showcase_themes() -> Result<[NamedTheme; 3], EayError> {
    let dark = EayTheme::dark();
    let light = EayTheme::light();
    Ok([
        NamedTheme {
            name: "Dark",
            theme: dark,
        },
        NamedTheme {
            name: "Light",
            theme: light,
        },
        NamedTheme {
            name: "Cobalt",
            theme: dark
                .to_builder()
                .accent_hex("#3E63DD")
                .color_hex(ColorRole::FocusRing, "#3E63DD")
                .build()?,
        },
    ])
}

pub(crate) struct ShowcaseApp {
    pub(crate) themes: [NamedTheme; 3],
    theme_index: usize,
    pub(crate) active_tab: usize,
    scan_progress: f32,
    safe_mode: bool,
    auto_hash: bool,
    input_focused: bool,
    drawer_open: bool,
    palette_open: bool,
    palette_query: String,
    palette_selected: usize,
    treemap_selected: Option<usize>,
    query_text: String,
    event_count: u32,
}

impl ShowcaseApp {
    fn new() -> Result<Self, EayError> {
        Ok(Self {
            themes: showcase_themes()?,
            theme_index: 0,
            active_tab: 0,
            scan_progress: 0.68,
            safe_mode: true,
            auto_hash: true,
            input_focused: false,
            drawer_open: false,
            palette_open: false,
            palette_query: String::new(),
            palette_selected: 0,
            treemap_selected: None,
            query_text: String::new(),
            event_count: 0,
        })
    }

    fn command_items(&self) -> Vec<CommandItem<'static>> {
        vec![
            CommandItem::new("Cycle Theme Preset", Msg::CycleTheme).shortcut("F2"),
            CommandItem::new("Open Theme Lab", Msg::Tab(3)).shortcut("Tab 4"),
            CommandItem::new("Open Arena Inspector Drawer", Msg::OpenDrawer).shortcut("Drawer"),
            CommandItem::new("Advance Scan Progress (+15%)", Msg::IncProgress).shortcut("+15%"),
            CommandItem::new("Reset Scan Progress", Msg::ResetProgress).shortcut("25%"),
            CommandItem::new("Toggle SafetyGuard Protection", Msg::ToggleSafeMode)
                .shortcut("Switch"),
            CommandItem::new("Toggle BLAKE3 Hash Caching", Msg::ToggleAutoHash).shortcut("Switch"),
            CommandItem::new("Focus Search Input", Msg::FocusInput).shortcut("Input"),
        ]
    }

    fn current_theme(&self) -> &NamedTheme {
        // Modulo keeps the index in bounds by construction.
        &self.themes[self.theme_index % self.themes.len()]
    }

    fn cycle_theme(&mut self) {
        self.theme_index = (self.theme_index + 1) % self.themes.len();
    }
}

impl EayApp for ShowcaseApp {
    type Msg = Msg;

    fn title(&self) -> &str {
        "eayui — Native WGSL SDF Component Showcase"
    }

    fn theme(&self) -> &EayTheme {
        &self.current_theme().theme
    }

    fn update(&mut self, msg: Msg) {
        self.event_count += 1;
        let opens_palette = msg == Msg::OpenPalette;
        match msg {
            Msg::IncProgress => {
                self.scan_progress = (self.scan_progress + 0.15).min(1.0);
            }
            Msg::ResetProgress => {
                self.scan_progress = 0.25;
            }
            Msg::ToggleSafeMode => {
                self.safe_mode = !self.safe_mode;
            }
            Msg::ToggleAutoHash => {
                self.auto_hash = !self.auto_hash;
            }
            Msg::FocusInput => {
                self.input_focused = !self.input_focused;
            }
            Msg::CycleTheme => self.cycle_theme(),
            Msg::OpenDrawer => self.drawer_open = true,
            Msg::CloseDrawer => self.drawer_open = false,
            Msg::OpenPalette => {
                self.palette_open = true;
                self.palette_selected = 0;
            }
            Msg::ClosePalette => self.palette_open = false,
            Msg::Tab(index) => self.active_tab = index,
            Msg::Theme(index) => self.theme_index = index,
            Msg::Treemap(index) => self.treemap_selected = Some(index),
            Msg::DemoGhost | Msg::DemoProtected => {}
        }
        if self.palette_open && !opens_palette {
            self.palette_open = false;
        }
    }

    fn on_text_input(&mut self, text: &str) {
        if self.palette_open {
            self.palette_query.push_str(text);
            self.palette_selected = 0;
        } else if self.input_focused {
            self.query_text.push_str(text);
        }
    }

    fn on_key_char(&mut self, key: &str, modifiers: ModifiersState) {
        let cmd_or_ctrl = modifiers.super_key() || modifiers.control_key();
        if cmd_or_ctrl && key == "k" {
            self.palette_open = !self.palette_open;
            self.palette_selected = 0;
        }
    }

    fn on_key_named(&mut self, key: NamedKey, _modifiers: ModifiersState) {
        if self.palette_open {
            let items = self.command_items();
            let filtered = filter_commands(&items, &self.palette_query);
            match key {
                NamedKey::Escape => self.palette_open = false,
                NamedKey::Backspace => {
                    self.palette_query.pop();
                    self.palette_selected = 0;
                }
                NamedKey::ArrowDown if !filtered.is_empty() => {
                    self.palette_selected = (self.palette_selected + 1) % filtered.len();
                }
                NamedKey::ArrowUp if !filtered.is_empty() => {
                    self.palette_selected = if self.palette_selected == 0 {
                        filtered.len() - 1
                    } else {
                        self.palette_selected - 1
                    };
                }
                NamedKey::Enter => {
                    if let Some(msg) = filtered
                        .get(self.palette_selected)
                        .and_then(|item| command_msg(item.action_id))
                    {
                        self.update(msg);
                    }
                }
                _ => {}
            }
            return;
        }

        if self.input_focused && key == NamedKey::Backspace {
            self.query_text.pop();
        } else if key == NamedKey::Escape {
            self.input_focused = false;
            self.drawer_open = false;
        } else if key == NamedKey::F2 {
            self.cycle_theme();
        }
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let theme_label = format!("Theme: {} (F2)", self.current_theme().name);
        let mark = brand_mark(arena, theme, 32.0);
        let header = ui!(arena, theme =>
            Row(
                gap: theme.space.md,
                items_center,
                children: [
                    mark,
                    Text("EAYUI // NATIVE GPU COMPONENT GALLERY", size: theme.type_scale.heading),
                    Badge("WGPU SDF • TAFFY • ZERO WEBVIEW", tone: BadgeTone::Accent),
                    for (label, action) in [
                        (theme_label.as_str(), Msg::CycleTheme),
                        ("Inspect Drawer", Msg::OpenDrawer),
                        ("Commands (Cmd+K)", Msg::OpenPalette),
                    ] {
                        Button(
                            label,
                            variant: ButtonVariant::Secondary,
                            size: ControlSize::Sm,
                            on_click: action,
                        )
                    }
                ],
            )
        );

        let nav_tabs = Tabs::new(
            [
                ("Controls & Inputs", Msg::Tab(0)),
                ("Telemetry & Status", Msg::Tab(1)),
                ("Safety & Alerts", Msg::Tab(2)),
                ("Theme Lab", Msg::Tab(3)),
            ],
            self.active_tab,
        )
        .build(arena, theme);

        let stats_row = div()
            .row()
            .gap(theme.space.lg)
            .children([
                StatTile::new("RENDER PIPELINE", "1 Draw Call")
                    .tag("SDF INSTANCED", BadgeTone::Success)
                    .build(arena, theme),
                StatTile::new("ARENA NODES", format!("{} active", arena.nodes.len()))
                    .tag("ZERO ALLOC", BadgeTone::Accent)
                    .build(arena, theme),
                StatTile::new("DISPATCHED EVENTS", format!("{} clicks", self.event_count))
                    .tag("DETERMINISTIC", BadgeTone::Neutral)
                    .build(arena, theme),
            ])
            .build(arena);

        let main_body = if self.active_tab == 3 {
            self.build_theme_lab(arena, theme)
        } else {
            let bar = ProgressBar::new(PROGRESS_W, self.scan_progress).build(arena, theme);
            let btn_row = div()
                .row()
                .gap(theme.space.sm)
                .children([
                    Button::new("Advance (+15%)")
                        .variant(ButtonVariant::Primary)
                        .size(ControlSize::Md)
                        .on_click(Msg::IncProgress)
                        .build(arena, theme),
                    Button::new("Reset")
                        .variant(ButtonVariant::Secondary)
                        .size(ControlSize::Md)
                        .on_click(Msg::ResetProgress)
                        .build(arena, theme),
                    Button::new("Ghost")
                        .variant(ButtonVariant::Ghost)
                        .size(ControlSize::Sm)
                        .on_click(Msg::DemoGhost)
                        .build(arena, theme),
                    Button::new("Protected Path")
                        .variant(ButtonVariant::Danger)
                        .size(ControlSize::Md)
                        .on_click(Msg::DemoProtected)
                        .build(arena, theme),
                ])
                .build(arena);

            let btn_states_row = div()
                .row()
                .gap(theme.space.sm)
                .children([
                    Button::new("Large")
                        .variant(ButtonVariant::Secondary)
                        .size(ControlSize::Lg)
                        .build(arena, theme),
                    Button::new("Focused")
                        .variant(ButtonVariant::Secondary)
                        .focused(true)
                        .build(arena, theme),
                    Button::new("Disabled")
                        .variant(ButtonVariant::Primary)
                        .disabled(true)
                        .on_click(Msg::IncProgress)
                        .build(arena, theme),
                    Button::new("Pill Override")
                        .variant(ButtonVariant::Secondary)
                        .style(ButtonStyle {
                            radius: Some(theme.radius.full),
                            ..Default::default()
                        })
                        .build(arena, theme),
                ])
                .build(arena);

            let toggles = div()
                .col()
                .gap(theme.space.sm)
                .children([
                    Switch::new("SafetyGuard OS Path Protection", self.safe_mode)
                        .on_click(Msg::ToggleSafeMode)
                        .build(arena, theme),
                    Switch::new("BLAKE3 Partial Hash Caching", self.auto_hash)
                        .on_click(Msg::ToggleAutoHash)
                        .build(arena, theme),
                ])
                .build(arena);

            let search_box = TextInput::new(&self.query_text)
                .placeholder("Click here & type to test keyboard input...")
                .focused(self.input_focused)
                .on_click(Msg::FocusInput)
                .build(arena, theme);

            let left_card = Card::new("Interactive Primitives")
                .subtitle("Hover, click, and focus states rendered via custom WGSL SDF shaders")
                .children([bar, btn_row, btn_states_row, search_box])
                .build(arena, theme);

            let dry_run_banner = AlertBanner::new(
                "Dry-Run Mode Enabled",
                "All AI Agent ActionPlans require explicit confirmation prior to disk mutation.",
            )
            .tone(BadgeTone::Accent)
            .build(arena, theme);

            let vlist = VirtualList::new(1_000_000, 28.0, SCROLL_BOX_H, 1, |a, t, idx| {
                let row_label = text(
                    a,
                    format!("Virtual Row #{idx:07} — 1M+ windowed"),
                    t.colors.text_secondary,
                    t.type_scale.small,
                );
                div()
                    .px(10.0)
                    .py(5.0)
                    .h(28.0)
                    .rounded(6.0)
                    .bg(t.colors.elevated)
                    .child(row_label)
                    .build(a)
            })
            .build(arena, theme);

            let treemap_items = [
                TreemapItem::new("target/debug (1.8 GB)", 1800.0)
                    .tone(TreemapTone::Warning)
                    .on_click(Msg::Treemap(0)),
                TreemapItem::new("node_modules (920 MB)", 920.0)
                    .tone(TreemapTone::Danger)
                    .on_click(Msg::Treemap(1)),
                TreemapItem::new("crates/eayui (410 MB)", 410.0)
                    .tone(TreemapTone::Accent)
                    .on_click(Msg::Treemap(2)),
                TreemapItem::new(".git/objects (260 MB)", 260.0)
                    .tone(TreemapTone::Success)
                    .on_click(Msg::Treemap(3)),
                TreemapItem::new("docs (85 MB)", 85.0)
                    .tone(TreemapTone::Neutral)
                    .on_click(Msg::Treemap(4)),
            ];
            let folders = [
                ("target/debug", "1.8 GB", 1800.0),
                ("node_modules", "920 MB", 920.0),
            ]
            .map(|(name, value, size)| BarListItem::new(name, size).value(value));
            let folders = BarList::new(folders)
                .percent(true)
                .on_select(Msg::Treemap)
                .build(arena, theme);
            let selected_label = self
                .treemap_selected
                .and_then(|idx| treemap_items.get(idx))
                .map(|item| format!("Selected cell: {}", item.label))
                .unwrap_or_else(|| "Click any treemap cell to inspect".to_string());
            let treemap_caption = text(
                arena,
                selected_label,
                theme.colors.text_muted,
                theme.type_scale.caption,
            );
            let treemap = TreemapCanvas::new(&treemap_items, 420.0, 128.0)
                .selected(self.treemap_selected)
                .build(arena, theme);

            let right_card = Card::new("VirtualList (1M) & Treemap")
                .subtitle("Windowed 1M+ row list + GPU-instanced treemap visualizer")
                .children([
                    toggles,
                    dry_run_banner,
                    vlist,
                    treemap,
                    treemap_caption,
                    folders,
                ])
                .build(arena, theme);

            div()
                .row()
                .gap(theme.space.lg)
                .children([left_card, right_card])
                .build(arena)
        };

        let mut root_children = vec![header, nav_tabs, stats_row, main_body];
        if self.drawer_open {
            let drawer_items: Vec<NodeId> = [
                ("Active Theme", self.current_theme().name.to_string()),
                ("Active Tab", format!("#{}", self.active_tab + 1)),
                (
                    "Scan Progress",
                    format!("{:.0}%", self.scan_progress * 100.0),
                ),
                (
                    "Safe Mode",
                    if self.safe_mode { "Enabled" } else { "Off" }.to_string(),
                ),
                ("Pointer Events", self.event_count.to_string()),
            ]
            .into_iter()
            .map(|(k, v)| {
                let k_node = text(arena, k, theme.colors.text_muted, theme.type_scale.small);
                let v_node = text(arena, v, theme.colors.text, theme.type_scale.body);
                div()
                    .row()
                    .gap(theme.space.sm)
                    .p(theme.space.sm)
                    .rounded(theme.radius.sm)
                    .bg(theme.colors.surface)
                    .border(1.0, theme.colors.border)
                    .children([k_node, v_node])
                    .build(arena)
            })
            .collect();

            let drawer_note = AlertBanner::new(
                "Overlay Layering Active",
                "Click outside this panel or press Esc to close the SplitDrawer.",
            )
            .tone(BadgeTone::Accent)
            .build(arena, theme);

            let drawer = SplitDrawer::new("Arena Inspector", Msg::CloseDrawer)
                .subtitle("Slide-over overlay with backdrop scrim & z-layer hit-testing")
                .scroll_y(2)
                .children(drawer_items)
                .child(drawer_note)
                .build(arena, theme);
            root_children.push(drawer);
        }
        if self.palette_open {
            let items = self.command_items();
            let palette = CommandPalette::new(
                &self.palette_query,
                &items,
                self.palette_selected,
                Msg::ClosePalette,
            )
            .build(arena, theme);
            root_children.push(palette);
        }

        div()
            .col()
            .gap(theme.space.lg)
            .p(theme.space.xl)
            .bg(theme.colors.canvas)
            .children(root_children)
            .build(arena)
    }
}

/// Registry key for the bundled eayui brand mark texture.
const BRAND_MARK: ImageId = ImageId(0xEA1B_0001);

/// The eayui brand mark (rounded app icon), decoded once into the arena's image registry.
fn brand_mark(arena: &mut UiArena, theme: &EayTheme, size: f32) -> NodeId {
    arena.images.ensure_with(BRAND_MARK, || {
        decode_rgba8(include_bytes!("../../../assets/brand/eayui-256.png"))
            .expect("bundled brand PNG decodes")
    });
    Image::new(BRAND_MARK)
        .size(size, size)
        .bordered(false)
        .build(arena, theme)
}

fn main() -> Result<(), EayError> {
    let app = ShowcaseApp::new()?;
    run_app(app)
}

/// The message of a palette command, found by the id the palette item carries.
fn command_msg(id: eayui_core::ActionId) -> Option<Msg> {
    [
        Msg::CycleTheme,
        Msg::Tab(3),
        Msg::OpenDrawer,
        Msg::IncProgress,
        Msg::ResetProgress,
        Msg::ToggleSafeMode,
        Msg::ToggleAutoHash,
        Msg::FocusInput,
    ]
    .into_iter()
    .find(|msg| eayui_core::message_id(msg) == id)
}
