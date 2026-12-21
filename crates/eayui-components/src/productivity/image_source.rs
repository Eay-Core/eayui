//! Flutter-inspired image sources ([`ImageSource`]), structured error & progress models
//! ([`ImageError`], [`ImageLoadProgress`]), loading presets ([`ImageLoadingPreset`]),
//! and an in-memory LRU [`ImageCache`] backed by [`eayui_core::ImageRegistry`].

use std::collections::{HashMap, VecDeque};

use eayui_core::{ImageId, UiArena, decode_rgba8};

/// Deterministic 64-bit FNV-1a [`ImageId`] for a namespaced key (asset, URL, file, or cache key).
#[must_use]
pub fn image_id_for_key(namespace: &str, key: &str) -> ImageId {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in namespace
        .as_bytes()
        .iter()
        .chain(b":".iter())
        .chain(key.as_bytes())
    {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    // Keep namespace IDs in high bit range so they never collide with small manual ImageId(1..1000).
    ImageId(hash | (1u64 << 63))
}

/// Deterministic [`ImageId`] derived from raw encoded image bytes (for `Image::memory`).
#[must_use]
pub fn image_id_for_bytes(bytes: &[u8]) -> ImageId {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash ^= (bytes.len() as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    ImageId(hash | (1u64 << 62))
}

/// Deterministic [`ImageId`] for an SVG document rasterised at quantized physical size `(qw, qh)`.
#[must_use]
pub fn image_id_for_svg(bytes: &[u8], qw: u32, qh: u32) -> ImageId {
    let base = image_id_for_bytes(bytes).0;
    let mut h = base ^ (u64::from(qw) << 32) ^ u64::from(qh);
    h = h.wrapping_mul(0x0000_0100_0000_01b3);
    ImageId((h & !(3u64 << 62)) | (3u64 << 61))
}

/// Caching strategy for [`ImageSource::Network`] and [`ImageSource::CachedNetwork`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImageCachePolicy {
    /// Serve cached GPU texture immediately; fetch only on cache miss or expiry.
    #[default]
    CacheFirst,
    /// Revalidate from network first and fall back to the cached texture if offline.
    NetworkFirst,
    /// Only read from [`ImageCache`]; report [`ImageError::CacheMiss`] if absent.
    CacheOnly,
    /// Bypass [`ImageCache`] entirely without storing the fetched texture.
    NoStore,
}

impl ImageCachePolicy {
    /// Concise display label for badges and inspector readouts.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::CacheFirst => "CacheFirst",
            Self::NetworkFirst => "NetworkFirst",
            Self::CacheOnly => "CacheOnly",
            Self::NoStore => "NoStore",
        }
    }
}

/// Runtime cache lookup outcome for an image source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImageCacheStatus {
    /// Texture was served straight from [`ImageCache`] without network I/O.
    Hit,
    /// Cache miss; texture must be fetched or decoded.
    #[default]
    Miss,
    /// Fetch or decode is currently in flight.
    Loading,
    /// Cached texture served while expired / awaiting revalidation.
    Stale,
    /// Cache bypassed (`NoStore` or non-cached source).
    Bypass,
}

impl ImageCacheStatus {
    /// Short badge label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Hit => "CACHE HIT",
            Self::Miss => "MISS",
            Self::Loading => "FETCHING",
            Self::Stale => "STALE",
            Self::Bypass => "NO-STORE",
        }
    }
}

/// Origin of pixels rendered by [`crate::Image`], mirroring Flutter's `ImageProvider` family.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageSource {
    /// Pre-registered GPU texture handle (`Image::new`).
    Texture(ImageId),
    /// Bundled application asset key (`Image::asset`).
    Asset {
        /// Logical asset key (e.g. `"assets/photos/alpine.png"`).
        key: String,
    },
    /// Encoded image bytes in memory (`Image::memory` — PNG, JPEG, WebP, GIF).
    Memory {
        /// Encoded image bytes decoded lazily via [`eayui_core::decode_rgba8`].
        bytes: Vec<u8>,
    },
    /// Raw SVG document bytes (`Image::svg`), rasterised at the display scale factor and cached.
    Svg {
        /// UTF-8 SVG document bytes decoded lazily via [`eayui_core::decode_svg_rgba8`].
        bytes: Vec<u8>,
    },
    /// Local filesystem path (`Image::file` — native desktop; sandboxed fallback on WASM).
    File {
        /// Filesystem path to an encoded image file.
        path: String,
    },
    /// Remote HTTP/HTTPS URL (`Image::network`).
    Network {
        /// Remote URL string.
        url: String,
        /// Optional override cache policy (defaults to [`ImageCachePolicy::NoStore`]).
        cache_policy: ImageCachePolicy,
        /// Optional custom cache key.
        cache_key: Option<String>,
    },
    /// Cached remote HTTP/HTTPS URL (`Image::cached_network`, like Flutter `CachedNetworkImage`).
    CachedNetwork {
        /// Remote URL string.
        url: String,
        /// Optional explicit cache key (defaults to `url`).
        cache_key: Option<String>,
        /// Optional TTL in seconds before cached entry is considered stale.
        max_age_secs: Option<u64>,
        /// Active cache policy (defaults to [`ImageCachePolicy::CacheFirst`]).
        cache_policy: ImageCachePolicy,
    },
    /// No image source assigned (`Image::empty`).
    Empty,
}

impl ImageSource {
    /// Short uppercase tag describing the provider kind (`GPU`, `ASSET`, `MEMORY`, `FILE`, `NET`, `CACHED`).
    #[must_use]
    pub const fn kind_tag(&self) -> &'static str {
        match self {
            Self::Texture(_) => "GPU",
            Self::Asset { .. } => "ASSET",
            Self::Memory { .. } => "MEMORY",
            Self::Svg { .. } => "SVG",
            Self::File { .. } => "FILE",
            Self::Network { .. } => "NETWORK",
            Self::CachedNetwork { .. } => "CACHED NET",
            Self::Empty => "EMPTY",
        }
    }

    /// Resolves the deterministic [`ImageId`] for this source inside [`eayui_core::ImageRegistry`].
    #[must_use]
    pub fn resolved_id(&self) -> Option<ImageId> {
        match self {
            Self::Texture(id) => Some(*id),
            Self::Asset { key } => Some(image_id_for_key("asset", key)),
            Self::Memory { bytes } | Self::Svg { bytes } => Some(image_id_for_bytes(bytes)),
            Self::File { path } => Some(image_id_for_key("file", path)),
            Self::Network { url, cache_key, .. } => {
                let k = cache_key.as_deref().unwrap_or(url.as_str());
                Some(image_id_for_key("net", k))
            }
            Self::CachedNetwork { url, cache_key, .. } => {
                let k = cache_key.as_deref().unwrap_or(url.as_str());
                Some(image_id_for_key("cache", k))
            }
            Self::Empty => None,
        }
    }

    /// Returns a human-readable descriptor (URL, asset key, file path, or byte count).
    #[must_use]
    pub fn descriptor(&self) -> String {
        match self {
            Self::Texture(id) => format!("ImageId(0x{:X})", id.0),
            Self::Asset { key } => key.clone(),
            Self::Memory { bytes } => format!("memory ({} B)", bytes.len()),
            Self::Svg { bytes } => format!("svg ({} B)", bytes.len()),
            Self::File { path } => path.clone(),
            Self::Network { url, .. } | Self::CachedNetwork { url, .. } => url.clone(),
            Self::Empty => "empty".into(),
        }
    }
}

/// Structured failure reason passed to `error_builder` and the default error fallback UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageError {
    /// Network transport failure (timeout, DNS, CORS, offline).
    Network(String),
    /// Remote server responded with a non-2xx HTTP status code.
    HttpStatus {
        /// HTTP status code (e.g. `404`, `504`).
        status: u16,
        /// Short status message.
        message: String,
    },
    /// Failed to decode image bytes into RGBA8.
    Decode(String),
    /// Requested bundled asset key was not registered.
    AssetNotFound(String),
    /// Requested local file could not be read or is unavailable in WASM sandbox.
    FileNotFound(String),
    /// `ImageCachePolicy::CacheOnly` requested an uncached key.
    CacheMiss(String),
    /// Application-defined custom error message.
    Custom(String),
}

impl ImageError {
    /// Short badge label for the error category (e.g. `"HTTP 404"`, `"DECODE"`, `"OFFLINE"`).
    #[must_use]
    pub fn code_label(&self) -> String {
        match self {
            Self::Network(_) => "NETWORK".into(),
            Self::HttpStatus { status, .. } => format!("HTTP {status}"),
            Self::Decode(_) => "DECODE".into(),
            Self::AssetNotFound(_) => "ASSET 404".into(),
            Self::FileNotFound(_) => "FILE IO".into(),
            Self::CacheMiss(_) => "CACHE MISS".into(),
            Self::Custom(_) => "ERROR".into(),
        }
    }

    /// Concise user-facing summary string.
    #[must_use]
    pub fn summary(&self) -> String {
        match self {
            Self::Network(msg) | Self::Decode(msg) | Self::Custom(msg) => msg.clone(),
            Self::HttpStatus { status, message } => format!("HTTP {status}: {message}"),
            Self::AssetNotFound(key) => format!("Asset not found: {key}"),
            Self::FileNotFound(path) => format!("File unavailable: {path}"),
            Self::CacheMiss(key) => format!("Not in cache: {key}"),
        }
    }
}

/// Incremental download or decode progress (mirrors Flutter's `ImageChunkEvent`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageLoadProgress {
    /// Cumulative bytes received so far.
    pub loaded_bytes: u64,
    /// Total expected bytes from `Content-Length`, if known.
    pub total_bytes: Option<u64>,
}

impl ImageLoadProgress {
    /// Creates a progress snapshot from `loaded_bytes` and optional `total_bytes`.
    #[must_use]
    pub const fn new(loaded_bytes: u64, total_bytes: Option<u64>) -> Self {
        Self {
            loaded_bytes,
            total_bytes,
        }
    }

    /// Creates a normalized progress snapshot from a `0.0..=1.0` fraction over a synthetic byte scale.
    #[must_use]
    pub fn from_fraction(fraction: f32) -> Self {
        let f = if fraction.is_finite() {
            fraction.clamp(0.0, 1.0)
        } else {
            0.0
        };
        Self {
            loaded_bytes: (f * 1000.0).round() as u64,
            total_bytes: Some(1000),
        }
    }

    /// Returns the normalized progress ratio in `0.0..=1.0` when `total_bytes > 0`.
    #[must_use]
    pub fn fraction(self) -> Option<f32> {
        let total = self.total_bytes?;
        if total == 0 {
            return None;
        }
        Some((self.loaded_bytes as f32 / total as f32).clamp(0.0, 1.0))
    }

    /// Formats a compact readout (e.g. `"68%"` or `"48 KB"`).
    #[must_use]
    pub fn label(self) -> String {
        if let Some(f) = self.fraction() {
            format!("{}%", (f * 100.0).round() as u32)
        } else if self.loaded_bytes >= 1024 {
            format!("{} KB", self.loaded_bytes / 1024)
        } else {
            format!("{} B", self.loaded_bytes)
        }
    }
}

/// Built-in loading indicator preset when no custom `loading_widget` / `loading_builder` is provided.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImageLoadingPreset {
    /// Animated shimmer [`crate::Skeleton`] matching the image shape (default).
    #[default]
    Skeleton,
    /// Centered animated GPU [`crate::Spinner`] with optional progress readout.
    Spinner,
    /// Determinate [`crate::CircularProgress`] ring driven by [`ImageLoadProgress`].
    CircularProgress,
    /// Renders a low-res placeholder texture [`ImageId`] with a subtle loading pill overlay.
    Placeholder(ImageId),
}

/// Live telemetry snapshot for [`ImageCache`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ImageCacheStats {
    /// Number of textures currently cached.
    pub entries: usize,
    /// Maximum entry capacity.
    pub max_entries: usize,
    /// Total RGBA8 pixel bytes currently retained in memory.
    pub bytes: usize,
    /// Maximum byte budget.
    pub max_bytes: usize,
    /// Total cache hits.
    pub hits: u64,
    /// Total cache misses.
    pub misses: u64,
    /// Total LRU evictions.
    pub evictions: u64,
}

impl ImageCacheStats {
    /// Hit ratio as an integer percentage (`0..=100`).
    #[must_use]
    pub fn hit_rate_pct(self) -> u32 {
        (self.hits * 100)
            .checked_div(self.hits + self.misses)
            .unwrap_or(0) as u32
    }
}

#[derive(Debug, Clone)]
struct CacheEntry {
    id: ImageId,
    bytes: usize,
    namespace: &'static str,
}

/// In-memory LRU image cache synchronized with [`eayui_core::ImageRegistry`].
///
/// Mirrors Flutter's `PaintingBinding.instance.imageCache` / `DefaultCacheManager`:
/// tracks entry count, byte budget, hit/miss telemetry, and evicts least-recently-used
/// GPU textures cleanly from `arena.images`.
#[derive(Debug, Clone)]
pub struct ImageCache {
    max_entries: usize,
    max_bytes: usize,
    current_bytes: usize,
    entries: HashMap<String, CacheEntry>,
    lru: VecDeque<String>,
    hits: u64,
    misses: u64,
    evictions: u64,
}

impl Default for ImageCache {
    fn default() -> Self {
        Self::new(64, 32 * 1024 * 1024)
    }
}

impl ImageCache {
    /// Creates an [`ImageCache`] bounded by `max_entries` and `max_bytes`.
    #[must_use]
    pub fn new(max_entries: usize, max_bytes: usize) -> Self {
        Self {
            max_entries: max_entries.max(1),
            max_bytes: max_bytes.max(1024),
            current_bytes: 0,
            entries: HashMap::new(),
            lru: VecDeque::new(),
            hits: 0,
            misses: 0,
            evictions: 0,
        }
    }

    /// Looks up `key` in cache, bumping its LRU recency and updating hit/miss counters.
    pub fn lookup(&mut self, key: &str) -> Option<ImageId> {
        if let Some(entry) = self.entries.get(key).cloned() {
            self.hits += 1;
            self.touch_lru(key);
            Some(entry.id)
        } else {
            self.misses += 1;
            None
        }
    }

    /// Returns `true` if `key` is cached without mutating telemetry.
    #[must_use]
    pub fn contains(&self, key: &str) -> bool {
        self.entries.contains_key(key)
    }

    /// Inserts decoded RGBA8 pixels under `key` (namespace `"cache"`) and uploads into `arena.images`.
    pub fn put_rgba(
        &mut self,
        arena: &mut UiArena,
        key: impl Into<String>,
        width: u32,
        height: u32,
        pixels: Vec<u8>,
    ) -> ImageId {
        self.put_namespaced(arena, "cache", key.into(), width, height, pixels)
    }

    /// Registers a bundled app asset under `key` (namespace `"asset"`) into `arena.images`.
    pub fn register_asset(
        &mut self,
        arena: &mut UiArena,
        key: impl Into<String>,
        width: u32,
        height: u32,
        pixels: Vec<u8>,
    ) -> ImageId {
        self.put_namespaced(arena, "asset", key.into(), width, height, pixels)
    }

    /// Decodes encoded PNG/JPEG/WebP bytes and stores the resulting texture under `key`.
    pub fn put_encoded(
        &mut self,
        arena: &mut UiArena,
        key: impl Into<String>,
        bytes: &[u8],
    ) -> Result<ImageId, ImageError> {
        let (w, h, px) = decode_rgba8(bytes).map_err(|e| ImageError::Decode(e.to_string()))?;
        Ok(self.put_rgba(arena, key, w, h, px))
    }

    /// Evicts a single `key` from cache and removes its texture from `arena.images`.
    pub fn evict(&mut self, arena: &mut UiArena, key: &str) -> bool {
        if let Some(entry) = self.entries.remove(key) {
            self.current_bytes = self.current_bytes.saturating_sub(entry.bytes);
            self.lru.retain(|k| k != key);
            arena.images.remove(entry.id);
            self.evictions += 1;
            true
        } else {
            false
        }
    }

    /// Clears all cached entries and removes their GPU textures from `arena.images`.
    pub fn clear(&mut self, arena: &mut UiArena) {
        let count = self.entries.len() as u64;
        for entry in self.entries.values() {
            arena.images.remove(entry.id);
        }
        self.entries.clear();
        self.lru.clear();
        self.current_bytes = 0;
        self.evictions += count;
    }

    /// Returns a snapshot of current cache metrics.
    #[must_use]
    pub fn stats(&self) -> ImageCacheStats {
        ImageCacheStats {
            entries: self.entries.len(),
            max_entries: self.max_entries,
            bytes: self.current_bytes,
            max_bytes: self.max_bytes,
            hits: self.hits,
            misses: self.misses,
            evictions: self.evictions,
        }
    }

    /// Returns cached keys ordered from most-recently-used to oldest.
    #[must_use]
    pub fn keys_mru(&self) -> Vec<(&str, &'static str, usize)> {
        self.lru
            .iter()
            .rev()
            .filter_map(|k| {
                self.entries
                    .get(k)
                    .map(|e| (k.as_str(), e.namespace, e.bytes))
            })
            .collect()
    }

    fn put_namespaced(
        &mut self,
        arena: &mut UiArena,
        namespace: &'static str,
        key: String,
        width: u32,
        height: u32,
        pixels: Vec<u8>,
    ) -> ImageId {
        let id = image_id_for_key(namespace, &key);
        let byte_len = pixels.len();
        if let Some(prev) = self.entries.remove(&key) {
            self.current_bytes = self.current_bytes.saturating_sub(prev.bytes);
            self.lru.retain(|k| k != &key);
        }
        while !self.lru.is_empty()
            && (self.entries.len() >= self.max_entries
                || self.current_bytes.saturating_add(byte_len) > self.max_bytes)
        {
            if let Some(oldest) = self.lru.pop_front()
                && let Some(removed) = self.entries.remove(&oldest)
            {
                self.current_bytes = self.current_bytes.saturating_sub(removed.bytes);
                arena.images.remove(removed.id);
                self.evictions += 1;
            }
        }
        arena.images.insert(id, width, height, pixels);
        self.current_bytes = self.current_bytes.saturating_add(byte_len);
        self.entries.insert(
            key.clone(),
            CacheEntry {
                id,
                bytes: byte_len,
                namespace,
            },
        );
        self.lru.push_back(key);
        id
    }

    fn touch_lru(&mut self, key: &str) {
        if let Some(pos) = self.lru.iter().position(|k| k == key) {
            let item = self.lru.remove(pos).expect("index valid");
            self.lru.push_back(item);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_cache_should_track_hits_misses_and_lru_eviction() {
        let mut arena = UiArena::default();
        let mut cache = ImageCache::new(2, 1024 * 1024);
        assert!(cache.lookup("a").is_none());
        let id_a = cache.put_rgba(&mut arena, "a", 2, 2, vec![255; 16]);
        let _id_b = cache.put_rgba(&mut arena, "b", 2, 2, vec![200; 16]);
        assert_eq!(cache.lookup("a"), Some(id_a));
        // Inserting "c" should evict "b" (oldest after touching "a")
        let _id_c = cache.put_rgba(&mut arena, "c", 2, 2, vec![128; 16]);
        assert!(cache.contains("a"));
        assert!(!cache.contains("b"));
        assert!(cache.contains("c"));
        let st = cache.stats();
        assert_eq!(st.entries, 2);
        assert_eq!(st.hits, 1);
        assert_eq!(st.misses, 1);
        assert_eq!(st.evictions, 1);
        assert_eq!(st.hit_rate_pct(), 50);
    }

    #[test]
    fn image_source_ids_should_be_deterministic() {
        let s1 = ImageSource::Asset {
            key: "hero.png".into(),
        };
        let s2 = ImageSource::Asset {
            key: "hero.png".into(),
        };
        assert_eq!(s1.resolved_id(), s2.resolved_id());
        let p = ImageLoadProgress::new(50, Some(200));
        assert_eq!(p.fraction(), Some(0.25));
        assert_eq!(p.label(), "25%");
    }
}
