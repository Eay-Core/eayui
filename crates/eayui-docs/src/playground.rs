//! The Playground tab of a component page: the stage, the settings and the code.
//! What each component offers is in [`crate::play`].

use crate::catalog::ComponentId;
use crate::play::{self, Control, Played, view};
use crate::{DocsApp, PgMsg, copy_to_clipboard};
use eayui_components::{Badge, BadgeTone, Button, ButtonSize, ButtonVariant, IconKind, Separator};
use eayui_core::{
    ActionId, Breakpoint, ColorRole, EayTheme, NodeId, RadiusScale, UiArena, div, text_medium,
    text_semibold,
};
use std::cell::RefCell;

/// Base action ID for Playground corner radius presets (`Theme`, `0`, `4`, `8`, `12`, `Full`).
pub const ACT_PG_RADIUS_BASE: ActionId = 7266;
/// Base action ID for Playground accent override presets (`Theme`, `Blue`, `Emerald`, `Rose`, `Amber`).
pub const ACT_PG_ACCENT_BASE: ActionId = 7272;
/// Base action ID for Playground stage surface presets (`Canvas`, `Surface`, `Elevated`).
pub const ACT_PG_SURFACE_BASE: ActionId = 7277;
/// Copy live generated Rust Playground snippet.
pub const ACT_PG_COPY: ActionId = 7280;
/// Reset all Playground overrides back to defaults.
pub const ACT_PG_RESET: ActionId = 7281;
/// Base action ID for stage Viewport Switcher (`0 = Desktop, 1 = Tablet, 2 = Mobile`).
pub const ACT_PG_VIEWPORT_BASE: ActionId = 7282;

const PG_RADIUS_OPTIONS: [(&str, Option<f32>); 6] = [
    ("Theme", None),
    ("0", Some(0.0)),
    ("4", Some(4.0)),
    ("8", Some(8.0)),
    ("12", Some(12.0)),
    ("20", Some(20.0)),
];

const PG_ACCENT_OPTIONS: [(&str, Option<(&str, &str)>); 5] = [
    ("Theme", None),
    ("Blue", Some(("#3B82F6", "#FFFFFF"))),
    ("Emerald", Some(("#10B981", "#052E16"))),
    ("Rose", Some(("#F43F5E", "#FFFFFF"))),
    ("Amber", Some(("#F59E0B", "#18181B"))),
];

const PG_SURFACE_OPTIONS: [&str; 3] = ["Canvas", "Surface", "Elevated"];
/// Window width from which the settings stand beside the stage.
const WIDE: f32 = 1100.0;
const PANEL_W: f32 = 270.0;
const PG_VIEWPORT_OPTIONS: [(&str, Option<f32>, &str, IconKind); 3] = [
    ("Desktop", None, "Full", IconKind::Monitor),
    ("Tablet", Some(768.0), "768px", IconKind::PanelLeft),
    ("Mobile", Some(390.0), "390px", IconKind::Smartphone),
];

/// Persistent live configuration for the component Detail Playground tab. The settings of the
/// component itself live in the arena, see [`crate::play`].
#[derive(Debug, Clone, Default)]
pub(crate) struct PlaygroundState {
    pub radius_idx: usize,
    pub accent_idx: usize,
    pub surface_idx: usize,
    pub viewport_idx: usize,
    /// Goes up with every reset, which starts all settings from their defaults.
    pub round: u16,
    /// Where the card of the drag and drop playground was dropped.
    pub dropped: usize,
    /// The code on screen.
    code: RefCell<String>,
    /// The code that was copied last.
    copied: Option<String>,
}

impl DocsApp {
    /// Handles clicks originating from the component detail Playground tab.
    pub(crate) fn handle_playground_actions(&mut self, action_id: ActionId) -> bool {
        match action_id {
            id if (ACT_PG_RADIUS_BASE..ACT_PG_RADIUS_BASE + 6).contains(&id) => {
                self.playground.radius_idx = (id - ACT_PG_RADIUS_BASE) as usize;
            }
            id if (ACT_PG_ACCENT_BASE..ACT_PG_ACCENT_BASE + 5).contains(&id) => {
                self.playground.accent_idx = (id - ACT_PG_ACCENT_BASE) as usize;
            }
            id if (ACT_PG_SURFACE_BASE..ACT_PG_SURFACE_BASE + 3).contains(&id) => {
                self.playground.surface_idx = (id - ACT_PG_SURFACE_BASE) as usize;
            }
            id if (ACT_PG_VIEWPORT_BASE..ACT_PG_VIEWPORT_BASE + 3).contains(&id) => {
                self.playground.viewport_idx = (id - ACT_PG_VIEWPORT_BASE) as usize;
            }
            ACT_PG_COPY => {
                let code = self.playground.code.borrow().clone();
                copy_to_clipboard(&code);
                self.playground.copied = Some(code);
            }
            ACT_PG_RESET => {
                self.playground = PlaygroundState {
                    round: self.playground.round.wrapping_add(1),
                    viewport_idx: self.playground.viewport_idx,
                    ..PlaygroundState::default()
                };
            }
            _ => return false,
        }
        true
    }

    fn build_playground_theme(&self) -> EayTheme {
        let pg = &self.playground;
        if pg.radius_idx == 0 && pg.accent_idx == 0 {
            return self.theme;
        }
        let mut builder = self.theme.to_builder();
        if let Some(px) = PG_RADIUS_OPTIONS[pg.radius_idx].1 {
            builder = builder.radius(RadiusScale::from_base(px));
        }
        if let Some((accent, on_accent)) = PG_ACCENT_OPTIONS[pg.accent_idx].1 {
            builder = builder
                .accent_hex(accent)
                .color_hex(ColorRole::OnAccent, on_accent)
                .color_hex(ColorRole::FocusRing, accent);
        }
        builder.build().unwrap_or(self.theme)
    }

    /// The code for the component as it is set now, with the theme when that was changed too.
    fn playground_code(&self, component: &str) -> String {
        let pg = &self.playground;
        let mut theme = String::new();
        if let Some(px) = PG_RADIUS_OPTIONS[pg.radius_idx].1 {
            theme.push_str(&format!("    .radius(RadiusScale::from_base({px:?}))\n"));
        }
        if let Some((accent, on_accent)) = PG_ACCENT_OPTIONS[pg.accent_idx].1 {
            theme.push_str(&format!(
                "    .accent_hex(\"{accent}\")\n    .color_hex(ColorRole::OnAccent, \"{on_accent}\")\n    .color_hex(ColorRole::FocusRing, \"{accent}\")\n"
            ));
        }
        if !theme.is_empty() {
            theme = format!("let theme = &theme\n    .to_builder()\n{theme}    .build()?;\n\n");
        }
        format!("use eayui::prelude::*;\n\n{theme}{component}\n")
    }

    /// Renders a compact Desktop / Tablet / Mobile viewport toggle strip with icons.
    pub(crate) fn render_viewport_switcher(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let vp_idx = self.playground.viewport_idx.min(2);
        let btns: Vec<NodeId> = PG_VIEWPORT_OPTIONS
            .iter()
            .enumerate()
            .map(|(i, &(lbl, _, _, icon))| {
                Button::new(lbl)
                    .leading_icon(icon)
                    .variant(if vp_idx == i {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::Demo(crate::DemoMsg::Pg(
                        crate::PgMsg::Viewport(i),
                    )))
                    .build(arena, t)
            })
            .collect();
        div()
            .row()
            .items_center()
            .gap(2.0)
            .p(2.0)
            .bg(t.colors.surface)
            .border(1.0, t.colors.border)
            .rounded(t.radius.md)
            .children(btns)
            .build(arena)
    }

    /// Builds and wraps a component preview inside the active Desktop / Tablet / Mobile
    /// viewport frame, temporarily overriding `arena.viewport_width` so `Breakpoint`
    /// and `Responsive<T>` queries reflow accurately inside the stage.
    pub(crate) fn render_stage_viewport(
        &self,
        arena: &mut UiArena,
        stage_theme: &EayTheme,
        build_inner: impl FnOnce(&mut UiArena) -> NodeId,
    ) -> NodeId {
        let vp_idx = self.playground.viewport_idx.min(2);
        let (lbl, max_w_opt, dim_lbl, icon) = PG_VIEWPORT_OPTIONS[vp_idx];
        let Some(max_w) = max_w_opt else {
            return build_inner(arena);
        };
        let bp = Breakpoint::from_width(max_w);
        let bp_lbl = match bp {
            Breakpoint::Xs => "Xs",
            Breakpoint::Sm => "Sm",
            Breakpoint::Md => "Md",
            Breakpoint::Lg => "Lg",
            Breakpoint::Xl => "Xl",
        };
        let inner = arena.with_viewport_width(max_w, build_inner);
        let dev_icon = eayui_components::Icon::new(icon)
            .size(12.0)
            .color(stage_theme.colors.accent)
            .build(arena, stage_theme);
        let frame_left = div()
            .row()
            .items_center()
            .gap(6.0)
            .children([
                dev_icon,
                text_medium(
                    arena,
                    format!("{lbl} Preview"),
                    stage_theme.colors.text_secondary,
                    11.0,
                ),
            ])
            .build(arena);
        let frame_right = div()
            .row()
            .items_center()
            .gap(6.0)
            .children([
                Badge::new(format!("Breakpoint::{bp_lbl}"))
                    .tone(BadgeTone::Accent)
                    .build(arena, stage_theme),
                Badge::new(dim_lbl)
                    .tone(BadgeTone::Neutral)
                    .build(arena, stage_theme),
            ])
            .build(arena);
        let frame_bar = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(10.0)
            .py(6.0)
            .bg(stage_theme.colors.elevated)
            .children([frame_left, frame_right])
            .build(arena);
        let sep = Separator::horizontal().build(arena, stage_theme);
        let body = div()
            .col()
            .w_full()
            .items_center()
            .justify_center()
            .p(stage_theme.space.md)
            .child(inner)
            .build(arena);
        div()
            .col()
            .w_full()
            .max_w(max_w)
            .clip()
            .bg(stage_theme.colors.canvas)
            .border(1.5, stage_theme.colors.border_strong)
            .rounded(stage_theme.radius.lg)
            .children([frame_bar, sep, body])
            .build(arena)
    }

    /// The Playground tab: the component on a stage, its settings beside it and the code below.
    pub(crate) fn render_playground_panel(&self, arena: &mut UiArena, id: ComponentId) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let pg = &self.playground;
        let pg_theme = self.build_playground_theme();

        let mut played = None;
        let framed = self.render_stage_viewport(arena, &pg_theme, |arena| {
            let Played { node, knobs, code } = play::render(arena, &pg_theme, id, pg);
            played = Some((knobs, code));
            node
        });
        let (knobs, code) = played.unwrap_or_default();
        let code = self.playground_code(&code);
        pg.code.replace(code.clone());
        let copied = pg.copied.as_ref() == Some(&code);

        let stage_bg = match pg.surface_idx {
            1 => pg_theme.colors.surface,
            2 => pg_theme.colors.elevated,
            _ => pg_theme.colors.canvas,
        };
        let stage = div()
            .row()
            .min_h(320.0)
            .items_center()
            .justify_center()
            .p(t.space.lg)
            .clip()
            .bg(stage_bg)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .child(framed);

        let reset = Button::new("Reset")
            .leading_icon(IconKind::RotateCcw)
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Xs)
            .on_click(pg_msg(PgMsg::Reset))
            .build(arena, t);
        let heading = |arena: &mut UiArena, label: &str| {
            text_semibold(arena, label, c.text, t.type_scale.small)
        };
        let title = heading(arena, "Settings");
        let head = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([title, reset])
            .build(arena);
        let mut rows = vec![head];
        // Switches go last: they are small and read better together.
        let (flags, others): (Vec<_>, Vec<_>) = knobs
            .iter()
            .partition(|knob| matches!(knob.control, Control::Flag(_)));
        rows.extend(
            others
                .into_iter()
                .chain(flags)
                .map(|k| view::knob(arena, t, k)),
        );
        rows.push(Separator::horizontal().build(arena, t));
        rows.push(heading(arena, "Theme"));
        type Make = fn(usize) -> PgMsg;
        let theme_rows: [(&str, Vec<&str>, usize, Make); 3] = [
            (
                "Radius",
                PG_RADIUS_OPTIONS.map(|o| o.0).to_vec(),
                pg.radius_idx,
                PgMsg::Radius,
            ),
            (
                "Accent",
                PG_ACCENT_OPTIONS.map(|o| o.0).to_vec(),
                pg.accent_idx,
                PgMsg::Accent,
            ),
            (
                "Surface",
                PG_SURFACE_OPTIONS.to_vec(),
                pg.surface_idx,
                PgMsg::Surface,
            ),
        ];
        for (name, labels, chosen, make) in theme_rows {
            let buttons = view::choices(arena, t, labels, chosen, |i| pg_msg(make(i)).into());
            rows.push(view::row(arena, t, name, "", buttons));
        }
        let panel = div()
            .col()
            .shrink_0()
            .gap(14.0)
            .p(16.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children(rows);

        let listing = crate::source::Listing {
            full: code,
            ..Default::default()
        };
        let code_card = self.render_source_card(
            arena,
            0x3000 + id as u64,
            "playground.rs",
            &listing,
            pg_msg(PgMsg::Copy),
            copied,
        );
        let stage = stage.w_full().build(arena);
        if arena.viewport_width < WIDE {
            let panel = panel.w_full().build(arena);
            return div()
                .col()
                .w_full()
                .gap(t.space.md)
                .children([stage, panel, code_card])
                .build(arena);
        }
        let main = div()
            .col()
            .grow(1.0)
            .basis_0()
            .min_w(0.0)
            .gap(t.space.md)
            .children([stage, code_card])
            .build(arena);
        let panel = panel.w(PANEL_W).build(arena);
        div()
            .row()
            .w_full()
            .items_start()
            .gap(t.space.md)
            .children([main, panel])
            .build(arena)
    }
}

fn pg_msg(msg: PgMsg) -> crate::Msg {
    crate::Msg::Demo(crate::DemoMsg::Pg(msg))
}
