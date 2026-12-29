//! [`SwipeDeck`]: a stack of cards whose top card is dragged off to either side.

use crate::{BORDER_W, Button, ButtonSize, ButtonStyle, ButtonVariant};
use eayui_core::{
    AUTO_ACTION, AccessRole, Accessible, Action, ActionId, BoxShadow, CursorStyle, Easing,
    EayTheme, NodeId, Rgba, Spring, UiArena, auto_set_action, div, rubber_band, text_semibold,
};
use eayui_icons::IconKind;

/// Seconds a swiped card takes to leave.
const LEAVE_SECS: f32 = 0.36;
/// How much smaller each card further down the stack is drawn.
const DEPTH_SCALE: f32 = 0.06;

/// The side a [`SwipeDeck`] card leaves to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwipeSide {
    /// Off to the left, usually "skip".
    Left,
    /// Off to the right, usually "keep".
    Right,
}

impl SwipeSide {
    const fn sign(self) -> f32 {
        match self {
            Self::Left => -1.0,
            Self::Right => 1.0,
        }
    }
}

/// The side a card `width` wide leaves to when let go `dx` pixels from its place.
/// `threshold` is the share of the width it must have travelled.
#[must_use]
pub fn swipe_side(dx: f32, width: f32, threshold: f32) -> Option<SwipeSide> {
    if dx.abs() < (width * threshold).max(1.0) {
        None
    } else if dx < 0.0 {
        Some(SwipeSide::Left)
    } else {
        Some(SwipeSide::Right)
    }
}

/// Per-instance style overrides for [`SwipeDeck`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SwipeDeckStyle {
    /// Override card surface colour.
    pub bg: Option<Rgba>,
    /// Override card border colour.
    pub border: Option<Rgba>,
    /// Override card corner radius.
    pub radius: Option<f32>,
    /// Override colour of a swipe to the left.
    pub left: Option<Rgba>,
    /// Override colour of a swipe to the right.
    pub right: Option<Rgba>,
}

/// Fully resolved visual properties for [`SwipeDeck`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedSwipeDeckStyle {
    /// Card surface colour.
    pub bg: Rgba,
    /// Card border colour.
    pub border: Rgba,
    /// Card corner radius.
    pub radius: f32,
    /// Colour of a swipe to the left.
    pub left: Rgba,
    /// Colour of a swipe to the right.
    pub right: Rgba,
    /// Shadow under each card.
    pub shadow: BoxShadow,
    /// How far each lower card peeks out below the one above.
    pub peek: f32,
    /// Space between the stack and its buttons, and inside the stamp.
    pub gap: f32,
    /// Font size of the stamp shown while dragging.
    pub stamp_size: f32,
}

/// Pure style-resolution function for [`SwipeDeck`].
#[must_use]
pub fn resolve_swipe_deck_style(
    theme: &EayTheme,
    overrides: SwipeDeckStyle,
) -> ResolvedSwipeDeckStyle {
    ResolvedSwipeDeckStyle {
        bg: overrides.bg.unwrap_or(theme.colors.elevated),
        border: overrides.border.unwrap_or(theme.colors.border),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
        left: overrides.left.unwrap_or(theme.colors.danger),
        right: overrides.right.unwrap_or(theme.colors.success),
        shadow: theme.shadow.md,
        peek: theme.space.md,
        gap: theme.space.md,
        stamp_size: theme.type_scale.label,
    }
}

/// A stack of cards. Drag the top card sideways and it tilts with the pointer; let go past
/// the threshold and it flies off, otherwise it springs back.
///
/// Without actions the deck keeps its own place and goes round the cards endlessly. With
/// [`Self::index`] and the two actions the app owns the order: advance the index in the
/// handler. A side without an action then resists and springs back. An index past the last
/// card shows an empty deck.
///
/// Buttons under the stack do the same for keyboard and screen reader users. Under
/// `UiArena::reduced_motion` cards change without flying.
#[derive(Debug, Clone)]
pub struct SwipeDeck {
    key: u64,
    cards: Vec<NodeId>,
    index: Option<usize>,
    on_left: Option<ActionId>,
    on_right: Option<ActionId>,
    width: f32,
    height: f32,
    threshold: f32,
    tilt: f32,
    depth: usize,
    controls: bool,
    labels: (String, String),
    spring: Spring,
    style: SwipeDeckStyle,
}

/// Takes the interactions out of a card that is covered or leaving.
fn silence(arena: &mut UiArena, root: NodeId) -> NodeId {
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        let node = &mut arena.nodes[id];
        (node.on_click, node.on_drag, node.on_context_menu) = (None, None, None);
        stack.extend_from_slice(&node.children);
    }
    root
}

fn action_id(action: impl Into<Action>) -> Option<ActionId> {
    Some(action.into().id()).filter(|&id| id != AUTO_ACTION)
}

impl SwipeDeck {
    /// Creates an empty deck; `key` must be stable and unique on screen.
    #[must_use]
    pub fn new(key: u64) -> Self {
        Self {
            key,
            cards: Vec::new(),
            index: None,
            on_left: None,
            on_right: None,
            width: 260.0,
            height: 300.0,
            threshold: 0.35,
            tilt: 14.0,
            depth: 2,
            controls: true,
            labels: ("Skip".to_owned(), "Keep".to_owned()),
            spring: Spring::with_duration(0.45, 0.35),
            style: SwipeDeckStyle::default(),
        }
    }

    /// The content of each card, top card first. The deck draws the surface around it.
    #[must_use]
    pub fn children(mut self, cards: impl IntoIterator<Item = NodeId>) -> Self {
        self.cards = cards.into_iter().collect();
        self
    }

    /// Index of the top card when the app owns the order.
    #[must_use]
    pub const fn index(mut self, index: usize) -> Self {
        self.index = Some(index);
        self
    }

    /// Runs when the top card is swiped left.
    #[must_use]
    pub fn on_left(mut self, action: impl Into<Action>) -> Self {
        self.on_left = action_id(action);
        self
    }

    /// Runs when the top card is swiped right.
    #[must_use]
    pub fn on_right(mut self, action: impl Into<Action>) -> Self {
        self.on_right = action_id(action);
        self
    }

    /// Size of one card in logical pixels (default `260` by `300`).
    #[must_use]
    pub const fn size(mut self, width: f32, height: f32) -> Self {
        (self.width, self.height) = (width, height);
        self
    }

    /// Share of the card width a drag must cover to count (default `0.35`).
    #[must_use]
    pub const fn threshold(mut self, share: f32) -> Self {
        self.threshold = share;
        self
    }

    /// Degrees the card leans at the threshold (default `14`).
    #[must_use]
    pub const fn tilt(mut self, degrees: f32) -> Self {
        self.tilt = degrees;
        self
    }

    /// Number of cards peeking out under the top one (default `2`, at most `5`).
    #[must_use]
    pub const fn depth(mut self, depth: usize) -> Self {
        self.depth = depth;
        self
    }

    /// Shows the two buttons under the stack (default `true`).
    #[must_use]
    pub const fn controls(mut self, controls: bool) -> Self {
        self.controls = controls;
        self
    }

    /// Names of the two sides, used for the buttons and the stamp on a dragged card
    /// (default `"Skip"` and `"Keep"`).
    #[must_use]
    pub fn labels(mut self, left: impl Into<String>, right: impl Into<String>) -> Self {
        self.labels = (left.into(), right.into());
        self
    }

    /// Spring that brings a released card home.
    #[must_use]
    pub const fn spring(mut self, spring: Spring) -> Self {
        self.spring = spring;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub const fn style(mut self, style: SwipeDeckStyle) -> Self {
        self.style = style;
        self
    }

    fn card(&self, s: &ResolvedSwipeDeckStyle, content: NodeId) -> eayui_core::DivBuilder {
        div()
            .absolute()
            .inset(Some(0.0), None, None, Some(0.0))
            .col()
            .w(self.width)
            .h(self.height)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .box_shadow(s.shadow)
            .clip()
            .child(content)
    }

    fn stamp(&self, arena: &mut UiArena, s: &ResolvedSwipeDeckStyle, pull: f32) -> NodeId {
        let left = pull < 0.0;
        let (label, color) = if left {
            (&self.labels.0, s.left)
        } else {
            (&self.labels.1, s.right)
        };
        let words = text_semibold(arena, label.clone(), color, s.stamp_size);
        let tag = div()
            .row()
            .px(s.gap * 0.75)
            .py(s.gap * 0.3)
            .bg(s.bg)
            .border(1.5, color)
            .rounded(s.radius * 0.6)
            .rotate(if left { 10.0 } else { -10.0 })
            .opacity(pull.abs())
            .child(words)
            .build(arena);
        // The stamp sits in the corner that stays in view.
        let layer = div().absolute().inset_all(s.gap).row().items_start();
        let layer = if left {
            layer.justify_end()
        } else {
            layer.justify_start()
        };
        layer.child(tag).build(arena)
    }

    /// Emits the stack and its buttons into `arena`.
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_swipe_deck_style(theme, self.style);
        self.width = arena.fit_width(self.width.max(80.0), s.gap).max(80.0);
        self.height = self.height.max(80.0);
        let threshold = self.threshold.clamp(0.05, 1.0);
        let reach = self.width * threshold;
        let depth = self.depth.min(5);
        let count = self.cards.len();

        let state = arena.auto_state_key(0x5357_4950 ^ self.key.wrapping_mul(0x9E37_79B9));
        let key = |part: u64| ((0x5357_5000 | part) << 32) | state;
        let (x_key, y_key, rise_key, leave_key) = (key(0), key(1), key(2), key(3));
        let (side_key, gone_key, from_x, from_y) = (key(4), key(5), key(6), key(7));

        // `turn` counts swipes; `top` is the card it points at.
        let owned = self.index.is_none() && self.on_left.is_none() && self.on_right.is_none();
        let (turn, left, right) = if owned {
            let turn = arena.auto_int(state, 0, 0, 60_000) as usize;
            // The low bit remembers the side of the last swipe.
            let next = ((turn / 2 + 1) % 30_000 * 2) as u16;
            let live = count > 0;
            (
                turn,
                live.then(|| auto_set_action(state, next)),
                live.then(|| auto_set_action(state, next + 1)),
            )
        } else {
            (self.index.unwrap_or(0), self.on_left, self.on_right)
        };
        let top = if owned {
            (turn / 2) % count.max(1)
        } else {
            turn.min(count)
        };
        let has_top = top < count;

        // A new turn throws the card that was on top.
        let before = arena.transition_keys.insert(gone_key, turn as u64);
        if let Some(before) = before.map(|b| b as usize)
            && before != turn
            && count > 0
        {
            let gone = if owned { (before / 2) % count } else { before };
            let side = if owned {
                if turn % 2 == 1 { 1.0 } else { -1.0 }
            } else {
                arena.peek_auto_f32(side_key).unwrap_or(1.0)
            };
            let held = |arena: &UiArena, k| arena.spring_values.get(&k).map_or(0.0, |v| v.0);
            let (x, y) = (held(arena, x_key), held(arena, y_key));
            arena.set_auto_f32(from_x, x);
            arena.set_auto_f32(from_y, y);
            arena.set_auto_f32(gone_key, gone as f32);
            arena.set_auto_f32(leave_key, side);
            arena.stagger_starts.insert(leave_key, arena.elapsed_secs);
            arena.spring_values.remove(&x_key);
            arena.spring_values.remove(&y_key);
            arena.spring_values.insert(rise_key, (1.0, 0.0, 0.0));
        }

        let grab = auto_set_action(state ^ 0x5A5A_5A5A, 0);
        let slide = arena.slide_press(Action::from_id(grab));
        let action_for = |side| match side {
            SwipeSide::Left => left,
            SwipeSide::Right => right,
        };
        let mut held = false;
        if let Some(slide) = slide {
            let dx = slide.pos.0 - slide.start.0;
            let dy = slide.pos.1 - slide.start.1;
            let toward = if dx < 0.0 {
                SwipeSide::Left
            } else {
                SwipeSide::Right
            };
            let open = action_for(toward).is_some();
            let decided = swipe_side(dx, self.width, threshold).and_then(action_for);
            arena.slide_release(Action::from_id(grab), decided);
            if slide.travel_x().is_some() || arena.peek_auto_f32(x_key).is_some() {
                held = true;
                arena.set_auto_f32(x_key, 1.0);
                let x = if open {
                    dx
                } else {
                    rubber_band(dx, reach * 0.5)
                };
                let y = rubber_band(dy, self.height * 0.25);
                arena.spring_values.insert(x_key, (x, 0.0, x));
                arena.spring_values.insert(y_key, (y, 0.0, y));
                if open {
                    arena.set_auto_f32(side_key, toward.sign());
                }
            }
        }
        if !held {
            arena.take_auto_f32(x_key);
            if !owned {
                // Remember which button is about to be used, so the card leaves that way.
                let aimed = arena.active_action.or_else(|| arena.focused_action());
                for side in [SwipeSide::Left, SwipeSide::Right] {
                    if aimed.is_some() && aimed == action_for(side) && left != right {
                        arena.set_auto_f32(side_key, side.sign());
                    }
                }
            }
        }
        let (x, y) = if held {
            let at = |k| arena.spring_values.get(&k).map_or(0.0, |v| v.0);
            (at(x_key), at(y_key))
        } else {
            (
                arena.animate_spring_with(x_key, 0.0, self.spring),
                arena.animate_spring_with(y_key, 0.0, self.spring),
            )
        };
        let pull = (x / reach).clamp(-1.0, 1.0);
        let rise = arena.animate_spring_with(rise_key, 0.0, Spring::SMOOTH);

        let leaving = if arena.stagger_starts.contains_key(&leave_key) {
            let t = arena.stagger_progress(leave_key, 0.0, LEAVE_SECS);
            let gone = arena.peek_auto_f32(gone_key).unwrap_or(0.0) as usize;
            (t < 1.0 && gone < count && (gone != top || !has_top)).then_some((gone, t))
        } else {
            None
        };

        let mut layers = Vec::new();
        let shown = if owned {
            count.min(depth + 1)
        } else {
            (count - top).min(depth + 1)
        };
        for level in (1..shown).rev() {
            let i = (top + level) % count;
            if leaving.is_some_and(|(gone, _)| gone == i) {
                continue;
            }
            let d = (level as f32 + rise - pull.abs() * 0.6).max(0.0);
            let scale = 1.0 - d * DEPTH_SCALE;
            // Scaling about the centre lifts the lower edge; put it back and add the peek.
            let drop = d * s.peek + self.height * (1.0 - scale) / 2.0;
            let content = silence(arena, self.cards[i]);
            layers.push(
                self.card(&s, content)
                    // Separate layers keep the text of lower cards underneath.
                    .z_index((depth - level + 1) as i32)
                    .scale(scale)
                    .translate(0.0, drop)
                    .build(arena),
            );
        }
        if has_top {
            let mut card = self
                .card(&s, self.cards[top])
                .z_index(depth as i32 + 1)
                .translate(x, y)
                .rotate((x / reach).clamp(-1.6, 1.6) * self.tilt)
                .scale(1.0 - rise * DEPTH_SCALE)
                .cursor(if held {
                    CursorStyle::Grabbing
                } else {
                    CursorStyle::Grab
                })
                .on_click(Action::from_id(grab))
                .tab_stop(false)
                .accessible(Accessible::new(
                    AccessRole::Group,
                    format!("Card {} of {count}", top + 1),
                ));
            if pull.abs() > 0.02 {
                card = card.child(self.stamp(arena, &s, pull));
            }
            layers.push(card.build(arena));
        }
        if let Some((gone, t)) = leaving {
            let read = |k| arena.peek_auto_f32(k).unwrap_or(0.0);
            let (side, sx, sy) = (read(leave_key), read(from_x), read(from_y));
            let e = Easing::EaseOut.apply(t);
            let out = sx + (side * self.width * 1.5 - sx) * e;
            let content = silence(arena, self.cards[gone]);
            layers.push(
                self.card(&s, content)
                    .z_index(depth as i32 + 2)
                    .translate(out, sy + e * s.peek * 2.0)
                    .rotate((out / reach).clamp(-1.8, 1.8) * self.tilt)
                    .opacity(1.0 - t * t)
                    .build(arena),
            );
        }

        let stack = div()
            .w(self.width)
            .h(self.height + s.peek * depth as f32)
            .shrink_0()
            .children(layers)
            .build(arena);
        let mut root = div()
            .col()
            .items_center()
            .gap(s.gap)
            .shrink_0()
            .child(stack);
        if self.controls {
            let mut button = |icon, label: String, color, action: Option<ActionId>| {
                let b = Button::new("")
                    .a11y_label(label)
                    .leading_icon(icon)
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::IconLg)
                    .rounded_full(true)
                    .style(ButtonStyle {
                        fg: Some(color),
                        ..Default::default()
                    });
                match action.filter(|_| has_top) {
                    Some(id) => b.on_click(Action::from_id(id)),
                    None => b.disabled(true),
                }
                .build(arena, theme)
            };
            let pair = [
                button(IconKind::Close, self.labels.0, s.left, left),
                button(IconKind::Check, self.labels.1, s.right, right),
            ];
            root = root.child(div().row().gap(s.gap).children(pair).build(arena));
        }
        root.build(arena)
    }
}

#[cfg(test)]
#[path = "swipe_deck_tests.rs"]
mod tests;
