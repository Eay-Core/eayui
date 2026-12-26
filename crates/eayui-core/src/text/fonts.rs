use super::TextEngine;
use crate::error::{EayError, Result};
use cosmic_text::fontdb::ID;

/// Registers app-provided font files before the first frame.
///
/// Passed to [`crate::EayApp::register_fonts`]. Each registered family can then be
/// selected with [`crate::FontFamily::Named`], or set as the theme's UI face through
/// [`crate::FontTokens::ui_family`].
pub struct FontRegistry<'a> {
    engine: &'a mut TextEngine,
}

impl<'a> FontRegistry<'a> {
    pub(crate) fn new(engine: &'a mut TextEngine) -> Self {
        Self { engine }
    }

    /// Loads a font file (TTF, OTF, or TTC bytes) and makes its family available as `family`.
    ///
    /// `family` must be the family name stored in the font file (for example
    /// `"Lobster"`). Files may contain several weights of one family; each is
    /// registered, and text picks the closest available weight.
    ///
    /// # Errors
    /// Returns [`EayError::InvalidFont`] if the bytes contain no font faces or none of
    /// them is named `family`. The registry is left unchanged in that case.
    pub fn register(&mut self, family: &'static str, data: impl Into<Vec<u8>>) -> Result<()> {
        self.engine.register_font(family, data.into())
    }
}

impl TextEngine {
    /// Loads `data` into the font database and checks that it provides `family`.
    /// Clears shaping and measurement caches so later text uses the new face.
    pub(crate) fn register_font(&mut self, family: &'static str, data: Vec<u8>) -> Result<()> {
        let db = self.font_system.db_mut();
        let before: Vec<ID> = db.faces().map(|face| face.id).collect();
        db.load_font_data(data);
        let added: Vec<ID> = db
            .faces()
            .map(|face| face.id)
            .filter(|id| !before.contains(id))
            .collect();
        let provides_family = db.faces().any(|face| {
            added.contains(&face.id) && face.families.iter().any(|(name, _)| name == family)
        });
        if !provides_family {
            let reason = if added.is_empty() {
                "the data contains no readable font faces"
            } else {
                "the font file does not contain this family name"
            };
            for id in added {
                db.remove_face(id);
            }
            return Err(EayError::InvalidFont { family, reason });
        }
        if !self.custom_families.contains(&family) {
            self.custom_families.push(family);
        }
        self.measure_cache.clear();
        self.shape_cache.clear();
        // A word may have fallen back to another face, or to none, without this one.
        self.font_system.shape_run_cache = cosmic_text::ShapeRunCache::default();
        self.clear_caret_caches();
        self.layout_epoch = self.layout_epoch.wrapping_add(1);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::{FontFamily, FontWeight};

    const JETBRAINS_MONO: &[u8] = include_bytes!("../../assets/JetBrainsMono-Regular.ttf");

    fn width(engine: &mut TextEngine, text: &str, family: FontFamily) -> f32 {
        engine
            .measure_text_styled(text, 16.0, FontWeight::Regular, family, None)
            .0
    }

    #[test]
    fn registered_family_is_used_for_measurement() {
        let mut engine = TextEngine::new();
        let sample = "Shaping uses the registered face";
        let sans = width(&mut engine, sample, FontFamily::Sans);
        FontRegistry::new(&mut engine)
            .register("JetBrains Mono", JETBRAINS_MONO)
            .expect("bundled font data should register");
        let named = width(&mut engine, sample, FontFamily::Named("JetBrains Mono"));
        let mono = width(&mut engine, sample, FontFamily::Mono);
        assert!(
            (named - mono).abs() < f32::EPSILON,
            "named {named} != mono {mono}"
        );
        assert!(
            (named - sans).abs() > 1.0,
            "registered face should not measure like Geist"
        );
    }

    #[test]
    fn a_font_registered_late_replaces_text_that_was_already_measured_and_shaped() {
        let mut engine = TextEngine::new();
        let (sample, late) = ("iiii WWWW", FontFamily::Named("JetBrains Mono"));
        let shape = |engine: &mut TextEngine| {
            let mut out = Vec::new();
            let weight = FontWeight::Regular;
            engine.shape_text_styled_into(
                sample, 0.0, 0.0, None, 16.0, weight, late, 1.0, [1.0; 4], &mut out,
            );
            out.last().expect("glyphs").rect[0]
        };
        let (width_before, last_before) = (width(&mut engine, sample, late), shape(&mut engine));
        let epoch = engine.layout_epoch();
        engine
            .register_font("JetBrains Mono", JETBRAINS_MONO.to_vec())
            .expect("bundled font data should register");
        assert_ne!(
            epoch,
            engine.layout_epoch(),
            "retained layouts must re-measure"
        );
        assert!((width(&mut engine, sample, late) - width_before).abs() > 1.0);
        assert!((shape(&mut engine) - last_before).abs() > 1.0);
    }

    #[test]
    fn a_font_registered_late_draws_the_characters_that_were_missing() {
        let mut engine = TextEngine::new();
        let db = engine.font_system.db_mut();
        let others: Vec<ID> = db
            .faces()
            .filter(|face| face.families[0].0 != "Geist")
            .map(|face| face.id)
            .collect();
        for id in others {
            db.remove_face(id);
        }
        let drawn = |engine: &mut TextEngine| {
            let mut out = Vec::new();
            let (weight, sans) = (FontWeight::Regular, FontFamily::Sans);
            engine.shape_text_styled_into(
                "\u{2560}", 0.0, 0.0, None, 16.0, weight, sans, 1.0, [1.0; 4], &mut out,
            );
            out.len()
        };
        assert_eq!(drawn(&mut engine), 0);
        engine
            .register_font("JetBrains Mono", JETBRAINS_MONO.to_vec())
            .expect("bundled font data should register");
        assert_eq!(drawn(&mut engine), 1);
    }

    #[test]
    fn unknown_family_falls_back_to_default_sans() {
        let mut engine = TextEngine::new();
        let sample = "Falls back predictably";
        let sans = width(&mut engine, sample, FontFamily::Sans);
        let unknown = width(&mut engine, sample, FontFamily::Named("No Such Brand"));
        assert!((unknown - sans).abs() < f32::EPSILON);
    }

    #[test]
    fn registering_wrong_family_name_is_rejected_and_leaves_db_unchanged() {
        let mut engine = TextEngine::new();
        let faces_before = engine.font_system.db().faces().count();
        let err = FontRegistry::new(&mut engine)
            .register("Brand Typeface", JETBRAINS_MONO)
            .expect_err("family name mismatch should fail");
        assert!(matches!(err, EayError::InvalidFont { .. }));
        assert_eq!(engine.font_system.db().faces().count(), faces_before);
    }

    #[test]
    fn registering_non_font_bytes_is_rejected() {
        let mut engine = TextEngine::new();
        let err = FontRegistry::new(&mut engine)
            .register("Brand", b"not a font".to_vec())
            .expect_err("garbage bytes should fail");
        assert!(matches!(err, EayError::InvalidFont { .. }));
    }
}
