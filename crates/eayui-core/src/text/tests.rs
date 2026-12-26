use super::*;
use cosmic_text::{CacheKey, FontSystem, SubpixelBin};

fn dummy_key(id: u16) -> CacheKey {
    CacheKey {
        font_id: cosmic_text::fontdb::ID::dummy(),
        glyph_id: id,
        font_size_bits: 16.0f32.to_bits(),
        x_bin: SubpixelBin::Zero,
        y_bin: SubpixelBin::Zero,
        flags: cosmic_text::CacheKeyFlags::empty(),
    }
}

#[test]
fn glyph_atlas_should_insert_lookup_and_avoid_duplicate_packing() {
    let mut atlas = GlyphAtlas::new(64);
    let key = dummy_key(1);
    let pixels = vec![255u8; 8 * 10];

    let first = atlas
        .insert(key, 8, 10, 1, 9, &pixels)
        .expect("first glyph should fit");
    let second = atlas
        .insert(key, 8, 10, 1, 9, &pixels)
        .expect("cached glyph should be returned");

    assert_eq!(first, second);
    assert_eq!(atlas.entry_count(), 1);
    assert_eq!(atlas.lookup(key), Some(Some(first)));
}

#[test]
fn glyph_atlas_should_wrap_to_next_shelf_and_compute_valid_uvs() {
    let mut atlas = GlyphAtlas::new(64);
    let pixels = vec![180u8; 30 * 12];

    let a = atlas.insert(dummy_key(1), 30, 12, 0, 10, &pixels).unwrap();
    let b = atlas.insert(dummy_key(2), 30, 12, 0, 10, &pixels).unwrap();
    let c = atlas.insert(dummy_key(3), 30, 12, 0, 10, &pixels).unwrap();

    assert_eq!(a.atlas_y, b.atlas_y);
    assert!(c.atlas_y > a.atlas_y);

    let uv = atlas.uv_rect(a);
    assert!(uv[0] >= 0.0 && uv[1] >= 0.0 && uv[2] <= 1.0 && uv[3] <= 1.0);
    assert!(uv[2] > uv[0] && uv[3] > uv[1]);
}

#[test]
fn text_engine_should_measure_wider_for_longer_strings() {
    let _ = FontSystem::new();
    let mut engine = TextEngine::new();
    let (short_w, short_h) = engine.measure_single_line("Hi", 14.0);
    let (long_w, long_h) = engine.measure_single_line("Hello, EayUI GPU text!", 14.0);

    assert!(long_w > short_w);
    assert_eq!(short_h, long_h);
}

#[test]
fn text_engine_should_wrap_and_grow_height_when_constrained() {
    let mut engine = TextEngine::new();
    let sample = "All AI Agent ActionPlans require explicit confirmation prior to disk mutation.";
    let (single_w, single_h) = engine.measure_text(sample, 13.0, None);
    let (wrapped_w, wrapped_h) = engine.measure_text(sample, 13.0, Some(140.0));

    assert!(wrapped_w <= 141.0);
    assert!(single_w > wrapped_w);
    assert!(wrapped_h > single_h);
}

/// WASM has no system fonts: symbols, box drawing and Arabic must resolve from
/// the bundled set when shaped as sans (Geist) text.
#[test]
fn bundled_fonts_cover_symbols_box_drawing_and_arabic() {
    use cosmic_text::{Attrs, Buffer, Family, Metrics, Shaping};
    let mut db = super::bundled_font_db();
    db.set_sans_serif_family("Geist");
    db.set_monospace_family("JetBrains Mono");
    let mut fs = FontSystem::new_with_locale_and_db("en-US".to_string(), db);
    for sample in ["⌘⌥⇧⌫ ← → ↑ ↓ ⏎", "├── src │ └── lib.rs", "مرحبا بالعالم"]
    {
        let mut buf = Buffer::new(&mut fs, Metrics::new(14.0, 18.0));
        buf.set_text(
            &mut fs,
            sample,
            Attrs::new().family(Family::SansSerif),
            Shaping::Advanced,
        );
        buf.shape_until_scroll(&mut fs, false);
        let missing = buf
            .layout_runs()
            .flat_map(|r| r.glyphs.iter())
            .filter(|g| g.glyph_id == 0)
            .count();
        assert_eq!(missing, 0, "tofu in {sample:?}");
    }
}

/// Number of glyphs in `text` that no font in `fs` provides (glyph id 0, drawn as a box).
fn missing_glyphs(fs: &mut FontSystem, text: &str) -> usize {
    use cosmic_text::{Attrs, Buffer, Family, Metrics, Shaping};
    let mut buffer = Buffer::new(fs, Metrics::new(16.0, 22.0));
    buffer.set_size(fs, Some(2000.0), None);
    buffer.set_text(
        fs,
        text,
        Attrs::new().family(Family::SansSerif),
        Shaping::Advanced,
    );
    buffer.shape_until_scroll(fs, false);
    buffer
        .layout_runs()
        .flat_map(|run| run.glyphs.iter())
        .filter(|glyph| glyph.glyph_id == 0)
        .count()
}

/// Every script an installed font covers must draw without missing glyphs (#104). CI sets
/// `EAYUI_EXPECT_CJK_FONTS` so that a machine without such fonts fails instead of passing empty.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn cjk_text_uses_the_installed_fonts() {
    let mut engine = TextEngine::new();
    let fs = &mut engine.font_system;
    let faces: Vec<_> = fs.db().faces().map(|face| face.id).collect();
    for (language, sample) in [
        ("Japanese", "日本語のテキスト"),
        ("Chinese", "中文字简体繁體"),
        ("Korean", "한국어텍스트"),
    ] {
        let covered = faces.iter().any(|&id| {
            fs.get_font(id).is_some_and(|font| {
                let mut chars = sample.chars();
                chars.all(|c| font.rustybuzz().glyph_index(c).is_some())
            })
        });
        if covered {
            assert_eq!(missing_glyphs(fs, sample), 0, "{language}: {sample}");
        } else {
            let expected = std::env::var_os("EAYUI_EXPECT_CJK_FONTS").is_some();
            assert!(!expected, "no installed font covers {language}");
            eprintln!("skipped {language}: no installed font covers it");
        }
    }
}

#[test]
fn plain_text_should_never_use_the_colour_atlas() {
    let mut engine = TextEngine::new();
    let mut out = Vec::new();
    engine.shape_line_into("Hello, world", 0.0, 0.0, 16.0, 1.0, [1.0; 4], &mut out);
    assert!(!out.is_empty());
    assert!(out.iter().all(|g| g.color_glyph == 0.0));
    assert_eq!(engine.colour_atlas.entry_count(), 0);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn native_colour_emoji_should_be_stored_as_rgba() {
    let mut engine = TextEngine::new();
    let mut out = Vec::new();
    engine.shape_line_into("😀", 0.0, 0.0, 32.0, 1.0, [1.0; 4], &mut out);
    let Some(glyph) = out.iter().find(|g| g.color_glyph > 0.5) else {
        // Hosts without a colour emoji face (for example headless Linux) draw nothing here.
        eprintln!("skipped: no colour emoji font installed");
        return;
    };

    // The glyph's UV rect addresses the colour atlas, whose texels are four bytes each.
    let size = engine.colour_atlas.size as f32;
    let stride = engine.colour_atlas.size as usize * 4;
    let [u0, v0, u1, v1] = glyph.uv_rect;
    let mut opaque_coloured = false;
    for y in (v0 * size) as usize..(v1 * size) as usize {
        for x in (u0 * size) as usize..(u1 * size) as usize {
            let i = y * stride + x * 4;
            let px = &engine.colour_atlas.data[i..i + 4];
            opaque_coloured |= px[3] > 0 && (px[0] > 0 || px[1] > 0 || px[2] > 0);
        }
    }
    assert!(opaque_coloured, "emoji pixels should keep their colour");
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn bundled_noto_colour_emoji_should_render_as_colour_bitmaps() {
    use crate::element::{FontFamily, FontWeight};
    const EMOJI: &str = "Noto Color Emoji";
    let mut engine = TextEngine::new();
    engine
        .register_font(EMOJI, eayui_emoji_font::NOTO_COLOR_EMOJI.to_vec())
        .expect("bundled emoji font should load");
    let mut out = Vec::new();
    engine.shape_text_styled_into(
        "😀🚀",
        0.0,
        0.0,
        None,
        32.0,
        FontWeight::Regular,
        FontFamily::Named(EMOJI),
        1.0,
        [1.0; 4],
        &mut out,
    );
    let colour = out.iter().filter(|g| g.color_glyph > 0.5).count();
    assert!(
        colour >= 2,
        "both emoji should be colour glyphs, got {colour}"
    );
}

#[test]
fn colour_atlas_should_store_four_bytes_per_texel_in_place() {
    let mut atlas = GlyphAtlas::new_colour(64);
    assert_eq!(atlas.data.len(), 64 * 64 * 4);
    let pixels = [
        255, 0, 0, 255, 0, 255, 0, 128, //
        0, 0, 255, 64, 255, 255, 255, 0,
    ];
    let entry = atlas
        .insert(dummy_key(7), 2, 2, 0, 2, &pixels)
        .expect("glyph should fit");
    let stride = 64 * 4;
    let row0 = (entry.atlas_y as usize) * stride + entry.atlas_x as usize * 4;
    let row1 = row0 + stride;
    assert_eq!(&atlas.data[row0..row0 + 8], &pixels[..8]);
    assert_eq!(&atlas.data[row1..row1 + 8], &pixels[8..]);
}

#[test]
fn colour_atlas_should_reject_monochrome_sized_pixels() {
    let mut atlas = GlyphAtlas::new_colour(64);
    assert!(atlas.insert(dummy_key(8), 2, 2, 0, 0, &[255; 4]).is_none());
}

#[test]
fn two_consumers_receive_identical_updates_and_resync_after_clear() {
    let mut atlas = GlyphAtlas::new(64);
    let mut win_a = AtlasSyncState {
        epoch: 0,
        revision: 0,
        size: 64,
    };
    let mut win_b = win_a;

    // Window A shapes glyphs 1 and 2, then uploads.
    let px = vec![200u8; 8 * 8];
    atlas.insert(dummy_key(1), 8, 8, 0, 8, &px).unwrap();
    atlas.insert(dummy_key(2), 8, 8, 0, 8, &px).unwrap();

    let (up_a, next_a) = atlas.plan_upload(win_a);
    assert!(matches!(up_a, AtlasUpload::Regions(ref r) if !r.is_empty()));
    win_a = next_a;
    assert_eq!(atlas.plan_upload(win_a).0, AtlasUpload::UpToDate);

    // Window B renders the exact same text later and MUST still upload those glyphs (#171).
    let (up_b, next_b) = atlas.plan_upload(win_b);
    assert_eq!(up_b, up_a);
    win_b = next_b;

    // Window B inserts glyph 3 -> Window A sees only the new dirty region.
    atlas.insert(dummy_key(3), 8, 8, 0, 8, &px).unwrap();
    let (up_b2, next_b2) = atlas.plan_upload(win_b);
    assert!(matches!(up_b2, AtlasUpload::Regions(ref r) if r.len() == 1));
    win_b = next_b2;
    let (up_a2, next_a2) = atlas.plan_upload(win_a);
    assert_eq!(up_a2, up_b2);
    win_a = next_a2;

    // Clearing bumps epoch so BOTH windows perform a full upload and drop stale texels.
    atlas.clear();
    assert_eq!(
        atlas.plan_upload(win_a).0,
        AtlasUpload::Full { resize: false }
    );
    assert_eq!(
        atlas.plan_upload(win_b).0,
        AtlasUpload::Full { resize: false }
    );
}

#[test]
fn atlas_grows_up_to_max_size_preserving_existing_pixels() {
    let mut atlas = GlyphAtlas::new(64);
    atlas.set_max_size(128);
    let px = vec![170u8; 30 * 30];
    let mut entries = Vec::new();
    for i in 0..8 {
        entries.push(atlas.insert(dummy_key(i), 30, 30, 0, 30, &px).unwrap());
    }
    assert_eq!(atlas.size, 128);
    let e0 = entries[0];
    let offset = (e0.atlas_y as usize) * 128 + e0.atlas_x as usize;
    assert_eq!(atlas.data[offset], 170);
    let stale = AtlasSyncState {
        epoch: 1,
        revision: 1,
        size: 64,
    };
    assert_eq!(
        atlas.plan_upload(stale).0,
        AtlasUpload::Full { resize: true }
    );
}

#[test]
fn atlas_evicts_unused_glyphs_before_full_clear() {
    let mut atlas = GlyphAtlas::new(64);
    atlas.set_max_size(64);
    let px = vec![255u8; 28 * 28];
    for i in 0..4 {
        assert!(atlas.insert(dummy_key(i), 28, 28, 0, 28, &px).is_some());
    }
    assert!(atlas.insert(dummy_key(99), 28, 28, 0, 28, &px).is_none());

    atlas.advance_frame();
    atlas.touch(dummy_key(0));
    atlas.touch(dummy_key(1));
    let evicted = atlas.evict_unused();
    assert_eq!(evicted, 2);
    assert!(atlas.lookup(dummy_key(0)).is_some());
    assert!(atlas.lookup(dummy_key(1)).is_some());
    assert!(atlas.lookup(dummy_key(2)).is_none());
    assert!(atlas.lookup(dummy_key(3)).is_none());
    assert!(atlas.insert(dummy_key(99), 28, 28, 0, 28, &px).is_some());
}

#[test]
fn a_full_atlas_keeps_the_glyphs_of_text_drawn_from_the_cache() {
    let mut engine = TextEngine::new();
    let frame = |engine: &mut TextEngine, texts: &[&str]| {
        engine.prepare_frame();
        for text in texts {
            engine.shape_line_into(text, 0.0, 0.0, 16.0, 1.0, [1.0; 4], &mut Vec::new());
        }
    };
    frame(&mut engine, &["A", "B"]);
    assert_eq!(engine.atlas.entry_count(), 2);
    frame(&mut engine, &["A"]);
    engine.atlas_overflowed = true;
    frame(&mut engine, &[]);
    assert_eq!(engine.atlas.entry_count(), 1, "only the B was unused");
}

#[test]
fn text_engine_grows_atlas_for_many_large_sizes_without_overflow_loop() {
    // Reproduces the #182 audit case: printable ASCII at 9 sizes from 40..=128 px at 2x scale.
    let mut engine = TextEngine::new();
    let ascii: String = (33u8..=126u8).map(char::from).collect();
    let sizes = [40.0, 51.0, 62.0, 73.0, 84.0, 95.0, 106.0, 117.0, 128.0];
    let mut out = Vec::new();
    engine.prepare_frame();
    for (idx, &size) in sizes.iter().enumerate() {
        engine.shape_line_into(
            &ascii,
            0.0,
            idx as f32 * 140.0,
            size,
            2.0,
            [1.0; 4],
            &mut out,
        );
    }
    assert!(
        !engine.atlas_overflowed,
        "atlas should grow instead of overflowing"
    );
    assert!(
        engine.atlas.size > ATLAS_INITIAL_SIZE,
        "expected atlas to grow past {ATLAS_INITIAL_SIZE}, got {}",
        engine.atlas.size
    );
    // Compare against a single small-size pass to account for font ligatures (e.g. `<=`, `=>`).
    let mut baseline = Vec::new();
    let mut base_engine = TextEngine::new();
    base_engine.shape_line_into(&ascii, 0.0, 0.0, 16.0, 1.0, [1.0; 4], &mut baseline);
    assert_eq!(out.len(), baseline.len() * sizes.len());
    // Every UV stays valid in [0, 1] after mid-frame growth rescaling.
    for g in &out {
        assert!(g.uv_rect[0] >= 0.0 && g.uv_rect[1] >= 0.0);
        assert!(g.uv_rect[2] <= 1.0 && g.uv_rect[3] <= 1.0);
        assert!(g.uv_rect[2] > g.uv_rect[0] && g.uv_rect[3] > g.uv_rect[1]);
    }
}

#[test]
fn text_engine_renders_oversized_glyph_via_scaled_path() {
    // Reproduces the #182 audit case: 'W' at 1100 px, 2x scale.
    let mut engine = TextEngine::new();
    let mut out = Vec::new();
    engine.shape_line_into("W", 0.0, 0.0, 1100.0, 2.0, [1.0; 4], &mut out);
    assert_eq!(out.len(), 1, "oversized glyph must still emit a quad");
    assert!(
        out[0].rect[2] > 1000.0 && out[0].rect[3] > 1000.0,
        "scaled quad should preserve full physical size, got {:?}",
        out[0].rect
    );
    assert!(!engine.atlas_overflowed);
}

#[test]
fn italic_text_slants_its_own_font_when_there_is_no_italic_face() {
    let mut engine = TextEngine::new();
    let (weight, sans) = (FontWeight::Regular, FontFamily::Sans);
    let words = "For the lamp";
    let width = |engine: &mut TextEngine, italic| {
        engine
            .measure_text_with_style(words, 14.0, weight, sans, None, italic, 0.0)
            .0
    };
    assert_eq!(width(&mut engine, false), width(&mut engine, true));

    let mut drawn = |italic| {
        let layout = TextLayout {
            italic,
            ..TextLayout::default()
        };
        let mut out = Vec::new();
        engine.shape_text_with_layout_into(
            words, 0.0, 0.0, None, 14.0, weight, sans, 1.0, layout, [1.0; 4], &mut out,
        );
        out
    };
    let (upright, slanted) = (drawn(false), drawn(true));
    assert_eq!(upright.len(), slanted.len());
    assert!(!slanted.is_empty());
    assert_ne!(format!("{upright:?}"), format!("{slanted:?}"));
}
