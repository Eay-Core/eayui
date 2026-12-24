//! A window that shows the desktop behind it.
//!
//! ```bash
//! cargo run -p eayui-glass-window            # clear
//! cargo run -p eayui-glass-window -- glass   # the system's glass behind the whole window
//! cargo run -p eayui-glass-window -- panel   # behind a rounded panel that grows
//! cargo run -p eayui-glass-window -- opaque  # the same window without transparency
//! ```

use eayui_components::{Card, ui};
use eayui_core::{
    BorderRadius, Easing, EayApp, EayTheme, NodeId, Result, SystemGlass, UiArena, WindowConfig,
    WindowLevel, div, run_app,
};

struct GlassApp {
    mode: String,
    theme: EayTheme,
}

impl EayApp for GlassApp {
    type Msg = ();

    fn title(&self) -> &str {
        "eayui glass window"
    }

    fn window(&self) -> WindowConfig {
        WindowConfig::new()
            .size(480.0, 320.0)
            .position(200.0, 200.0)
            .decorations(false)
            .level(WindowLevel::AlwaysOnTop)
            .transparent(self.mode != "opaque")
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        if self.mode == "panel" {
            let grown = arena.animate_tween_from(1, 0.0, 1.0, 6.0, Easing::Linear);
            let panel = div()
                .w(100.0 + 300.0 * grown)
                .h(40.0 + 200.0 * grown)
                .rounded_corners(BorderRadius::bottom(20.0 + 20.0 * grown))
                .system_glass(SystemGlass::CLEAR)
                .build(arena);
            return div()
                .w_full()
                .h_full()
                .items_start()
                .justify_center()
                .child(panel)
                .build(arena);
        }
        let card = ui!(arena, theme =>
            Card(
                "Glass window",
                subtitle: "The desktop is behind this card",
                width: 280.0,
                child: Text(self.mode.as_str(), color: theme.colors.text_muted),
            )
        );
        let page = div().w_full().h_full().items_center().justify_center();
        let page = match self.mode.as_str() {
            "glass" => page.system_glass(SystemGlass::REGULAR),
            _ => page,
        };
        page.child(card).build(arena)
    }
}

fn main() -> Result<()> {
    let mut theme = EayTheme::dark();
    theme.colors.canvas = theme.colors.canvas.with_alpha(0.0);
    run_app(GlassApp {
        mode: std::env::args().nth(1).unwrap_or_else(|| "clear".into()),
        theme,
    })
}
