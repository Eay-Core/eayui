//! Full-viewport GPU [`ImageLightbox`] overlay with spring zoom, fit mode toggle,
//! gallery `<`/`>` navigation, caption + metadata footer, and Escape/scrim dismissal.

use std::borrow::Cow;

use eayui_core::{
    Action, ActionId, BorderRadius, BoxDecoration, DecorationImage, EayTheme, ImageFit, ImageId,
    NodeId, Rgba, UiArena, div, text, text_medium, text_mono, text_no_wrap,
};

use crate::{BORDER_W, Button, ButtonVariant, ControlSize, Icon, IconKind};

/// Z-index for [`ImageLightbox`] above popovers, drawers, and dialogs.
pub const IMAGE_LIGHTBOX_Z_INDEX: i32 = 90;

/// Minimum allowed lightbox zoom factor (`50%`).
pub const IMAGE_LIGHTBOX_MIN_ZOOM: f32 = 0.5;

/// Maximum allowed lightbox zoom factor (`250%`).
pub const IMAGE_LIGHTBOX_MAX_ZOOM: f32 = 2.5;

/// Clamps a lightbox zoom scale to `[0.5, 2.5]`.
#[must_use]
pub fn clamp_zoom(zoom: f32) -> f32 {
    if zoom.is_finite() {
        zoom.clamp(IMAGE_LIGHTBOX_MIN_ZOOM, IMAGE_LIGHTBOX_MAX_ZOOM)
    } else {
        1.0
    }
}

/// Full-viewport GPU image preview lightbox with spring zoom, fit toggle,
/// optional prev/next gallery navigation, and caption bar.
#[derive(Debug, Clone)]
pub struct ImageLightbox<'a> {
    open: bool,
    image: ImageId,
    title: Option<Cow<'a, str>>,
    caption: Option<Cow<'a, str>>,
    meta: Option<Cow<'a, str>>,
    index_label: Option<Cow<'a, str>>,
    zoom: f32,
    fit: ImageFit,
    on_close: ActionId,
    on_prev: Option<ActionId>,
    on_next: Option<ActionId>,
    on_zoom_in: Option<ActionId>,
    on_zoom_out: Option<ActionId>,
    on_zoom_reset: Option<ActionId>,
    on_toggle_fit: Option<ActionId>,
}

impl<'a> ImageLightbox<'a> {
    /// Creates a lightbox overlay bound to `open`, texture `image`, and `on_close`.
    #[must_use]
    pub fn new(open: bool, image: ImageId, on_close: impl Into<Action>) -> Self {
        Self {
            open,
            image,
            title: None,
            caption: None,
            meta: None,
            index_label: None,
            zoom: 1.0,
            fit: ImageFit::Contain,
            on_close: on_close.into().id(),
            on_prev: None,
            on_next: None,
            on_zoom_in: None,
            on_zoom_out: None,
            on_zoom_reset: None,
            on_toggle_fit: None,
        }
    }

    /// Sets the primary title in the top toolbar (e.g. filename).
    #[must_use]
    pub fn title(mut self, title: impl Into<Cow<'a, str>>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets a descriptive caption in the bottom bar.
    #[must_use]
    pub fn caption(mut self, caption: impl Into<Cow<'a, str>>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Sets right-aligned metadata in the bottom bar (e.g. `"3840 × 2160 · PNG"`).
    #[must_use]
    pub fn meta(mut self, meta: impl Into<Cow<'a, str>>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    /// Displays a gallery counter badge in the top toolbar (e.g. `"2 / 4"`).
    #[must_use]
    pub fn index_label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.index_label = Some(label.into());
        self
    }

    /// Sets the current zoom scale (`0.5..=2.5`, animated via GPU spring).
    #[must_use]
    pub fn zoom(mut self, zoom: f32) -> Self {
        self.zoom = clamp_zoom(zoom);
        self
    }

    /// Sets the active texture fit mode (`Contain` or `Cover`).
    #[must_use]
    pub fn fit(mut self, fit: ImageFit) -> Self {
        self.fit = fit;
        self
    }

    /// Wires optional previous/next gallery navigation actions.
    #[must_use]
    pub fn on_navigate(mut self, prev: impl Into<Action>, next: impl Into<Action>) -> Self {
        self.on_prev = Some(prev.into().id());
        self.on_next = Some(next.into().id());
        self
    }

    /// Wires `-`, `1:1`, and `+` zoom toolbar buttons.
    #[must_use]
    pub fn on_zoom_controls(
        mut self,
        zoom_out: impl Into<Action>,
        zoom_reset: impl Into<Action>,
        zoom_in: impl Into<Action>,
    ) -> Self {
        self.on_zoom_out = Some(zoom_out.into().id());
        self.on_zoom_reset = Some(zoom_reset.into().id());
        self.on_zoom_in = Some(zoom_in.into().id());
        self
    }

    /// Wires a `Contain` / `Cover` toggle button in the top toolbar.
    #[must_use]
    pub fn on_toggle_fit(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle_fit = Some(action.into().id());
        self
    }

    /// Builds the overlay when `open` is `true`, returning `None` when closed.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> Option<NodeId> {
        if !self.open {
            return None;
        }
        let c = &theme.colors;
        let target_zoom = clamp_zoom(self.zoom);
        let animated_zoom = arena.animate_spring(0x4C49_4748_5442_5A4D, target_zoom);
        let pct = (target_zoom * 100.0).round() as i32;

        // Top bar: title + index badge + zoom/fit/close controls
        let mut left_info = Vec::new();
        if let Some(title) = self.title {
            let t_raw = text_medium(arena, title, Rgba::rgba8(248, 250, 252, 255), 13.0);
            left_info.push(text_no_wrap(arena, t_raw));
        }
        if let Some(idx) = self.index_label {
            let idx_raw = text_mono(arena, idx, Rgba::rgba8(203, 213, 225, 255), 11.0);
            let idx_lbl = text_no_wrap(arena, idx_raw);
            left_info.push(
                div()
                    .row()
                    .px(7.0)
                    .py(2.0)
                    .bg(Rgba::rgba8(255, 255, 255, 20))
                    .border(BORDER_W, Rgba::rgba8(255, 255, 255, 32))
                    .rounded(theme.radius.sm)
                    .child(idx_lbl)
                    .build(arena),
            );
        }

        let mut toolbar_btns = Vec::new();
        if let Some(z_out) = self.on_zoom_out {
            toolbar_btns.push(
                Button::new("-")
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(Action::from_id(z_out))
                    .build(arena, theme),
            );
        }
        if let Some(z_rst) = self.on_zoom_reset {
            toolbar_btns.push(
                Button::new(format!("{pct}%"))
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click(Action::from_id(z_rst))
                    .build(arena, theme),
            );
        }
        if let Some(z_in) = self.on_zoom_in {
            toolbar_btns.push(
                Button::new("+")
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(Action::from_id(z_in))
                    .build(arena, theme),
            );
        }
        if let Some(fit_act) = self.on_toggle_fit {
            let fit_lbl = match self.fit {
                ImageFit::Cover => "Cover",
                ImageFit::Fill => "Fill",
                ImageFit::Contain => "Contain",
            };
            toolbar_btns.push(
                Button::new(fit_lbl)
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Sm)
                    .on_click(Action::from_id(fit_act))
                    .build(arena, theme),
            );
        }
        let close_ic = Icon::new(IconKind::Close)
            .size(14.0)
            .color(Rgba::rgba8(248, 250, 252, 240))
            .build(arena, theme);
        toolbar_btns.push(
            div()
                .row()
                .w(28.0)
                .h(28.0)
                .items_center()
                .justify_center()
                .bg(Rgba::rgba8(255, 255, 255, 22))
                .border(BORDER_W, Rgba::rgba8(255, 255, 255, 38))
                .rounded(theme.radius.sm)
                .on_click(Action::from_id(self.on_close))
                .accessible(eayui_core::Accessible::new(
                    eayui_core::AccessRole::Button,
                    "Close lightbox",
                ))
                .child(close_ic)
                .build(arena),
        );

        let top_bar = div()
            .row()
            .w_full()
            .px(16.0)
            .py(12.0)
            .items_center()
            .justify_between()
            .gap(12.0)
            .bg(Rgba::rgba8(12, 12, 16, 220))
            .border_bottom(BORDER_W, Rgba::rgba8(255, 255, 255, 24))
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(10.0)
                    .children(left_info)
                    .build(arena),
                div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .children(toolbar_btns)
                    .build(arena),
            ])
            .build(arena);

        // Center stage: scaled GPU image with optional < / > buttons
        let stage_w = (580.0 * animated_zoom).clamp(240.0, 920.0);
        let stage_h = (380.0 * animated_zoom).clamp(160.0, 560.0);
        let img_frame = div()
            .w(stage_w)
            .h(stage_h)
            .decoration(
                BoxDecoration::new()
                    .image(DecorationImage::new(self.image, self.fit))
                    .border_radius(BorderRadius::all(theme.radius.md)),
            )
            .border(BORDER_W, Rgba::rgba8(255, 255, 255, 30))
            .rounded(theme.radius.md)
            .clip()
            .build(arena);

        let mut stage_row = Vec::new();
        if let Some(prev_act) = self.on_prev {
            let ic = Icon::new(IconKind::ChevronLeft)
                .size(16.0)
                .color(Rgba::rgba8(248, 250, 252, 245))
                .build(arena, theme);
            stage_row.push(
                div()
                    .row()
                    .w(36.0)
                    .h(36.0)
                    .shrink_0()
                    .items_center()
                    .justify_center()
                    .bg(Rgba::rgba8(18, 18, 24, 215))
                    .border(BORDER_W, Rgba::rgba8(255, 255, 255, 42))
                    .rounded(theme.radius.full)
                    .on_click(Action::from_id(prev_act))
                    .accessible(eayui_core::Accessible::new(
                        eayui_core::AccessRole::Button,
                        "Previous image",
                    ))
                    .child(ic)
                    .build(arena),
            );
        }
        stage_row.push(
            div()
                .row()
                .grow(1.0)
                .h(420.0)
                .items_center()
                .justify_center()
                .clip()
                .child(img_frame)
                .build(arena),
        );
        if let Some(next_act) = self.on_next {
            let ic = Icon::new(IconKind::ChevronRight)
                .size(16.0)
                .color(Rgba::rgba8(248, 250, 252, 245))
                .build(arena, theme);
            stage_row.push(
                div()
                    .row()
                    .w(36.0)
                    .h(36.0)
                    .shrink_0()
                    .items_center()
                    .justify_center()
                    .bg(Rgba::rgba8(18, 18, 24, 215))
                    .border(BORDER_W, Rgba::rgba8(255, 255, 255, 42))
                    .rounded(theme.radius.full)
                    .on_click(Action::from_id(next_act))
                    .accessible(eayui_core::Accessible::new(
                        eayui_core::AccessRole::Button,
                        "Next image",
                    ))
                    .child(ic)
                    .build(arena),
            );
        }

        let center_stage = div()
            .row()
            .w_full()
            .px(16.0)
            .py(18.0)
            .items_center()
            .justify_between()
            .gap(12.0)
            .children(stage_row)
            .build(arena);

        // Footer bar: caption + right-aligned metadata
        let mut shell_kids = vec![top_bar, center_stage];
        if self.caption.is_some() || self.meta.is_some() {
            let mut foot = Vec::new();
            if let Some(cap) = self.caption {
                foot.push(text(arena, cap, Rgba::rgba8(226, 232, 240, 245), 12.0));
            }
            if let Some(meta) = self.meta {
                let m_raw = text_mono(arena, meta, Rgba::rgba8(148, 163, 184, 240), 11.0);
                foot.push(text_no_wrap(arena, m_raw));
            }
            shell_kids.push(
                div()
                    .row()
                    .w_full()
                    .px(16.0)
                    .py(10.0)
                    .items_center()
                    .justify_between()
                    .gap(12.0)
                    .bg(Rgba::rgba8(12, 12, 16, 220))
                    .border_top(BORDER_W, Rgba::rgba8(255, 255, 255, 24))
                    .children(foot)
                    .build(arena),
            );
        }

        let dialog = div()
            .col()
            .w(820.0)
            .max_w(940.0)
            .bg(Rgba::rgba8(14, 14, 18, 248))
            .border(BORDER_W, c.border)
            .rounded(theme.radius.lg)
            .clip()
            .blocks_pointer()
            .children(shell_kids)
            .build(arena);
        arena.set_focus_trap(dialog);
        arena.set_modal_dismiss(Action::from_id(self.on_close));

        let scrim = div()
            .absolute()
            .inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .w_full()
            .h_full()
            .bg(Rgba::rgba8(4, 5, 9, 218))
            .blocks_pointer()
            .on_click(Action::from_id(self.on_close))
            .accessible(eayui_core::Accessible::new(
                eayui_core::AccessRole::Button,
                "Dismiss lightbox",
            ))
            .build(arena);

        Some(
            div()
                .absolute()
                .inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .w_full()
                .h_full()
                .z_index(IMAGE_LIGHTBOX_Z_INDEX)
                .row()
                .items_center()
                .justify_center()
                .p(20.0)
                .children([scrim, dialog])
                .build(arena),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_zoom_should_enforce_bounds_and_handle_nan() {
        assert_eq!(clamp_zoom(0.1), IMAGE_LIGHTBOX_MIN_ZOOM);
        assert_eq!(clamp_zoom(9.0), IMAGE_LIGHTBOX_MAX_ZOOM);
        assert_eq!(clamp_zoom(f32::NAN), 1.0);
        assert_eq!(clamp_zoom(1.5), 1.5);
    }

    #[test]
    fn lightbox_should_return_none_when_closed_and_mount_when_open() {
        let t = EayTheme::dark();
        let mut arena = UiArena::default();
        assert!(
            ImageLightbox::new(false, ImageId(1), Action::from_id(1))
                .build(&mut arena, &t)
                .is_none()
        );
        let open = ImageLightbox::new(true, ImageId(1), Action::from_id(1))
            .title("alpine-dusk.png")
            .caption("Alpine ridge at dusk")
            .meta("3840 × 2160 · PNG")
            .index_label("1 / 4")
            .zoom(1.25)
            .on_navigate(Action::from_id(2), Action::from_id(3))
            .on_zoom_controls(Action::from_id(4), Action::from_id(5), Action::from_id(6))
            .on_toggle_fit(Action::from_id(7))
            .build(&mut arena, &t);
        assert!(open.is_some());
    }
}
