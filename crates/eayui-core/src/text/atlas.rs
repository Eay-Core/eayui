use bytemuck::{Pod, Zeroable};
use cosmic_text::CacheKey;
use std::collections::HashMap;

/// Initial width and height of the GPU glyph atlas textures in pixels.
pub const ATLAS_INITIAL_SIZE: u32 = 2048;
/// Initial edge length of the RGBA colour glyph atlas. Colour emoji are small, so it is a
/// quarter of the monochrome atlas's size; the atlas grows up to its cap before evicting.
pub const COLOUR_ATLAS_INITIAL_SIZE: u32 = 1024;
/// Default maximum edge length a monochrome atlas may grow to when GPU limits allow (#182).
pub const ATLAS_DEFAULT_MAX_SIZE: u32 = 8192;
/// Default maximum edge length a colour atlas may grow to when GPU limits allow (#182).
pub const COLOUR_ATLAS_DEFAULT_MAX_SIZE: u32 = 4096;
/// Padding in pixels between adjacent glyphs in the atlas to prevent bilinear bleeding.
const GLYPH_PADDING: u32 = 1;
/// Cap on individual dirty rects tracked before falling back to a full upload for lagging consumers.
const MAX_DIRTY_LOG: usize = 512;

/// Per-glyph instance uploaded to the GPU text render pass.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct GlyphInstance {
    /// Physical pixel destination rect: `[x, y, width, height]`.
    pub rect: [f32; 4],
    /// Normalized UV rect in the atlas texture: `[u_min, v_min, u_max, v_max]`.
    pub uv_rect: [f32; 4],
    /// RGBA color in linear/theme space.
    pub color: [f32; 4],
    /// 2D transform `[pivot_x, pivot_y, scale, rotate_rad]` in logical coordinates.
    pub transform: [f32; 4],
    /// Logical rounded clip rect `[x, y, w, h]` (`w <= 0` = disabled).
    pub clip_rect: [f32; 4],
    /// Logical rounded clip radii `[tl, tr, br, bl]`.
    pub clip_radii: [f32; 4],
    /// `1.0` when the UV rect addresses the RGBA colour atlas (colour emoji, drawn with
    /// their own pixels); `0.0` for a monochrome glyph tinted by `color`.
    pub color_glyph: f32,
}

/// Cached placement and metrics of a rasterized glyph in the atlas.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GlyphEntry {
    /// X origin inside the atlas texture in pixels.
    pub atlas_x: u32,
    /// Y origin inside the atlas texture in pixels.
    pub atlas_y: u32,
    /// Rasterized bitmap width in pixels.
    pub width: u32,
    /// Rasterized bitmap height in pixels.
    pub height: u32,
    /// Horizontal bearing from pen position in pixels.
    pub left: i32,
    /// Vertical bearing from baseline in pixels.
    pub top: i32,
}

/// A modified pixel rectangle inside a [`GlyphAtlas`] (#182).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AtlasDirtyRect {
    /// Left texel coordinate.
    pub x: u32,
    /// Top texel coordinate.
    pub y: u32,
    /// Width in texels.
    pub width: u32,
    /// Height in texels.
    pub height: u32,
}

/// Per-consumer (per-window) upload progress against a shared [`GlyphAtlas`] (#171).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct AtlasSyncState {
    /// Epoch of the atlas buffer (`0` = never uploaded).
    pub epoch: u64,
    /// Last mutation revision uploaded by this consumer.
    pub revision: u64,
    /// Texture edge length currently allocated by this consumer.
    pub size: u32,
}

/// Upload work a GPU consumer must perform to catch up with a shared [`GlyphAtlas`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AtlasUpload {
    /// Consumer already matches the atlas; no upload needed.
    UpToDate,
    /// Upload only these modified texel rectangles.
    Regions(Vec<AtlasDirtyRect>),
    /// Upload the full atlas, recreating the GPU texture first when `resize` is true.
    Full {
        /// True when the consumer's GPU texture size differs from `atlas.size`.
        resize: bool,
    },
}

/// Atlas lookup payload pairing a [`GlyphEntry`] with an optional downsampled display size.
#[derive(Copy, Clone, Debug)]
pub(crate) struct CachedPlacement {
    pub(crate) entry: GlyphEntry,
    pub(crate) display_size: Option<(u32, u32)>,
}

#[derive(Copy, Clone, Debug)]
struct Slot {
    entry: Option<GlyphEntry>,
    last_used: u64,
    /// Logical display size when a bitmap had to be downsampled to fit the atlas (#182).
    display_size: Option<(u32, u32)>,
}

#[derive(Copy, Clone, Debug)]
struct Shelf {
    y: u32,
    height: u32,
    cursor_x: u32,
}

/// CPU-side shelf-packed glyph atlas. Monochrome atlases store one R8 coverage byte per
/// texel; colour atlases store straight-alpha RGBA8 per texel.
pub struct GlyphAtlas {
    /// Square texture edge length in pixels.
    pub size: u32,
    /// Row-major texel bytes (`size * size * channels`).
    pub data: Vec<u8>,
    /// True after any mutation; kept for compatibility while GPU consumers track revisions.
    pub dirty: bool,
    /// Bytes per texel: `1` for coverage (R8), `4` for colour (RGBA8).
    pub channels: u32,
    max_size: u32,
    shelves: Vec<Shelf>,
    next_y: u32,
    entries: HashMap<CacheKey, Slot>,
    frame_index: u64,
    epoch: u64,
    revision: u64,
    dirty_base_rev: u64,
    dirty_log: Vec<(u64, AtlasDirtyRect)>,
}

impl Default for GlyphAtlas {
    fn default() -> Self {
        Self::new(ATLAS_INITIAL_SIZE)
    }
}

impl GlyphAtlas {
    /// Creates an empty square monochrome (R8) [`GlyphAtlas`] of at least 64×64 pixels.
    pub fn new(size: u32) -> Self {
        let size = size.max(64);
        Self::with_channels(size, 1, ATLAS_DEFAULT_MAX_SIZE.max(size))
    }

    /// Creates an empty square colour (RGBA8) [`GlyphAtlas`] of at least 64×64 pixels.
    pub fn new_colour(size: u32) -> Self {
        let size = size.max(64);
        Self::with_channels(size, 4, COLOUR_ATLAS_DEFAULT_MAX_SIZE.max(size))
    }

    fn with_channels(size: u32, channels: u32, max_size: u32) -> Self {
        Self {
            size,
            data: vec![0; (size * size * channels) as usize],
            dirty: true,
            channels,
            max_size: max_size.max(size),
            shelves: Vec::new(),
            next_y: GLYPH_PADDING,
            entries: HashMap::new(),
            frame_index: 0,
            epoch: 1,
            revision: 0,
            dirty_base_rev: 0,
            dirty_log: Vec::new(),
        }
    }

    /// Maximum square edge length this atlas is permitted to grow to.
    #[must_use]
    pub const fn max_size(&self) -> u32 {
        self.max_size
    }

    /// Caps how large this atlas may grow (for example to the GPU's `max_texture_dimension_2d`).
    /// Never shrinks below the current `size`.
    pub fn set_max_size(&mut self, max_size: u32) {
        self.max_size = max_size.max(self.size);
    }

    /// Largest single glyph dimension (width or height) that can ever fit in this atlas.
    #[must_use]
    pub const fn max_glyph_dim(&self) -> u32 {
        self.max_size.saturating_sub(GLYPH_PADDING * 2)
    }

    /// Current sync token representing the exact state of this atlas.
    #[must_use]
    pub const fn sync_state(&self) -> AtlasSyncState {
        AtlasSyncState {
            epoch: self.epoch,
            revision: self.revision,
            size: self.size,
        }
    }

    /// Advances the recency clock used for LRU eviction (#182).
    pub fn advance_frame(&mut self) {
        self.frame_index = self.frame_index.saturating_add(1);
    }

    /// Looks up a previously inserted glyph by its `cosmic-text` [`CacheKey`].
    pub fn lookup(&self, key: CacheKey) -> Option<Option<GlyphEntry>> {
        self.entries.get(&key).map(|s| s.entry)
    }

    /// Looks up a glyph, marks it used in the current frame, and returns its entry plus
    /// any downsampled display size override.
    pub(crate) fn lookup_and_touch(&mut self, key: CacheKey) -> Option<Option<CachedPlacement>> {
        let slot = self.entries.get_mut(&key)?;
        slot.last_used = self.frame_index;
        Some(slot.entry.map(|entry| CachedPlacement {
            entry,
            display_size: slot.display_size,
        }))
    }

    /// Marks an already-cached glyph as used in the current frame (called on `shape_cache` hits).
    pub(crate) fn touch(&mut self, key: CacheKey) {
        if let Some(slot) = self.entries.get_mut(&key) {
            slot.last_used = self.frame_index;
        }
    }

    /// Number of glyph keys cached in the atlas.
    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }

    /// Clears all packed glyphs so the atlas can be freshly repacked on the next frame.
    pub fn clear(&mut self) {
        self.data.fill(0);
        self.shelves.clear();
        self.next_y = GLYPH_PADDING;
        self.entries.clear();
        self.epoch = self.epoch.wrapping_add(1);
        self.revision = self.revision.wrapping_add(1);
        self.dirty_base_rev = self.revision;
        self.dirty_log.clear();
        self.dirty = true;
    }

    /// Doubles the atlas edge length up to [`Self::max_size`], preserving every existing
    /// glyph at its original `(atlas_x, atlas_y)`. Returns the UV scale factor
    /// (`old_size / new_size`) so in-flight UVs can be rescaled without re-shaping (#182).
    pub fn grow(&mut self) -> Option<f32> {
        if self.size >= self.max_size {
            return None;
        }
        let old_size = self.size;
        let new_size = old_size.saturating_mul(2).min(self.max_size);
        if new_size <= old_size {
            return None;
        }
        let channels = self.channels as usize;
        let old_stride = old_size as usize * channels;
        let new_stride = new_size as usize * channels;
        let mut new_data = vec![0u8; new_size as usize * new_stride];
        for row in 0..old_size as usize {
            let src = row * old_stride;
            let dst = row * new_stride;
            new_data[dst..dst + old_stride].copy_from_slice(&self.data[src..src + old_stride]);
        }
        self.size = new_size;
        self.data = new_data;
        self.epoch = self.epoch.wrapping_add(1);
        self.revision = self.revision.wrapping_add(1);
        self.dirty_base_rev = self.revision;
        self.dirty_log.clear();
        self.dirty = true;
        Some(old_size as f32 / new_size as f32)
    }

    /// Evicts glyphs that were not used in the most recent frame (`last_used < frame_index`)
    /// and repacks the surviving glyphs tightly so space is reclaimed without wiping active
    /// text (#182). Returns the number of evicted glyph entries.
    pub fn evict_unused(&mut self) -> usize {
        let cutoff = self.frame_index;
        let stale_count = self
            .entries
            .values()
            .filter(|s| s.last_used < cutoff)
            .count();
        if stale_count == 0 {
            return 0;
        }

        let channels = self.channels as usize;
        let stride = self.size as usize * channels;
        let mut survivors: Vec<(CacheKey, Slot, Vec<u8>)> = Vec::new();
        for (&key, &slot) in &self.entries {
            if slot.last_used < cutoff {
                continue;
            }
            let pixels = if let Some(e) = slot.entry {
                let row_bytes = e.width as usize * channels;
                let mut buf = vec![0u8; row_bytes * e.height as usize];
                for row in 0..e.height as usize {
                    let src = (e.atlas_y as usize + row) * stride + e.atlas_x as usize * channels;
                    let dst = row * row_bytes;
                    buf[dst..dst + row_bytes].copy_from_slice(&self.data[src..src + row_bytes]);
                }
                buf
            } else {
                Vec::new()
            };
            survivors.push((key, slot, pixels));
        }

        // Pack tallest survivors first so shelves waste minimal vertical space.
        survivors.sort_unstable_by(|a, b| {
            let ha = a.1.entry.map_or(0, |e| e.height);
            let hb = b.1.entry.map_or(0, |e| e.height);
            hb.cmp(&ha)
        });

        self.data.fill(0);
        self.shelves.clear();
        self.next_y = GLYPH_PADDING;
        self.entries.clear();

        for (key, mut slot, pixels) in survivors {
            let Some(mut entry) = slot.entry else {
                self.entries.insert(key, slot);
                continue;
            };
            if let Some((ax, ay)) = self.allocate_shelf(entry.width, entry.height) {
                self.blit_pixels(ax, ay, entry.width, entry.height, &pixels);
                entry.atlas_x = ax;
                entry.atlas_y = ay;
                slot.entry = Some(entry);
                self.entries.insert(key, slot);
            }
        }

        self.epoch = self.epoch.wrapping_add(1);
        self.revision = self.revision.wrapping_add(1);
        self.dirty_base_rev = self.revision;
        self.dirty_log.clear();
        self.dirty = true;
        stale_count
    }

    /// Computes what a GPU consumer currently at `consumer` must upload to catch up with
    /// this atlas, along with the updated [`AtlasSyncState`] to store once uploaded (#171, #182).
    #[must_use]
    pub fn plan_upload(&self, consumer: AtlasSyncState) -> (AtlasUpload, AtlasSyncState) {
        let target = self.sync_state();
        if consumer == target {
            return (AtlasUpload::UpToDate, target);
        }
        if consumer.size != self.size {
            return (AtlasUpload::Full { resize: true }, target);
        }
        let fresh_first_epoch = consumer.epoch == 0 && self.epoch == 1 && self.dirty_base_rev == 0;
        if !fresh_first_epoch
            && (consumer.epoch != self.epoch || consumer.revision < self.dirty_base_rev)
        {
            return (AtlasUpload::Full { resize: false }, target);
        }
        let mut rects: Vec<AtlasDirtyRect> = Vec::new();
        for &(rev, r) in &self.dirty_log {
            if rev <= consumer.revision {
                continue;
            }
            if let Some(last) = rects.last_mut()
                && last.y == r.y
                && last.height == r.height
                && r.x <= last.x + last.width + GLYPH_PADDING * 2
                && r.x >= last.x
            {
                let end_x = (r.x + r.width).max(last.x + last.width);
                last.width = end_x - last.x;
            } else {
                rects.push(r);
            }
        }
        if rects.is_empty() {
            return (AtlasUpload::UpToDate, target);
        }
        let covered_area: u64 = rects
            .iter()
            .map(|r| u64::from(r.width) * u64::from(r.height))
            .sum();
        let total_area = u64::from(self.size) * u64::from(self.size);
        if rects.len() > 64 || covered_area * 2 > total_area {
            return (AtlasUpload::Full { resize: false }, target);
        }
        (AtlasUpload::Regions(rects), target)
    }

    /// Allocates space for a glyph bitmap and copies its pixels into the atlas, growing the
    /// atlas up to [`Self::max_size`] if needed.
    ///
    /// `pixels` holds `width * height * channels` bytes: one coverage byte per pixel for a
    /// monochrome atlas, or straight-alpha RGBA for a colour atlas.
    /// Returns `None` if the glyph has zero dimensions or the atlas is full at `max_size`.
    pub fn insert(
        &mut self,
        key: CacheKey,
        width: u32,
        height: u32,
        left: i32,
        top: i32,
        pixels: &[u8],
    ) -> Option<GlyphEntry> {
        self.insert_with_growth(key, width, height, left, top, pixels, None)
            .0
    }

    /// Like [`Self::insert`], also returning the combined UV scale factor if the atlas grew
    /// during insertion and recording an optional `display_size` for downsampled glyphs (#182).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn insert_with_growth(
        &mut self,
        key: CacheKey,
        width: u32,
        height: u32,
        left: i32,
        top: i32,
        pixels: &[u8],
        display_size: Option<(u32, u32)>,
    ) -> (Option<GlyphEntry>, Option<f32>) {
        if let Some(existing) = self.entries.get_mut(&key) {
            existing.last_used = self.frame_index;
            return (existing.entry, None);
        }

        let channels = self.channels as usize;
        if width == 0 || height == 0 || pixels.len() < (width * height) as usize * channels {
            self.entries.insert(
                key,
                Slot {
                    entry: None,
                    last_used: self.frame_index,
                    display_size: None,
                },
            );
            return (None, None);
        }

        if width + GLYPH_PADDING * 2 > self.max_size || height + GLYPH_PADDING * 2 > self.max_size {
            self.entries.insert(
                key,
                Slot {
                    entry: None,
                    last_used: self.frame_index,
                    display_size: None,
                },
            );
            return (None, None);
        }

        let mut uv_scale: Option<f32> = None;
        let placed = loop {
            if let Some(pos) = self.allocate_shelf(width, height) {
                break Some(pos);
            }
            if let Some(factor) = self.grow() {
                uv_scale = Some(uv_scale.map_or(factor, |prev| prev * factor));
            } else {
                break None;
            }
        };

        let Some((atlas_x, atlas_y)) = placed else {
            // Atlas full at max_size: do not cache as permanently empty.
            return (None, uv_scale);
        };

        self.blit_pixels(atlas_x, atlas_y, width, height, pixels);
        self.record_dirty(AtlasDirtyRect {
            x: atlas_x,
            y: atlas_y,
            width,
            height,
        });

        let entry = GlyphEntry {
            atlas_x,
            atlas_y,
            width,
            height,
            left,
            top,
        };
        self.entries.insert(
            key,
            Slot {
                entry: Some(entry),
                last_used: self.frame_index,
                display_size,
            },
        );
        (Some(entry), uv_scale)
    }

    fn allocate_shelf(&mut self, width: u32, height: u32) -> Option<(u32, u32)> {
        let mut best: Option<(usize, u32)> = None;
        for (idx, shelf) in self.shelves.iter().enumerate() {
            if shelf.height >= height
                && shelf.height <= height.saturating_mul(2).saturating_add(8)
                && shelf.cursor_x + width + GLYPH_PADDING <= self.size
            {
                let waste = shelf.height - height;
                if best.is_none_or(|(_, bw)| waste < bw) {
                    best = Some((idx, waste));
                }
            }
        }
        if let Some((idx, _)) = best {
            let shelf = &mut self.shelves[idx];
            let pos = (shelf.cursor_x, shelf.y);
            shelf.cursor_x += width + GLYPH_PADDING;
            return Some(pos);
        }
        if self.next_y + height + GLYPH_PADDING <= self.size
            && GLYPH_PADDING + width + GLYPH_PADDING <= self.size
        {
            let y = self.next_y;
            self.next_y += height + GLYPH_PADDING;
            self.shelves.push(Shelf {
                y,
                height,
                cursor_x: GLYPH_PADDING + width + GLYPH_PADDING,
            });
            return Some((GLYPH_PADDING, y));
        }
        None
    }

    fn blit_pixels(&mut self, atlas_x: u32, atlas_y: u32, width: u32, height: u32, pixels: &[u8]) {
        let channels = self.channels as usize;
        let row_bytes = width as usize * channels;
        let stride = self.size as usize * channels;
        for row in 0..height as usize {
            let src_start = row * row_bytes;
            let dst_start = (atlas_y as usize + row) * stride + atlas_x as usize * channels;
            self.data[dst_start..dst_start + row_bytes]
                .copy_from_slice(&pixels[src_start..src_start + row_bytes]);
        }
    }

    fn record_dirty(&mut self, rect: AtlasDirtyRect) {
        self.revision = self.revision.wrapping_add(1);
        self.dirty = true;
        if self.dirty_log.len() >= MAX_DIRTY_LOG {
            let drop_count = MAX_DIRTY_LOG / 2;
            self.dirty_base_rev = self.dirty_log[drop_count - 1].0;
            self.dirty_log.drain(..drop_count);
        }
        self.dirty_log.push((self.revision, rect));
    }

    /// Computes normalized `[u_min, v_min, u_max, v_max]` texture coordinates for `entry`.
    pub fn uv_rect(&self, entry: GlyphEntry) -> [f32; 4] {
        let inv = 1.0 / self.size as f32;
        [
            entry.atlas_x as f32 * inv,
            entry.atlas_y as f32 * inv,
            (entry.atlas_x + entry.width) as f32 * inv,
            (entry.atlas_y + entry.height) as f32 * inv,
        ]
    }
}
