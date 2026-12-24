//! The label under the pointer where the desktop does not draw one.

use crate::element::{DragOut, FontWeight};
use crate::text::{RasterLine, TextEngine};
use crate::theme::{EayTheme, Rgba};

/// Longest name shown, in characters.
const LONGEST: usize = 32;

/// An opaque picture in device pixels, four bytes each: blue, green, red and alpha.
pub(super) struct Picture {
    pub(super) width: u16,
    pub(super) height: u16,
    pub(super) bgra: Vec<u8>,
}

impl Picture {
    fn fill(&mut self, (x, y, w, h): (i32, i32, i32, i32), color: Rgba, alpha: f32) {
        let (width, height) = (i32::from(self.width), i32::from(self.height));
        for row in y.max(0)..(y + h).min(height) {
            for column in x.max(0)..(x + w).min(width) {
                let at = (row * width + column) as usize * 4;
                for (byte, new) in self.bgra[at..].iter_mut().zip([color.b, color.g, color.r]) {
                    *byte = (f32::from(*byte) * (1.0 - alpha) + new * 255.0 * alpha).round() as u8;
                }
            }
        }
    }

    /// Writes a line of text in the middle of the height.
    fn write(&mut self, line: &RasterLine, x: i32, color: Rgba) {
        let y = (i32::from(self.height) - line.height) / 2;
        for &(dx, dy, alpha) in &line.pixels {
            self.fill((x + dx, y + dy, 1, 1), color, alpha);
        }
    }
}

/// Draws the name of the first file, and the number of files when there are more.
pub(super) fn draw(
    engine: &mut TextEngine,
    theme: &EayTheme,
    content: &DragOut,
    scale: f32,
) -> Picture {
    let name = short(&name_of(content));
    let count = content.files.len();
    let badge = (count > 1).then(|| count.to_string());
    let px = |logical: f32| (logical * scale).round() as i32;
    let size = 13.0 * scale;
    let mut shape = |text: &str| engine.raster_line(text, size, FontWeight::Medium);
    let name = shape(&name);
    let badge = badge.map(|text| shape(&text));
    let (pad, height) = (px(10.0), px(28.0));
    let badge_width = badge
        .as_ref()
        .map_or(0, |b| (b.width + px(10.0)).max(px(18.0)));
    let gap = if badge.is_some() { px(8.0) } else { 0 };
    let width = pad * 2 + name.width + gap + badge_width;

    let mut picture = Picture {
        width: width as u16,
        height: height as u16,
        bgra: vec![255; (width * height * 4) as usize],
    };
    let colors = &theme.colors;
    let line = px(1.0).max(1);
    picture.fill((0, 0, width, height), colors.elevated, 1.0);
    picture.fill((0, 0, width, height), colors.border, colors.border.a);
    let inner = (line, line, width - line * 2, height - line * 2);
    picture.fill(inner, colors.elevated, 1.0);
    picture.write(&name, pad, colors.text);
    if let Some(badge) = badge {
        let x = pad + name.width + gap;
        let top = px(5.0);
        picture.fill((x, top, badge_width, height - top * 2), colors.accent, 1.0);
        picture.write(
            &badge,
            x + (badge_width - badge.width) / 2,
            colors.on_accent,
        );
    }
    picture
}

fn name_of(content: &DragOut) -> String {
    match content.files.first() {
        Some(path) => path
            .file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy()
            .into_owned(),
        None => {
            let text = content.text.as_deref().unwrap_or_default().trim();
            text.lines().next().unwrap_or_default().to_owned()
        }
    }
}

/// Cuts the middle out, so the file extension stays.
fn short(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    if chars.len() <= LONGEST {
        return name.to_owned();
    }
    let (start, end) = (LONGEST - 12, chars.len() - 11);
    chars[..start]
        .iter()
        .chain(&['…'])
        .chain(&chars[end..])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_names_keep_their_extension() {
        let name = short("a very long file name that nobody can read.tar.gz");
        assert_eq!(name.chars().count(), LONGEST);
        assert!(
            name.starts_with("a very long") && name.ends_with("read.tar.gz"),
            "{name}"
        );
        assert_eq!(short("logo.png"), "logo.png");
    }

    #[test]
    fn several_files_show_their_number() {
        let mut engine = TextEngine::new();
        let theme = EayTheme::dark();
        let mut draw = |files: &[&str]| draw(&mut engine, &theme, &DragOut::files(files), 2.0);
        let (one, two) = (draw(&["/a/logo.png"]), draw(&["/a/logo.png", "/b"]));
        assert_eq!(one.height, 56);
        assert_eq!(one.bgra.len(), usize::from(one.width) * 56 * 4);
        assert!(two.width > one.width);
        // The name is drawn: more than the two colours of the empty label.
        let mut colors: Vec<_> = one.bgra.chunks(4).collect();
        colors.sort_unstable();
        colors.dedup();
        assert!(colors.len() > 2);
    }
}
