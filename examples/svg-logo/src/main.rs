//! Displays an embedded SVG logo through `Image::svg` with live resize controls
//! and an invalid-SVG toggle demonstrating the built-in image error state.
//!
//! ```bash
//! cargo run -p eayui-svg-logo
//! ```

use eayui_components::{Button, ButtonVariant, Image, ui};
use eayui_core::{EayApp, EayTheme, Message, NodeId, Result, UiArena, run_app};

const EAY_LOGO_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 120">
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#38BDF8"/>
      <stop offset="50%" stop-color="#6366F1"/>
      <stop offset="100%" stop-color="#EC4899"/>
    </linearGradient>
  </defs>
  <rect x="6" y="6" width="108" height="108" rx="26" fill="url(#bg)"/>
  <circle cx="60" cy="60" r="34" fill="none" stroke="#FFFFFF" stroke-width="6" opacity="0.92"/>
  <path d="M44 62 L56 74 L78 46" fill="none" stroke="#FFFFFF" stroke-width="7" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"##;

#[derive(Clone, PartialEq, Eq, Hash)]
enum Msg {
    StepSize(i32),
    ToggleInvalid,
}

impl Message for Msg {}

struct SvgLogoApp {
    size: i32,
    show_invalid: bool,
    theme: EayTheme,
}

impl SvgLogoApp {
    fn new() -> Self {
        Self {
            size: 144,
            show_invalid: false,
            theme: EayTheme::dark(),
        }
    }
}

impl EayApp for SvgLogoApp {
    type Msg = Msg;

    fn title(&self) -> &str {
        "eayui — SVG Logo"
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::StepSize(delta) => self.size = (self.size + delta).clamp(48, 256),
            Msg::ToggleInvalid => self.show_invalid = !self.show_invalid,
        }
    }

    fn view(&self, arena: &mut UiArena, t: &EayTheme) -> NodeId {
        let bytes: &[u8] = if self.show_invalid {
            b"<svg><broken"
        } else {
            EAY_LOGO_SVG
        };
        let s = self.size as f32;
        let label = if self.show_invalid {
            "Showing invalid SVG (error state)".to_string()
        } else {
            format!("SVG logo at {}x{} logical px", self.size, self.size)
        };
        let logo = Image::svg(bytes)
            .size(s, s)
            .bordered(false)
            .alt("eayui logo")
            .build(arena, t);
        let smaller = Button::new("-")
            .variant(ButtonVariant::Outline)
            .on_click(Msg::StepSize(-32))
            .build(arena, t);
        let bigger = Button::new("+")
            .variant(ButtonVariant::Primary)
            .on_click(Msg::StepSize(32))
            .build(arena, t);
        let toggle = Button::new(if self.show_invalid {
            "Show valid SVG"
        } else {
            "Test invalid SVG"
        })
        .variant(ButtonVariant::Ghost)
        .on_click(Msg::ToggleInvalid)
        .build(arena, t);

        ui!(arena, t =>
            Column(
                w_full,
                h_full,
                bg: t.colors.canvas,
                items_center,
                justify_center,
                gap: t.space.md,
                children: [
                    logo,
                    Text(label, color: t.colors.text_muted),
                    Row(gap: t.space.sm, items_center, children: [smaller, bigger, toggle]),
                ],
            )
        )
    }
}

fn main() -> Result<()> {
    run_app(SvgLogoApp::new())
}
