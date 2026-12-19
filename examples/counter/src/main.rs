//! Minimal single-file `eayui` counter app written with `ui!` and `BoxDecoration`.
//!
//! ```bash
//! cargo run -p eayui-counter
//! ```

use eayui_components::{
    Badge, BadgeTone, BorderRadius, BoxDecoration, BoxShadow, Button, ButtonVariant, Card,
    ControlSize, Gradient, ui,
};
use eayui_core::{ActionId, EayApp, EayTheme, NodeId, Result, Rgba, UiArena, run_app};

const ACT_INCREMENT: ActionId = 1;
const ACT_DECREMENT: ActionId = 2;
const ACT_RESET: ActionId = 3;
const ACT_TOGGLE_THEME: ActionId = 4;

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
    type Msg = ();

    fn title(&self) -> &str {
        "eayui — Counter"
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn on_action(&mut self, action_id: ActionId) {
        match action_id {
            ACT_INCREMENT => self.count += 1,
            ACT_DECREMENT => self.count -= 1,
            ACT_RESET => self.count = 0,
            ACT_TOGGLE_THEME => {
                self.dark = !self.dark;
                self.theme = if self.dark {
                    EayTheme::dark()
                } else {
                    EayTheme::light()
                };
            }
            _ => {}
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
                                        on_click: ACT_INCREMENT,
                                    ),
                                    Button(
                                        "-1",
                                        variant: ButtonVariant::Secondary,
                                        on_click: ACT_DECREMENT,
                                    ),
                                    Button(
                                        "Reset",
                                        variant: ButtonVariant::Ghost,
                                        on_click: ACT_RESET,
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
                                        on_click: ACT_TOGGLE_THEME,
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
