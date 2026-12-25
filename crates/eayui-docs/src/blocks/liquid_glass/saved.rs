//! Keeps the glass tuning of this site between visits, in `localStorage`, and in shared links.
//! Apart from `tuning`, whose code is shown with the `glass-01` block.

use super::tuning::{KNOBS, LIGHT, SLIDER, Tune};
use eayui_core::UiArena;

/// `localStorage` key: six multipliers then the light flag, comma separated.
const PREF_KEY: &str = "eayui.glass-tune.v1";

/// Tuning saved by an earlier visit, loaded once.
fn saved() -> Option<Tune> {
    static SAVED: std::sync::OnceLock<Option<Tune>> = std::sync::OnceLock::new();
    *SAVED.get_or_init(|| {
        crate::browser_interop::load_pref(PREF_KEY).and_then(|raw| Tune::decode(&raw))
    })
}

/// Writes `tune` to storage when it differs from the last write.
fn persist(tune: Tune) {
    static LAST: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    let enc = tune.encode();
    if let Ok(mut last) = LAST.lock()
        && *last != enc
    {
        // The first read just mirrors what is stored; skip that write.
        if !last.is_empty() || saved() != Some(tune) {
            crate::browser_interop::save_pref(PREF_KEY, &enc);
        }
        *last = enc;
    }
}

impl Tune {
    fn encode(self) -> String {
        let mut out: Vec<String> = self.k.iter().map(|v| format!("{v:.3}")).collect();
        out.push(if self.light { "1" } else { "0" }.into());
        out.join(",")
    }

    fn decode(raw: &str) -> Option<Self> {
        let parts: Vec<&str> = raw.trim().split(',').collect();
        if parts.len() != 7 {
            return None;
        }
        let mut k = [1.0; 6];
        for (i, &(_, min, max, _)) in KNOBS.iter().enumerate() {
            k[i] = parts[i].parse::<f32>().ok()?.clamp(min, max);
        }
        Some(Self {
            k,
            light: parts[6] == "1",
        })
    }

    /// The tuning of this site: starts as saved by an earlier visit, and is saved again.
    pub(crate) fn read(arena: &mut UiArena) -> Self {
        let tune = Self::from_panel(arena, saved().unwrap_or_default());
        persist(tune);
        tune
    }

    /// Writes six multiplier values into the arena auto-state sliders and persists them.
    pub(crate) fn write_multipliers(arena: &mut UiArena, k: [f32; 6]) {
        for (i, &(_, min, max, _)) in KNOBS.iter().enumerate() {
            let clamped = k[i].clamp(min, max);
            let ratio = ((clamped - min) / (max - min)).clamp(0.0, 1.0);
            arena.set_auto_ratio(SLIDER + i as u64, ratio);
        }
        let tune = Self {
            k,
            light: arena.auto_bool(LIGHT, false),
        };
        persist(tune);
    }

    /// Compact URL-safe encoding (`1.00,1.00,1.00,1.00,1.00,1.00`) for shareable links.
    #[must_use]
    pub(crate) fn encode_compact(self) -> String {
        self.k
            .iter()
            .map(|v| format!("{v:.2}"))
            .collect::<Vec<_>>()
            .join(",")
    }

    /// Parses six comma-separated multipliers from a shareable URL query parameter.
    #[must_use]
    pub(crate) fn decode_compact(raw: &str) -> Option<[f32; 6]> {
        let parts: Vec<&str> = raw.trim().split(',').collect();
        if parts.len() != 6 {
            return None;
        }
        let mut out = [1.0; 6];
        for (i, &(_, min, max, _)) in KNOBS.iter().enumerate() {
            out[i] = parts[i].parse::<f32>().ok()?.clamp(min, max);
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tune_should_round_trip_through_storage_string() {
        let t = Tune {
            k: [2.0, 0.5, 0.0, 1.5, 1.0, 1.2],
            light: true,
        };
        assert_eq!(Tune::decode(&t.encode()), Some(t));
        assert_eq!(Tune::decode("garbage"), None);
        // Out-of-range values are clamped, not rejected.
        assert_eq!(Tune::decode("9,1,1,1,1,1,0").map(|t| t.k[0]), Some(2.5));
    }
}
