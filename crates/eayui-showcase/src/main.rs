use eayui_components::{
    BadgeTone, ButtonVariant, alert_banner, badge, button, card, progress_bar, stat_tile,
    switch_toggle, tabs, text_input,
};
use eayui_core::app::{EayApp, run_app};
use eayui_core::{ActionId, EayTheme, NodeId, UiArena, div, text};
use winit::keyboard::{ModifiersState, NamedKey};

const ACT_INC_PROGRESS: ActionId = 1;
const ACT_RESET_PROGRESS: ActionId = 2;
const ACT_TOGGLE_SAFE_MODE: ActionId = 3;
const ACT_TOGGLE_AUTO_HASH: ActionId = 4;
const ACT_FOCUS_INPUT: ActionId = 5;
const ACT_TAB_0: ActionId = 10;
const ACT_TAB_1: ActionId = 11;
const ACT_TAB_2: ActionId = 12;

/// Width of the scan progress bar; matches the default text input width.
const PROGRESS_W: f32 = 320.0;
/// Visible height of the scroll demo before content clips.
const SCROLL_BOX_H: f32 = 120.0;

struct ShowcaseApp {
    theme: EayTheme,
    active_tab: usize,
    scan_progress: f32,
    safe_mode: bool,
    auto_hash: bool,
    input_focused: bool,
    query_text: String,
    event_count: u32,
}

impl Default for ShowcaseApp {
    fn default() -> Self {
        Self {
            theme: EayTheme::default(),
            active_tab: 0,
            scan_progress: 0.68,
            safe_mode: true,
            auto_hash: true,
            input_focused: false,
            query_text: String::new(),
            event_count: 0,
        }
    }
}

impl EayApp for ShowcaseApp {
    fn title(&self) -> &str {
        "eayui — Native WGSL SDF Component Showcase"
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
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
        let header = div()
            .row()
            .gap(theme.space.md)
            .children([title, ver_badge])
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
            .gap(10.0)
            .children([
                button(
                    arena,
                    theme,
                    "Advance (+15%)",
                    ButtonVariant::Primary,
                    ACT_INC_PROGRESS,
                ),
                button(
                    arena,
                    theme,
                    "Reset",
                    ButtonVariant::Secondary,
                    ACT_RESET_PROGRESS,
                ),
                button(arena, theme, "Protected Path", ButtonVariant::Danger, 99),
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
            vec![bar, btn_row, search_box],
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

        div()
            .col()
            .gap(18.0)
            .p(theme.space.xl)
            .bg(theme.colors.canvas)
            .children([header, nav_tabs, stats_row, body_grid])
            .build(arena)
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    run_app(ShowcaseApp::default())?;
    Ok(())
}
