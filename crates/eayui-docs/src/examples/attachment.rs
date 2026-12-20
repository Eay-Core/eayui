//! Examples & Variants showcase for `/docs/components/attachment`:
//! Composition, Image, States, Sizes, Group, and Trigger.

use crate::DocsApp;
use crate::anchors::*;
use crate::previews::build_gpu_thumbnail;
use eayui_components::{
    Attachment, AttachmentAction, AttachmentActions, AttachmentContent, AttachmentDescription,
    AttachmentGroup, AttachmentMedia, AttachmentOrientation, AttachmentSize, AttachmentState,
    AttachmentTitle, AttachmentTrigger, Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon,
    IconKind,
};
use eayui_core::{NodeId, Rgba, UiArena, div, text, text_mono, text_semibold};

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
        let comp_body = div()
            .col()
            .w_full()
            .max_w(460.0)
            .p(14.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .child(text_mono(arena, tree_code, c.text_secondary, 11.5))
            .build(arena);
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
        let img_v1 = Attachment::compose()
            .orientation(AttachmentOrientation::Vertical)
            .media(
                AttachmentMedia::image(img_v1_thumb)
                    .fill_width(104.0)
                    .build(arena, t),
            )
            .content(
                AttachmentContent::new()
                    .children([
                        AttachmentTitle::new("workspace-hero.png").build(arena, t),
                        AttachmentDescription::new("PNG · 1.8 MB").build(arena, t),
                    ])
                    .build(arena, t),
            )
            .action(
                AttachmentAction::icon(
                    IconKind::Close,
                    crate::Msg::Demo(crate::DemoMsg::Attach(crate::AttachMsg::TriggerRemove)),
                )
                .aria_label("Remove workspace-hero.png")
                .build(arena, t),
            )
            .build(arena, t);

        let img_v2_thumb = build_gpu_thumbnail(
            arena,
            t,
            Rgba::rgba8(124, 58, 237, 255),
            Rgba::rgba8(236, 72, 153, 255),
            "WEBP",
            None,
            104.0,
        );
        let img_v2 = Attachment::compose()
            .orientation(AttachmentOrientation::Vertical)
            .media(
                AttachmentMedia::image(img_v2_thumb)
                    .fill_width(104.0)
                    .build(arena, t),
            )
            .content(
                AttachmentContent::new()
                    .children([
                        AttachmentTitle::new("shader-pass.webp").build(arena, t),
                        AttachmentDescription::new("WEBP · 640 KB").build(arena, t),
                    ])
                    .build(arena, t),
            )
            .action(
                AttachmentAction::icon(
                    IconKind::Close,
                    crate::Msg::Demo(crate::DemoMsg::Attach(crate::AttachMsg::TriggerRemove)),
                )
                .aria_label("Remove shader-pass.webp")
                .build(arena, t),
            )
            .build(arena, t);

        let img_h_thumb = div()
            .w(36.0)
            .h(36.0)
            .bg_gradient(eayui_core::Gradient::linear(
                135.0,
                Rgba::rgba8(16, 185, 129, 255),
                Rgba::rgba8(6, 182, 212, 255),
            ))
            .build(arena);
        let img_h = Attachment::compose()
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
                        AttachmentTitle::new("product-shot.jpg").build(arena, t),
                        AttachmentDescription::new("JPG · 920 KB · Horizontal").build(arena, t),
                    ])
                    .build(arena, t),
            )
            .action(
                AttachmentAction::icon(
                    IconKind::Close,
                    crate::Msg::Demo(crate::DemoMsg::Attach(crate::AttachMsg::TriggerRemove)),
                )
                .aria_label("Remove product-shot.jpg")
                .build(arena, t),
            )
            .build(arena, t);

        let image_body = div()
            .col()
            .items_center()
            .gap(12.0)
            .children([
                div()
                    .row()
                    .wrap()
                    .justify_center()
                    .gap(12.0)
                    .children([img_v1, img_v2])
                    .build(arena),
                img_h,
            ])
            .build(arena);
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
        let state_cards: Vec<NodeId> = state_specs
            .iter()
            .map(|(name, desc, s, ic)| {
                Attachment::new(*name)
                    .description(*desc)
                    .state(*s)
                    .icon(*ic)
                    .width(290.0)
                    .on_remove(crate::Msg::Demo(crate::DemoMsg::Attach(
                        crate::AttachMsg::TriggerRemove,
                    )))
                    .build(arena, t)
            })
            .collect();
        let states_body = div()
            .row()
            .wrap()
            .justify_center()
            .gap(10.0)
            .children(state_cards)
            .build(arena);
        let ex_states = self.anchored_example(
            arena,
            ANCHOR_ATTACH_STATES,
            "States",
            "Reflect upload lifecycle via AttachmentState. Uploading and Processing shimmer the title; Error applies destructive styling and keeps the failure reason in the description.",
            states_body,
        );

        // 4. Sizes (default, sm, xs)
        let size_cards: Vec<NodeId> = [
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
        .into_iter()
        .map(|(sz, tag, name, desc, w)| {
            let lbl = text_mono(arena, tag, c.text_muted, 10.5);
            let card = Attachment::new(name)
                .description(desc)
                .size(sz)
                .width(w)
                .on_remove(crate::Msg::Demo(crate::DemoMsg::Attach(
                    crate::AttachMsg::TriggerRemove,
                )))
                .build(arena, t);
            div().col().gap(4.0).children([lbl, card]).build(arena)
        })
        .collect();
        let sizes_body = div()
            .col()
            .items_start()
            .gap(10.0)
            .children(size_cards)
            .build(arena);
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
                group_items.push(
                    Attachment::new(*name)
                        .description(*desc)
                        .icon(*ic)
                        .size(AttachmentSize::Sm)
                        .width(210.0)
                        .on_remove(crate::Msg::Demo(crate::DemoMsg::Attach(
                            crate::AttachMsg::GroupRemove(i),
                        )))
                        .build(arena, t),
                );
            }
        }
        let group_stage = if group_items.is_empty() {
            Button::new("Restore all 6 attachments")
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Sm)
                .on_click(crate::Msg::Demo(crate::DemoMsg::Attach(
                    crate::AttachMsg::GroupReset,
                )))
                .build(arena, t)
        } else {
            let grp = AttachmentGroup::new(group_items)
                .scroll_index(st.group_scroll_idx)
                .step_px(218.0)
                .max_width(480.0)
                .fade_bg(c.canvas)
                .on_scroll(
                    crate::Msg::Demo(crate::DemoMsg::Attach(crate::AttachMsg::GroupPrev)),
                    crate::Msg::Demo(crate::DemoMsg::Attach(crate::AttachMsg::GroupNext)),
                )
                .build(arena, t);
            let removed_any = st.group_visible.iter().any(|&v| !v);
            let mut kids = vec![grp];
            if removed_any {
                kids.push(
                    Button::new("Reset group")
                        .variant(ButtonVariant::Ghost)
                        .size(ControlSize::Sm)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Attach(
                            crate::AttachMsg::GroupReset,
                        )))
                        .build(arena, t),
                );
            }
            div()
                .col()
                .w_full()
                .items_center()
                .gap(8.0)
                .children(kids)
                .build(arena)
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
                AttachmentTitle::new("research-summary.pdf").build(arena, t),
                AttachmentDescription::new("PDF · 3.1 MB · Click card to preview").build(arena, t),
            ])
            .build(arena, t);
        let trig_actions = AttachmentActions::new([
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
        ])
        .build(arena, t);
        let trig_card = Attachment::compose()
            .width(340.0)
            .media(trig_media)
            .content(trig_content)
            .actions(trig_actions)
            .trigger(
                AttachmentTrigger::new(crate::Msg::Demo(crate::DemoMsg::Attach(
                    crate::AttachMsg::TriggerOpen,
                )))
                .aria_label("Preview research-summary.pdf"),
            )
            .build(arena, t);

        let mut trig_kids = vec![
            trig_card,
            text_mono(arena, st.trigger_last_event, c.text_muted, 11.0),
        ];
        if st.trigger_preview_open {
            let preview_panel = div()
                .col()
                .w_full()
                .max_w(380.0)
                .gap(8.0)
                .p(12.0)
                .bg(c.surface)
                .border(1.0, c.accent.with_alpha(0.55))
                .rounded(t.radius.md)
                .children([
                    div()
                        .row()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .children([
                            div()
                                .row()
                                .items_center()
                                .gap(6.0)
                                .children([
                                    Icon::new(IconKind::File)
                                        .size(13.0)
                                        .color(c.accent)
                                        .build(arena, t),
                                    text_semibold(arena, "research-summary.pdf", c.text, 12.5),
                                    Badge::new("Preview").tone(BadgeTone::Accent).build(arena, t),
                                ])
                                .build(arena),
                            AttachmentAction::icon(IconKind::Close, crate::Msg::Demo(crate::DemoMsg::Attach(crate::AttachMsg::TriggerClose)))
                                .aria_label("Close preview")
                                .build(arena, t),
                        ])
                        .build(arena),
                    text(
                        arena,
                        "Full-card AttachmentTrigger opened this preview surface while keeping trailing AttachmentAction buttons independently clickable.",
                        c.text_secondary,
                        11.5,
                    ),
                ])
                .build(arena);
            trig_kids.push(preview_panel);
        }
        let trigger_body = div()
            .col()
            .w_full()
            .items_center()
            .gap(10.0)
            .children(trig_kids)
            .build(arena);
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
        let card = self.example_frame(arena, title, desc, body);
        div().col().w_full().anchor(anchor).child(card).build(arena)
    }
}
