//! High-leverage app widgets: numeric/time inputs, images, progress rings,
//! desktop chrome, and dev-tool views.

mod circular_progress;
mod desktop;
mod dev_views;
mod image_fallbacks;
mod image_lightbox;
mod image_source;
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
pub use image_lightbox::{
    IMAGE_LIGHTBOX_MAX_ZOOM, IMAGE_LIGHTBOX_MIN_ZOOM, IMAGE_LIGHTBOX_Z_INDEX, ImageLightbox,
    clamp_zoom,
};
pub use image_source::{
    ImageCache, ImageCachePolicy, ImageCacheStats, ImageCacheStatus, ImageError, ImageLoadProgress,
    ImageLoadingPreset, ImageSource, image_id_for_bytes, image_id_for_key,
};
pub use image_widget::{
    Image, ImagePhase, ImageShape, ImageStyle, ResolvedImageStyle, resolve_image_style,
};
pub use number_input::{
    NumberInput, NumberInputStyle, NumberSeparators, ResolvedNumberInputStyle, clamp_number,
    format_number, format_number_with, parse_number, parse_number_with, resolve_number_input_style,
};
pub use time_picker::{
    ResolvedTimePickerStyle, TimePicker, TimePickerStyle, format_time, parse_time,
    resolve_time_picker_style, snap_minute, step_clock,
};
