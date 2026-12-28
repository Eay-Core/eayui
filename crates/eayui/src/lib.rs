//! `eayui` — Pure Rust GPU-accelerated UI framework and design system for native
//! desktop (Metal / Vulkan / DX12) and WebAssembly (WebGPU / WebGL2).
//!
//! This umbrella crate re-exports [`core`] (`eayui-core`), [`components`]
//! (`eayui-components`), and the declarative `ui!` macro from a single dependency:
//!
//! ```toml
//! [dependencies]
//! eayui = "0.14"
//! ```
//!
//! Import the most commonly used engine types and widgets through [`prelude`]:
//!
//! ```rust,no_run
//! use eayui::prelude::*;
//!
//! struct HelloApp {
//!     theme: EayTheme,
//! }
//!
//! impl EayApp for HelloApp {
//!     type Msg = ();
//!
//!     fn title(&self) -> &str { "Hello eayui" }
//!     fn theme(&self) -> &EayTheme { &self.theme }
//!
//!     fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
//!         ui!(arena, theme =>
//!             Column(
//!                 w_full,
//!                 h_full,
//!                 items_center,
//!                 justify_center,
//!                 bg: theme.colors.canvas,
//!                 children: [
//!                     Card(
//!                         "Hello from eayui",
//!                         subtitle: "Pure Rust GPU SDF rendering",
//!                         children: [
//!                             Button("Get Started", variant: ButtonVariant::Primary),
//!                         ],
//!                     ),
//!                 ],
//!             )
//!         )
//!     }
//! }
//!
//! fn main() -> Result<()> {
//!     run_app(HelloApp { theme: EayTheme::dark() })
//! }
//! ```
//!
//! ## Feature Flags
//! - `components` *(default)*: includes the full `eayui-components` widget & viz library.
//! - `macros` *(default)*: re-exports the Flutter-style `ui!` macro.
//! - `devtools`: records an `InspectSnapshot` of every frame (timings, draw counts, node tree).
//! - `dev-state`: keeps the app's state across restarts during development.
//! - `theme-file`: enables TOML theme loading via `EayTheme::from_toml_str`.

#![deny(missing_docs)]

/// Low-level GPU UI engine (`eayui-core`).
pub use eayui_core as core;

/// Smooth rounded-corner GPU SDF icon library (`eayui-icons`).
pub use eayui_icons as icons;

/// Themed widget & chart library (`eayui-components`).
#[cfg(feature = "components")]
pub use eayui_components as components;

#[cfg(feature = "components")]
pub use eayui_components::*;
pub use eayui_core::motion;
pub use eayui_core::*;
#[cfg(not(feature = "components"))]
pub use eayui_icons::{Icon, IconCategory, IconKind, IconStyle};

/// Builds a widget tree and returns its root `NodeId`.
///
/// Works with only `eayui` in `Cargo.toml` — no direct `eayui-core` dependency is needed.
/// See [`components::ui`] for the full grammar.
#[cfg(feature = "macros")]
#[macro_export]
macro_rules! ui {
    ($($tt:tt)*) => {
        $crate::components::__ui_in!($crate::core; $($tt)*)
    };
}

/// Common imports for building `eayui` applications.
pub mod prelude {
    #[cfg(feature = "macros")]
    pub use crate::ui;
    #[cfg(feature = "components")]
    pub use eayui_components::*;
    pub use eayui_core::{
        Action, ActionId, Align, AppHandle, AppPhase, BorderRadius, BorderSides, BorderStyle,
        BoxDecoration, BoxShadow, ClickThrough, ColorRole, DecorateNode, DecoratedBox,
        DecorationImage, Density, DivBuilder, DropEvent, DroppedFile, Easing, EayApp, EayError,
        EayTheme, EdgeInsets, FlexDir, FocusGroupStep, FocusNav, FontFamily, FontRegistry,
        FontWeight, Gradient, GradientStop, ImageData, ImageFit, ImageId, Justify, Message,
        Monitor, NamedTheme, NodeId, Outline, RadiusScale, Rect, Result, Rgba, ScrollId, Spring,
        ThemeMode, UiArena, UiContext, UiMount, WindowConfig, WindowIcon, WindowKey, WindowLevel,
        div, indexed, message_id, run_app, spawn, text, text_bold, text_medium, text_mono,
        text_semibold,
    };
    #[cfg(not(feature = "components"))]
    pub use eayui_icons::{Icon, IconCategory, IconKind, IconStyle};
}

#[cfg(test)]
mod tests {
    use super::prelude::*;

    #[test]
    fn umbrella_prelude_should_mount_core_and_components() {
        let mut arena = UiArena::default();
        let theme = EayTheme::dark();
        let root = div().col().w(200.0).build(&mut arena);
        assert!(root < arena.nodes.len());

        #[cfg(feature = "macros")]
        {
            let node = ui!(&mut arena, &theme =>
                Column(
                    gap: theme.space.sm,
                    children: [
                        Badge("eayui", tone: BadgeTone::Accent),
                        Button("OK", variant: ButtonVariant::Primary),
                    ],
                )
            );
            assert!(node < arena.nodes.len());
        }
    }
}
