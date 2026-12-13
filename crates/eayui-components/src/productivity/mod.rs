//! High-leverage app widgets: numeric/time inputs, images, progress rings,
//! desktop chrome, and dev-tool views.

mod circular_progress;
mod desktop;
mod dev_views;
mod image_widget;
mod number_input;
mod time_picker;

pub use circular_progress::{
    CircularProgress, CircularProgressStyle, ResolvedCircularProgressStyle,
    resolve_circular_progress_style,
};
pub use desktop::{
    CopyButton, CopyButtonStyle, PropertyInspector, PropertyInspectorStyle,
    ResolvedCopyButtonStyle, ResolvedPropertyInspectorStyle, ResolvedSplitButtonStyle,
    ResolvedStatusBarStyle, SplitButton, SplitButtonStyle, SplitItem, StatusBar, StatusBarStyle,
    resolve_copy_button_style, resolve_property_inspector_style, resolve_split_button_style,
    resolve_status_bar_style,
};
pub use dev_views::{
    DiffKind, DiffViewer, DiffViewerStyle, LogLevel, LogLine, LogViewer, LogViewerStyle, Notice,
    NotificationCenter, NotificationCenterStyle, ResolvedDiffViewerStyle, ResolvedLogViewerStyle,
    ResolvedNotificationCenterStyle, line_diff, resolve_diff_viewer_style,
    resolve_log_viewer_style, resolve_notification_center_style,
};
pub use image_widget::{Image, ImagePhase, ImageStyle, ResolvedImageStyle, resolve_image_style};
pub use number_input::{
    NumberInput, NumberInputStyle, ResolvedNumberInputStyle, clamp_number, format_number,
    parse_number, resolve_number_input_style,
};
pub use time_picker::{
    ResolvedTimePickerStyle, TimePicker, TimePickerStyle, format_time, resolve_time_picker_style,
    step_clock,
};
