use super::image_textures::DEMO_PHOTOS;
use super::media_preview_state::*;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, ImageCropper, QrCode,
};
use eayui_core::{EayTheme, NodeId, UiArena, div};

pub(super) fn qr_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    mp: &MediaPreviewDemoState,
) -> NodeId {
    let (lbl, payload) = QR_PRESETS[mp.qr_preset % QR_PRESETS.len()];
    let preset_btns: Vec<NodeId> = QR_PRESETS
        .iter()
        .enumerate()
        .map(|(i, (name, _))| {
            Button::new(*name)
                .variant(if mp.qr_preset % QR_PRESETS.len() == i {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Outline
                })
                .size(ControlSize::Sm)
                .on_click(crate::Msg::Demo(crate::DemoMsg::Mp(
                    crate::MpMsg::QrPreset(i),
                )))
                .build(arena, theme)
        })
        .collect();
    let qr = QrCode::new(payload)
        .size(188.0)
        .rounded_modules(mp.qr_rounded)
        .label(lbl)
        .caption(payload)
        .on_copy(crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::QrCopy)))
        .build(arena, theme);
    let mut ctrl = preset_btns;
    ctrl.push(
        Button::new(if mp.qr_rounded {
            "Modules: Rounded"
        } else {
            "Modules: Square"
        })
        .variant(ButtonVariant::Secondary)
        .size(ControlSize::Sm)
        .on_click(crate::Msg::Demo(crate::DemoMsg::Mp(
            crate::MpMsg::QrRounded,
        )))
        .build(arena, theme),
    );
    let mut kids = vec![
        div()
            .row()
            .wrap()
            .justify_center()
            .gap(6.0)
            .children(ctrl)
            .build(arena),
        qr,
    ];
    if mp.qr_copied {
        kids.push(
            Badge::new("Payload copied to clipboard")
                .tone(BadgeTone::Success)
                .build(arena, theme),
        );
    }
    div()
        .col()
        .items_center()
        .gap(10.0)
        .children(kids)
        .build(arena)
}

pub(super) fn cropper_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    mp: &MediaPreviewDemoState,
) -> NodeId {
    let cropper = ImageCropper::new(DEMO_PHOTOS[0].id)
        .aspect(mp.crop_aspect)
        .zoom(mp.crop_zoom)
        .rotation_deg(mp.crop_rot)
        .center(mp.crop_cx, mp.crop_cy)
        .show_grid(mp.crop_grid)
        .on_drag(crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::CropDrag)))
        .on_aspect_base(eayui_core::indexed(|i| {
            crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::CropAspect(i)))
        }))
        .on_zoom_out(crate::Msg::Demo(crate::DemoMsg::Mp(
            crate::MpMsg::CropZoomOut,
        )))
        .on_zoom_in(crate::Msg::Demo(crate::DemoMsg::Mp(
            crate::MpMsg::CropZoomIn,
        )))
        .on_rotate(crate::Msg::Demo(crate::DemoMsg::Mp(
            crate::MpMsg::CropRotate,
        )))
        .on_reset(crate::Msg::Demo(crate::DemoMsg::Mp(
            crate::MpMsg::CropReset,
        )))
        .on_apply(crate::Msg::Demo(crate::DemoMsg::Mp(
            crate::MpMsg::CropApply,
        )))
        .build(arena, theme);
    let mut kids = vec![cropper];
    if mp.crop_applied {
        kids.push(
            Badge::new(format!(
                "Crop saved · {} · {:.1}x · {}°",
                mp.crop_aspect.label(),
                mp.crop_zoom,
                mp.crop_rot
            ))
            .tone(BadgeTone::Success)
            .build(arena, theme),
        );
    }
    div()
        .col()
        .items_center()
        .gap(8.0)
        .children(kids)
        .build(arena)
}
