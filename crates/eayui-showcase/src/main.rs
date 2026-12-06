use eayui_components::{
    BadgeTone, Button, ButtonStyle, ButtonVariant, ControlSize, SplitDrawer, alert_banner, badge,
    card, progress_bar, stat_tile, switch_toggle, tabs, text_input,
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
const ACT_TAB_0: ActionId = 10;
const ACT_TAB_1: ActionId = 11;
const ACT_TAB_2: ActionId = 12;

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
            query_text: String::new(),
            event_count: 0,
        })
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
            ACT_TAB_0 => self.active_tab = 0,
            ACT_TAB_1 => self.active_tab = 1,
            ACT_TAB_2 => self.active_tab = 2,
            _ => {}
        }
    }

    fn on_text_input(&mut self, text: &str) {
        if self.input_focused {
            self.query_text.push_str(text);
        }
    }

    fn on_key_named(&mut self, key: NamedKey, _modifiers: ModifiersState) {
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
        let header = div()
            .row()
            .gap(theme.space.md)
            .children([title, ver_badge, theme_switch, drawer_btn])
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

        let scroll_items: Vec<NodeId> = (1..=12)
            .map(|idx| {
                let label = text(
                    arena,
                    format!("Scrollable Row #{idx:02} — scissor clipped"),
                    theme.colors.text_secondary,
                    theme.type_scale.small,
                );
                div()
                    .px(10.0)
                    .py(6.0)
                    .rounded(6.0)
                    .bg(theme.colors.elevated)
                    .child(label)
                    .build(arena)
            })
            .collect();

        let scroll_box = div()
            .col()
            .gap(6.0)
            .p(theme.space.sm)
            .h(SCROLL_BOX_H)
            .rounded(theme.radius.md)
            .bg(theme.colors.canvas)
            .border(1.0, theme.colors.border)
            .scroll_y(1)
            .children(scroll_items)
            .build(arena);

        let right_card = card(
            arena,
            theme,
            "Switches, Alerts & Scroll",
            Some("Composable design system blocks for eay-sweep & eay-workspace"),
            vec![toggles, dry_run_banner, scroll_box],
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
