//! Live interactive preview builders for all 13 `eayui-components` doc pages.

use crate::catalog::ComponentId;
use eayui_components::{
    AlertBanner, Badge, BadgeTone, Button, ButtonVariant, Card, ControlSize, ControlState,
    ProgressBar, StatTile, Switch, Tabs, TextInput, TreemapCanvas, TreemapItem, TreemapTone,
    VirtualList,
};
use eayui_core::{ActionId, EayTheme, NodeId, ScrollId, UiArena, div, text};

/// Primary button preview click action.
pub const ACT_PREVIEW_PRIMARY: ActionId = 400;
/// Secondary/Ghost/Danger button preview click action.
pub const ACT_PREVIEW_SECONDARY: ActionId = 401;
/// Switch preview toggle action.
pub const ACT_PREVIEW_SWITCH: ActionId = 402;
/// Base action ID for Tabs preview (`ACT_PREVIEW_TABS_BASE + index`).
pub const ACT_PREVIEW_TABS_BASE: ActionId = 410;
/// TextInput preview focus action.
pub const ACT_PREVIEW_INPUT: ActionId = 420;
/// SplitDrawer preview open action.
pub const ACT_PREVIEW_OPEN_DRAWER: ActionId = 430;
/// CommandPalette preview open action.
pub const ACT_PREVIEW_OPEN_PALETTE: ActionId = 431;
/// Base action ID for TreemapCanvas cells.
pub const ACT_PREVIEW_TREEMAP_BASE: ActionId = 440;

/// Scroll ID for the `VirtualList` live preview.
pub const SCROLL_PREVIEW_VIRTUAL: ScrollId = 20;

/// Interactive state shared by component live previews.
pub struct PreviewState {
    /// Selected `ControlSize` for interactive matrix previews.
    pub size: ControlSize,
    /// Selected `ControlState` for interactive matrix previews.
    pub control_state: ControlState,
    /// Whether `TextInput` invalid state is active.
    pub input_invalid: bool,
    /// Toggle value for the `Switch` preview.
    pub switch_on: bool,
    /// Active tab index for the `Tabs` preview.
    pub active_tab: usize,
    /// Current string in the `TextInput` preview.
    pub input_value: String,
    /// Click counter for the `Button` preview.
    pub button_clicks: u32,
    /// Selected treemap cell index.
    pub treemap_selected: Option<usize>,
    /// Whether the `SplitDrawer` demo is open.
    pub drawer_open: bool,
}

impl Default for PreviewState {
    fn default() -> Self {
        Self {
            size: ControlSize::Md,
            control_state: ControlState::default(),
            input_invalid: false,
            switch_on: true,
            active_tab: 0,
            input_value: "eayui-core".to_string(),
            button_clicks: 0,
            treemap_selected: Some(0),
            drawer_open: false,
        }
    }
}

/// Builds the live interactive preview node for `component` using real `eayui-components`.
pub fn build_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    component: ComponentId,
    state: &PreviewState,
) -> NodeId {
    match component {
        ComponentId::Button => {
            let b1 = Button::new("Primary")
                .variant(ButtonVariant::Primary)
                .size(state.size)
                .focused(state.control_state.focused)
                .disabled(state.control_state.disabled)
                .on_click(ACT_PREVIEW_PRIMARY)
                .build(arena, theme);
            let b2 = Button::new("Secondary")
                .variant(ButtonVariant::Secondary)
                .size(state.size)
                .focused(state.control_state.focused)
                .disabled(state.control_state.disabled)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, theme);
            let b3 = Button::new("Ghost")
                .variant(ButtonVariant::Ghost)
                .size(state.size)
                .focused(state.control_state.focused)
                .disabled(state.control_state.disabled)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, theme);
            let b4 = Button::new("Danger")
                .variant(ButtonVariant::Danger)
                .size(state.size)
                .focused(state.control_state.focused)
                .disabled(state.control_state.disabled)
                .on_click(ACT_PREVIEW_SECONDARY)
                .build(arena, theme);
            let row = div()
                .row()
                .gap(theme.space.sm)
                .children([b1, b2, b3, b4])
                .build(arena);
            let counter = text(
                arena,
                format!("Clicks: {}", state.button_clicks),
                theme.colors.text_muted,
                theme.type_scale.small,
            );
            div()
                .col()
                .gap(theme.space.md)
                .children([row, counter])
                .build(arena)
        }
        ComponentId::Switch => {
            let sw = Switch::new(
                if state.switch_on {
                    "GPU vsync enabled"
                } else {
                    "GPU vsync disabled"
                },
                state.switch_on,
            )
            .size(state.size)
            .focused(state.control_state.focused)
            .disabled(state.control_state.disabled)
            .on_click(ACT_PREVIEW_SWITCH)
            .build(arena, theme);
            div().row().child(sw).build(arena)
        }
        ComponentId::Tabs => Tabs::new(
            [
                ("Overview", ACT_PREVIEW_TABS_BASE),
                ("Tokens", ACT_PREVIEW_TABS_BASE + 1),
                ("Layout", ACT_PREVIEW_TABS_BASE + 2),
                ("Shaders", ACT_PREVIEW_TABS_BASE + 3),
            ],
            state.active_tab,
        )
        .size(state.size)
        .build(arena, theme),
        ComponentId::TextInput => TextInput::new(&state.input_value)
            .placeholder("Type a crate name...")
            .label("Workspace Crate")
            .hint(if state.input_invalid {
                "Crate name cannot be empty"
            } else {
                "Click input and type on your keyboard"
            })
            .size(state.size)
            .focused(state.control_state.focused)
            .disabled(state.control_state.disabled)
            .invalid(state.input_invalid)
            .on_click(ACT_PREVIEW_INPUT)
            .build(arena, theme),
        ComponentId::Badge => {
            let n = Badge::new("Neutral")
                .tone(BadgeTone::Neutral)
                .build(arena, theme);
            let a = Badge::new("Accent")
                .tone(BadgeTone::Accent)
                .build(arena, theme);
            let s = Badge::new("Success")
                .tone(BadgeTone::Success)
                .build(arena, theme);
            let w = Badge::new("Warning")
                .tone(BadgeTone::Warning)
                .build(arena, theme);
            let d = Badge::new("Danger")
                .tone(BadgeTone::Danger)
                .build(arena, theme);
            div()
                .row()
                .gap(theme.space.sm)
                .children([n, a, s, w, d])
                .build(arena)
        }
        ComponentId::Card => {
            let desc = text(
                arena,
                "Cards wrap arbitrary Flexbox trees with theme.colors.surface and hairline border.",
                theme.colors.text_muted,
                theme.type_scale.body,
            );
            let badge = Badge::new("theme.colors.surface")
                .tone(BadgeTone::Neutral)
                .build(arena, theme);
            Card::new("Surface Card")
                .subtitle("Elevated container with semantic tokens")
                .children([desc, badge])
                .build(arena, theme)
        }
        ComponentId::StatTile => {
            let t1 = StatTile::new("Frame Time", "0.42 ms").build(arena, theme);
            let t2 = StatTile::new("Draw Calls", "2").build(arena, theme);
            let t3 = StatTile::new("Atlas Usage", "14%").build(arena, theme);
            div()
                .row()
                .gap(theme.space.md)
                .children([t1, t2, t3])
                .build(arena)
        }
        ComponentId::ProgressBar => {
            let p1 = ProgressBar::new(360.0, 0.25).build(arena, theme);
            let p2 = ProgressBar::new(360.0, 0.68).build(arena, theme);
            let p3 = ProgressBar::new(360.0, 1.0).build(arena, theme);
            div()
                .col()
                .gap(theme.space.md)
                .children([p1, p2, p3])
                .build(arena)
        }
        ComponentId::AlertBanner => {
            let a1 = AlertBanner::new(
                "Build Healthy",
                "Workspace compiled cleanly for both native Metal/Vulkan and wasm32-unknown-unknown.",
            )
            .tone(BadgeTone::Success)
            .build(arena, theme);
            let a2 = AlertBanner::new(
                "WebGL2 Fallback",
                "WebGL2 backend active when WebGPU adapter is unavailable.",
            )
            .tone(BadgeTone::Warning)
            .build(arena, theme);
            div()
                .col()
                .gap(theme.space.sm)
                .children([a1, a2])
                .build(arena)
        }
        ComponentId::SplitDrawer => {
            let btn = Button::new("Open SplitDrawer")
                .variant(ButtonVariant::Primary)
                .on_click(ACT_PREVIEW_OPEN_DRAWER)
                .build(arena, theme);
            let note = text(
                arena,
                "Opens a z-layered right slide-over panel with dismissal scrim.",
                theme.colors.text_muted,
                theme.type_scale.small,
            );
            div()
                .row()
                .gap(theme.space.md)
                .children([btn, note])
                .build(arena)
        }
        ComponentId::CommandPalette => {
            let btn = Button::new("Open CommandPalette (Cmd+K)")
                .variant(ButtonVariant::Primary)
                .on_click(ACT_PREVIEW_OPEN_PALETTE)
                .build(arena, theme);
            let note = text(
                arena,
                "Press Cmd+K / F1 anywhere in eayui-docs to filter all 13 components.",
                theme.colors.text_muted,
                theme.type_scale.small,
            );
            div()
                .row()
                .gap(theme.space.md)
                .children([btn, note])
                .build(arena)
        }
        ComponentId::VirtualList => {
            let hdr = text(
                arena,
                "1,000,000 virtual rows (scroll with mouse wheel)",
                theme.colors.text_muted,
                theme.type_scale.small,
            );
            let list = VirtualList::new(
                1_000_000,
                26.0,
                180.0,
                SCROLL_PREVIEW_VIRTUAL,
                |a, t, idx| {
                    let row_bg = if idx % 2 == 0 {
                        t.colors.surface
                    } else {
                        t.colors.elevated
                    };
                    let left = text(
                        a,
                        format!("Row #{idx:07} — O(viewport) arena nodes"),
                        t.colors.text,
                        t.type_scale.small,
                    );
                    div()
                        .row()
                        .h(26.0)
                        .px(t.space.sm)
                        .py(4.0)
                        .bg(row_bg)
                        .child(left)
                        .build(a)
                },
            )
            .build(arena, theme);
            div()
                .col()
                .gap(theme.space.xs)
                .children([hdr, list])
                .build(arena)
        }
        ComponentId::TreemapCanvas => {
            let items = [
                TreemapItem::new("eayui-core", 44.0)
                    .tone(TreemapTone::Accent)
                    .on_click(ACT_PREVIEW_TREEMAP_BASE),
                TreemapItem::new("wgpu-hal", 26.0)
                    .tone(TreemapTone::Neutral)
                    .on_click(ACT_PREVIEW_TREEMAP_BASE + 1),
                TreemapItem::new("cosmic-text", 18.0)
                    .tone(TreemapTone::Success)
                    .on_click(ACT_PREVIEW_TREEMAP_BASE + 2),
                TreemapItem::new("taffy", 12.0)
                    .tone(TreemapTone::Warning)
                    .on_click(ACT_PREVIEW_TREEMAP_BASE + 3),
            ];
            let canvas = TreemapCanvas::new(&items, 460.0, 180.0)
                .selected(state.treemap_selected)
                .build(arena, theme);
            let selected_lbl = state
                .treemap_selected
                .and_then(|i| items.get(i))
                .map(|it| format!("Selected cell: {} ({:.0}%)", it.label, it.weight))
                .unwrap_or_else(|| "Click any treemap cell to inspect".to_string());
            let caption = text(
                arena,
                selected_lbl,
                theme.colors.text_muted,
                theme.type_scale.small,
            );
            div()
                .col()
                .gap(theme.space.sm)
                .children([canvas, caption])
                .build(arena)
        }
    }
}
