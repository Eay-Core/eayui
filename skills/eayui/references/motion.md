# Motion, Animation & Transitions

`view()` rebuilds the tree every frame, so animation state lives on `UiArena`, keyed by a
stable `u64` you choose. Read the current value each frame and feed it into `.opacity()`,
`.translate()`, `.scale()`, `.rotate()`, sizes, or colours (`Rgba::lerp`). Transforms and
opacity are applied after layout and never re-flow siblings. Live docs: `#/motion`.

## Pick the right primitive

| Need | API |
| --- | --- |
| Ease a value whenever it changes (CSS `transition`) | `arena.animate_tween(key, target, secs, Easing)` |
| Same, but animate in from `initial` on first sight | `arena.animate_tween_from(key, initial, target, secs, Easing)` |
| Physical, interruptible motion | `arena.animate_spring_with(key, target, Spring::BOUNCY)` |
| Infinite phase `0..1` for custom loops | `arena.loop_phase(period_secs)` |
| One-shot entrance (staggered) | `Animate` / `AnimateGroup` |
| Enter **and** exit for conditional content | `Presence` |
| Re-animate when content changes (steps, tabs) | `AnimatedSwitcher` |
| Pulse / Spin / Float / Wiggle / Breathe | `AnimateLoop` + `LoopPreset` |
| Entrance that waits until scrolled into view | `Animate::on_view(true)` / `AnimateGroup::on_view(true)` |
| Multi-step timeline (shake, heartbeat, paths) | `Keyframes::new(key, child).translate_x([(0.0, 0.0), (0.5, 40.0)])` / `.preset(KeyframePreset::Shake)` |
| Count-up number (KPIs, prices) | `AnimatedNumber::new(key, value)` |
| Character reveal / AI streaming text | `Typewriter::new(key, text)` |
| Endless scrolling strip (logos, ticker) | `Marquee::new(key, \|arena, theme\| ..)` |
| Reorder / move items smoothly (FLIP) | `.layout_key(stable_id)` on each item's `div()` (used by `KanbanBoard`) |
| Route / page transition | wrap the page in `AnimatedSwitcher::new(id, route_key, page).preset(AnimatePreset::SlideUp)` |
| Cycling headline word | `WordRotate::new(key, ["web", "desktop"])` |
| Spinning / ringing / beating icon | `AnimatedIcon::new(IconKind::BellRing).motion(IconMotion::Wiggle)`, add `.on_hover(key)` for hover-only |
| Orbiting logos / avatars | `OrbitingCircles::new(center).orbit(radius, period_secs, items)` |
| Live / recording beacon | `PulseRings::new(core)` |
| Animated gradient border | `BorderBeam::new(child)` |
| Pointer-following spotlight | `GlowCard::new(key, child)` |
| Rolling countdown digits | `Countdown::new(key, remaining_secs)` |
| Magnifying launcher | `IconDock::new(key, items)` |

`Easing`: `Linear`, `EaseIn`, `EaseOut` (default), `EaseInOut`, `EaseOutBack`, `EaseOutElastic`,
`EaseOutBounce`, `CubicBezier(x1, y1, x2, y2)`, `Easing::STANDARD`. `Spring`: `DEFAULT`
(critically damped, used by overlays), `GENTLE`, `SNAPPY`, `BOUNCY`, `WOBBLY`, `Spring::new(k, d)`.
`AnimatePreset`: `Fade`, `SlideUp`, `SlideDown`, `SlideLeft`, `SlideRight`, `Pop`, `Scale`.

## Examples

```rust
use eayui_components::{AnimatePreset, AnimatedSwitcher, Easing, Presence, Spring};

// Tween: first call snaps, later target changes ease from the current value.
let t = arena.animate_tween(0xA1, if open { 1.0 } else { 0.0 }, 0.3, Easing::EaseOut);
let panel = div().w(200.0 + 120.0 * t).bg(c.surface.lerp(c.accent, t)).build(arena);

// Presence: returns None once hidden and settled (closure is skipped).
if let Some(node) = Presence::new(0xA2, self.toast_visible)
    .preset(AnimatePreset::SlideUp)
    .spring(Spring::BOUNCY)
    .build(arena, |arena| Toast::new("Saved", "All changes synced").build(arena, theme))
{
    children.push(node);
}

// Switcher: initial content is static; each change of `step` replays the entrance.
let pane = AnimatedSwitcher::new(0xA3, self.step as u64, step_view)
    .preset(AnimatePreset::SlideLeft)
    .build(arena);
```

`Animate`, `AnimateGroup`, `AnimatedSwitcher`, and `AnimateLoop` implement `UiMount`, so they work
inside `ui!` (`AnimateLoop(icon, preset: LoopPreset::Spin)`). `Presence` takes a closure; call it
through the Builder API.

## Rules

- **Keys must be stable and unique** per animated element. Derive them from data IDs, never list
  positions. Replay an `Animate` by changing its key (e.g. XOR a replay counter).
- **Tween** colours, opacity, and designed durations (150–250 ms feedback, 250–400 ms panels).
  **Spring** anything the user can interrupt (drawers, toggles, drag release).
- Prefer `opacity` / `translate` / `scale` / `rotate`. Width and height animations relayout every frame.
- Layout is sub-pixel (taffy rounding is off), so springing a width, height or `left` inset moves smoothly instead of stepping 1px; text still snaps to device pixels when drawn.
- Tweens and springs redraw at full refresh rate only while moving. `loop_phase` / `AnimateLoop`
  request ambient frames (~30 fps on native), so `.paused(true)` loops that are off-screen.
- Don't keep animation clocks in app state. `arena.elapsed_secs` is the shared clock.
- The ambient effects (`OrbitingCircles`, `PulseRings`, `BorderBeam`, `WordRotate`, `AnimatedIcon`) hold still when `arena.reduced_motion` is set; custom `loop_phase` loops should check it too.
- `WordRotate` (and anything that sets `arena.wants_continuous_frame`) keeps frames flowing while on screen; keep it to hero areas.
