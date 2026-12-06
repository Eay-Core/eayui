use eayui_components::{
    BadgeTone, Button, ButtonStyle, ButtonVariant, CommandItem, CommandPalette, ControlSize,
    SplitDrawer, TreemapCanvas, TreemapItem, TreemapTone, VirtualList, alert_banner, badge, card,
    filter_commands, progress_bar, stat_tile, switch_toggle, tabs, text_input,
};
use eayui_core::app::{EayApp, run_app};
use eayui_core::{ActionId, ColorRole, EayError, EayTheme, NodeId, UiArena, div, text};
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

/// Themes the showcase cycles through (`Dark`, `Light`, `Cobalt`).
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
            treemap_selected: Some(0),
            query_text: String::new(),
            event_count: 0,
        })
    }

    fn command_items(&self) -> [CommandItem<'static>; 6] {
        [
            CommandItem::new("Cycle Theme", ACT_CYCLE_THEME)
                .detail("Switch between Dark, Light, and Cobalt presets")
                .shortcut("F2"),
            CommandItem::new("Open Arena Inspector", ACT_OPEN_DRAWER)
                .detail("Inspect live UiArena state in SplitDrawer"),
            CommandItem::new("Advance Scan Progress", ACT_INC_PROGRESS)
                .detail("Increment scan progress by +15%"),
            CommandItem::new("Reset Scan Progress", ACT_RESET_PROGRESS)
                .detail("Reset scan progress back to 25%"),
            CommandItem::new("Toggle Safe Mode", ACT_TOGGLE_SAFE_MODE)
                .detail("Move files to Trash instead of hard deleting"),
            CommandItem::new("Switch to Telemetry Tab", ACT_TAB_1)
                .detail("View 1M-row VirtualList and TreemapCanvas"),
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
        let ver_badge = badge(
            arena,
            theme,
            "WGPU SDF • TAFFY • ZERO WEBVIEW",
            BadgeTone::Accent,
        );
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

        let nav_tabs = tabs(
            arena,
            theme,
            &[
                ("Controls & Inputs", ACT_TAB_0),
                ("Telemetry & Status", ACT_TAB_1),
                ("Safety & Alerts", ACT_TAB_2),
            ],
            self.active_tab,
        );

        let stats_row = div()
            .row()
            .gap(theme.space.lg)
            .children([
                stat_tile(
                    arena,
                    theme,
                    "RENDER PIPELINE",
                    "1 Draw Call",
                    Some(("SDF INSTANCED", BadgeTone::Success)),
                ),
                stat_tile(
                    arena,
                    theme,
                    "ARENA NODES",
                    &format!("{} active", arena.nodes.len()),
                    Some(("ZERO ALLOC", BadgeTone::Accent)),
                ),
                stat_tile(
                    arena,
                    theme,
                    "DISPATCHED EVENTS",
                    &format!("{} clicks", self.event_count),
                    Some(("DETERMINISTIC", BadgeTone::Neutral)),
                ),
            ])
            .build(arena);

        let bar = progress_bar(arena, theme, PROGRESS_W, self.scan_progress);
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
                switch_toggle(
                    arena,
                    theme,
                    "SafetyGuard OS Path Protection",
                    self.safe_mode,
                    ACT_TOGGLE_SAFE_MODE,
                ),
                switch_toggle(
                    arena,
                    theme,
                    "BLAKE3 Partial Hash Caching",
                    self.auto_hash,
                    ACT_TOGGLE_AUTO_HASH,
                ),
            ])
            .build(arena);

        let search_box = text_input(
            arena,
            theme,
            &self.query_text,
            "Click here & type to test keyboard input...",
            self.input_focused,
            ACT_FOCUS_INPUT,
        );

        let left_card = card(
            arena,
            theme,
            "Interactive Primitives",
            Some("Hover, click, and focus states rendered via custom WGSL SDF shaders"),
            vec![bar, btn_row, btn_states_row, search_box],
        );

        let dry_run_banner = alert_banner(
            arena,
            theme,
            "Dry-Run Mode Enabled",
            "All AI Agent ActionPlans require explicit confirmation prior to disk mutation.",
            BadgeTone::Accent,
        );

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

        let right_card = card(
            arena,
            theme,
            "VirtualList (1M) & Treemap",
            Some("Windowed 1M+ row list + GPU-instanced treemap visualizer"),
            vec![toggles, dry_run_banner, vlist, treemap, treemap_caption],
        );

        let body_grid = div()
            .row()
            .gap(theme.space.lg)
            .children([left_card, right_card])
            .build(arena);

        let mut root_children = vec![header, nav_tabs, stats_row, body_grid];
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

            let drawer_note = alert_banner(
                arena,
                theme,
                "Overlay Layering Active",
                "Click outside this panel or press Esc to close the SplitDrawer.",
                BadgeTone::Accent,
            );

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
            .scroll_y(3)
            .build(arena, theme);
            root_children.push(palette);
        }

        div()
            .col()
            .gap(18.0)
            .p(theme.space.xl)
            .bg(theme.colors.canvas)
            .children(root_children)
            .build(arena)
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    run_app(ShowcaseApp::new()?)?;
    Ok(())
}
