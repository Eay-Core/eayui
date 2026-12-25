//! Interactive state, actions, and live hero preview for the [`Attachment`] doc page.

use crate::DocsApp;
use eayui_components::{
    Attachment, AttachmentAction, AttachmentActions, AttachmentContent, AttachmentDescription,
    AttachmentMedia, AttachmentOrientation, AttachmentSize, AttachmentState, AttachmentTitle,
    AttachmentTrigger, Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, ui,
};
use eayui_core::{ActionId, EayTheme, Gradient, NodeId, Rgba, UiArena};

pub(crate) const ACT_ATTACH_STATE_BASE: ActionId = 12_500; // +0..=4 (Idle, Uploading, Processing, Error, Done)
pub(crate) const ACT_ATTACH_SIZE_BASE: ActionId = 12_506; // +0..=2 (Default, Sm, Xs)
pub(crate) const ACT_ATTACH_ORIENT_TOGGLE: ActionId = 12_510;
pub(crate) const ACT_ATTACH_REMOVE_HERO: ActionId = 12_511;
pub(crate) const ACT_ATTACH_RESTORE_HERO: ActionId = 12_512;
pub(crate) const ACT_ATTACH_GROUP_PREV: ActionId = 12_514;
pub(crate) const ACT_ATTACH_GROUP_NEXT: ActionId = 12_515;
pub(crate) const ACT_ATTACH_GROUP_REMOVE_BASE: ActionId = 12_516; // +0..=5
pub(crate) const ACT_ATTACH_GROUP_RESET: ActionId = 12_524;
pub(crate) const ACT_ATTACH_TRIGGER_OPEN: ActionId = 12_526;
pub(crate) const ACT_ATTACH_TRIGGER_CLOSE: ActionId = 12_527;
pub(crate) const ACT_ATTACH_TRIGGER_REMOVE: ActionId = 12_528;
pub(crate) const ACT_ATTACH_TRIGGER_DOWNLOAD: ActionId = 12_529;

/// Interactive preview & examples state for the `Attachment` documentation page.
#[derive(Debug, Clone)]
pub struct AttachmentDemoState {
    /// Active upload state in the hero preview (`0..=4`).
    pub state_idx: usize,
    /// Active size tier in the hero preview (`0=Default, 1=Sm, 2=Xs`).
    pub size_idx: usize,
    /// Whether the hero preview uses `AttachmentOrientation::Vertical`.
    pub vertical: bool,
    /// Whether the primary hero attachment has been removed (shows Restore button).
    pub hero_removed: bool,
    /// Active horizontal snap index for the `AttachmentGroup` example.
    pub group_scroll_idx: usize,
    /// Visibility flags for the 6 items inside the `AttachmentGroup` example.
    pub group_visible: [bool; 6],
    /// Whether the Trigger example preview modal/panel is currently open.
    pub trigger_preview_open: bool,
    /// Last interaction note displayed under the Trigger example.
    pub trigger_last_event: &'static str,
}

impl Default for AttachmentDemoState {
    fn default() -> Self {
        Self {
            state_idx: 4, // Done
            size_idx: 0,  // Default
            vertical: false,
            hero_removed: false,
            group_scroll_idx: 0,
            group_visible: [true; 6],
            trigger_preview_open: false,
            trigger_last_event: "Click the card to open preview, or click an action icon independently.",
        }
    }
}

impl AttachmentDemoState {
    /// Returns the selected [`AttachmentState`] for the hero preview.
    #[must_use]
    pub const fn active_state(&self) -> AttachmentState {
        match self.state_idx {
            0 => AttachmentState::Idle,
            1 => AttachmentState::Uploading,
            2 => AttachmentState::Processing,
            3 => AttachmentState::Error,
            _ => AttachmentState::Done,
        }
    }

    /// Returns the selected [`AttachmentSize`] for the hero preview.
    #[must_use]
    pub const fn active_size(&self) -> AttachmentSize {
        match self.size_idx {
            1 => AttachmentSize::Sm,
            2 => AttachmentSize::Xs,
            _ => AttachmentSize::Default,
        }
    }
}

impl DocsApp {
    pub(crate) fn handle_attachment_action(&mut self, action_id: ActionId) -> bool {
        let a = &mut self.preview.attachment;
        if (ACT_ATTACH_STATE_BASE..ACT_ATTACH_STATE_BASE + 5).contains(&action_id) {
            a.state_idx = (action_id - ACT_ATTACH_STATE_BASE) as usize;
            a.hero_removed = false;
            return true;
        }
        if (ACT_ATTACH_SIZE_BASE..ACT_ATTACH_SIZE_BASE + 3).contains(&action_id) {
            a.size_idx = (action_id - ACT_ATTACH_SIZE_BASE) as usize;
            return true;
        }
        if (ACT_ATTACH_GROUP_REMOVE_BASE..ACT_ATTACH_GROUP_REMOVE_BASE + 6).contains(&action_id) {
            let idx = (action_id - ACT_ATTACH_GROUP_REMOVE_BASE) as usize;
            a.group_visible[idx] = false;
            let remaining = a.group_visible.iter().filter(|&&v| v).count();
            a.group_scroll_idx = a.group_scroll_idx.min(remaining.saturating_sub(1));
            return true;
        }
        match action_id {
            ACT_ATTACH_ORIENT_TOGGLE => {
                a.vertical = !a.vertical;
                true
            }
            ACT_ATTACH_REMOVE_HERO => {
                a.hero_removed = true;
                true
            }
            ACT_ATTACH_RESTORE_HERO => {
                a.hero_removed = false;
                true
            }
            ACT_ATTACH_GROUP_PREV => {
                a.group_scroll_idx = a.group_scroll_idx.saturating_sub(1);
                true
            }
            ACT_ATTACH_GROUP_NEXT => {
                let remaining = a.group_visible.iter().filter(|&&v| v).count();
                if a.group_scroll_idx + 1 < remaining {
                    a.group_scroll_idx += 1;
                }
                true
            }
            ACT_ATTACH_GROUP_RESET => {
                a.group_visible = [true; 6];
                a.group_scroll_idx = 0;
                true
            }
            ACT_ATTACH_TRIGGER_OPEN => {
                a.trigger_preview_open = true;
                a.trigger_last_event = "AttachmentTrigger fired -> opened preview dialog.";
                true
            }
            ACT_ATTACH_TRIGGER_CLOSE => {
                a.trigger_preview_open = false;
                true
            }
            ACT_ATTACH_TRIGGER_REMOVE => {
                a.trigger_preview_open = false;
                a.trigger_last_event =
                    "AttachmentAction (Remove) fired independently without opening dialog.";
                true
            }
            ACT_ATTACH_TRIGGER_DOWNLOAD => {
                a.trigger_last_event =
                    "AttachmentAction (Open) fired independently without triggering card overlay.";
                true
            }
            _ => false,
        }
    }
}

/// Renders a stylized pure-GPU miniature visual thumbnail for image attachment demos.
pub(crate) fn build_gpu_thumbnail(
    arena: &mut UiArena,
    t: &EayTheme,
    start: Rgba,
    end: Rgba,
    badge_txt: &str,
    w: Option<f32>,
    h: f32,
) -> NodeId {
    ui!(arena, t =>
        Column(
            h: h,
            p: 8.0,
            justify_between,
            items_start,
            bg_gradient: Gradient::linear(135.0, start, end),
            if let Some(width) = w { w: width } else { w_full },
            children: [
                Row(
                    w_full,
                    justify_between,
                    items_start,
                    children: [
                        Container(
                            w: 28.0,
                            h: 28.0,
                            rounded: t.radius.full,
                            bg: Rgba::rgba8(255, 255, 255, 58),
                        ),
                        Row(
                            px: 5.0,
                            py: 2.0,
                            bg: Rgba::rgba8(9, 9, 11, 130),
                            rounded: t.radius.sm,
                            child: Text(
                                badge_txt,
                                color: Rgba::rgba8(255, 255, 255, 235),
                                size: 9.5,
                                family: Mono,
                                no_wrap,
                            ),
                        ),
                    ],
                ),
                Column(
                    gap: 3.0,
                    children: [
                        Container(
                            w: 42.0,
                            h: 5.0,
                            rounded: t.radius.full,
                            bg: Rgba::rgba8(255, 255, 255, 165),
                        ),
                        Container(
                            w: 26.0,
                            h: 4.0,
                            rounded: t.radius.full,
                            bg: Rgba::rgba8(255, 255, 255, 110),
                        ),
                    ],
                ),
            ],
        )
    )
}

/// Builds the interactive hero preview for `/docs/components/attachment`.
pub(super) fn build_attachment_preview(
    arena: &mut UiArena,
    t: &EayTheme,
    state: &AttachmentDemoState,
) -> NodeId {
    let c = &t.colors;
    let cur_state = state.active_state();
    let cur_size = state.active_size();
    let orient = if state.vertical {
        AttachmentOrientation::Vertical
    } else {
        AttachmentOrientation::Horizontal
    };

    let state_names = ["Idle", "Uploading", "Processing", "Error", "Done"];

    let size_names = ["default", "sm", "xs"];

    let desc_text = match cur_state {
        AttachmentState::Idle => "PDF · 2.4 MB · Queued",
        AttachmentState::Uploading => "PDF · Uploading 68%...",
        AttachmentState::Processing => "PDF · Indexing pages...",
        AttachmentState::Error => "Upload failed — exceeds 10 MB limit",
        AttachmentState::Done => "PDF · 2.4 MB",
    };

    let stage_card = if state.hero_removed {
        ui!(arena, t =>
            Row(
                items_center,
                gap: 10.0,
                children: [
                    Text(
                        "sales-dashboard.pdf removed from composer.",
                        color: c.text_muted,
                        size: t.type_scale.small,
                    ),
                    Button(
                        "Restore attachment",
                        variant: ButtonVariant::Outline,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Demo(crate::DemoMsg::Attach(crate::AttachMsg::RestoreHero)),
                    ),
                ],
            )
        )
    } else {
        let media = if state.vertical {
            let thumb = build_gpu_thumbnail(
                arena,
                t,
                Rgba::rgba8(37, 99, 235, 255),
                Rgba::rgba8(14, 165, 233, 255),
                "PDF",
                None,
                match cur_size {
                    AttachmentSize::Default => 104.0,
                    AttachmentSize::Sm => 84.0,
                    AttachmentSize::Xs => 66.0,
                },
            );
            AttachmentMedia::image(thumb)
                .fill_width(match cur_size {
                    AttachmentSize::Default => 104.0,
                    AttachmentSize::Sm => 84.0,
                    AttachmentSize::Xs => 66.0,
                })
                .state(cur_state)
                .build(arena, t)
        } else {
            AttachmentMedia::icon(if cur_state == AttachmentState::Error {
                IconKind::AlertTriangle
            } else {
                IconKind::File
            })
            .size(match cur_size {
                AttachmentSize::Default => 36.0,
                AttachmentSize::Sm => 30.0,
                AttachmentSize::Xs => 22.0,
            })
            .state(cur_state)
            .build(arena, t)
        };

        let title = ui!(arena, t =>
            AttachmentTitle("sales-dashboard.pdf", size: cur_size, state: cur_state)
        );
        let desc = ui!(arena, t =>
            AttachmentDescription(desc_text, size: cur_size, state: cur_state)
        );
        let content = AttachmentContent::new()
            .children([title, desc])
            .build(arena, t);
        let rm = AttachmentAction::icon(
            IconKind::Close,
            crate::Msg::Demo(crate::DemoMsg::Attach(crate::AttachMsg::RemoveHero)),
        )
        .aria_label("Remove sales-dashboard.pdf")
        .build(arena, t);
        let actions = ui!(arena, t => AttachmentActions([rm]));

        let mut att = Attachment::compose()
            .state(cur_state)
            .size(cur_size)
            .orientation(orient)
            .media(media)
            .content(content)
            .actions(actions)
            .trigger(
                AttachmentTrigger::new(crate::Msg::Demo(crate::DemoMsg::Attach(
                    crate::AttachMsg::TriggerOpen,
                )))
                .aria_label("Preview sales-dashboard.pdf"),
            );
        if !state.vertical {
            att = att.width(match cur_size {
                AttachmentSize::Default => 300.0,
                AttachmentSize::Sm => 260.0,
                AttachmentSize::Xs => 220.0,
            });
        }
        att.build(arena, t)
    };

    ui!(arena, t =>
        Column(
            w_full,
            items_center,
            gap: 16.0,
            children: [
                Column(
                    w_full,
                    items_center,
                    gap: 8.0,
                    children: [
                        Row(
                            wrap,
                            justify_center,
                            gap: 6.0,
                            children: [
                                for (i, lbl) in state_names.iter().enumerate() {
                                    Button(
                                        *lbl,
                                        variant: if state.state_idx == i {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Outline
                                        },
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Demo(crate::DemoMsg::Attach(
                                            crate::AttachMsg::State(i),
                                        )),
                                    )
                                }
                            ],
                        ),
                        Row(
                            wrap,
                            justify_center,
                            gap: 6.0,
                            children: [
                                Row(
                                    gap: 4.0,
                                    children: [
                                        for (i, lbl) in size_names.iter().enumerate() {
                                            Button(
                                                *lbl,
                                                variant: if state.size_idx == i {
                                                    ButtonVariant::Primary
                                                } else {
                                                    ButtonVariant::Outline
                                                },
                                                size: ControlSize::Sm,
                                                on_click: crate::Msg::Demo(crate::DemoMsg::Attach(
                                                    crate::AttachMsg::Size(i),
                                                )),
                                            )
                                        }
                                    ],
                                ),
                                Button(
                                    if state.vertical {
                                        "Orientation: Vertical"
                                    } else {
                                        "Orientation: Horizontal"
                                    },
                                    variant: ButtonVariant::Outline,
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Attach(
                                        crate::AttachMsg::OrientToggle,
                                    )),
                                ),
                            ],
                        ),
                    ],
                ),
                stage_card,
                Row(
                    items_center,
                    gap: 6.0,
                    children: [
                        Icon(IconKind::Info, size: 12.0, color: c.text_muted),
                        Text(
                            "Switch upload states to inspect title shimmer & error styling.",
                            color: c.text_muted,
                            size: 11.0,
                            weight: Medium,
                        ),
                        Badge(
                            state_names[state.state_idx],
                            tone: match cur_state {
                                AttachmentState::Error => BadgeTone::Danger,
                                AttachmentState::Uploading | AttachmentState::Processing => {
                                    BadgeTone::Accent
                                }
                                AttachmentState::Done => BadgeTone::Success,
                                AttachmentState::Idle => BadgeTone::Neutral,
                            },
                        ),
                    ],
                ),
            ],
        )
    )
}
