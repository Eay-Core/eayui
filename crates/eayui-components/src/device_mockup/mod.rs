//! 3D-styled hardware device mockup frames: phones, a foldable, tablet, laptop, monitor, TV,
//! watches and a handheld console.
//!
//! Renders pure-GPU extruded metallic chassis layers, chamfered highlights,
//! physical side buttons, camera hardware (Dynamic Island, punch-hole, notch),
//! glass specular reflections, and spring-damped pointer-reactive 3D parallax.
//!
//! ```ignore
//! use eayui_components::{DeviceFinish, DeviceKind, DeviceMockup, DeviceTilt};
//!
//! let node = DeviceMockup::new(DeviceKind::Iphone, screen_node)
//!     .id(1)
//!     .finish(DeviceFinish::Titanium)
//!     .tilt(DeviceTilt::Interactive3d)
//!     .build(arena, theme);
//! ```

mod chrome;
mod hardware;
mod more;

use eayui_core::{Action, EayTheme, NodeId, Rgba, Spring, UiArena, UiNode};

/// Upper half of the bounds key of every device.
const TRACK_PREFIX: u64 = 0x4445_564D;

/// Hardware form factor rendered by [`DeviceMockup`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DeviceKind {
    /// Flagship iPhone Pro frame with Dynamic Island and titanium side buttons.
    #[default]
    Iphone,
    /// Flagship Android frame with punch-hole camera and slim symmetrical bezels.
    Android,
    /// Studio tablet slate (iPad Pro style) with flat chamfered rails and stylus strip.
    Tablet,
    /// Sculpted 3D laptop with display lid, camera notch, hinge spine, and keyboard deck.
    Laptop,
    /// Phone that opens like a book, see [`DeviceMockup::folded`].
    Foldable,
    /// Desktop monitor on its foot.
    Monitor,
    /// Wide TV on two legs, with hardly any frame.
    Tv,
    /// Rounded square watch with crown and strap.
    Watch,
    /// Round watch with a minute ring around the screen.
    RoundWatch,
    /// Handheld console, see [`DeviceMockup::on_pad`].
    Handheld,
}

impl DeviceKind {
    /// Every kind, in the order of a selector.
    pub const ALL: [Self; 10] = [
        Self::Iphone,
        Self::Android,
        Self::Foldable,
        Self::Tablet,
        Self::Laptop,
        Self::Monitor,
        Self::Tv,
        Self::Watch,
        Self::RoundWatch,
        Self::Handheld,
    ];

    /// Human-readable label for selectors and documentation.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Iphone => "iPhone",
            Self::Android => "Android",
            Self::Tablet => "Tablet",
            Self::Laptop => "Laptop",
            Self::Foldable => "Foldable",
            Self::Monitor => "Monitor",
            Self::Tv => "TV",
            Self::Watch => "Watch",
            Self::RoundWatch => "Round Watch",
            Self::Handheld => "Handheld",
        }
    }
}

/// Metallic chassis finish for [`DeviceMockup`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DeviceFinish {
    /// Brushed natural titanium.
    #[default]
    Titanium,
    /// Anodized matte space black.
    SpaceBlack,
    /// Bead-blasted studio silver aluminum.
    Silver,
    /// Warm desert titanium gold.
    DesertGold,
}

impl DeviceFinish {
    /// Human-readable label for finish selectors.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Titanium => "Titanium",
            Self::SpaceBlack => "Space Black",
            Self::Silver => "Silver",
            Self::DesertGold => "Desert Gold",
        }
    }
}

/// 3D presentation angle and pointer interactivity mode for [`DeviceMockup`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DeviceTilt {
    /// Head-on studio elevation with subtle bottom thickness.
    Flat,
    /// Sculpted 3D angle facing slightly left with right-side extrusion depth.
    AngleLeft,
    /// Sculpted 3D angle facing slightly right with left-side extrusion depth.
    AngleRight,
    /// Pointer-reactive spring-damped 3D parallax tilt and sliding glass reflection.
    #[default]
    Interactive3d,
}

impl DeviceTilt {
    /// Human-readable label for tilt controls.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Flat => "Flat",
            Self::AngleLeft => "3D Left",
            Self::AngleRight => "3D Right",
            Self::Interactive3d => "Interactive 3D",
        }
    }
}

/// Resolved metallic color ramp for a [`DeviceFinish`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct FinishPalette {
    pub frame_light: Rgba,
    pub frame_mid: Rgba,
    pub frame_dark: Rgba,
    pub side_wall_mid: Rgba,
    pub side_wall_deep: Rgba,
    pub rim_highlight: Rgba,
    pub button_fill: Rgba,
    pub deck_top: Rgba,
    pub deck_front_light: Rgba,
    pub deck_front_dark: Rgba,
    pub hinge_dark: Rgba,
    pub bezel_black: Rgba,
}

pub(crate) const CLEAR: Rgba = Rgba::rgba8(0, 0, 0, 0);

pub(crate) const fn rgb(r: u8, g: u8, b: u8) -> Rgba {
    Rgba::rgba8(r, g, b, 255)
}

impl DeviceFinish {
    /// Resolves metallic stop colors for the chosen hardware finish.
    #[must_use]
    pub(crate) const fn palette(self) -> FinishPalette {
        match self {
            Self::Titanium => FinishPalette {
                frame_light: rgb(178, 174, 168),
                frame_mid: rgb(126, 122, 117),
                frame_dark: rgb(76, 73, 70),
                side_wall_mid: rgb(96, 92, 88),
                side_wall_deep: rgb(48, 46, 44),
                rim_highlight: Rgba::rgba8(245, 242, 236, 145),
                button_fill: rgb(138, 134, 128),
                deck_top: rgb(142, 138, 133),
                deck_front_light: rgb(172, 168, 162),
                deck_front_dark: rgb(82, 79, 75),
                hinge_dark: rgb(26, 27, 30),
                bezel_black: rgb(12, 13, 16),
            },
            Self::SpaceBlack => FinishPalette {
                frame_light: rgb(82, 86, 96),
                frame_mid: rgb(44, 47, 54),
                frame_dark: rgb(22, 24, 29),
                side_wall_mid: rgb(34, 36, 42),
                side_wall_deep: rgb(14, 15, 19),
                rim_highlight: Rgba::rgba8(190, 200, 222, 95),
                button_fill: rgb(58, 61, 70),
                deck_top: rgb(46, 49, 56),
                deck_front_light: rgb(76, 80, 90),
                deck_front_dark: rgb(20, 22, 27),
                hinge_dark: rgb(12, 13, 16),
                bezel_black: rgb(9, 10, 13),
            },
            Self::Silver => FinishPalette {
                frame_light: rgb(236, 239, 244),
                frame_mid: rgb(194, 199, 208),
                frame_dark: rgb(136, 142, 152),
                side_wall_mid: rgb(152, 158, 168),
                side_wall_deep: rgb(96, 102, 112),
                rim_highlight: Rgba::rgba8(255, 255, 255, 195),
                button_fill: rgb(204, 209, 218),
                deck_top: rgb(208, 212, 220),
                deck_front_light: rgb(238, 241, 246),
                deck_front_dark: rgb(132, 138, 148),
                hinge_dark: rgb(32, 34, 38),
                bezel_black: rgb(14, 15, 18),
            },
            Self::DesertGold => FinishPalette {
                frame_light: rgb(224, 198, 164),
                frame_mid: rgb(178, 148, 114),
                frame_dark: rgb(118, 94, 68),
                side_wall_mid: rgb(142, 114, 84),
                side_wall_deep: rgb(78, 60, 42),
                rim_highlight: Rgba::rgba8(255, 240, 214, 165),
                button_fill: rgb(192, 162, 126),
                deck_top: rgb(192, 164, 130),
                deck_front_light: rgb(222, 196, 162),
                deck_front_dark: rgb(116, 92, 66),
                hinge_dark: rgb(34, 28, 22),
                bezel_black: rgb(13, 12, 14),
            },
        }
    }
}

/// Computed 3D parallax pose for the current frame.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Pose3d {
    pub depth_x: f32,
    pub depth_y: f32,
    pub rotate_deg: f32,
    pub lift_scale: f32,
    pub sheen_x: f32,
    pub sheen_y: f32,
    pub sheen_strength: f32,
    pub shadow_x: f32,
    pub shadow_y: f32,
}

/// 3D-styled hardware mockup container that wraps any live `eayui` screen node
/// inside the chassis of a [`DeviceKind`].
#[derive(Debug, Clone, Copy)]
pub struct DeviceMockup {
    id: u64,
    kind: DeviceKind,
    screen: NodeId,
    finish: DeviceFinish,
    tilt: DeviceTilt,
    landscape: Option<bool>,
    scale: f32,
    show_status_bar: bool,
    show_reflection: bool,
    screen_bg: Option<Rgba>,
    screen_width: Option<f32>,
    band: Rgba,
    folded: bool,
    pad: Option<[Action; 5]>,
}

impl DeviceMockup {
    /// Creates a new 3D hardware mockup wrapping `screen`.
    #[must_use]
    pub const fn new(kind: DeviceKind, screen: NodeId) -> Self {
        Self {
            id: 0,
            kind,
            screen,
            finish: DeviceFinish::Titanium,
            tilt: DeviceTilt::Interactive3d,
            landscape: None,
            scale: 1.0,
            show_status_bar: true,
            show_reflection: true,
            screen_bg: None,
            screen_width: None,
            band: rgb(38, 41, 48),
            folded: false,
            pad: None,
        }
    }

    /// Stable unique identifier used for pointer-driven 3D spring physics.
    #[must_use]
    pub const fn id(mut self, id: u64) -> Self {
        self.id = id;
        self
    }

    /// Sets the brushed metallic hardware finish (default [`DeviceFinish::Titanium`]).
    #[must_use]
    pub const fn finish(mut self, finish: DeviceFinish) -> Self {
        self.finish = finish;
        self
    }

    /// Sets the 3D angle or interactive parallax mode (default [`DeviceTilt::Interactive3d`]).
    #[must_use]
    pub const fn tilt(mut self, tilt: DeviceTilt) -> Self {
        self.tilt = tilt;
        self
    }

    /// Rotates phones and tablets between portrait (`false`) and landscape (`true`).
    ///
    /// By default phones render in portrait and tablets render in landscape.
    /// All other devices have one orientation.
    #[must_use]
    pub const fn landscape(mut self, landscape: bool) -> Self {
        self.landscape = Some(landscape);
        self
    }

    /// Uniform geometry scale factor (clamped to `0.25..=1.5`, default `1.0`).
    #[must_use]
    pub const fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    /// Shows or hides the top OS status bar / menu bar overlay (default `true`).
    #[must_use]
    pub const fn show_status_bar(mut self, show: bool) -> Self {
        self.show_status_bar = show;
        self
    }

    /// Shows or hides the diagonal specular glass reflection overlay (default `true`).
    #[must_use]
    pub const fn show_reflection(mut self, show: bool) -> Self {
        self.show_reflection = show;
        self
    }

    /// Overrides the screen canvas background color (defaults to `theme.colors.bg`).
    #[must_use]
    pub const fn screen_bg(mut self, color: Rgba) -> Self {
        self.screen_bg = Some(color);
        self
    }

    /// Lays the screen out `width` px wide and scales it to the device, as on the real thing:
    /// a phone is about 390 wide, a laptop 1280. Without it the content keeps its size, and a
    /// smaller [`Self::scale`] leaves less room for it. For a foldable this is the open width.
    #[must_use]
    pub const fn screen_width(mut self, width: f32) -> Self {
        self.screen_width = Some(width);
        self
    }

    /// Sets the colour of a watch strap.
    #[must_use]
    pub const fn band(mut self, color: Rgba) -> Self {
        self.band = color;
        self
    }

    /// Closes a foldable. It moves on a spring, and the screen is laid out again on the way.
    #[must_use]
    pub const fn folded(mut self, folded: bool) -> Self {
        self.folded = folded;
        self
    }

    /// Makes the direction pad and the main key of a handheld work.
    #[must_use]
    pub fn on_pad(
        mut self,
        [up, right, down, left]: [impl Into<Action>; 4],
        main: impl Into<Action>,
    ) -> Self {
        self.pad = Some([
            up.into(),
            right.into(),
            down.into(),
            left.into(),
            main.into(),
        ]);
        self
    }

    /// Emits the sculpted 3D hardware mockup into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let scale = self.scale.clamp(0.25, 1.5);
        let is_landscape = match self.kind {
            DeviceKind::Tablet => self.landscape.unwrap_or(true),
            DeviceKind::Iphone | DeviceKind::Android => self.landscape.unwrap_or(false),
            _ => true,
        };
        let id = self.id ^ ((self.kind as u64) << 40);
        let track = TRACK_PREFIX << 32 | (id ^ (id >> 32)) & 0xFFFF_FFFF;
        let pose = self.compute_pose(arena, track, scale);
        let palette = self.finish.palette();
        let screen_bg = self.screen_bg.unwrap_or(theme.colors.canvas);

        let params = hardware::BuildParams {
            track,
            scale,
            is_landscape,
            show_status_bar: self.show_status_bar,
            show_reflection: self.show_reflection,
            screen_bg,
            screen: self.screen,
            palette,
            pose,
            screen_width: self.screen_width,
            band: self.band,
            fold: if matches!(self.kind, DeviceKind::Foldable) {
                let closed = f32::from(self.folded);
                arena.animate_spring_with(track ^ 0xA8, closed, Spring::new(150.0, 21.0))
            } else {
                0.0
            },
            pad: self.pad,
        };

        match self.kind {
            DeviceKind::Iphone => hardware::build_iphone(arena, theme, params),
            DeviceKind::Android => hardware::build_android(arena, theme, params),
            DeviceKind::Tablet => hardware::build_tablet(arena, theme, params),
            DeviceKind::Laptop => hardware::build_laptop(arena, theme, params),
            DeviceKind::Foldable => more::build_foldable(arena, theme, params),
            DeviceKind::Monitor => more::build_display(arena, theme, params, false),
            DeviceKind::Tv => more::build_display(arena, theme, params, true),
            DeviceKind::Watch => more::build_watch(arena, theme, params, false),
            DeviceKind::RoundWatch => more::build_watch(arena, theme, params, true),
            DeviceKind::Handheld => more::build_handheld(arena, theme, params),
        }
    }

    /// Whether `node` is the outermost node of a mockup, so that a page that restyles its
    /// surfaces can leave the device as it is.
    #[must_use]
    #[doc(hidden)]
    pub fn is_frame(node: &UiNode) -> bool {
        let key = node.style.track_bounds_key;
        key.is_some_and(|k| k >> 32 == TRACK_PREFIX)
    }

    fn compute_pose(&self, arena: &mut UiArena, track: u64, scale: f32) -> Pose3d {
        let spring = Spring::new(240.0, 22.0);
        let (tx, ty, trot, tscale, tsheen_x, tsheen_y, tsheen_a) = match self.tilt {
            DeviceTilt::Flat => (0.0, 5.0, 0.0, 1.0, 0.28, 0.16, 0.45),
            DeviceTilt::AngleLeft => (11.0, 9.0, -2.6, 1.0, 0.22, 0.18, 0.72),
            DeviceTilt::AngleRight => (-11.0, 9.0, 2.6, 1.0, 0.76, 0.18, 0.72),
            DeviceTilt::Interactive3d => {
                if arena.reduced_motion {
                    (-7.5, 7.5, 1.6, 1.0, 0.68, 0.20, 0.55)
                } else if let Some((px, py, rect)) = arena.pointer_in(track) {
                    let nx = ((px / rect.width.max(1.0)) * 2.0 - 1.0).clamp(-1.0, 1.0);
                    let ny = ((py / rect.height.max(1.0)) * 2.0 - 1.0).clamp(-1.0, 1.0);
                    // Chassis wall shifts opposite to the tilted screen edge for 3D depth.
                    let dx = -nx * 14.0;
                    let dy = 8.0 - ny * 7.0;
                    let rot = nx * 3.6;
                    (
                        dx,
                        dy,
                        rot,
                        1.018,
                        (0.5 + nx * 0.42).clamp(0.05, 0.95),
                        (0.35 + ny * 0.35).clamp(0.05, 0.95),
                        0.95,
                    )
                } else {
                    // Subtle resting 3D showcase hero angle when idle.
                    (-8.0, 8.5, 1.8, 1.0, 0.68, 0.18, 0.58)
                }
            }
        };

        let dx = arena.animate_spring_with(track ^ 0xA1, tx, spring) * scale;
        let dy = arena.animate_spring_with(track ^ 0xA2, ty, spring) * scale;
        let rot = arena.animate_spring_with(track ^ 0xA3, trot, spring);
        let lift = arena.animate_spring_with(track ^ 0xA4, tscale, spring);
        let sx = arena.animate_spring_with(track ^ 0xA5, tsheen_x, spring);
        let sy = arena.animate_spring_with(track ^ 0xA6, tsheen_y, spring);
        let sa = arena.animate_spring_with(track ^ 0xA7, tsheen_a, spring);

        Pose3d {
            depth_x: dx,
            depth_y: dy,
            rotate_deg: rot,
            lift_scale: lift,
            sheen_x: sx,
            sheen_y: sy,
            sheen_strength: sa,
            shadow_x: dx * 1.45,
            shadow_y: (14.0 * scale) + dy * 1.35,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eayui_core::div;

    #[test]
    fn builds_all_device_kinds_without_panicking() {
        let theme = EayTheme::dark();
        let mut arena = UiArena::default();
        for (i, kind) in DeviceKind::ALL.into_iter().enumerate() {
            let screen = div().w_full().h_full().build(&mut arena);
            let node = DeviceMockup::new(kind, screen)
                .id(i as u64 + 1)
                .finish(DeviceFinish::Titanium)
                .tilt(DeviceTilt::Interactive3d)
                .build(&mut arena, &theme);
            assert!(!arena.nodes[node].children.is_empty());
        }
    }

    #[test]
    fn landscape_toggle_swaps_phone_aspect_ratio() {
        let theme = EayTheme::dark();
        let mut arena = UiArena::default();
        let s1 = div().build(&mut arena);
        let portrait = DeviceMockup::new(DeviceKind::Iphone, s1)
            .id(10)
            .landscape(false)
            .build(&mut arena, &theme);
        let s2 = div().build(&mut arena);
        let landscape = DeviceMockup::new(DeviceKind::Iphone, s2)
            .id(11)
            .landscape(true)
            .build(&mut arena, &theme);
        assert_ne!(portrait, landscape);
    }
}
