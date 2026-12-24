//! A window that shows the desktop behind it.
//!
//! ```bash
//! cargo run -p eayui-glass-window             # clear
//! cargo run -p eayui-glass-window -- acrylic  # blurred by the system
//! cargo run -p eayui-glass-window -- mica     # the standard system material
//! cargo run -p eayui-glass-window -- opaque   # the same window without transparency
//! ```

use eayui_components::{Card, ui};
use eayui_core::{
    EayApp, EayTheme, NodeId, Result, SystemGlass, UiArena, WindowConfig, WindowLevel, div, run_app,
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
            .click_through(
                if std::env::var("EAYUI_PROBE").as_deref() == Ok("through") {
                    eayui_core::ClickThrough::On
                } else {
                    eayui_core::ClickThrough::Off
                },
            )
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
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
            "acrylic" => page.system_glass(SystemGlass::CLEAR),
            "mica" => page.system_glass(SystemGlass::REGULAR),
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
