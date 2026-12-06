use eayui_components::{
    AlertBanner, Badge, BadgeTone, Button, ButtonStyle, ButtonVariant, Card, CommandItem,
    CommandPalette, ControlSize, ProgressBar, SplitDrawer, StatTile, Switch, Tabs, TextInput,
    TreemapCanvas, TreemapItem, TreemapTone, VirtualList, filter_commands,
};
use eayui_core::app::{EayApp, run_app};
use eayui_core::{ActionId, ColorRole, EayError, EayTheme, NodeId, Rgba, UiArena, div, text};
use winit::keyboard::{ModifiersState, NamedKey};

const ACT_INC_PROGRESS: ActionId = 1;
const ACT_RESET_PROGRESS: ActionId = 2;
const ACT_TOGGLE_SAFE_MODE: ActionId = 3;
const ACT_TOGGLE_AUTO_HASH: ActionId = 4;
const ACT_FOCUS_INPUT: ActionId = 5;
const ACT_CYCLE_THEME: ActionId = 6;
const ACT_OPEN_DRAWER: ActionId = 7;
const ACT_CLOSE_DRAWER: ActionId = 8;
const ACT_OPEN_PALETTE: ActionId = 9;
const ACT_CLOSE_PALETTE: ActionId = 13;
const ACT_TAB_0: ActionId = 10;
const ACT_TAB_1: ActionId = 11;
const ACT_TAB_2: ActionId = 12;
const ACT_TAB_3: ActionId = 14;
const ACT_THEME_BASE: ActionId = 50;
const ACT_TREEMAP_BASE: ActionId = 200;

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

struct ShowcaseApp {
    themes: [NamedTheme; 3],
    theme_index: usize,
    active_tab: usize,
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
            CommandItem::new("Cycle Theme Preset", ACT_CYCLE_THEME).shortcut("F2"),
            CommandItem::new("Open Theme Lab", ACT_TAB_3).shortcut("Tab 4"),
            CommandItem::new("Open Arena Inspector Drawer", ACT_OPEN_DRAWER).shortcut("Drawer"),
            CommandItem::new("Advance Scan Progress (+15%)", ACT_INC_PROGRESS).shortcut("+15%"),
            CommandItem::new("Reset Scan Progress", ACT_RESET_PROGRESS).shortcut("25%"),
            CommandItem::new("Toggle SafetyGuard Protection", ACT_TOGGLE_SAFE_MODE)
                .shortcut("Switch"),
            CommandItem::new("Toggle BLAKE3 Hash Caching", ACT_TOGGLE_AUTO_HASH).shortcut("Switch"),
            CommandItem::new("Focus Search Input", ACT_FOCUS_INPUT).shortcut("Input"),
        ]
    }

    fn current_theme(&self) -> &NamedTheme {
        // Modulo keeps the index in bounds by construction.
        &self.themes[self.theme_index % self.themes.len()]
    }

    fn cycle_theme(&mut self) {
        self.theme_index = (self.theme_index + 1) % self.themes.len();
    }

    fn build_theme_lab(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let preset_buttons: Vec<NodeId> = self
            .themes
            .iter()
            .enumerate()
            .map(|(idx, preset)| {
                let variant = if idx == self.theme_index {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                };
                Button::new(preset.name)
                    .variant(variant)
                    .size(ControlSize::Sm)
                    .on_click(ACT_THEME_BASE + idx as ActionId)
                    .build(arena, theme)
            })
            .collect();

        let preset_row = div()
            .row()
            .gap(theme.space.sm)
            .children(preset_buttons)
            .build(arena);

        let c = &theme.colors;
        let swatches: [(&str, Rgba); 7] = [
            ("canvas", c.canvas),
            ("surface", c.surface),
            ("elevated", c.elevated),
            ("border", c.border),
            ("accent", c.accent),
            ("on_accent", c.on_accent),
            ("text", c.text),
        ];

        let swatch_nodes: Vec<NodeId> = swatches
            .into_iter()
            .map(|(name, color)| {
                let chip = div()
                    .w(28.0)
                    .h(20.0)
                    .bg(color)
                    .border(1.0, c.border_strong)
                    .rounded(theme.radius.sm)
                    .build(arena);
                let lbl = text(arena, name, c.text_muted, theme.type_scale.caption);
                div()
                    .col()
                    .gap(theme.space.xs)
                    .children([chip, lbl])
                    .build(arena)
            })
            .collect();

        let swatch_strip = div()
            .row()
            .gap(theme.space.md)
            .children(swatch_nodes)
            .build(arena);

        let tokens_card = Card::new("Theme Presets & Color Tokens")
            .subtitle("Switch presets live or inspect semantic monochrome roles")
            .child(preset_row)
            .child(swatch_strip)
            .build(arena, theme);

        let btn_matrix = div()
            .row()
            .gap(theme.space.sm)
            .children([
                Button::new("Primary")
                    .variant(ButtonVariant::Primary)
                    .build(arena, theme),
                Button::new("Secondary")
                    .variant(ButtonVariant::Secondary)
                    .build(arena, theme),
                Button::new("Ghost")
                    .variant(ButtonVariant::Ghost)
                    .build(arena, theme),
                Button::new("Danger")
                    .variant(ButtonVariant::Danger)
                    .build(arena, theme),
                Button::new("Focused")
                    .variant(ButtonVariant::Secondary)
                    .focused(true)
                    .build(arena, theme),
                Button::new("Disabled")
                    .variant(ButtonVariant::Primary)
                    .disabled(true)
                    .build(arena, theme),
            ])
            .build(arena);

        let switch_matrix = div()
            .row()
            .gap(theme.space.lg)
            .children([
                Switch::new("Enabled", true)
                    .size(ControlSize::Sm)
                    .build(arena, theme),
                Switch::new("Focused", false)
                    .focused(true)
                    .build(arena, theme),
                Switch::new("Disabled", true)
                    .disabled(true)
                    .build(arena, theme),
            ])
            .build(arena);

        let input_matrix = div()
            .row()
            .gap(theme.space.md)
            .children([
                TextInput::new("Valid value")
                    .label("Default")
                    .width(180.0)
                    .build(arena, theme),
                TextInput::new("Focus ring")
                    .label("Focused")
                    .focused(true)
                    .width(180.0)
                    .build(arena, theme),
                TextInput::new("Bad path")
                    .label("Invalid")
                    .invalid(true)
                    .hint("Must be absolute")
                    .width(180.0)
                    .build(arena, theme),
            ])
            .build(arena);

        let badge_matrix = div()
            .row()
            .gap(theme.space.sm)
            .children([
                Badge::new("Neutral")
                    .tone(BadgeTone::Neutral)
                    .build(arena, theme),
                Badge::new("Accent")
                    .tone(BadgeTone::Accent)
                    .build(arena, theme),
                Badge::new("Success")
                    .tone(BadgeTone::Success)
                    .build(arena, theme),
                Badge::new("Warning")
                    .tone(BadgeTone::Warning)
                    .build(arena, theme),
                Badge::new("Danger")
                    .tone(BadgeTone::Danger)
                    .build(arena, theme),
            ])
            .build(arena);

        let matrix_card = Card::new("Component State Matrix")
            .subtitle("Buttons, switches, inputs, and badges across interactive states")
            .child(btn_matrix)
            .child(switch_matrix)
            .child(input_matrix)
            .child(badge_matrix)
            .build(arena, theme);

        div()
            .col()
            .gap(theme.space.lg)
            .children([tokens_card, matrix_card])
            .build(arena)
    }
}

impl EayApp for ShowcaseApp {
    fn title(&self) -> &str {
        "eayui — Native WGSL SDF Component Showcase"
    }

    fn theme(&self) -> &EayTheme {
        &self.current_theme().theme
    }

    fn on_action(&mut self, action_id: ActionId) {
        self.event_count += 1;
        match action_id {
            ACT_INC_PROGRESS => {
                self.scan_progress = (self.scan_progress + 0.15).min(1.0);
            }
            ACT_RESET_PROGRESS => {
                self.scan_progress = 0.25;
            }
            ACT_TOGGLE_SAFE_MODE => {
                self.safe_mode = !self.safe_mode;
            }
            ACT_TOGGLE_AUTO_HASH => {
                self.auto_hash = !self.auto_hash;
            }
            ACT_FOCUS_INPUT => {
                self.input_focused = !self.input_focused;
            }
            ACT_CYCLE_THEME => self.cycle_theme(),
            ACT_OPEN_DRAWER => self.drawer_open = true,
            ACT_CLOSE_DRAWER => self.drawer_open = false,
            ACT_OPEN_PALETTE => {
                self.palette_open = true;
                self.palette_selected = 0;
            }
            ACT_CLOSE_PALETTE => self.palette_open = false,
            ACT_TAB_0 => self.active_tab = 0,
            ACT_TAB_1 => self.active_tab = 1,
            ACT_TAB_2 => self.active_tab = 2,
            ACT_TAB_3 => self.active_tab = 3,
            id if (ACT_THEME_BASE..ACT_THEME_BASE + 3).contains(&id) => {
                self.theme_index = (id - ACT_THEME_BASE) as usize;
            }
            id if (ACT_TREEMAP_BASE..ACT_TREEMAP_BASE + 16).contains(&id) => {
                self.treemap_selected = Some((id - ACT_TREEMAP_BASE) as usize);
            }
            _ => {}
        }
        if self.palette_open && action_id != ACT_OPEN_PALETTE {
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

    fn on_key_named(&mut self, key: NamedKey, modifiers: ModifiersState) {
        let cmd_or_ctrl = modifiers.super_key() || modifiers.control_key();
        // `eayui-core` maps Cmd+K / Ctrl+K to NamedKey::F1 with modifier state preserved.
        if cmd_or_ctrl && key == NamedKey::F1 {
            self.palette_open = !self.palette_open;
            self.palette_selected = 0;
            return;
        }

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
                    if let Some(item) = filtered.get(self.palette_selected) {
                        self.on_action(item.action_id);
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
        let title = text(
            arena,
            "EAYUI // NATIVE GPU COMPONENT GALLERY",
            theme.colors.text,
            theme.type_scale.heading,
        );
        let ver_badge = Badge::new("WGPU SDF • TAFFY • ZERO WEBVIEW")
            .tone(BadgeTone::Accent)
            .build(arena, theme);
        let theme_label = format!("Theme: {} (F2)", self.current_theme().name);
        let theme_switch = Button::new(theme_label)
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(ACT_CYCLE_THEME)
            .build(arena, theme);
        let drawer_btn = Button::new("Inspect Drawer")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(ACT_OPEN_DRAWER)
            .build(arena, theme);
        let palette_btn = Button::new("Commands (Cmd+K)")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(ACT_OPEN_PALETTE)
            .build(arena, theme);
        let header = div()
            .row()
            .gap(theme.space.md)
            .children([title, ver_badge, theme_switch, drawer_btn, palette_btn])
            .build(arena);

        let nav_tabs = Tabs::new(
            [
                ("Controls & Inputs", ACT_TAB_0),
                ("Telemetry & Status", ACT_TAB_1),
                ("Safety & Alerts", ACT_TAB_2),
                ("Theme Lab", ACT_TAB_3),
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
                        .on_click(ACT_INC_PROGRESS)
                        .build(arena, theme),
                    Button::new("Reset")
                        .variant(ButtonVariant::Secondary)
                        .size(ControlSize::Md)
                        .on_click(ACT_RESET_PROGRESS)
                        .build(arena, theme),
                    Button::new("Ghost")
                        .variant(ButtonVariant::Ghost)
                        .size(ControlSize::Sm)
                        .on_click(98)
                        .build(arena, theme),
                    Button::new("Protected Path")
                        .variant(ButtonVariant::Danger)
                        .size(ControlSize::Md)
                        .on_click(99)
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
                        .on_click(ACT_INC_PROGRESS)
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
                        .on_click(ACT_TOGGLE_SAFE_MODE)
                        .build(arena, theme),
                    Switch::new("BLAKE3 Partial Hash Caching", self.auto_hash)
                        .on_click(ACT_TOGGLE_AUTO_HASH)
                        .build(arena, theme),
                ])
                .build(arena);

            let search_box = TextInput::new(&self.query_text)
                .placeholder("Click here & type to test keyboard input...")
                .focused(self.input_focused)
                .on_click(ACT_FOCUS_INPUT)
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
                    .on_click(ACT_TREEMAP_BASE),
                TreemapItem::new("node_modules (920 MB)", 920.0)
                    .tone(TreemapTone::Danger)
                    .on_click(ACT_TREEMAP_BASE + 1),
                TreemapItem::new("crates/eayui (410 MB)", 410.0)
                    .tone(TreemapTone::Accent)
                    .on_click(ACT_TREEMAP_BASE + 2),
                TreemapItem::new(".git/objects (260 MB)", 260.0)
                    .tone(TreemapTone::Success)
                    .on_click(ACT_TREEMAP_BASE + 3),
                TreemapItem::new("docs (85 MB)", 85.0)
                    .tone(TreemapTone::Neutral)
                    .on_click(ACT_TREEMAP_BASE + 4),
            ];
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
                .children([toggles, dry_run_banner, vlist, treemap, treemap_caption])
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

            let drawer = SplitDrawer::new("Arena Inspector", ACT_CLOSE_DRAWER)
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
                ACT_CLOSE_PALETTE,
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

fn main() -> Result<(), EayError> {
    let app = ShowcaseApp::new()?;
    run_app(app)
}
