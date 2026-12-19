//! Interactive `BoxDecoration` and `EayTheme` studio (gradients, multi-shadows,
//! per-corner radii, dashed borders, glass blur, transforms, and TOML theming).
//!
//! ```bash
//! cargo run -p eayui-styling
//! ```

use eayui_components::{
    Badge, BadgeTone, BorderRadius, BorderSides, BoxDecoration, BoxShadow, Button, ButtonVariant,
    Card, ControlSize, DecorateNode, DecoratedBox, EdgeInsets, Gradient, Navbar, Outline,
    Separator, ui,
};
use eayui_core::{
    ActionId, EayApp, EayTheme, NodeId, RadiusScale, Result, Rgba, ScrollId, UiArena, run_app,
};

const SCROLL_MAIN: ScrollId = 71;
const ACT_PRESET_BASE: ActionId = 100;
const ACT_RADIUS_SM: ActionId = 200;
const ACT_RADIUS_MD: ActionId = 201;
const ACT_RADIUS_LG: ActionId = 202;
const ACT_TOGGLE_TILT: ActionId = 210;

const SLATE_TOML: &str = include_str!("../../monochrome-slate.toml");

const PRESET_NAMES: [&str; 5] = ["Dark", "Light", "Slate (TOML)", "Ocean", "Emerald"];

struct StylingApp {
    preset: usize,
    base_radius: f32,
    tilted: bool,
    theme: EayTheme,
}

impl StylingApp {
    fn new() -> Self {
        let mut app = Self {
            preset: 0,
            base_radius: 8.0,
            tilted: false,
            theme: EayTheme::dark(),
        };
        app.rebuild_theme();
        app
    }

    fn rebuild_theme(&mut self) {
        let base = match self.preset {
            1 => EayTheme::light(),
            2 => EayTheme::from_toml_str(SLATE_TOML).unwrap_or_else(|_| EayTheme::dark()),
            3 => EayTheme::dark()
                .to_builder()
                .accent_hex("#3B82F6")
                .build()
                .unwrap_or_else(|_| EayTheme::dark()),
            4 => EayTheme::dark()
                .to_builder()
                .accent_hex("#10B981")
                .build()
                .unwrap_or_else(|_| EayTheme::dark()),
            _ => EayTheme::dark(),
        };
        self.theme = base
            .to_builder()
            .radius(RadiusScale::from_base(self.base_radius))
            .build()
            .unwrap_or(base);
    }
}

impl EayApp for StylingApp {
    type Msg = ();

    fn title(&self) -> &str {
        "eayui — BoxDecoration & Theming Studio"
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn on_action(&mut self, action_id: ActionId) {
        match action_id {
            id if (ACT_PRESET_BASE..ACT_PRESET_BASE + 5).contains(&id) => {
                self.preset = (id - ACT_PRESET_BASE) as usize;
                self.rebuild_theme();
            }
            ACT_RADIUS_SM => {
                self.base_radius = 4.0;
                self.rebuild_theme();
            }
            ACT_RADIUS_MD => {
                self.base_radius = 8.0;
                self.rebuild_theme();
            }
            ACT_RADIUS_LG => {
                self.base_radius = 14.0;
                self.rebuild_theme();
            }
            ACT_TOGGLE_TILT => self.tilted = !self.tilted,
            _ => {}
        }
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let t = theme;
        let c = &t.colors;

        let linear_card = ui!(arena, t =>
            Container(
                w: 240.0,
                h: 112.0,
                p: t.space.lg,
                col,
                justify_between,
                decoration: BoxDecoration::new()
                    .gradient(Gradient::linear_3(
                        125.0,
                        Rgba::rgba8(14, 165, 233, 255),
                        Rgba::rgba8(99, 102, 241, 255),
                        Rgba::rgba8(217, 70, 239, 255),
                    ))
                    .border_radius(BorderRadius::all(t.radius.lg))
                    .shadow(BoxShadow::new(0.0, 12.0, 28.0, -4.0, Rgba::rgba8(99, 102, 241, 120))),
                children: [
                    Text("Linear 3-Stop", weight: SemiBold, color: Rgba::hex(0xFFFFFF)),
                    Text("Gradient + elevation shadow", size: t.type_scale.caption, color: Rgba::rgba8(255, 255, 255, 210)),
                ],
            )
        );

        let radial_card = ui!(arena, t =>
            Container(
                w: 240.0,
                h: 112.0,
                p: t.space.lg,
                col,
                justify_between,
                decoration: BoxDecoration::new()
                    .gradient(Gradient::radial(
                        Rgba::rgba8(16, 185, 129, 230),
                        Rgba::rgba8(15, 23, 42, 255),
                    ))
                    .border_radius(BorderRadius::only(24.0, 6.0, 24.0, 6.0))
                    .outline(Outline::new(2.0, 3.0, c.accent.with_alpha(0.45))),
                children: [
                    Text("Radial + Asymmetric", weight: SemiBold, color: Rgba::hex(0xFFFFFF)),
                    Text("Per-corner radius + outline ring", size: t.type_scale.caption, color: Rgba::rgba8(255, 255, 255, 200)),
                ],
            )
        );

        let dashed_inner = ui!(arena, t =>
            Column(
                gap: 4.0,
                children: [
                    Text("DecoratedBox", weight: SemiBold, color: c.text),
                    Text("Dashed border + EdgeInsets", size: t.type_scale.caption, color: c.text_secondary),
                ],
            )
        );
        let dashed_box = DecoratedBox::new(
            dashed_inner,
            BoxDecoration::new()
                .color(c.surface)
                .border(BorderSides::dashed(1.5, c.accent, 6.0, 4.0))
                .border_radius(BorderRadius::all(t.radius.lg)),
        )
        .width(240.0)
        .height(112.0)
        .padding(EdgeInsets::all(t.space.lg))
        .clip()
        .build(arena);

        let glass_badge = Badge::new("Backdrop Blur + Transform")
            .tone(BadgeTone::Accent)
            .build(arena, t)
            .with_backdrop_blur(arena, 12.0)
            .with_ring(arena, 1.5, 3.0, c.accent.with_alpha(0.6))
            .with_transform(
                arena,
                if self.tilted { 1.05 } else { 1.0 },
                if self.tilted { -3.0 } else { 0.0 },
            );

        ui!(arena, t =>
            Column(
                w_full,
                h_full,
                bg: c.canvas,
                children: [
                    Navbar(
                        left: [Text("BoxDecoration & Theming Studio", weight: SemiBold)],
                        right: [Badge(PRESET_NAMES[self.preset], tone: BadgeTone::Accent)],
                    ),
                    Column(
                        w_full,
                        grow: 1.0,
                        min_h: 0.0,
                        clip,
                        scroll_y: SCROLL_MAIN,
                        p: t.space.xl,
                        gap: t.space.lg,
                        children: [
                            Card(
                                "Theme Presets & Radius Scale",
                                subtitle: "Built-in dark/light, TOML file loader, and EayTheme::to_builder() overrides",
                                children: [
                                    Row(
                                        wrap,
                                        gap: t.space.sm,
                                        children: [
                                            for (i, name) in PRESET_NAMES.into_iter().enumerate() {
                                                Button(
                                                    name,
                                                    variant: if self.preset == i { ButtonVariant::Primary } else { ButtonVariant::Outline },
                                                    size: ControlSize::Sm,
                                                    on_click: ACT_PRESET_BASE + i as u64,
                                                )
                                            }
                                        ],
                                    ),
                                    Separator::horizontal(),
                                    Row(
                                        wrap,
                                        gap: t.space.sm,
                                        items_center,
                                        children: [
                                            Text("Corner radius:", color: c.text_secondary, size: t.type_scale.small),
                                            Button("Sharp (4px)", variant: if self.base_radius < 6.0 { ButtonVariant::Primary } else { ButtonVariant::Ghost }, size: ControlSize::Sm, on_click: ACT_RADIUS_SM),
                                            Button("Balanced (8px)", variant: if (self.base_radius - 8.0).abs() < 0.5 { ButtonVariant::Primary } else { ButtonVariant::Ghost }, size: ControlSize::Sm, on_click: ACT_RADIUS_MD),
                                            Button("Pill (14px)", variant: if self.base_radius > 10.0 { ButtonVariant::Primary } else { ButtonVariant::Ghost }, size: ControlSize::Sm, on_click: ACT_RADIUS_LG),
                                        ],
                                    ),
                                ],
                            ),
                            Card(
                                "GPU SDF Surfaces",
                                subtitle: "Evaluated per-pixel in WGSL without textures or DOM layers",
                                children: [
                                    Row(
                                        wrap,
                                        gap: t.space.lg,
                                        children: [linear_card, radial_card, dashed_box],
                                    ),
                                ],
                            ),
                            Card(
                                "Universal DecorateNode Trait",
                                subtitle: "Attach rings, backdrop blur, and 2D transforms to any built widget",
                                children: [
                                    Row(
                                        gap: t.space.lg,
                                        items_center,
                                        children: [
                                            glass_badge,
                                            Button(
                                                if self.tilted { "Reset transform" } else { "Tilt & scale" },
                                                variant: ButtonVariant::Secondary,
                                                size: ControlSize::Sm,
                                                on_click: ACT_TOGGLE_TILT,
                                            ),
                                        ],
                                    ),
                                ],
                            ),
                        ],
                    ),
                ],
            )
        )
    }
}

fn main() -> Result<()> {
    run_app(StylingApp::new())
}
