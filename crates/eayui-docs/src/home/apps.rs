//! "Built with eayui": released apps made with the framework, on the Home page.

use crate::{DocsApp, Msg};
use eayui_components::{BoxShadow, Button, ButtonSize, ButtonVariant, Gradient, IconKind, ui};
use eayui_core::{
    AccessRole, Accessible, ImageFit, ImageId, NodeId, Rgba, UiArena, decode_rgba8, div,
};
use std::sync::OnceLock;

const GAP: f32 = 16.0;
const PAD: f32 = 18.0;
/// Below this content width the cards stack.
const SIDE_BY_SIDE: f32 = 720.0;
const IMAGE_BASE: u64 = 0xEA1C_0000;

/// A bundled picture, decoded once per process.
struct Picture {
    slot: usize,
    bytes: &'static [u8],
    /// Width over height.
    ratio: f32,
}

type Pixels = (u32, u32, Vec<u8>);
static DECODED: [OnceLock<Pixels>; 5] = [const { OnceLock::new() }; 5];

macro_rules! picture {
    ($slot:expr, $file:literal, $w:expr, $h:expr) => {
        Picture {
            slot: $slot,
            bytes: include_bytes!(concat!("../../assets/apps/", $file)),
            ratio: $w / $h,
        }
    };
}

const NOTCH_ICON: Picture = picture!(0, "notch-icon.png", 96.0, 96.0);
const SWEEP_ICON: Picture = picture!(1, "sweep-icon.png", 96.0, 96.0);
const NOTCH_SHOT: Picture = picture!(2, "notch.png", 1100.0, 445.0);
const SWEEP_DARK: Picture = picture!(3, "sweep-dark.jpg", 1200.0, 825.0);
const SWEEP_LIGHT: Picture = picture!(4, "sweep-light.jpg", 1200.0, 825.0);

impl Picture {
    fn pixels(&self) -> &'static Pixels {
        DECODED[self.slot]
            .get_or_init(|| decode_rgba8(self.bytes).unwrap_or_else(|_| (1, 1, vec![0; 4])))
    }

    /// The picture `width` wide, at its own proportions.
    fn draw(&self, arena: &mut UiArena, width: f32, radius: f32, alt: &str) -> NodeId {
        let id = ImageId(IMAGE_BASE + self.slot as u64);
        arena.images.ensure_with(id, || self.pixels().clone());
        let mut node = div()
            .w(width)
            .h(width / self.ratio)
            .shrink_0()
            .rounded(radius)
            .bg_image(id, ImageFit::Fill);
        if !alt.is_empty() {
            node = node.accessible(Accessible::new(AccessRole::Image, alt));
        }
        node.build(arena)
    }
}

/// One app shown in the section.
struct App {
    name: &'static str,
    platforms: &'static str,
    about: &'static str,
    alt: &'static str,
    icon: &'static Picture,
    dark: &'static Picture,
    light: &'static Picture,
    /// Hangs from the top edge of the screen instead of floating as a window.
    hangs: bool,
    repo: &'static str,
    download: &'static str,
}

const APPS: [App; 2] = [
    App {
        name: "eay-notch",
        platforms: "macOS · Windows",
        about: "A notch for your AI agents. Watch them work, approve what they want to run, and keep files, music and a focus timer one hover away.",
        alt: "eay-notch asking for approval before an agent runs a command",
        icon: &NOTCH_ICON,
        dark: &NOTCH_SHOT,
        light: &NOTCH_SHOT,
        hangs: true,
        repo: "https://github.com/Eay-Core/eay-notch",
        download: "https://github.com/Eay-Core/eay-notch/releases/latest",
    },
    App {
        name: "eay-sweep",
        platforms: "macOS · Windows · Linux",
        about: "A storage manager that shows where your disk space went, clears junk and duplicates, and can undo every cleanup.",
        alt: "eay-sweep overview with disk usage and reclaimable junk",
        icon: &SWEEP_ICON,
        dark: &SWEEP_DARK,
        light: &SWEEP_LIGHT,
        hangs: false,
        repo: "https://github.com/Eay-Core/eay-sweep",
        download: "https://github.com/Eay-Core/eay-sweep/releases/latest",
    },
];

/// Address behind [`Msg::OpenApp`]: the repository of app `index`, or its latest release.
pub(crate) fn app_url(index: usize, download: bool) -> Option<&'static str> {
    let app = APPS.get(index)?;
    Some(if download { app.download } else { app.repo })
}

impl DocsApp {
    pub(super) fn render_home_apps(
        &self,
        arena: &mut UiArena,
        content_w: f32,
        tint: Rgba,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let wide = content_w >= SIDE_BY_SIDE;
        let n = APPS.len() as f32;
        let card_w = if wide {
            (content_w - GAP * (n - 1.0)) / n
        } else {
            content_w
        };
        let cards: Vec<NodeId> = APPS
            .iter()
            .enumerate()
            .map(|(i, app)| {
                let card = self.render_app_card(arena, i, app, card_w - 2.0 * PAD, tint, wide);
                let cell = div().col().min_w(0.0).child(card);
                if wide {
                    cell.grow(1.0).basis_0()
                } else {
                    cell.w_full()
                }
                .build(arena)
            })
            .collect();
        let row = if wide {
            div().row().items_stretch()
        } else {
            div().col()
        };
        let row = row.w_full().gap(GAP).children(cards).build(arena);
        ui!(arena, t =>
            Column(
                w_full,
                gap: GAP,
                py: 12.0,
                children: [
                    Column(
                        gap: 6.0,
                        children: [
                            Text("Built with eayui", size: 22.0, weight: Bold, color: c.text),
                            Text(
                                "Real desktop apps, drawn by the same engine as this page.",
                                size: t.type_scale.small,
                                color: c.text_muted,
                            ),
                        ],
                    ),
                    row,
                ],
            )
        )
    }

    fn render_app_card(
        &self,
        arena: &mut UiArena,
        index: usize,
        app: &App,
        inner_w: f32,
        tint: Rgba,
        wide: bool,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let dark = t.is_dark();
        let stage = self.render_app_stage(arena, app, inner_w, tint, dark);
        let icon = app.icon.draw(arena, 40.0, 0.0, "");
        let open = |download| Msg::OpenApp { index, download };
        // Two lines are kept for the text, so the buttons of both cards line up.
        let about_h = if wide { 44.0 } else { 0.0 };
        let body = ui!(arena, t =>
            Column(
                w_full,
                grow: 1.0,
                gap: 12.0,
                pt: 4.0,
                children: [
                    Row(
                        items_center,
                        gap: 12.0,
                        children: [
                            icon,
                            Column(
                                gap: 2.0,
                                children: [
                                    Text(app.name, size: 17.0, weight: SemiBold, color: c.text),
                                    Text(app.platforms, size: 12.0, color: c.text_muted),
                                ],
                            ),
                        ],
                    ),
                    Column(
                        w_full,
                        grow: 1.0,
                        min_h: about_h,
                        child: Text(app.about, size: t.type_scale.body, color: c.text_secondary),
                    ),
                    Row(
                        wrap,
                        gap: 8.0,
                        children: [
                            Button(
                                "Download",
                                a11y_label: format!("Download {}", app.name),
                                leading_icon: IconKind::Download,
                                size: ButtonSize::Sm,
                                on_click: open(true),
                            ),
                            Button(
                                "Source",
                                a11y_label: format!("{} source on GitHub", app.name),
                                leading_icon: IconKind::GitHub,
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                on_click: open(false),
                            ),
                        ],
                    ),
                ],
            )
        );
        let raw = div()
            .col()
            .w_full()
            .min_w(0.0)
            .grow(1.0)
            .clip()
            .gap(12.0)
            .p(PAD)
            .children([stage, body])
            .build(arena);
        self.studio_surface(arena, tint, false, raw)
    }

    /// The screenshot on a backdrop in the colour of the page.
    fn render_app_stage(
        &self,
        arena: &mut UiArena,
        app: &App,
        w: f32,
        tint: Rgba,
        dark: bool,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let h = (w * 0.5).round();
        let shot = if dark { app.dark } else { app.light };
        let shot_w = (w * 0.88).round();
        let (top, radius) = if app.hangs {
            (0.0, 0.0)
        } else {
            ((w * 0.06).round(), 10.0)
        };
        let picture = shot.draw(arena, shot_w, radius, app.alt);
        let mut frame = div()
            .absolute()
            .inset(Some(top), None, None, Some(((w - shot_w) / 2.0).round()))
            .child(picture);
        if !app.hangs {
            frame = frame.rounded(radius).box_shadow(BoxShadow::new(
                0.0,
                12.0,
                32.0,
                -6.0,
                Rgba::rgba8(0, 0, 0, if dark { 140 } else { 60 }),
            ));
        }
        let frame = frame.build(arena);
        let (near, far) = if dark { (0.62, 0.16) } else { (0.42, 0.12) };
        let backdrop = Gradient::radial_stops(
            [0.5, if app.hangs { 0.15 } else { 0.0 }],
            1.1,
            &[c.canvas.lerp(tint, near), c.canvas.lerp(tint, far)],
        );
        div()
            .w_full()
            .h(h)
            .shrink_0()
            .clip()
            .rounded(t.radius.md.max(8.0))
            .bg_gradient(backdrop)
            .border(1.0, c.border)
            .child(frame)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Route;
    use eayui_core::TestHarness;

    #[test]
    fn every_picture_decodes_at_its_stated_proportions() {
        for p in [
            &NOTCH_ICON,
            &SWEEP_ICON,
            &NOTCH_SHOT,
            &SWEEP_DARK,
            &SWEEP_LIGHT,
        ] {
            let (w, h, _) = p.pixels();
            assert!(*w > 1, "picture {} decodes", p.slot);
            assert!((*w as f32 / *h as f32 - p.ratio).abs() < 0.01);
        }
    }

    #[test]
    fn app_links_lead_to_the_repository_and_its_release() {
        assert_eq!(
            app_url(0, false),
            Some("https://github.com/Eay-Core/eay-notch")
        );
        assert_eq!(
            app_url(1, true),
            Some("https://github.com/Eay-Core/eay-sweep/releases/latest")
        );
        assert_eq!(app_url(APPS.len(), false), None);
    }

    #[test]
    fn cards_sit_side_by_side_and_stack_on_phones() {
        let buttons = |w: f32| {
            let mut h = TestHarness::with_size(DocsApp::new(Route::Home), w, 900.0);
            h.advance(1.0);
            h.advance(1.0);
            APPS.map(|app| {
                let id = h
                    .find_by_label(&format!("Download {}", app.name))
                    .expect("download button");
                h.node_bounds(id).unwrap()
            })
        };
        let [a, b] = buttons(1280.0);
        assert!((a.y - b.y).abs() < 1.0 && b.x > a.x);
        let [a, b] = buttons(390.0);
        assert!(b.y > a.y && (a.x - b.x).abs() < 1.0);
        assert!(a.x + a.width <= 390.0);
    }
}
