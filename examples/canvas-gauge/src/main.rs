//! Custom radial gauge drawn with [`Canvas`] (S4, #114). The gauge is not a built-in
//! component: it is composed from arcs, ticks, a dashed target line, a needle, and a hub.
//!
//! ```bash
//! cargo run -p eayui-canvas-gauge
//! ```

use std::f32::consts::{PI, TAU};

use eayui_components::{Button, ButtonVariant, Canvas, CanvasPainter, ControlSize, ui};
use eayui_core::{EayApp, EayTheme, Message, NodeId, Result, UiArena, run_app};

/// Canvas edge length in logical pixels.
const SIZE: f32 = 240.0;
/// Gauge pivot, slightly below the middle to leave room for the arc opening at the bottom.
const CENTER: (f32, f32) = (SIZE * 0.5, SIZE * 0.56);
/// Outer radius of the dial arc.
const RADIUS: f32 = 92.0;
/// Thickness of the dial arc band.
const BAND: f32 = 14.0;
/// Sweep start: bottom-left (`0.75π`), measured clockwise from the +x axis.
const START: f32 = PI * 0.75;
/// Full dial sweep: 270 degrees.
const SWEEP: f32 = PI * 1.5;

/// Events emitted by the gauge controls.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Msg {
    /// Changes the gauge value by this many tenths.
    Step(i32),
}

impl Message for Msg {}

struct GaugeApp {
    /// Gauge value in tenths (`0..=10`).
    tenths: i32,
    theme: EayTheme,
}

impl GaugeApp {
    fn new() -> Self {
        Self {
            tenths: 6,
            theme: EayTheme::dark(),
        }
    }
}

impl EayApp for GaugeApp {
    type Msg = Msg;

    fn title(&self) -> &str {
        "eayui — Canvas Gauge"
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Step(delta) => self.tenths = (self.tenths + delta).clamp(0, 10),
        }
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let t = theme;
        let value = self.tenths as f32 / 10.0;
        ui!(arena, t =>
            Column(
                w_full,
                h_full,
                items_center,
                justify_center,
                gap: t.space.md,
                children: [
                    Canvas(SIZE, SIZE, paint: |p| draw_gauge(p, value, t)),
                    Row(
                        gap: t.space.sm,
                        children: [
                            Button("-", variant: ButtonVariant::Ghost, size: ControlSize::Sm, on_click: Msg::Step(-1)),
                            Button("+", variant: ButtonVariant::Primary, size: ControlSize::Sm, on_click: Msg::Step(1)),
                        ],
                    ),
                ],
            )
        )
    }
}

/// Records the whole gauge for a `value` in `0.0..=1.0` using `theme` colours.
fn draw_gauge(p: &mut CanvasPainter, value: f32, t: &EayTheme) {
    let c = &t.colors;
    let v = value.clamp(0.0, 1.0);

    // Card frame.
    p.fill_rounded_rect([0.0, 0.0, SIZE, SIZE], 16.0, c.surface);
    p.stroke_rounded_rect([0.5, 0.5, SIZE - 1.0, SIZE - 1.0], 16.0, 1.0, c.border);

    // Dial track and value arc.
    let inner = RADIUS - BAND;
    p.arc(CENTER, RADIUS, inner, START, SWEEP, c.elevated);
    let fill = if v >= 0.8 {
        c.danger
    } else if v >= 0.5 {
        c.warning
    } else {
        c.success
    };
    p.arc(CENTER, RADIUS, inner, START, SWEEP * v, fill);

    // Tick marks outside the band, every tenth of the sweep.
    for i in 0..=10 {
        let a = START + SWEEP * i as f32 / 10.0;
        let (near, far) = (RADIUS + 6.0, RADIUS + 12.0);
        p.line(polar(a, near), polar(a, far), 2.0, c.text_muted);
    }

    // Dashed target guide at 80 percent.
    let target = START + SWEEP * 0.8;
    p.dashed_line(
        CENTER,
        polar_from(CENTER, target, RADIUS - BAND - 6.0),
        1.5,
        4.0,
        c.accent,
    );

    // Needle shaft with a triangular head pointing at the value angle.
    let angle = START + SWEEP * v;
    let head_base = polar_from(CENTER, angle, RADIUS - 28.0);
    let head_tip = polar_from(CENTER, angle, RADIUS - 12.0);
    p.line(CENTER, head_base, 3.0, c.text);
    let side = angle + PI * 0.5;
    p.triangle(
        polar_from(head_base, side, 5.0),
        polar_from(head_base, side - PI, 5.0),
        head_tip,
        c.text,
    );

    // Hub.
    p.arc(CENTER, 7.0, 0.0, 0.0, TAU, c.text);
}

/// Point at `radius` along `angle` from the gauge pivot.
fn polar(angle: f32, radius: f32) -> (f32, f32) {
    polar_from(CENTER, angle, radius)
}

/// Point at `radius` along `angle` from `origin`, with angles clockwise from +x.
fn polar_from(origin: (f32, f32), angle: f32, radius: f32) -> (f32, f32) {
    (
        origin.0 + radius * angle.cos(),
        origin.1 + radius * angle.sin(),
    )
}

fn main() -> Result<()> {
    run_app(GaugeApp::new())
}
