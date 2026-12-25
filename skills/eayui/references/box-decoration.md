# `BoxDecoration` & Universal Widget Styling Reference

`eayui` provides a full CSS & Flutter-grade GPU decoration system evaluated per-pixel in WGSL SDF shaders, usable on `div()` and **every widget**.

All types are re-exported from both `eayui_core` and `eayui_components`:

```rust
use eayui_components::{
    BorderRadius, BorderSides, BorderStyle, BoxDecoration, BoxShadow, DecorateNode,
    DecoratedBox, DecorationImage, EdgeInsets, Gradient, GradientStop, ImageData,
    ImageFit, ImageId, Outline,
};
```

---

## 3 Ways to Decorate Any Widget

### 1. Direct `.decoration(BoxDecoration)` Builder Method
Supported natively on `div()` (`Column`/`Row`/`Container` in `ui!`) and the 8 core surface components:
`Button`, `Card`, `Badge`, `StatTile`, `AlertBanner`, `Toast`, `Modal` (applied to the inner dialog panel, not the scrim), and `TextInput` (applied to the input box, not the outer label/hint wrapper).

```rust
let cta = Button::new("Deploy Shader")
    .variant(ButtonVariant::Primary)
    .decoration(
        BoxDecoration::new()
            .gradient(Gradient::linear_3(
                125.0,
                Rgba::rgba8(14, 165, 233, 255),
                Rgba::rgba8(99, 102, 241, 255),
                Rgba::rgba8(217, 70, 239, 255),
            ))
            .border_radius(BorderRadius::all(999.0))
            .shadow(BoxShadow::new(0.0, 10.0, 24.0, -4.0, Rgba::rgba8(99, 102, 241, 130))),
    )
    .build(arena, theme);
```

And inside `ui!`:

```rust
ui!(arena, theme =>
    Button(
        "Deploy Shader",
        variant: ButtonVariant::Primary,
        decoration: BoxDecoration::new()
            .gradient(Gradient::linear(120.0, sky, indigo))
            .border_radius(BorderRadius::all(999.0)),
        on_click: ACT_DEPLOY,
    )
)
```

### 2. Universal `DecorateNode` Trait on Any Built `NodeId`
Works on **every component** without modifying the component:

```rust
use eayui_components::{BoxDecoration, BoxShadow, DecorateNode, Gradient};

let decorated = any_widget.build(arena, theme)
    .decorate(arena, BoxDecoration::new().backdrop_blur(14.0))
    .with_gradient(arena, Gradient::linear(135.0, start, end))
    .with_shadow(arena, BoxShadow::new(0.0, 12.0, 28.0, -4.0, shadow_col))
    .with_ring(arena, 2.0, 3.0, theme.colors.accent)
    .with_rotate(arena, 2.0);
```

Available `DecorateNode` methods:
- `.decorate(arena, BoxDecoration)`
- `.with_gradient(arena, Gradient)`
- `.with_shadow(arena, BoxShadow)` / `.with_shadows(arena, iter)`
- `.with_border_sides(arena, BorderSides)`
- `.with_rounded_corners(arena, BorderRadius)`
- `.with_ring(arena, width, offset, color)`
- `.with_backdrop_blur(arena, radius)`
- `.with_bg_image(arena, DecorationImage)`
- `.with_padding(arena, EdgeInsets)` / `.with_margin(arena, EdgeInsets)`
- `.with_scale(arena, scale)` / `.with_rotate(arena, degrees)` / `.with_transform(arena, scale, degrees)`
- `.with_opacity(arena, alpha)` / `.with_clip(arena)`

### 3. Flutter-Style `DecoratedBox` Wrapper
Wraps any child `NodeId` with decoration, padding, margin, fixed size, `ClipRRect`, and 2D transform:

```rust
let wrapped = DecoratedBox::new(
    Badge::new("Live GPU").build(arena, theme),
    BoxDecoration::new()
        .border(BorderSides::dashed(1.5, theme.colors.accent, 6.0, 4.0))
        .border_radius(BorderRadius::all(10.0)),
)
.padding(EdgeInsets::all(4.0))
.clip()
.build(arena);
```

---

## Decoration Primitives Cheatsheet

### Gradients (`Gradient`)
- `Gradient::linear(angle_deg, from, to)`
- `Gradient::linear_3(angle_deg, from, mid, to)`
- `Gradient::radial(center: [f32; 2], radius: f32, inner, outer)`
- `Gradient::radial_3(center, radius, inner, mid, outer)`
- `Gradient::conic(start_deg, from, to)` / `Gradient::conic_3(start_deg, c0, c1, c2)`
- Direct `div()` helpers: `.bg_linear(...)`, `.bg_linear_3(...)`, `.bg_radial(...)`, `.bg_conic(...)`, `.bg_gradient(...)`.

### Shadows (`BoxShadow`)
- Outer drop shadow: `BoxShadow::new(offset_x, offset_y, blur_radius, spread_radius, color)`
- Inner inset shadow: `BoxShadow::inset(offset_x, offset_y, blur_radius, spread_radius, color)`
- Layer multiple shadows via `.shadow(...)` repeated on `BoxDecoration` or `.box_shadows([...])` on `div()`.

### Per-Corner Radii (`BorderRadius`)
- `BorderRadius::all(r)`, `BorderRadius::only(tl, tr, br, bl)`
- `BorderRadius::top(r)`, `BorderRadius::bottom(r)`, `BorderRadius::left(r)`, `BorderRadius::right(r)`
- Combine with `.clip()` for automatic GPU `ClipRRect` rounded child clipping.

### Per-Side, Dashed & Dotted Borders (`BorderSides`)
- `BorderSides::all(w, color)`
- `BorderSides::only(top, right, bottom, left, color)`
- `BorderSides::dashed(w, color, dash_len, gap_len)`
- `BorderSides::dotted(w, color, dot_size, gap_len)`

### Outer Ring (`Outline`)
- `Outline::new(width, offset, color)` — rendered outside the border without shifting Taffy layout.

### Spacing (`EdgeInsets`)
- `EdgeInsets::all(v)`, `EdgeInsets::symmetric(h, v)`, `EdgeInsets::only(top, right, bottom, left)`
- `div()` helpers: `.pt(v)`, `.pr(v)`, `.pb(v)`, `.pl(v)`, `.m(v)`, `.mx(v)`, `.my(v)`, `.mt(v)`, `.mr(v)`, `.mb(v)`, `.ml(v)`.

### GPU Background Images (`DecorationImage`)
1. Register RGBA8 pixels once: `arena.register_image(ImageId(1), ImageData::new(w, h, rgba_bytes));`
2. Apply: `BoxDecoration::new().image(DecorationImage::new(ImageId(1), ImageFit::Cover))` (also `ImageFit::Contain`, `ImageFit::Fill`).

### Frosted-Glass Backdrop Blur (`backdrop_blur`)
- `BoxDecoration::new().color(c.surface.with_alpha(0.55)).backdrop_blur(14.0)`
- Blurs the scene behind the box and draws it back through the box's per-corner `BorderRadius`. The scene is scaled down before it is blurred, so any radius up to `48` stays smooth (no repeated copies of sharp content) and a larger radius costs no more than a small one.
- Neighbouring surfaces with the same radius share one snapshot of the scene, so a toolbar of frosted or glass buttons interrupts the frame once. A surface that sits on top of another (a glass button on a glass panel) takes its own snapshot and sees the one beneath it. Surfaces scrolled or clipped out of view cost nothing.
- `arena.reduced_transparency = true` draws every frosted and glass surface as an opaque fill of `theme.colors.elevated` with a hairline edge. It starts from the system setting (`arena.prefers_reduced_transparency`) on the web, macOS, iOS and Windows; set it in `view` from a user setting. A surface's own `bg` still paints over the fill.

### Liquid Glass (`liquid_glass`)
- `div().liquid_glass(LiquidGlass::REGULAR).rounded(24.0)`: refracting glass. The curved edge bends the backdrop inwards, with colour dispersion, a specular rim and a dark inner edge. Presets are `REGULAR`, `CLEAR`, `THICK` and `LENS`; `.tinted(color)` and `.dark(bool)` adjust them, and every field is public.
- It reads a snapshot of the scene behind it, blurred by the material's own `LiquidGlass::blur` (`0` = clear), and redraws it bent. Leave `bg` empty or translucent so the glass shows. It only looks like glass over a busy backdrop such as images, gradients or text.
- On any component: `Button::new("Go").decoration(BoxDecoration::new().liquid_glass(LiquidGlass::CLEAR))`, or `.decorate(arena, BoxDecoration::new().liquid_glass(..))` on any built `NodeId`. The component's own fill is dropped and its hover fill becomes a faint sheen, unless the same decoration sets `color` or `gradient`, which then acts as a tint.
- Scale, translate and rotation all work: a rotated surface bends the backdrop along its turned edge and is still lit from the top of the screen.
- Pressed glass brightens and its rim sharpens (any node with `on_click`); add `.press_effect(action)` so it also swells, leans to the pointer and lights up where it is touched. It works on solid surfaces too; `Button`, `Checkbox`, `RadioGroup`, `Stepper` and `FloatingActionButton` have it built in. `.press_scale(0.97)` only shrinks.
- `LiquidGlass::floating()` adds continuous corners and a coloured shadow (`smoothing`, `shadow*` fields). `.scaled(k)` fits the optics to another size, `.presence(t)` lets glass appear by thickening.
- Fused shapes: `div().glass_group(glass, fuse)` draws up to 8 `.glass_drop(tint)` nodes inside it as one body; drops closer than `fuse` px run together.
- Light or dark by content: `let t = arena.backdrop_darkness(key, dark_theme)`, then `.watch_backdrop(key).liquid_glass(glass.darkness(t))`, and blend the label colours with `t`.
- Sliding controls of your own: `arena.slide_press(action)` returns the held pointer, `arena.slide_release(action, run)` decides what letting go does; `rubber_band(distance, limit)` softens the ends.
- Glass controls: `SegmentedControl::glass(true)` (frosted strip, clear thumb that swells while pressed), `Switch::glass(true)` and `Slider::glass(true)` (the knob turns into a `LENS` while held). Use them on controls that float over content.
- Prefer `GlassPanel` from `eayui-components` when you want padding plus theme-aware dark/light glass.

### System Glass (`system_glass`)
- `GlassPanel`, `liquid_glass` and `backdrop_blur` see only what this window painted. To see the desktop and other apps through a window, use `div().system_glass(SystemGlass::REGULAR).rounded(24.0)`, or `.with_system_glass(arena, ..)` on a built `NodeId` such as an `Island`. `SystemGlass::CLEAR` lets more through, and `.tint(color)` mixes in a colour as strong as its alpha.
- It needs `WindowConfig::transparent(true)`, a theme whose `canvas` is not opaque, and nothing painted between the node and the canvas.
- macOS 26 and later draws Liquid Glass and older macOS `NSVisualEffectView`, and Windows 11 blurs, all behind any number of nodes and also while the window is not active. On Windows eayui paints a see-through layer of the node's `bg`, or `theme.colors.elevated`, over the blur.
- Everywhere else, and with "Reduce transparency" on, the node is solid: its own `bg`, or `theme.colors.elevated`. So choose text colours that also read well on that colour.
