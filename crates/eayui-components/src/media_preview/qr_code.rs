//! Pure-Rust scannable QR Code encoder (ISO/IEC 18004 Versions 1–4, Byte mode,
//! ECC Level L, full GF(256) Reed-Solomon) and GPU [`QrCode`] widget.

use std::borrow::Cow;

use eayui_core::{
    Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_mono,
};

use crate::BORDER_W;

/// Encoded square boolean QR matrix (`size × size`) ready for GPU rendering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrMatrix {
    /// QR version (`1..=4`).
    pub version: u8,
    /// Matrix width and height in modules (`21`, `25`, `29`, or `33`).
    pub size: usize,
    /// Row-major module bits (`true` = dark module).
    pub modules: Vec<bool>,
}

impl QrMatrix {
    /// Returns whether module `(x, y)` is dark.
    #[must_use]
    pub fn get(&self, x: usize, y: usize) -> bool {
        self.modules
            .get(y * self.size + x)
            .copied()
            .unwrap_or(false)
    }
}

/// Encodes `data` into a standards-compliant Version 1–4 Byte-mode QR code (ECC Level L).
///
/// Payloads exceeding Version 4 capacity (`78` bytes) are safely truncated to 78 bytes.
#[must_use]
pub fn encode_qr(data: &str) -> QrMatrix {
    let bytes = data.as_bytes();
    let (ver, data_cw, ecc_cw, align_pos): (u8, usize, usize, Option<usize>) = if bytes.len() <= 17
    {
        (1, 19, 7, None)
    } else if bytes.len() <= 32 {
        (2, 34, 10, Some(18))
    } else if bytes.len() <= 53 {
        (3, 55, 15, Some(22))
    } else {
        (4, 80, 20, Some(26))
    };
    let payload = &bytes[..bytes.len().min(data_cw.saturating_sub(2))];
    let size = (17 + 4 * ver) as usize;

    // 1. Build Byte-mode bit stream: mode (0100), 8-bit count, payload, terminator, pad bytes
    let mut bits: Vec<bool> = Vec::with_capacity(data_cw * 8);
    push_bits(&mut bits, 0b0100, 4);
    push_bits(&mut bits, payload.len() as u32, 8);
    for &b in payload {
        push_bits(&mut bits, u32::from(b), 8);
    }
    let cap_bits = data_cw * 8;
    bits.extend(std::iter::repeat_n(
        false,
        4.min(cap_bits.saturating_sub(bits.len())),
    ));
    while !bits.len().is_multiple_of(8) {
        bits.push(false);
    }
    let mut codewords = Vec::with_capacity(data_cw + ecc_cw);
    for chunk in bits.as_chunks::<8>().0 {
        let mut v = 0u8;
        for &bit in chunk {
            v = (v << 1) | u8::from(bit);
        }
        codewords.push(v);
    }
    let pad = [0xECu8, 0x11u8];
    let mut pi = 0usize;
    while codewords.len() < data_cw {
        codewords.push(pad[pi & 1]);
        pi += 1;
    }

    // 2. Append GF(256) Reed-Solomon ECC codewords (primitive poly 0x11D)
    let ecc = rs_compute(&codewords, ecc_cw);
    codewords.extend_from_slice(&ecc);

    // 3. Place function patterns (finder, separator, alignment, timing, dark module, format reserve)
    let mut modules = vec![false; size * size];
    let mut is_func = vec![false; size * size];
    place_finder(&mut modules, &mut is_func, size, 0, 0);
    place_finder(&mut modules, &mut is_func, size, size - 7, 0);
    place_finder(&mut modules, &mut is_func, size, 0, size - 7);
    if let Some(ap) = align_pos {
        place_alignment(&mut modules, &mut is_func, size, ap, ap);
    }
    for i in 8..(size - 8) {
        set_func(&mut modules, &mut is_func, size, i, 6, i % 2 == 0);
        set_func(&mut modules, &mut is_func, size, 6, i, i % 2 == 0);
    }
    set_func(&mut modules, &mut is_func, size, 8, size - 8, true);
    reserve_format(&mut is_func, size);

    // 4. Zig-zag data bit placement
    let mut bit_idx = 0usize;
    let total_bits = codewords.len() * 8;
    let mut upward = true;
    let mut right = size as isize - 1;
    while right >= 1 {
        if right == 6 {
            right -= 1;
        }
        for step in 0..size {
            let y = if upward { size - 1 - step } else { step };
            for dx in [0isize, -1] {
                let x = (right + dx) as usize;
                let idx = y * size + x;
                if !is_func[idx] {
                    let bit = if bit_idx < total_bits {
                        ((codewords[bit_idx >> 3] >> (7 - (bit_idx & 7))) & 1) != 0
                    } else {
                        false
                    };
                    modules[idx] = bit;
                    bit_idx += 1;
                }
            }
        }
        upward = !upward;
        right -= 2;
    }

    // 5. Evaluate masks 0..=7 and pick lowest penalty (checkerboard + balance)
    let mut best_mask = 0u8;
    let mut best_score = u32::MAX;
    let mut best_mods = modules.clone();
    for mask in 0u8..8 {
        let mut cand = modules.clone();
        for y in 0..size {
            for x in 0..size {
                if !is_func[y * size + x] && mask_cond(mask, x, y) {
                    cand[y * size + x] = !cand[y * size + x];
                }
            }
        }
        write_format_bits(&mut cand, size, mask);
        let score = penalty_score(&cand, size);
        if score < best_score {
            best_score = score;
            best_mask = mask;
            best_mods = cand;
        }
    }
    let _ = best_mask;
    QrMatrix {
        version: ver,
        size,
        modules: best_mods,
    }
}

fn push_bits(out: &mut Vec<bool>, val: u32, len: u32) {
    for i in (0..len).rev() {
        out.push(((val >> i) & 1) != 0);
    }
}

fn gf_mul(mut a: u8, mut b: u8) -> u8 {
    let mut res = 0u8;
    for _ in 0..8 {
        if (b & 1) != 0 {
            res ^= a;
        }
        let hi = (a & 0x80) != 0;
        a <<= 1;
        if hi {
            a ^= 0x1D;
        }
        b >>= 1;
    }
    res
}

fn rs_compute(data: &[u8], degree: usize) -> Vec<u8> {
    let mut poly = vec![0u8; degree];
    poly[degree - 1] = 1;
    let mut root = 1u8;
    for _ in 0..degree {
        for j in 0..degree {
            poly[j] = gf_mul(poly[j], root);
            if j + 1 < degree {
                poly[j] ^= poly[j + 1];
            }
        }
        root = gf_mul(root, 0x02);
    }
    let mut rem = vec![0u8; degree];
    for &b in data {
        let factor = b ^ rem[0];
        rem.rotate_left(1);
        rem[degree - 1] = 0;
        for (r, &g) in rem.iter_mut().zip(poly.iter()) {
            *r ^= gf_mul(g, factor);
        }
    }
    rem
}

fn set_func(m: &mut [bool], f: &mut [bool], size: usize, x: usize, y: usize, val: bool) {
    m[y * size + x] = val;
    f[y * size + x] = true;
}

fn place_finder(m: &mut [bool], f: &mut [bool], size: usize, ox: usize, oy: usize) {
    for dy in -1isize..=7 {
        for dx in -1isize..=7 {
            let x = ox as isize + dx;
            let y = oy as isize + dy;
            if x >= 0 && y >= 0 && (x as usize) < size && (y as usize) < size {
                let dark = (0..=6).contains(&dx)
                    && (0..=6).contains(&dy)
                    && (dx == 0
                        || dx == 6
                        || dy == 0
                        || dy == 6
                        || ((2..=4).contains(&dx) && (2..=4).contains(&dy)));
                set_func(m, f, size, x as usize, y as usize, dark);
            }
        }
    }
}

fn place_alignment(m: &mut [bool], f: &mut [bool], size: usize, cx: usize, cy: usize) {
    for dy in -2isize..=2 {
        for dx in -2isize..=2 {
            let dark = dx.abs().max(dy.abs()) != 1;
            set_func(
                m,
                f,
                size,
                (cx as isize + dx) as usize,
                (cy as isize + dy) as usize,
                dark,
            );
        }
    }
}

fn reserve_format(f: &mut [bool], size: usize) {
    for i in 0..9 {
        if i != 6 {
            f[8 * size + i] = true;
            f[i * size + 8] = true;
        }
    }
    for i in 0..8 {
        f[8 * size + (size - 1 - i)] = true;
        f[(size - 1 - i) * size + 8] = true;
    }
}

fn mask_cond(mask: u8, x: usize, y: usize) -> bool {
    match mask {
        0 => (x + y).is_multiple_of(2),
        1 => y.is_multiple_of(2),
        2 => x.is_multiple_of(3),
        3 => (x + y).is_multiple_of(3),
        4 => ((y / 2) + (x / 3)).is_multiple_of(2),
        5 => ((x * y) % 2) + ((x * y) % 3) == 0,
        6 => (((x * y) % 2) + ((x * y) % 3)).is_multiple_of(2),
        _ => (((x + y) % 2) + ((x * y) % 3)).is_multiple_of(2),
    }
}

/// Precomputed 15-bit BCH format info strings for ECC Level L (`01`) and masks `0..=7`.
const FORMAT_BITS_L: [u16; 8] = [
    0x77C4, 0x72F3, 0x7DAA, 0x789D, 0x662F, 0x6318, 0x6C41, 0x6976,
];

fn write_format_bits(m: &mut [bool], size: usize, mask: u8) {
    let bits = FORMAT_BITS_L[(mask & 7) as usize];
    for i in 0..6 {
        let b = ((bits >> i) & 1) != 0;
        m[8 * size + i] = b;
        m[(size - 1 - i) * size + 8] = b;
    }
    let b6 = ((bits >> 6) & 1) != 0;
    let b7 = ((bits >> 7) & 1) != 0;
    let b8 = ((bits >> 8) & 1) != 0;
    m[8 * size + 7] = b6;
    m[8 * size + 8] = b7;
    m[7 * size + 8] = b8;
    m[(size - 7) * size + 8] = b6;
    m[8 * size + (size - 8)] = b7;
    m[8 * size + (size - 7)] = b8;
    for i in 9..15 {
        let b = ((bits >> i) & 1) != 0;
        m[(14 - i) * size + 8] = b;
        m[8 * size + (size - 15 + i)] = b;
    }
}

fn penalty_score(m: &[bool], size: usize) -> u32 {
    let mut score = 0u32;
    let dark = m.iter().filter(|&&b| b).count() as i32;
    let total = (size * size) as i32;
    score += ((dark * 20 / total - 10).unsigned_abs()) * 10;
    for y in 0..size {
        let mut run = 1u32;
        for x in 1..size {
            if m[y * size + x] == m[y * size + x - 1] {
                run += 1;
                if run == 5 {
                    score += 3;
                } else if run > 5 {
                    score += 1;
                }
            } else {
                run = 1;
            }
        }
    }
    score
}

/// Per-instance style overrides for [`QrCode`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct QrCodeStyle {
    /// Quiet-zone background colour (defaults to crisp white for maximum scan reliability).
    pub bg: Option<Rgba>,
    /// Dark module foreground colour (defaults to deep ink black).
    pub fg: Option<Rgba>,
    /// Outer frame border colour.
    pub border: Option<Rgba>,
    /// Outer corner radius.
    pub radius: Option<f32>,
}

/// Resolved visual tokens for [`QrCode`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedQrCodeStyle {
    /// Quiet-zone background colour.
    pub bg: Rgba,
    /// Module foreground colour.
    pub fg: Rgba,
    /// Outer border colour.
    pub border: Rgba,
    /// Corner radius.
    pub radius: f32,
}

/// Resolves [`QrCode`] visual tokens from `theme` and `overrides`.
#[must_use]
pub fn resolve_qr_code_style(theme: &EayTheme, overrides: QrCodeStyle) -> ResolvedQrCodeStyle {
    let c = &theme.colors;
    ResolvedQrCodeStyle {
        bg: overrides.bg.unwrap_or(Rgba::rgba8(255, 255, 255, 255)),
        fg: overrides.fg.unwrap_or(Rgba::rgba8(12, 12, 16, 255)),
        border: overrides.border.unwrap_or(c.border),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
    }
}

/// Pure-Rust GPU [`QrCode`] widget rendering scannable ISO/IEC 18004 QR matrices.
#[derive(Debug, Clone)]
pub struct QrCode<'a> {
    value: Cow<'a, str>,
    size: f32,
    rounded_modules: bool,
    label: Option<Cow<'a, str>>,
    caption: Option<Cow<'a, str>>,
    on_copy: Option<ActionId>,
    style: QrCodeStyle,
}

impl<'a> QrCode<'a> {
    /// Creates a new [`QrCode`] encoding `value`.
    #[must_use]
    pub fn new(value: impl Into<Cow<'a, str>>) -> Self {
        Self {
            value: value.into(),
            size: 168.0,
            rounded_modules: false,
            label: None,
            caption: None,
            on_copy: None,
            style: QrCodeStyle::default(),
        }
    }

    /// Sets the square QR code canvas size in logical pixels (default `168.0`).
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.clamp(96.0, 320.0);
        self
    }

    /// Renders slightly rounded dots instead of sharp square modules.
    #[must_use]
    pub const fn rounded_modules(mut self, rounded: bool) -> Self {
        self.rounded_modules = rounded;
        self
    }

    /// Sets an optional title displayed above or below the matrix.
    #[must_use]
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets an optional subtitle/payload caption below the matrix.
    #[must_use]
    pub fn caption(mut self, caption: impl Into<Cow<'a, str>>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Action fired when clicking the QR card or Copy payload button.
    #[must_use]
    pub fn on_copy(mut self, action: impl Into<Action>) -> Self {
        self.on_copy = Some(action.into().id());
        self
    }

    /// Applies per-instance colour and radius overrides.
    #[must_use]
    pub const fn style(mut self, style: QrCodeStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the GPU [`QrCode`] node tree into `arena`.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_qr_code_style(theme, self.style);
        let c = &theme.colors;
        let matrix = encode_qr(self.value.as_ref());
        let quiet = 12.0;
        let inner = (self.size - quiet * 2.0).max(60.0);
        let cell = (inner / matrix.size as f32).floor().max(2.0);
        let grid_px = cell * matrix.size as f32;
        let mod_radius = if self.rounded_modules {
            cell * 0.32
        } else {
            0.0
        };

        // Emit horizontal run-length merged dark strips per row (super fast GPU instancing!)
        let mut rects = Vec::new();
        for y in 0..matrix.size {
            let mut x = 0usize;
            while x < matrix.size {
                if !matrix.get(x, y) {
                    x += 1;
                    continue;
                }
                let start = x;
                if self.rounded_modules {
                    x += 1;
                } else {
                    while x < matrix.size && matrix.get(x, y) {
                        x += 1;
                    }
                }
                let run_w = (x - start) as f32 * cell;
                rects.push(
                    div()
                        .absolute()
                        .inset(Some(y as f32 * cell), None, None, Some(start as f32 * cell))
                        .w(run_w)
                        .h(cell)
                        .rounded(mod_radius)
                        .bg(s.fg)
                        .build(arena),
                );
            }
        }

        let matrix_box = div().w(grid_px).h(grid_px).children(rects).build(arena);

        let qr_plate = div()
            .row()
            .items_center()
            .justify_center()
            .p(quiet)
            .bg(s.bg)
            .rounded(s.radius)
            .border(BORDER_W, s.border)
            .accessible(
                eayui_core::Accessible::new(
                    eayui_core::AccessRole::Image,
                    self.label.as_deref().unwrap_or("QR code"),
                )
                .description(self.value.as_ref()),
            )
            .child(matrix_box)
            .build(arena);

        let mut kids = vec![qr_plate];
        if let Some(ref lbl) = self.label {
            kids.push(text_medium(arena, lbl.as_ref(), c.text, 12.0));
        }
        if let Some(ref cap) = self.caption {
            kids.push(text(arena, cap.as_ref(), c.text_muted, 10.5));
        }
        if let Some(act) = self.on_copy {
            kids.push(
                div()
                    .px(8.0)
                    .py(3.0)
                    .rounded(theme.radius.sm)
                    .bg(c.elevated)
                    .border(BORDER_W, c.border)
                    .hover_bg(c.hover)
                    .on_click(Action::from_id(act))
                    .accessible(eayui_core::Accessible::new(
                        eayui_core::AccessRole::Button,
                        "Copy QR code payload",
                    ))
                    .child(text_mono(
                        arena,
                        format!("V{} · Copy", matrix.version),
                        c.text_secondary,
                        10.0,
                    ))
                    .build(arena),
            );
        }

        div()
            .col()
            .items_center()
            .gap(6.0)
            .children(kids)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_qr_selects_version_and_draws_finder_patterns() {
        let m = encode_qr("https://eayui.dev");
        assert_eq!(m.version, 1);
        assert_eq!(m.size, 21);
        assert!(m.get(0, 0));
        assert!(m.get(3, 3));
        assert!(!m.get(1, 1));
    }
}
