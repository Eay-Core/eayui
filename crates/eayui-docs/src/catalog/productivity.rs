//! Catalog specs for the productivity pack (numeric, time, image, desktop, dev-tools).

use super::{Category, ComponentDoc, ComponentId};

const PROPS: &[(&str, &str, &str)] = &[
    ("style", "FooStyle", "Optional colour overrides"),
    ("build", "(arena, theme) -> NodeId", "Mounts the widget"),
];

pub(super) const DOCS: &[ComponentDoc] = &[
    doc(
        ComponentId::RangeSlider,
        "range-slider",
        "RangeSlider",
        Category::FormControls,
        "Dual-thumb min/max slider.",
        "use eayui_components::RangeSlider;",
        "RangeSlider::new(20.0, 80.0, 0.0, 100.0)\n    .on_slide(ACT_SLIDE)\n    .label(\"Price\")\n    .build(arena, theme)",
    ),
    doc(
        ComponentId::NumberInput,
        "number-input",
        "NumberInput",
        Category::FormControls,
        "Numeric field with prefix/suffix, grouping, and step buttons. `NumberInput::currency` is the $ preset.",
        "use eayui_components::{NumberInput, format_number, parse_number, clamp_number};",
        "NumberInput::currency(1250.0)\n    .on_increment(ACT_INC)\n    .on_decrement(ACT_DEC)\n    .build(arena, theme)",
    ),
    doc(
        ComponentId::TimePicker,
        "time-picker",
        "TimePicker",
        Category::FormControls,
        "Hour/minute stepper with optional 12-hour AM/PM.",
        "use eayui_components::{TimePicker, format_time, step_clock};",
        "TimePicker::new(15, 30).hour_12(true).on_toggle_period(ACT_AMPM).build(arena, theme)",
    ),
    ComponentDoc {
        id: ComponentId::Image,
        slug: "image",
        name: "Image",
        category: Category::DataDisplay,
        summary: "Flutter-inspired GPU image widget: Image::network, Image::cached_network, Image::asset, Image::memory, Image::file, LRU ImageCache, custom loading_builder/error_builder/frame_builder, LQIP placeholders, captions, and ImageLightbox.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Image, ImageCache, ImageCachePolicy, ImageError, ImageLightbox, ImageLoadProgress, ImageLoadingPreset, ImagePhase, ImageShape};",
        code_example: "Image::cached_network(\"https://cdn.eayui.dev/alpine-dusk.png\")\n    .width(320.0)\n    .aspect_ratio(16.0 / 9.0)\n    .fit(ImageFit::Cover)\n    .cache_policy(ImageCachePolicy::CacheFirst)\n    .placeholder(LQIP_ID)\n    .loading_builder(|arena, theme, progress| {\n        let pct = progress.and_then(|p| p.fraction()).unwrap_or(0.0);\n        CircularProgress::new(pct).size(44.0).build(arena, theme)\n    })\n    .error_builder(|arena, theme, err| {\n        // Custom error fallback with err.code_label() & Retry button\n        text(arena, err.summary(), theme.colors.danger, 12.0)\n    })\n    .on_retry(ACT_RETRY)\n    .zoomable(true)\n    .on_click(ACT_OPEN_LIGHTBOX)\n    .build(arena, theme)",
        props: &[
            (
                "network / cached_network",
                "url -> Image",
                "Remote HTTP image or cached network image with policy & TTL",
            ),
            (
                "asset / memory / file / new",
                "key / &[u8] / path / ImageId",
                "Bundled asset, runtime PNG/JPEG/WebP bytes, local file, or GPU texture",
            ),
            (
                "cache_key / cache_policy / ImageCache",
                "ImageCachePolicy / LRU",
                "CacheFirst, NetworkFirst, CacheOnly, NoStore + LRU eviction & telemetry",
            ),
            (
                "loading_builder / loading_widget",
                "FnOnce(..., Option<ImageLoadProgress>)",
                "Custom loading widget or closure receiving download progress",
            ),
            (
                "loading_preset / placeholder",
                "ImageLoadingPreset / ImageId",
                "Skeleton, Spinner, CircularProgress ring, or LQIP blurred placeholder",
            ),
            (
                "error_builder / error_widget / error",
                "FnOnce(..., &ImageError)",
                "Custom error handler receiving HttpStatus, Network, Decode, or AssetNotFound",
            ),
            (
                "frame_builder / on_retry / on_load",
                "FnOnce / ActionId",
                "Custom frame wrapper plus retry and load/error lifecycle hooks",
            ),
            (
                "fit / shape / aspect_ratio",
                "ImageFit / ImageShape / f32",
                "Cover/Contain/Fill, Rounded/Square/Circle/Pill, width-driven aspect",
            ),
            (
                "caption / caption_overlay / badge",
                "String / bool",
                "Gradient caption scrim or figcaption below, corner metadata badges",
            ),
            (
                "zoomable / ImageLightbox",
                "bool / struct",
                "Full-viewport modal with spring zoom, Contain/Cover, and gallery nav",
            ),
        ],
    },
    doc(
        ComponentId::CircularProgress,
        "circular-progress",
        "CircularProgress",
        Category::DataDisplay,
        "Determinate progress ring with a percent label.",
        "use eayui_components::CircularProgress;",
        "CircularProgress::new(0.64).size(56.0).build(arena, theme)",
    ),
    doc(
        ComponentId::StatusBar,
        "status-bar",
        "StatusBar",
        Category::Navigation,
        "Thin footer bar for branch, FPS, and status actions.",
        "use eayui_components::StatusBar;",
        "StatusBar::new().item(\"main\", None).trailing(\"60 FPS\", Some(ACT_FPS)).build(arena, theme)",
    ),
    doc(
        ComponentId::LogViewer,
        "log-viewer",
        "LogViewer",
        Category::DataDisplay,
        "Monospace log tail with level filter and search.",
        "use eayui_components::{LogViewer, LogLine, LogLevel};",
        "LogViewer::new([LogLine::new(LogLevel::Error, \"boom\")]).filter(LogLevel::Error).build(arena, theme)",
    ),
    doc(
        ComponentId::DiffViewer,
        "diff-viewer",
        "DiffViewer",
        Category::DataDisplay,
        "Unified diff rows. `line_diff` builds a simple line comparison.",
        "use eayui_components::{DiffViewer, line_diff};",
        "DiffViewer::new(line_diff(before, after)).build(arena, theme)",
    ),
    doc(
        ComponentId::SplitButton,
        "split-button",
        "SplitButton",
        Category::FormControls,
        "Primary action plus a chevron menu.",
        "use eayui_components::{SplitButton, SplitItem};",
        "SplitButton::new(\"Deploy\", ACT_DEPLOY).on_toggle(ACT_MENU).item(SplitItem::new(\"Prod\", ACT_PROD)).open(true).build(arena, theme)",
    ),
    doc(
        ComponentId::PropertyInspector,
        "property-inspector",
        "PropertyInspector",
        Category::LayoutViews,
        "Label/control rows for inspectors and settings.",
        "use eayui_components::PropertyInspector;",
        "PropertyInspector::new().row(\"Opacity\", slider).build(arena, theme)",
    ),
    doc(
        ComponentId::CopyButton,
        "copy-button",
        "CopyButton",
        Category::FormControls,
        "Copy button that shows a check while `copied` is set.",
        "use eayui_components::CopyButton;",
        "CopyButton::new(\"Copy\", ACT_COPY).copied(false).build(arena, theme)",
    ),
    doc(
        ComponentId::NotificationCenter,
        "notification-center",
        "NotificationCenter",
        Category::Overlays,
        "Persistent unread/read inbox beside ephemeral toasts.",
        "use eayui_components::{NotificationCenter, Notice};",
        "NotificationCenter::new([Notice::new(\"Build\", \"Ready\", true, ACT_OPEN)]).build(arena, theme)",
    ),
];

const fn doc(
    id: ComponentId,
    slug: &'static str,
    name: &'static str,
    category: Category,
    summary: &'static str,
    import_path: &'static str,
    code_example: &'static str,
) -> ComponentDoc {
    ComponentDoc {
        id,
        slug,
        name,
        category,
        summary,
        supports_control_matrix: false,
        import_path,
        code_example,
        props: PROPS,
    }
}
