//! Cryptographically secure password generation backed by the OS / Web CSPRNG.

const UPPER: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ";
const LOWER: &[u8] = b"abcdefghijkmnopqrstuvwxyz";
const DIGIT: &[u8] = b"23456789";
const SYM: &[u8] = b"!@#$%^&*-_+=";

/// Configuration for [`generate_password`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PasswordGeneratorConfig {
    /// Target password length in characters (clamped to at least the number of enabled classes).
    pub length: usize,
    /// Include uppercase ASCII letters (`A-Z`, excluding visually ambiguous `I`/`O`).
    pub uppercase: bool,
    /// Include lowercase ASCII letters (`a-z`, excluding visually ambiguous `l`).
    pub lowercase: bool,
    /// Include ASCII digits (`2-9`).
    pub digits: bool,
    /// Include punctuation symbols (`!@#$%^&*-_+=`).
    pub symbols: bool,
}

impl Default for PasswordGeneratorConfig {
    fn default() -> Self {
        Self {
            length: 16,
            uppercase: true,
            lowercase: true,
            digits: true,
            symbols: true,
        }
    }
}

impl PasswordGeneratorConfig {
    /// Creates the default 16-character configuration with all four character classes enabled.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            length: 16,
            uppercase: true,
            lowercase: true,
            digits: true,
            symbols: true,
        }
    }

    /// Sets the desired password length in characters.
    #[must_use]
    pub const fn length(mut self, length: usize) -> Self {
        self.length = length;
        self
    }

    /// Enables or disables uppercase letters.
    #[must_use]
    pub const fn uppercase(mut self, enabled: bool) -> Self {
        self.uppercase = enabled;
        self
    }

    /// Enables or disables lowercase letters.
    #[must_use]
    pub const fn lowercase(mut self, enabled: bool) -> Self {
        self.lowercase = enabled;
        self
    }

    /// Enables or disables digits.
    #[must_use]
    pub const fn digits(mut self, enabled: bool) -> Self {
        self.digits = enabled;
        self
    }

    /// Enables or disables symbols.
    #[must_use]
    pub const fn symbols(mut self, enabled: bool) -> Self {
        self.symbols = enabled;
        self
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn fill_csprng(buf: &mut [u8]) {
    getrandom::fill(buf).expect("OS CSPRNG unavailable");
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(
    inline_js = "export function eayui_fill_random_bytes(buf) { globalThis.crypto.getRandomValues(buf); }"
)]
extern "C" {
    fn eayui_fill_random_bytes(buf: &mut [u8]);
}

#[cfg(target_arch = "wasm32")]
fn fill_csprng(buf: &mut [u8]) {
    eayui_fill_random_bytes(buf);
}

fn next_csprng_u32() -> u32 {
    let mut bytes = [0u8; 4];
    fill_csprng(&mut bytes);
    u32::from_le_bytes(bytes)
}

/// Returns a uniformly distributed index in `0..bound` via rejection sampling (no modulo bias).
fn pick_unbiased(bound: usize, next_u32: &mut impl FnMut() -> u32) -> usize {
    debug_assert!(bound > 0 && bound <= u32::MAX as usize);
    let b = bound as u32;
    let limit = (u32::MAX / b) * b;
    loop {
        let v = next_u32();
        if v < limit {
            return (v % b) as usize;
        }
    }
}

fn generate_with_rng(
    config: &PasswordGeneratorConfig,
    next_u32: &mut impl FnMut() -> u32,
) -> String {
    let mut classes: Vec<&[u8]> = Vec::with_capacity(4);
    if config.uppercase {
        classes.push(UPPER);
    }
    if config.lowercase {
        classes.push(LOWER);
    }
    if config.digits {
        classes.push(DIGIT);
    }
    if config.symbols {
        classes.push(SYM);
    }
    if classes.is_empty() {
        classes.push(LOWER);
    }

    let pool: Vec<u8> = classes.iter().flat_map(|c| c.iter().copied()).collect();
    let len = config.length.max(classes.len());
    let mut out = Vec::with_capacity(len);
    for class in &classes {
        out.push(class[pick_unbiased(class.len(), next_u32)] as char);
    }
    while out.len() < len {
        out.push(pool[pick_unbiased(pool.len(), next_u32)] as char);
    }
    // Fisher-Yates shuffle so required character classes land in uniformly random positions.
    for i in (1..out.len()).rev() {
        let j = pick_unbiased(i + 1, next_u32);
        out.swap(i, j);
    }
    out.into_iter().collect()
}

/// Generates a cryptographically strong 16-character password using the OS / Web CSPRNG.
///
/// Guarantees at least one uppercase letter, lowercase letter, digit, and symbol, with
/// unbiased character selection and Fisher-Yates shuffling across all positions.
#[must_use]
pub fn generate_strong_password() -> String {
    generate_password(&PasswordGeneratorConfig::default())
}

/// Generates a cryptographically strong password matching `config` using the OS / Web CSPRNG.
#[must_use]
pub fn generate_password(config: &PasswordGeneratorConfig) -> String {
    let mut next = next_csprng_u32;
    generate_with_rng(config, &mut next)
}

/// Deterministically generates a strong 16-character password from `seed` for **tests only**.
///
/// Do not use this helper for real user credentials — use [`generate_strong_password`] or
/// [`generate_password`] instead.
#[must_use]
pub fn generate_strong_password_for_tests(seed: u64) -> String {
    let mut state = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let mut next = || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 32) as u32
    };
    generate_with_rng(&PasswordGeneratorConfig::default(), &mut next)
}
