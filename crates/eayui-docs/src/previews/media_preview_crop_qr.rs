use super::image_textures::DEMO_PHOTOS;
use super::media_preview_state::*;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, ImageCropper, QrCode, ui,
};
use eayui_core::{EayTheme, NodeId, UiArena};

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
            ui!(arena, theme =>
                Button(
                    *name,
                    variant: if mp.qr_preset % QR_PRESETS.len() == i {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    },
                    size: ControlSize::Sm,
                    on_click: crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::QrPreset(i))),
                )
            )
        })
        .collect();
    let mut ctrl = preset_btns;
    ctrl.push(ui!(arena, theme =>
        Button(
            if mp.qr_rounded { "Modules: Rounded" } else { "Modules: Square" },
            variant: ButtonVariant::Secondary,
            size: ControlSize::Sm,
            on_click: crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::QrRounded)),
        )
    ));
    ui!(arena, theme =>
        Column(
            items_center,
            gap: 10.0,
            children: [
                Row(wrap, justify_center, gap: 6.0, children: [..ctrl]),
                QrCode(
                    payload,
                    size: 188.0,
                    rounded_modules: mp.qr_rounded,
                    label: lbl,
                    caption: payload,
                    on_copy: crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::QrCopy)),
                ),
                if mp.qr_copied {
                    Badge("Payload copied to clipboard", tone: BadgeTone::Success)
                }
            ],
        )
    )
}

pub(super) fn cropper_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    mp: &MediaPreviewDemoState,
) -> NodeId {
    ui!(arena, theme =>
        Column(
            items_center,
            gap: 8.0,
            children: [
                ImageCropper(
                    DEMO_PHOTOS[0].id,
                    aspect: mp.crop_aspect,
                    zoom: mp.crop_zoom,
                    rotation_deg: mp.crop_rot,
                    center: (mp.crop_cx, mp.crop_cy),
                    show_grid: mp.crop_grid,
                    on_drag: crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::CropDrag)),
                    on_aspect: |i| crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::CropAspect(i))),
                    on_zoom_out: crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::CropZoomOut)),
                    on_zoom_in: crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::CropZoomIn)),
                    on_rotate: crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::CropRotate)),
                    on_reset: crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::CropReset)),
                    on_apply: crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::CropApply)),
                ),
                if mp.crop_applied {
                    Badge(
                        format!(
                            "Crop saved · {} · {:.1}x · {}°",
                            mp.crop_aspect.label(),
                            mp.crop_zoom,
                            mp.crop_rot
                        ),
                        tone: BadgeTone::Success,
                    )
                }
            ],
        )
    )
}
