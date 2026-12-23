//! Markdown prose & code snippets for the `/motion` page.

pub(super) const OVERVIEW_MD: &str = "\
eayui is immediate-mode: `view()` rebuilds the tree every frame. Motion state therefore lives on `UiArena`, keyed by a stable `u64` you choose. Each frame you ask for the current value and feed it into `.opacity()`, `.translate()`, `.scale()`, `.rotate()`, or any size and colour.

Transforms and opacity are applied after layout, so animating them never re-flows siblings. The window loop keeps redrawing only while something is still moving.

| Need | API | Crate |
| --- | --- | --- |
| Ease a value whenever it changes (CSS `transition`) | `arena.animate_tween(key, target, secs, Easing)` | `eayui-core` |
| Physical, interruptible motion | `arena.animate_spring_with(key, target, Spring)` | `eayui-core` |
| Infinite ambient phase `0..1` | `arena.loop_phase(period_secs)` | `eayui-core` |
| One-shot entrance (optionally staggered) | `Animate` / `AnimateGroup` | `eayui-components` |
| Enter **and** exit for conditional content | `Presence` | `eayui-components` |
| Re-animate when content changes | `AnimatedSwitcher` | `eayui-components` |
| Pulse / spin / float / wiggle / breathe | `AnimateLoop` | `eayui-components` |
";

pub(super) const EASING_MD: &str = "\
## Easing Curves

An `Easing` maps linear progress `0..=1` to eased progress. `EaseOutBack` and `EaseOutElastic` deliberately overshoot past `1.0` for a playful, physical feel. Any CSS curve works through `Easing::CubicBezier(x1, y1, x2, y2)`; `Easing::STANDARD` is the Material standard curve.

Click a curve to use it in the tween demo below.
";

pub(super) const EASING_CODE: &str = "\
```rust
use eayui_core::Easing;

let eased = Easing::EaseOutBack.apply(0.5);
let css = Easing::CubicBezier(0.4, 0.0, 0.2, 1.0).apply(t);
for curve in Easing::ALL { /* Linear, EaseIn, EaseOut, ... */ }
```
";

pub(super) const TWEEN_MD: &str = "\
## Tween Transitions

`animate_tween` behaves like a CSS `transition`: the first call snaps to the target, and every later change of `target` eases from the **current** visual value over the given duration. Interrupting a running tween never jumps. Tweens keep the window redrawing at full refresh rate until they finish.
";

pub(super) const TWEEN_CODE: &str = "\
```rust
let t = arena.animate_tween(KEY, if open { 1.0 } else { 0.0 }, 0.6, Easing::EaseOutBack);

div()
    .w(56.0 + 64.0 * t)
    .rounded(6.0 + 22.0 * t)
    .bg(c.elevated.lerp(c.accent, t))
    .translate(200.0 * t, 0.0)
    .build(arena)
```
";

pub(super) const SPRING_MD: &str = "\
## Spring Physics

Springs have no fixed duration. They carry velocity, so retargeting mid-flight feels natural, which makes them the right choice for drawers, toggles, and anything interruptible. `Spring::DEFAULT` is critically damped and is what overlays and collapsibles already use. Lower `damping` to get overshoot.
";

pub(super) const SPRING_CODE: &str = "\
```rust
use eayui_core::Spring;

let x = arena.animate_spring_with(KEY, if on { 1.0 } else { 0.0 }, Spring::BOUNCY);
let custom = Spring::new(300.0, 18.0); // stiffness, damping
```
";

pub(super) const ENTRANCE_MD: &str = "\
## Entrance Animations

`Animate` plays a one-shot entrance the first time its key is seen, and `AnimateGroup` staggers it across children. Presets: `Fade`, `SlideUp`, `SlideDown`, `SlideLeft`, `SlideRight`, `Pop` (scale with `EaseOutBack` overshoot), and `Scale`. Override the curve with `.easing(...)`. To replay, change the key.
";

pub(super) const ENTRANCE_CODE: &str = "\
```rust
ui!(arena, theme =>
    Animate(1, card, preset: AnimatePreset::Pop, delay_ms: 80)
)

AnimateGroup::new(2, rows)
    .preset(AnimatePreset::SlideUp)
    .easing(Easing::STANDARD)
    .stagger_ms(70)
    .build(arena)
```
";

pub(super) const PRESENCE_MD: &str = "\
## Presence (Enter & Exit)

Plain `if visible { ... }` can only animate in. `Presence` keeps the content mounted while it animates out, then returns `None` so nothing hidden is allocated. It is spring-driven, so toggling quickly reverses smoothly.
";

pub(super) const PRESENCE_CODE: &str = "\
```rust
if let Some(node) = Presence::new(KEY, self.visible)
    .preset(AnimatePreset::Scale)
    .spring(Spring::BOUNCY)
    .build(arena, |arena| Card::new(\"Deploy complete\").build(arena, theme))
{
    children.push(node);
}
```
";

pub(super) const SWITCHER_MD: &str = "\
## Animated Switcher

`AnimatedSwitcher` replays an entrance whenever its `content_key` changes. Use it for wizard steps, tab panes, carousels, and counters. The very first content appears instantly; only changes animate. Pick the preset from the navigation direction.
";

pub(super) const SWITCHER_CODE: &str = "\
```rust
AnimatedSwitcher::new(KEY, step as u64, pane)
    .preset(if forward { AnimatePreset::SlideLeft } else { AnimatePreset::SlideRight })
    .duration_ms(280)
    .build(arena)
```
";

pub(super) const LOOPS_MD: &str = "\
## Ambient Loops

`AnimateLoop` wraps any node in an infinite `Pulse`, `Spin`, `Float`, `Wiggle`, or `Breathe` loop. Use `.period_ms()` and `.amplitude()` to tune it, and `.paused(true)` to stop requesting frames. For custom loops, read `arena.loop_phase(secs)` directly.
";

pub(super) const LOOPS_CODE: &str = "\
```rust
ui!(arena, theme =>
    AnimateLoop(icon, preset: LoopPreset::Float, period_ms: 2000, amplitude: 4.0)
)

let phase = arena.loop_phase(1.2); // 0..1, repeats every 1.2 s
```
";

pub(super) const MICRO_MD: &str = "\
## Micro-interactions

Give any interactive node `.press_scale(0.97)` to shrink while pressed and `.hover_lift(3.0)` to rise while hovered. The engine eases both over `theme.motion.fast_ms`, so you never track pointer state yourself. `Button` and `FloatingActionButton` already press-scale.
";

pub(super) const MICRO_CODE: &str = "\
```rust
div()
    .on_click(ACT_OPEN)
    .press_scale(0.96)
    .hover_lift(3.0)
    .box_shadow(theme.shadow.md)
    .child(card_body)
    .build(arena)
```
";

pub(super) const LAYOUT_MD: &str = "\
## Layout Animation & Reduced Motion

Give list items a stable `.layout_key(id)` and they glide to their new slot whenever layout moves them (reorder, insert, filter), sprung over `theme.motion.normal_ms`. Scrolling never triggers it. `Draggable` uses the same mechanism for its drop settle and snap-back.

`arena.reduced_motion` makes tweens, springs, staggers and layout animations jump to their end value. It starts from the system setting (`arena.prefers_reduced_motion`), and native apps read that again when the window gets focus; override it in `view` from a user setting. Spinners and other loading indicators keep running because they carry state.
";

pub(super) const LAYOUT_CODE: &str = "\
```rust
for item in &state.items {
    rows.push(row(arena, item).layout_key(item.id).build(arena));
}

// in view(): honour a user setting, else the platform preference
arena.reduced_motion = state.reduce_motion.unwrap_or(arena.prefers_reduced_motion);
```
";

pub(super) const GUIDE_MD: &str = "\
---

## Guidelines

- **Durations.** 150 to 250 ms for small UI feedback, 250 to 400 ms for panels and page content. Longer motion feels sluggish.
- **Tween or spring?** Tween colours, opacity, and anything with a designed duration. Use springs for positions and sizes the user can interrupt.
- **Animate cheap properties.** Prefer `opacity`, `translate`, `scale`, and `rotate`: they skip layout. Width and height animations relayout every frame.
- **Stable keys.** Keys identify animation state across frames. Derive them from data IDs, never from list positions that can shift.
- **Loops cost frames.** Ambient loops run at about 30 fps on native to save power. Pause loops that are off-screen or decorative.
";

pub(super) const REVEAL_MD: &str = "\
## Scroll Reveal

`Animate::on_view(true)` holds an entrance until the wrapper scrolls into view, so content far down a page animates when the reader gets there instead of on load. `AnimateGroup::on_view(true)` reveals each item on its own as it enters. Visibility comes from last frame's layout (`arena.in_view(key)`): the bounds must overlap the viewport and the nearest clip.
";

pub(super) const REVEAL_CODE: &str = "\
```rust
AnimateGroup::new(FEATURES_KEY, cards)
    .preset(AnimatePreset::SlideUp)
    .stagger_ms(80)
    .on_view(true)
    .build(arena)
```
";

pub(super) const COMPONENTS_MD: &str = "\
## Motion Components

- `AnimatedNumber` counts toward its value whenever it changes. Use `.mono(true)` so the digits keep a fixed width while counting.
- `Typewriter` reveals text character by character. When streamed tokens append to the text it keeps typing from where it was, so it works for AI replies.
- `Marquee` scrolls an endless strip. It builds the content twice for a seamless loop and stays still under reduced motion.
";

pub(super) const COMPONENTS_CODE: &str = "\
```rust
AnimatedNumber::new(REVENUE, state.revenue).prefix(\"$\").decimals(2).mono(true).build(arena, theme);
Typewriter::new(msg.id, &msg.text).cps(45.0).build(arena, theme);
Marquee::new(LOGOS, |arena, theme| logo_row(arena, theme)).speed(40.0).build(arena, theme);
```
";

pub(super) const KEYFRAMES_MD: &str = "\
## Keyframes

`Keyframes` wraps a child in a timeline. Opacity, translate, scale and rotate each take `(at, value)` stops, where `at` runs `0..=1` over `.duration_ms`. Every segment uses `.easing`. Play once (change `key` to replay) or loop with `.repeat(true)`. Several tracks on one timeline give you a sequence. `KeyframePreset` covers `Shake`, `Heartbeat`, `Wobble` and `BounceIn`. Under reduced motion the child sits at its final pose.
";

pub(super) const KEYFRAMES_CODE: &str = "\
```rust
Keyframes::new(err_count, field).preset(KeyframePreset::Shake).build(arena);

Keyframes::new(DOT, dot)
    .duration_ms(3200)
    .repeat(true)
    .translate_x([(0.0, 0.0), (0.25, 120.0), (0.5, 120.0), (0.75, 0.0), (1.0, 0.0)])
    .translate_y([(0.0, 0.0), (0.25, 0.0), (0.5, 60.0), (0.75, 60.0), (1.0, 0.0)])
    .build(arena)
```
";
