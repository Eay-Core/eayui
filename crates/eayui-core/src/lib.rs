#![deny(missing_docs)]

//! Core GPU UI engine, layout solver, text shaper, and design tokens for `eayui`.

/// Window lifecycle, wgpu surface/pipeline management, and pointer/keyboard event loop.
pub mod app;
/// Per-frame inspection data for developer tools.
#[cfg(feature = "devtools")]
pub mod devtools;
/// Arena-allocated UI element tree, Flexbox builders, and hit-testing.
pub mod element;
/// Typed error hierarchy (`EayError`) and `Result` alias.
pub mod error;
/// Headless offscreen GPU renderer and pixel-diff utilities for regression tests.
#[cfg(not(target_arch = "wasm32"))]
pub mod headless;
/// Taffy Flexbox layout integration and text intrinsic sizing.
pub mod layout;
mod layout_retain;
mod layout_style;
/// Monochrome design tokens, WCAG contrast helpers, and theme builders.
pub mod locale;
/// Easing curves, spring presets, and tweens for motion & transitions.
pub mod motion;
/// Instanced SDF rectangle and glyph draw-list collection.
pub mod renderer;
/// CPU draw-list fingerprints for visual regression tests.
pub mod snapshot;
/// `cosmic-text` glyph shaping and `R8Unorm` shelf-packed GPU texture atlas.
pub mod text;
pub mod theme;

#[cfg(target_os = "android")]
pub use app::run_android_app;
#[cfg(target_arch = "wasm32")]
pub use app::spawn_local;
pub use app::{
    AppHandle, AppPhase, ClickThrough, ClipboardContent, ClipboardData, ClipboardError,
    ClipboardFormat, DEFAULT_WINDOW_HEIGHT, DEFAULT_WINDOW_WIDTH, DroppedFile, EayApp,
    FileDialogKind, FileDialogRequest, FileDialogResult, FileFilter, InputEvent, InputOutcome,
    Monitor, Panicked, PointerButton, Task, TestHarness, TouchPhaseKind, UiContext, WindowChange,
    WindowConfig, WindowIcon, WindowKey, WindowLevel, run_app, spawn,
};
#[doc(hidden)]
pub use element::debug_tag;
pub use element::{
    AUTO_ACTION, AccessRequest, AccessRole, AccessSort, Accessible, Action, ActionId, AdjustSpec,
    Align, AutoSet, BorderRadius, BorderSides, BorderStyle, BoxDecoration, BoxShadow, BoxStyle,
    Breakpoint, Canvas, CanvasPainter, CursorStyle, DRAG_SLOP, DecorateNode, DecoratedBox,
    DecorationImage, DivBuilder, DragOut, DragOutcome, DragSession, DropEvent, EdgeInsets,
    FillRule, FlexDir, FocusGridSpec, FocusGroupStep, FocusNav, FontFamily, FontWeight, GpuShape,
    Gradient, GradientStop, GridPlacement, GridTrack, ImageData, ImageDecodeError, ImageFit,
    ImageId, ImageRegistry, Justify, LineCap, LineJoin, LiquidGlass, Message, NodeId, Outline,
    PathBuilder, PressSlide, REPEAT_INITIAL_DELAY_SECS, REPEAT_INTERVAL_SECS, Rect, Responsive,
    ScrollId, Shortcut, SpinBinding, StrokeStyle, SystemGlass, TextEdit, TurnSpec, UiArena,
    UiMount, UiNode, VectorPath, WIDGET_STATE_IDLE_SECS, auto_drag_action, auto_field_action,
    auto_field_of, auto_set_action, auto_step_action, auto_toggle_action, decode_rgba8,
    decode_svg_rgba8, decorate_node, div, drag_layout_key, indexed, is_message_id,
    is_primary_modifier, message_id, rich_text, rubber_band, shortcut_ascii_key, step_spring, text,
    text_bold, text_cut, text_layout, text_medium, text_mono, text_no_wrap, text_selectable,
    text_semibold, text_style, text_weighted, text_with_family,
};
pub use error::{EayError, Result};
pub use locale::{ByteUnits, DateOrder, Locale, UiDirection, UiStrings};
pub use motion::{Easing, Spring, Tween};
pub use snapshot::draw_list_fingerprint;
pub use text::{FontRegistry, TextAlign, TextCut, TextLayout, TextSpan};
pub use theme::{
    BaseColor, ColorRole, ColorTokens, Density, EayTheme, EayThemeBuilder, FontTokens, MotionScale,
    NamedTheme, RadiusScale, Rgba, ShadowScale, SpaceScale, ThemeMode, TypeScale,
};
pub use winit::keyboard::{ModifiersState, NamedKey};
