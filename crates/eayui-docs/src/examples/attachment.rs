//! Examples & Variants showcase for `/docs/components/attachment`:
//! Composition, Image, States, Sizes, Group, and Trigger.

use crate::DocsApp;
use crate::anchors::*;
use crate::previews::build_gpu_thumbnail;
use eayui_components::{
    Attachment, AttachmentAction, AttachmentActions, AttachmentContent, AttachmentDescription,
    AttachmentGroup, AttachmentMedia, AttachmentOrientation, AttachmentSize, AttachmentState,
    AttachmentTitle, AttachmentTrigger, Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon,
    IconKind, ui,
};
use eayui_core::{NodeId, Rgba, UiArena};

impl DocsApp {
    pub(super) fn examples_attachment(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let st = &self.preview.attachment;

        // 1. Composition anatomy diagram
        let tree_code = "\
Attachment
├── AttachmentMedia
├── AttachmentContent
│   ├── AttachmentTitle
│   └── AttachmentDescription
├── AttachmentActions
│   └── AttachmentAction
└── AttachmentTrigger

AttachmentGroup
├── Attachment
└── Attachment";
        let comp_body = ui!(arena, t =>
            Column(
                w_full,
                max_w: 460.0,
                p: 14.0,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.md,
                child: Text(tree_code, color: c.text_secondary, size: 11.5, family: Mono),
            )
        );
        let ex_comp = self.anchored_example(
            arena,
            ANCHOR_ATTACH_COMPOSITION,
            "Composition",
            "Compose Attachment from media, content, actions, and trigger slots, or group multiple items in AttachmentGroup.",
            comp_body,
        );

        // 2. Image (Vertical & Horizontal image attachments)
        let img_v1_thumb = build_gpu_thumbnail(
            arena,
            t,
            Rgba::rgba8(37, 99, 235, 255),
            Rgba::rgba8(14, 165, 233, 255),
            "PNG",
            None,
            104.0,
        );

        let img_v2_thumb = build_gpu_thumbnail(
            arena,
            t,
            Rgba::rgba8(124, 58, 237, 255),
            Rgba::rgba8(236, 72, 153, 255),
            "WEBP",
            None,
            104.0,
        );

        let img_h_thumb = ui!(arena, t =>
            Container(
                w: 36.0,
                h: 36.0,
                bg_gradient: eayui_core::Gradient::linear(
                    135.0,
                    Rgba::rgba8(16, 185, 129, 255),
                    Rgba::rgba8(6, 182, 212, 255),
                ),
            )
        );

        let image_body = ui!(arena, t =>
            Column(
                items_center,
                gap: 12.0,
                children: [
                    Row(
                        wrap,
                        justify_center,
                        gap: 12.0,
                        children: [
                            Attachment::compose()
                                .orientation(AttachmentOrientation::Vertical)
                                .media(
                                    AttachmentMedia::image(img_v1_thumb)
                                        .fill_width(104.0)
                                        .build(arena, t),
                                )
                                .content(
                                    AttachmentContent::new()
                                        .children([ui!(arena, t =>
                                            AttachmentTitle("workspace-hero.png")
                                        ), ui!(arena, t => AttachmentDescription("PNG · 1.8 MB"))])
                                        .build(arena, t),
                                )
                                .action(
                                    AttachmentAction::icon(
                                        IconKind::Close,
                                        crate::Msg::Demo(crate::DemoMsg::Attach(
                                            crate::AttachMsg::TriggerRemove,
                                        )),
                                    )
                                    .aria_label("Remove workspace-hero.png")
                                    .build(arena, t),
                                ),
                            Attachment::compose()
                                .orientation(AttachmentOrientation::Vertical)
                                .media(
                                    AttachmentMedia::image(img_v2_thumb)
                                        .fill_width(104.0)
                                        .build(arena, t),
                                )
                                .content(
                                    AttachmentContent::new()
                                        .children([ui!(arena, t =>
                                            AttachmentTitle("shader-pass.webp")
                                        ), ui!(arena, t => AttachmentDescription("WEBP · 640 KB"))])
                                        .build(arena, t),
                                )
                                .action(
                                    AttachmentAction::icon(
                                        IconKind::Close,
                                        crate::Msg::Demo(crate::DemoMsg::Attach(
                                            crate::AttachMsg::TriggerRemove,
                                        )),
                                    )
                                    .aria_label("Remove shader-pass.webp")
                                    .build(arena, t),
                                ),
                        ],
                    ),
                    Attachment::compose()
                        .orientation(AttachmentOrientation::Horizontal)
                        .width(270.0)
                        .media(
                            AttachmentMedia::image(img_h_thumb)
                                .size(36.0)
                                .build(arena, t),
                        )
                        .content(
                            AttachmentContent::new()
                                .children([
                                    ui!(arena, t => AttachmentTitle("product-shot.jpg")),
                                    ui!(arena, t =>
                                        AttachmentDescription("JPG · 920 KB · Horizontal")
                                    ),
                                ])
                                .build(arena, t),
                        )
                        .action(
                            AttachmentAction::icon(
                                IconKind::Close,
                                crate::Msg::Demo(crate::DemoMsg::Attach(
                                    crate::AttachMsg::TriggerRemove,
                                )),
                            )
                            .aria_label("Remove product-shot.jpg")
                            .build(arena, t),
                        ),
                ],
            )
        );
        let ex_image = self.anchored_example(
            arena,
            ANCHOR_ATTACH_IMAGE,
            "Image",
            "Use AttachmentMedia::image(...) with AttachmentOrientation::Vertical to stack media previews above content.",
            image_body,
        );

        // 3. States (idle, uploading, processing, error, done)
        let state_specs: [(&str, &str, AttachmentState, IconKind); 5] = [
            (
                "queued-brief.docx",
                "DOCX · Queued (idle)",
                AttachmentState::Idle,
                IconKind::File,
            ),
            (
                "quarterly-deck.pdf",
                "PDF · Uploading 64%...",
                AttachmentState::Uploading,
                IconKind::File,
            ),
            (
                "architecture.png",
                "PNG · Generating preview...",
                AttachmentState::Processing,
                IconKind::Sparkles,
            ),
            (
                "raw-capture.mov",
                "Upload failed — exceeds 25 MB limit",
                AttachmentState::Error,
                IconKind::AlertTriangle,
            ),
            (
                "sales-dashboard.pdf",
                "PDF · 2.4 MB · Ready",
                AttachmentState::Done,
                IconKind::File,
            ),
        ];
        let states_body = ui!(arena, t =>
            Row(
                wrap,
                justify_center,
                gap: 10.0,
                children: [
                    for (name, desc, s, ic) in state_specs.iter() {
                        Attachment(
                            *name,
                            description: *desc,
                            state: *s,
                            icon: *ic,
                            width: 290.0,
                            on_remove: crate::Msg::Demo(crate::DemoMsg::Attach(
                                crate::AttachMsg::TriggerRemove,
                            )),
                        )
                    }
                ],
            )
        );
        let ex_states = self.anchored_example(
            arena,
            ANCHOR_ATTACH_STATES,
            "States",
            "Reflect upload lifecycle via AttachmentState. Uploading and Processing shimmer the title; Error applies destructive styling and keeps the failure reason in the description.",
            states_body,
        );
        let sizes_body = ui!(arena, t =>
            Column(
                items_start,
                gap: 10.0,
                children: [
                    // 4. Sizes (default, sm, xs)
                    for (sz, tag, name, desc, w) in [
                        (
                            AttachmentSize::Default,
                            "default",
                            "sales-dashboard.pdf",
                            "PDF · 2.4 MB",
                            290.0,
                        ),
                        (
                            AttachmentSize::Sm,
                            "sm",
                            "release-notes.md",
                            "MD · 48 KB",
                            250.0,
                        ),
                        (
                            AttachmentSize::Xs,
                            "xs",
                            "theme.toml",
                            "TOML · 2.1 KB",
                            215.0,
                        ),
                    ]
                    .into_iter() {
                        Column(
                            gap: 4.0,
                            children: [
                                Text(tag, color: c.text_muted, size: 10.5, family: Mono),
                                Attachment(
                                    name,
                                    description: desc,
                                    size: sz,
                                    width: w,
                                    on_remove: crate::Msg::Demo(crate::DemoMsg::Attach(
                                        crate::AttachMsg::TriggerRemove,
                                    )),
                                ),
                            ],
                        )
                    }
                ],
            )
        );
        let ex_sizes = self.anchored_example(
            arena,
            ANCHOR_ATTACH_SIZES,
            "Sizes",
            "Switch between AttachmentSize::Default, Sm, and Xs to match composers, cards, or dense chip rows.",
            sizes_body,
        );

        // 5. Group (horizontally scrolling, snapping AttachmentGroup with edge fades)
        let group_specs: [(&str, &str, IconKind); 6] = [
            ("sales-dashboard.pdf", "PDF · 2.4 MB", IconKind::File),
            ("shader-pass.wgsl", "WGSL · 18 KB", IconKind::Sparkles),
            ("metrics-q4.csv", "CSV · 840 KB", IconKind::Grid),
            ("design-tokens.json", "JSON · 12 KB", IconKind::Settings),
            ("bench-report.md", "MD · 64 KB", IconKind::File),
            ("workspace.png", "PNG · 1.5 MB", IconKind::Eye),
        ];
        let mut group_items = Vec::new();
        for (i, (name, desc, ic)) in group_specs.iter().enumerate() {
            if st.group_visible[i] {
                group_items.push(ui!(arena, t =>
                    Attachment(
                        *name,
                        description: *desc,
                        icon: *ic,
                        size: AttachmentSize::Sm,
                        width: 210.0,
                        on_remove: crate::Msg::Demo(crate::DemoMsg::Attach(crate::AttachMsg::GroupRemove(
                            i,
                        ))),
                    )
                ));
            }
        }
        let group_stage = if group_items.is_empty() {
            ui!(arena, t =>
                Button(
                    "Restore all 6 attachments",
                    variant: ButtonVariant::Outline,
                    size: ControlSize::Sm,
                    on_click: crate::Msg::Demo(crate::DemoMsg::Attach(crate::AttachMsg::GroupReset)),
                )
            )
        } else {
            let removed_any = st.group_visible.iter().any(|&v| !v);
            ui!(arena, t =>
                Column(
                    w_full,
                    items_center,
                    gap: 8.0,
                    children: [
                        AttachmentGroup(
                            group_items,
                            scroll_index: st.group_scroll_idx,
                            step_px: 218.0,
                            max_width: 480.0,
                            fade_bg: c.canvas,
                            on_scroll: (
                                crate::Msg::Demo(crate::DemoMsg::Attach(
                                    crate::AttachMsg::GroupPrev,
                                )),
                                crate::Msg::Demo(crate::DemoMsg::Attach(
                                    crate::AttachMsg::GroupNext,
                                )),
                            ),
                        ),
                        if removed_any {
                            Button(
                                "Reset group",
                                variant: ButtonVariant::Ghost,
                                size: ControlSize::Sm,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Attach(
                                    crate::AttachMsg::GroupReset,
                                )),
                            )
                        }
                    ],
                )
            )
        };
        let ex_group = self.anchored_example(
            arena,
            ANCHOR_ATTACH_GROUP,
            "Group",
            "Wrap attachments in AttachmentGroup for a horizontally snapping row with smooth GPU spring scroll and edge fades.",
            group_stage,
        );

        // 6. Trigger (full-card trigger opening preview while actions stay independently clickable)
        let trig_media = AttachmentMedia::icon(IconKind::File)
            .tint(c.accent)
            .build(arena, t);
        let trig_content = AttachmentContent::new()
            .children([
                ui!(arena, t => AttachmentTitle("research-summary.pdf")),
                ui!(arena, t =>
                    AttachmentDescription("PDF · 3.1 MB · Click card to preview")
                ),
            ])
            .build(arena, t);
        let trig_actions = ui!(arena, t =>
            AttachmentActions(
                [
                    AttachmentAction::icon(
                        IconKind::Eye,
                        crate::Msg::Demo(crate::DemoMsg::Attach(crate::AttachMsg::TriggerDownload)),
                    )
                    .aria_label("Quick inspect research-summary.pdf")
                    .build(arena, t),
                    AttachmentAction::icon(
                        IconKind::Close,
                        crate::Msg::Demo(crate::DemoMsg::Attach(crate::AttachMsg::TriggerRemove)),
                    )
                    .aria_label("Remove research-summary.pdf")
                    .build(arena, t),
                ],
            )
        );
        let trigger_body = ui!(arena, t =>
            Column(
                w_full,
                items_center,
                gap: 10.0,
                children: [
                    Attachment::compose()
                        .width(340.0)
                        .media(trig_media)
                        .content(trig_content)
                        .actions(trig_actions)
                        .trigger(
                            AttachmentTrigger::new(crate::Msg::Demo(crate::DemoMsg::Attach(
                                crate::AttachMsg::TriggerOpen,
                            )))
                            .aria_label("Preview research-summary.pdf"),
                        ),
                    Text(st.trigger_last_event, color: c.text_muted, size: 11.0, family: Mono),
                    if st.trigger_preview_open {
                        let preview_panel = ui!(arena, t =>
                            Column(
                                w_full,
                                max_w: 380.0,
                                gap: 8.0,
                                p: 12.0,
                                bg: c.surface,
                                border: (1.0, c.accent.with_alpha(0.55)),
                                rounded: t.radius.md,
                                children: [
                                    Row(
                                        w_full,
                                        items_center,
                                        justify_between,
                                        children: [
                                            Row(
                                                items_center,
                                                gap: 6.0,
                                                children: [
                                                    Icon(
                                                        IconKind::File,
                                                        size: 13.0,
                                                        color: c.accent,
                                                    ),
                                                    Text(
                                                        "research-summary.pdf",
                                                        color: c.text,
                                                        size: 12.5,
                                                        weight: SemiBold,
                                                    ),
                                                    Badge("Preview", tone: BadgeTone::Accent),
                                                ],
                                            ),
                                            AttachmentAction::icon(
                                                IconKind::Close,
                                                crate::Msg::Demo(crate::DemoMsg::Attach(
                                                    crate::AttachMsg::TriggerClose,
                                                )),
                                            )
                                            .aria_label("Close preview"),
                                        ],
                                    ),
                                    Text(
                                        "Full-card AttachmentTrigger opened this preview surface while keeping trailing AttachmentAction buttons independently clickable.",
                                        color: c.text_secondary,
                                        size: 11.5,
                                    ),
                                ],
                            )
                        );
                        preview_panel
                    }
                ],
            )
        );
        let ex_trigger = self.anchored_example(
            arena,
            ANCHOR_ATTACH_TRIGGER,
            "Trigger",
            "Add AttachmentTrigger to activate the full card (opening a preview or link) while nested AttachmentAction buttons stay independently clickable.",
            trigger_body,
        );

        vec![ex_comp, ex_image, ex_states, ex_sizes, ex_group, ex_trigger]
    }

    fn anchored_example(
        &self,
        arena: &mut UiArena,
        anchor: u64,
        title: &str,
        desc: &str,
        body: NodeId,
    ) -> NodeId {
        ui!(arena =>
            Column(
                w_full,
                anchor: anchor,
                child: self.example_frame(arena, title, desc, body),
            )
        )
    }
}
