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
/// the bundled set when shaped as sans (Inter) text.
#[test]
fn bundled_fonts_cover_symbols_box_drawing_and_arabic() {
    use cosmic_text::{Attrs, Buffer, Family, Metrics, Shaping};
    let mut db = super::bundled_font_db();
    db.set_sans_serif_family("Inter");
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

#[test]
fn native_engine_system_fonts_never_add_missing_cjk_glyphs() {
    // Bundled fonts are Latin, Arabic, and symbols only. System fonts (loaded on
    // native) must not leave more CJK glyphs unrendered than the bundled set alone.
    let sample = "日本語 中文字 한국어";
    let mut bundled = FontSystem::new_with_locale_and_db("en-US".to_string(), bundled_font_db());
    let mut engine = TextEngine::new();
    let with_system = missing_glyphs(&mut engine.font_system, sample);
    let without_system = missing_glyphs(&mut bundled, sample);
    assert!(
        with_system <= without_system,
        "system fonts left {with_system} missing glyphs, bundled-only left {without_system}"
    );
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
        .register_font(
            EMOJI,
            include_bytes!("../../assets/NotoColorEmoji.ttf").to_vec(),
        )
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
