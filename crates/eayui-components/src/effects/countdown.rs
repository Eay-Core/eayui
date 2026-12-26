//! `Countdown`: days / hours / minutes / seconds tiles that roll on change.

use crate::{AnimatePreset, AnimatedSwitcher};
use eayui_core::{
    AccessRole, Accessible, EayTheme, NodeId, UiArena, div, text, text_mono, text_semibold,
};

/// Splits `secs` into `[days, hours, minutes, seconds]`.
#[must_use]
pub const fn split_duration(secs: u64) -> [u64; 4] {
    [secs / 86_400, secs / 3_600 % 24, secs / 60 % 60, secs % 60]
}

/// Launch / sale countdown. Each unit sits in its own tile and the number
/// slides up whenever it changes. Pass the remaining seconds every frame
/// (e.g. from your clock); hide the day tile with `.show_days(false)`.
#[derive(Debug, Clone, Copy)]
pub struct Countdown {
    key: u64,
    remaining_secs: u64,
    show_days: bool,
    labels: bool,
    size: f32,
}

impl Countdown {
    /// Creates a countdown showing `remaining_secs`; `key` must be stable.
    #[must_use]
    pub const fn new(key: u64, remaining_secs: u64) -> Self {
        Self {
            key,
            remaining_secs,
            show_days: true,
            labels: true,
            size: 28.0,
        }
    }

    /// Shows the day tile (default `true`).
    #[must_use]
    pub const fn show_days(mut self, show: bool) -> Self {
        self.show_days = show;
        self
    }

    /// Shows `Days / Hours / ...` captions under the tiles (default `true`).
    #[must_use]
    pub const fn labels(mut self, labels: bool) -> Self {
        self.labels = labels;
        self
    }

    /// Digit font size in logical pixels (default `28.0`).
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Emits the countdown into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let parts = split_duration(self.remaining_secs);
        let names = ["Days", "Hours", "Minutes", "Seconds"];
        let first = usize::from(!self.show_days);
        let whole: Vec<_> = (first..4)
            .map(|i| format!("{} {}", parts[i], names[i]))
            .collect();
        let mut kids = Vec::with_capacity(7);
        for i in first..4 {
            if i > first {
                kids.push(text_semibold(arena, ":", c.text_muted, self.size * 0.8));
            }
            let digits = text_mono(arena, format!("{:02}", parts[i]), c.text, self.size);
            let rolling = AnimatedSwitcher::new(self.key ^ (i as u64) << 56, parts[i], digits)
                .preset(AnimatePreset::SlideUp)
                .distance(self.size * 0.5)
                .duration_ms(theme.motion.fast_ms.max(120))
                .w_full(false)
                .build(arena);
            let tile = div()
                .row()
                .justify_center()
                .min_w(self.size * 1.9)
                .px(theme.space.sm)
                .py(theme.space.sm)
                .bg(c.elevated)
                .border(1.0, c.border)
                .rounded(theme.radius.md)
                .clip()
                .child(rolling)
                .build(arena);
            let mut col = vec![tile];
            if self.labels {
                col.push(text(
                    arena,
                    names[i],
                    c.text_muted,
                    theme.type_scale.caption,
                ));
            }
            kids.push(
                div()
                    .col()
                    .items_center()
                    .gap(theme.space.xs)
                    .children(col)
                    .build(arena),
            );
        }
        div()
            .row()
            .items_start()
            .gap(theme.space.sm)
            .accessible(Accessible::new(AccessRole::Label, whole.join(" ")))
            .children(kids)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_duration_should_carry_units() {
        assert_eq!(split_duration(0), [0, 0, 0, 0]);
        assert_eq!(split_duration(90_061), [1, 1, 1, 1]);
        assert_eq!(split_duration(86_399), [0, 23, 59, 59]);
    }
}
