//! Minimal single-file `eayui` counter app written with `ui!` and `BoxDecoration`.
//!
//! ```bash
//! cargo run -p eayui-counter
//! ```

use eayui_components::{
    Badge, BadgeTone, BorderRadius, BoxDecoration, BoxShadow, Button, ButtonVariant, Card,
    ControlSize, Gradient, ui,
};
use eayui_core::{
    EayApp, EayTheme, Message, NodeId, Result, Rgba, UiArena, WindowConfig, WindowIcon, run_app,
};

/// Everything that can happen in this app.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Msg {
    Increment,
    Decrement,
    Reset,
    ToggleTheme,
}

impl Message for Msg {}

struct CounterApp {
    count: i32,
    dark: bool,
    theme: EayTheme,
}

impl CounterApp {
    fn new() -> Self {
        Self {
            count: 0,
            dark: true,
            theme: EayTheme::dark(),
        }
    }
}

impl EayApp for CounterApp {
    type Msg = Msg;

    fn title(&self) -> &str {
        "eayui — Counter"
    }

    fn window(&self) -> WindowConfig {
        let mut cfg = WindowConfig::new()
            .size(640.0, 520.0)
            .min_size(420.0, 380.0);
        if let Some(icon) = counter_icon() {
            cfg = cfg.icon(icon);
        }
        cfg
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    // Kept across restarts by `cargo xtask dev eayui-counter`.
    fn save_state(&self) -> Option<String> {
        Some(format!("{} {}", self.count, self.dark))
    }

    fn restore_state(&mut self, state: &str) {
        let mut parts = state.split(' ');
        if let Some(count) = parts.next().and_then(|p| p.parse().ok()) {
            self.count = count;
        }
        if parts.next().and_then(|p| p.parse().ok()) == Some(!self.dark) {
            self.update(Msg::ToggleTheme);
        }
    }

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Increment => self.count += 1,
            Msg::Decrement => self.count -= 1,
            Msg::Reset => self.count = 0,
            Msg::ToggleTheme => {
                self.dark = !self.dark;
                self.theme = if self.dark {
                    EayTheme::dark()
                } else {
                    EayTheme::light()
                };
            }
        }
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let t = theme;
        let c = &t.colors;
        let tone = if self.count > 0 {
            BadgeTone::Success
        } else if self.count < 0 {
            BadgeTone::Danger
        } else {
            BadgeTone::Neutral
        };
        let cta_deco = BoxDecoration::new()
            .gradient(Gradient::linear(
                125.0,
                Rgba::rgba8(14, 165, 233, 255),
                Rgba::rgba8(99, 102, 241, 255),
            ))
            .border_radius(BorderRadius::all(t.radius.md))
            .shadow(BoxShadow::new(
                0.0,
                8.0,
                20.0,
                -4.0,
                Rgba::rgba8(99, 102, 241, 110),
            ));

        ui!(arena, t =>
            Column(
                w_full,
                h_full,
                items_center,
                justify_center,
                p: t.space.xl,
                bg: c.canvas,
                children: [
                    Card(
                        "GPU Counter",
                        subtitle: "Pure Rust wgpu SDF · 0% idle CPU",
                        action: Badge(format!("Count: {}", self.count), tone: tone),
                        width: 380.0,
                        children: [
                            Text(
                                format!("{}", self.count),
                                size: 42.0,
                                weight: Bold,
                                color: c.text,
                            ),
                            Row(
                                gap: t.space.sm,
                                items_center,
                                children: [
                                    Button(
                                        "+ Increment",
                                        variant: ButtonVariant::Primary,
                                        decoration: cta_deco,
                                        on_click: Msg::Increment,
                                    ),
                                    Button(
                                        "-1",
                                        variant: ButtonVariant::Secondary,
                                        on_click: Msg::Decrement,
                                    ),
                                    Button(
                                        "Reset",
                                        variant: ButtonVariant::Ghost,
                                        on_click: Msg::Reset,
                                    ),
                                ],
                            ),
                            Row(
                                w_full,
                                justify_between,
                                items_center,
                                children: [
                                    Text(
                                        if self.dark { "Dark monochrome" } else { "Light monochrome" },
                                        color: c.text_muted,
                                        size: t.type_scale.caption,
                                    ),
                                    Button(
                                        if self.dark { "Light mode" } else { "Dark mode" },
                                        variant: ButtonVariant::Outline,
                                        size: ControlSize::Sm,
                                        on_click: Msg::ToggleTheme,
                                    ),
                                ],
                            ),
                        ],
                    ),
                ],
            )
        )
    }
}

fn main() -> Result<()> {
    run_app(CounterApp::new())
}

/// Builds a simple 16×16 indigo-to-violet RGBA8 window icon.
fn counter_icon() -> Option<WindowIcon> {
    let (w, h) = (16u32, 16u32);
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let r = (99 + (x * 4) as u8).min(255);
            let g = (102 - (y * 2) as u8).max(40);
            rgba.extend_from_slice(&[r, g, 241, 255]);
        }
    }
    WindowIcon::from_rgba(rgba, w, h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_survives_a_restart_and_unknown_state_is_ignored() {
        let mut app = CounterApp::new();
        app.count = -4;
        app.update(Msg::ToggleTheme);
        let mut next = CounterApp::new();
        next.restore_state(&app.save_state().expect("state"));
        assert_eq!((next.count, next.dark), (-4, false));
        // Written by an older version that kept only the count, then by something else.
        next.restore_state("12");
        next.restore_state("not a state");
        assert_eq!((next.count, next.dark), (12, false));
    }
}
