//! Examples & Variants showcase for `/docs/components/image`:
//! 1. Flutter-style Image Sources (`network`, `cached_network`, `asset`, `memory`, `file`, `empty`)
//! 2. Cached Network & LRU Cache Policies (`CacheFirst`, `NetworkFirst`, `CacheOnly`, `NoStore`)
//! 3. Custom Loading Widgets & `loading_builder` (`Skeleton`, `Spinner`, `CircularProgress`, LQIP)
//! 4. Error Handlers, `error_builder` & Live Retry Recovery
//! 5. Object Fit & Shapes
//! 6. Captions, Badges & Overlays
//! 7. Gallery & GPU Lightbox

use crate::DocsApp;
use crate::anchors::*;
use crate::previews::{
    DEMO_ASSET_KEY, DEMO_CACHED_URL, DEMO_NET_URL, DEMO_PHOTOS, LQIP_PHOTO_ID,
    demo_memory_png_bytes, ensure_demo_photos,
};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, Image, ImageCachePolicy,
    ImageCacheStatus, ImageLoadProgress, ImageLoadingPreset, ImagePhase, ImageShape, ProgressBar,
    Spinner,
};
use eayui_core::{ImageFit, NodeId, Rgba, UiArena, div, text, text_medium, text_mono};

mod layout;
mod parts;

impl DocsApp {}
