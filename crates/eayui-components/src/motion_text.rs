//! Text & strip motion components: [`AnimatedNumber`] (count-up), [`Typewriter`]
//! (character reveal for AI streaming) and [`Marquee`] (endless scrolling strip).
//! All three snap to their final state under `UiArena::reduced_motion`.

use crate::format_number;
use eayui_core::{
    Easing, EayTheme, FontFamily, FontWeight, NodeId, Rgba, UiArena, div, text_with_family,
};

const NUMBER_KEY: u64 = 0x4E55_4D00_0000_0000;
const TYPE_KEY: u64 = 0x5459_5045_0000_0000;
const MARQUEE_KEY: u64 = 0x4D41_5251_0000_0000;

/// Shared text appearance for the motion text components.
#[derive(Debug, Clone, Copy, Default)]
struct TextLook {
    size: Option<f32>,
    color: Option<Rgba>,
    weight: Option<FontWeight>,
    mono: bool,
}

impl TextLook {
    fn emit(self, arena: &mut UiArena, theme: &EayTheme, content: String) -> NodeId {
        text_with_family(
            arena,
            content,
            self.color.unwrap_or(theme.colors.text),
            self.size.unwrap_or(theme.type_scale.body),
            self.weight.unwrap_or(FontWeight::Regular),
            if self.mono {
                FontFamily::Mono
            } else {
                FontFamily::Sans
            },
        )
    }
}

macro_rules! text_look_setters {
    () => {
        /// Font size in px (default `theme.type_scale.body`).
        #[must_use]
        pub const fn size(mut self, size: f32) -> Self {
            self.look.size = Some(size);
            self
        }

        /// Text color (default `theme.colors.text`).
        #[must_use]
        pub const fn color(mut self, color: Rgba) -> Self {
            self.look.color = Some(color);
            self
        }

        /// Font weight (default regular).
        #[must_use]
        pub const fn weight(mut self, weight: FontWeight) -> Self {
            self.look.weight = Some(weight);
            self
        }

        /// Uses JetBrains Mono (equal-width digits stop count-ups from jittering).
        #[must_use]
        pub const fn mono(mut self, mono: bool) -> Self {
            self.look.mono = mono;
            self
        }
    };
}

/// Number that counts toward `value` whenever it changes (KPIs, prices, scores).
#[derive(Debug, Clone)]
pub struct AnimatedNumber {
    key: u64,
    value: f64,
    from: f64,
    decimals: u8,
    grouping: bool,
    prefix: String,
    suffix: String,
    duration_ms: Option<u32>,
    look: TextLook,
}

impl AnimatedNumber {
    /// Creates a counter identified by `key`; the first frame counts up from `0`.
    #[must_use]
    pub fn new(key: u64, value: f64) -> Self {
        Self {
            key,
            value,
            from: 0.0,
            decimals: 0,
            grouping: true,
            prefix: String::new(),
            suffix: String::new(),
            duration_ms: None,
            look: TextLook::default(),
        }
    }

    /// Value shown on the very first frame (default `0`).
    #[must_use]
    pub const fn from(mut self, from: f64) -> Self {
        self.from = from;
        self
    }

    /// Fixed decimal places (default `0`).
    #[must_use]
    pub const fn decimals(mut self, decimals: u8) -> Self {
        self.decimals = decimals;
        self
    }

    /// Thousands separators (default `true`).
    #[must_use]
    pub const fn grouping(mut self, grouping: bool) -> Self {
        self.grouping = grouping;
        self
    }

    /// Text before the number, e.g. `"$"`.
    #[must_use]
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = prefix.into();
        self
    }

    /// Text after the number, e.g. `"%"`.
    #[must_use]
    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = suffix.into();
        self
    }

    /// Count duration (default `3 × theme.motion.normal_ms`).
    #[must_use]
    pub const fn duration_ms(mut self, ms: u32) -> Self {
        self.duration_ms = Some(ms);
        self
    }

    text_look_setters!();

    /// Emits the counter text node.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let ms = self.duration_ms.unwrap_or(theme.motion.normal_ms * 3);
        let target = self.value as f32;
        let shown = arena.animate_tween_from(
            NUMBER_KEY ^ self.key,
            self.from as f32,
            target,
            ms as f32 / 1000.0,
            Easing::EaseOut,
        );
        // The tween runs in f32; print the exact f64 once it has landed.
        let value = if (shown - target).abs() <= f32::EPSILON {
            self.value
        } else {
            f64::from(shown)
        };
        let label = format!(
            "{}{}{}",
            self.prefix,
            format_number(value, self.decimals, self.grouping),
            self.suffix
        );
        self.look.emit(arena, theme, label)
    }
}

/// Reveals `text` character by character; when `text` grows (streamed AI tokens)
/// it keeps typing from where it was. Use a new `key` for an unrelated message.
#[derive(Debug, Clone)]
pub struct Typewriter {
    key: u64,
    text: String,
    cps: f32,
    cursor: bool,
    look: TextLook,
}

impl Typewriter {
    /// Creates a typewriter identified by `key`.
    #[must_use]
    pub fn new(key: u64, text: impl Into<String>) -> Self {
        Self {
            key,
            text: text.into(),
            cps: 40.0,
            cursor: true,
            look: TextLook::default(),
        }
    }

    /// Characters per second (default `40`).
    #[must_use]
    pub const fn cps(mut self, cps: f32) -> Self {
        self.cps = cps;
        self
    }

    /// Shows a caret while typing (default `true`).
    #[must_use]
    pub const fn cursor(mut self, cursor: bool) -> Self {
        self.cursor = cursor;
        self
    }

    text_look_setters!();

    /// Number of characters visible this frame.
    pub fn visible_chars(&self, arena: &mut UiArena) -> usize {
        let key = TYPE_KEY ^ self.key;
        let len = self.text.chars().count() as f32;
        let now = arena.elapsed_secs;
        let shown = arena.tweens.get(&key).map_or(0.0, |t| t.value_at(now));
        let secs = (len - shown).abs() / self.cps.max(1.0);
        let n = arena.animate_tween_from(key, 0.0, len, secs, Easing::Linear);
        (n.round().max(0.0) as usize).min(len as usize)
    }

    /// Emits the partially revealed text (plus caret while typing).
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let n = self.visible_chars(arena);
        let typing = n < self.text.chars().count();
        let size = self.look.size.unwrap_or(theme.type_scale.body);
        let label = self
            .look
            .emit(arena, theme, self.text.chars().take(n).collect());
        // shortcut: caret sits after the text block, not the last wrapped line; fine for one-liners.
        let mut row = div().row().items_center().gap(2.0).child(label);
        if self.cursor && typing {
            let caret = div()
                .w(2.0)
                .h(size * 1.15)
                .rounded(1.0)
                .bg(theme.colors.accent)
                .build(arena);
            row = row.child(caret);
        }
        row.build(arena)
    }
}

type StripFn<'a> = Box<dyn Fn(&mut UiArena, &EayTheme) -> NodeId + 'a>;

/// Endless horizontally scrolling strip (logos, tickers, announcements). Content is
/// built twice so the loop is seamless; it pauses under reduced motion.
pub struct Marquee<'a> {
    key: u64,
    content: StripFn<'a>,
    speed: f32,
    gap: f32,
    reverse: bool,
    paused: bool,
}

impl std::fmt::Debug for Marquee<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Marquee").field("key", &self.key).finish()
    }
}

impl<'a> Marquee<'a> {
    /// Creates a marquee whose single copy of content is built by `content`.
    #[must_use]
    pub fn new(key: u64, content: impl Fn(&mut UiArena, &EayTheme) -> NodeId + 'a) -> Self {
        Self {
            key,
            content: Box::new(content),
            speed: 48.0,
            gap: 32.0,
            reverse: false,
            paused: false,
        }
    }

    /// Scroll speed in px per second (default `48`).
    #[must_use]
    pub const fn speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }

    /// Gap between the two copies in px (default `32`).
    #[must_use]
    pub const fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Scrolls left-to-right instead of right-to-left.
    #[must_use]
    pub const fn reverse(mut self, reverse: bool) -> Self {
        self.reverse = reverse;
        self
    }

    /// Freezes the strip (e.g. while hovered).
    #[must_use]
    pub const fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }

    /// Emits the clipped strip.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let key = MARQUEE_KEY ^ self.key;
        // Width of one copy comes from last frame's layout; the first frame is static.
        let span = arena.tracked_bounds(key).map_or(0.0, |r| r.width) + self.gap;
        // The way so far is kept, so that a paused strip stays where it is.
        let (way_key, seen_key) = (key ^ 0x5741, key ^ 0x5345);
        let now = arena.elapsed_secs;
        let seen = arena.auto_f32(seen_key, now);
        arena.set_auto_f32(seen_key, now);
        let mut way = arena.auto_f32(way_key, 0.0);
        if span > self.gap && !self.paused && !arena.reduced_motion {
            arena.wants_continuous_frame = true;
            way = (way + (now - seen).max(0.0) * self.speed.max(1.0)) % span;
            arena.set_auto_f32(way_key, way);
        }
        let offset = if self.reverse && way > 0.0 {
            way - span
        } else {
            -way
        };
        let first = (self.content)(arena, theme);
        let first = div()
            .row()
            .shrink_0()
            .track_bounds(key)
            .child(first)
            .build(arena);
        let second = (self.content)(arena, theme);
        let second = div().row().shrink_0().child(second).build(arena);
        let track = div()
            .row()
            .shrink_0()
            .gap(self.gap)
            .translate(offset, 0.0)
            .children([first, second])
            .build(arena);
        div().row().w_full().clip().child(track).build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A strip that stands still while the flag is set.
    struct Strip(std::rc::Rc<std::cell::Cell<bool>>, EayTheme);

    impl eayui_core::EayApp for Strip {
        type Msg = ();

        fn theme(&self) -> &EayTheme {
            &self.1
        }

        fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
            Marquee::new(7, |arena, _| div().w(168.0).h(20.0).build(arena))
                .speed(50.0)
                .paused(self.0.get())
                .build(arena, theme)
        }
    }

    #[test]
    fn a_paused_marquee_stays_where_it_is() {
        let paused = std::rc::Rc::new(std::cell::Cell::new(false));
        let app = Strip(paused.clone(), EayTheme::dark());
        let mut h = eayui_core::TestHarness::new(app);
        let way = |h: &eayui_core::TestHarness<Strip>| {
            let way = h.arena().peek_auto_f32(MARQUEE_KEY ^ 7 ^ 0x5741);
            way.unwrap_or(0.0).round()
        };
        h.advance(0.0);
        let start = way(&h);
        h.advance(1.0);
        assert_eq!(way(&h), start + 50.0);
        paused.set(true);
        h.advance(2.0);
        assert_eq!(way(&h), start + 50.0);
        paused.set(false);
        h.advance(1.0);
        assert_eq!(way(&h), start + 100.0);
        h.advance(3.0);
        assert_eq!(way(&h), start + 50.0, "it goes round after 200 px");
    }

    #[test]
    fn typewriter_reveals_over_time_and_resumes_on_growth() {
        let mut arena = UiArena::default();
        let tw = |t: &str| Typewriter::new(1, t).cps(10.0);
        assert_eq!(tw("hello").visible_chars(&mut arena), 0);
        arena.elapsed_secs = 0.3;
        assert_eq!(tw("hello").visible_chars(&mut arena), 3);
        // Streaming more text keeps the 3 already typed.
        assert_eq!(tw("hello world").visible_chars(&mut arena), 3);
        arena.elapsed_secs = 5.0;
        assert_eq!(tw("hello world").visible_chars(&mut arena), 11);
    }

    #[test]
    fn typewriter_and_number_snap_under_reduced_motion() {
        let mut arena = UiArena::default();
        arena.reduced_motion = true;
        assert_eq!(Typewriter::new(1, "abc").visible_chars(&mut arena), 3);
        let theme = EayTheme::default();
        let node = AnimatedNumber::new(2, 1234.0).build(&mut arena, &theme);
        assert!(matches!(
            &arena.nodes[node].kind,
            eayui_core::element::NodeKind::Text { content, .. } if content == "1,234"
        ));
    }
}
