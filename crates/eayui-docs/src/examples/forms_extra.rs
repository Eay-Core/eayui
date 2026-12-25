use crate::DocsApp;
use eayui_components::{
    Badge, BadgeTone, Card, ChipItem, Chips, ColorFieldVariant, ColorPicker, ColorSwatch, Dropzone,
    MultiSelect, MultiSelectOption, ui,
};
use eayui_core::{NodeId, Rgba, UiArena};

impl DocsApp {
    pub(super) fn examples_color_picker(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let panel = self.color_field_demo(arena, 0, ColorFieldVariant::Panel);
        let compact = self.color_field_demo(arena, 1, ColorFieldVariant::Compact);
        let sliders = self.color_field_demo(arena, 2, ColorFieldVariant::Sliders);
        // Room below the trigger so the floating panel isn't clipped by the frame.
        let popover = ui!(arena, t =>
            Column(
                h: 470.0,
                child: self.color_field_demo(arena, 3, ColorFieldVariant::Popover),
            )
        );
        let brand_wrap = ui!(arena, t =>
            Column(
                w: 360.0,
                child: ColorPicker(
                    [
                        ColorSwatch::new("Zinc", c.text),
                        ColorSwatch::new("Cobalt", Rgba::hex(0x3B82F6)),
                        ColorSwatch::new("Violet", Rgba::hex(0x8B5CF6)),
                        ColorSwatch::new("Emerald", Rgba::hex(0x10B981)),
                        ColorSwatch::new("Rose", Rgba::hex(0xF43F5E)),
                        ColorSwatch::new("Amber", Rgba::hex(0xF59E0B)),
                    ],
                    self.preview.color.selected,
                    |i| crate::Msg::Preview(crate::PreviewMsg::Color(i)),
                    label: "Brand Accent Palette",
                ),
            )
        );
        let neut_wrap = ui!(arena, t =>
            Column(
                w: 360.0,
                child: ColorPicker(
                    [
                        ColorSwatch::new("Obsidian", Rgba::hex(0x09090B)),
                        ColorSwatch::new("Graphite", Rgba::hex(0x18181B)),
                        ColorSwatch::new("Slate", Rgba::hex(0x3F3F46)),
                        ColorSwatch::new("Pewter", Rgba::hex(0x71717A)),
                        ColorSwatch::new("Silver", Rgba::hex(0xD4D4D8)),
                        ColorSwatch::new("Paper", Rgba::hex(0xFAFAFA)),
                    ],
                    self.preview.color.selected,
                    |i| crate::Msg::Preview(crate::PreviewMsg::Color(i)),
                    label: "Monochrome Surface Scale",
                ),
            )
        );

        vec![
            self.example_frame(
                arena,
                "Panel (HSV)",
                "Drag the saturation/value area, hue and alpha tracks; click the readout to cycle HEX / RGB / HSL.",
                panel,
            ),
            self.example_frame(
                arena,
                "Compact",
                "Narrow SV area with hue + alpha, for sidebars and inspectors.",
                compact,
            ),
            self.example_frame(
                arena,
                "Channel Sliders",
                "Precise R / G / B / A sliders with gradient tracks and live values.",
                sliders,
            ),
            self.example_frame(
                arena,
                "Popover Trigger",
                "Compact trigger chip that opens a floating Panel.",
                popover,
            ),
            self.example_frame(
                arena,
                "Brand Accent Swatches",
                "Click a swatch to update the active selection ring and label.",
                brand_wrap,
            ),
            self.example_frame(
                arena,
                "Monochrome Surface Swatches",
                "Curated neutral scale for canvas, surface, and border tokens.",
                neut_wrap,
            ),
        ]
    }

    pub(super) fn examples_chips(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;

        let filters = ui!(arena, t =>
            Chips(
                [
                    ChipItem::new("All Crates", self.preview.chips_active[0])
                        .on_click(crate::Msg::Preview(crate::PreviewMsg::ChipToggle(0))),
                    ChipItem::new("No-Std Ready", self.preview.chips_active[1])
                        .on_click(crate::Msg::Preview(crate::PreviewMsg::ChipToggle(1))),
                    ChipItem::new("WebGPU", self.preview.chips_active[2])
                        .on_click(crate::Msg::Preview(crate::PreviewMsg::ChipToggle(2))),
                    ChipItem::new("WCAG AA", self.preview.chips_active[3])
                        .on_click(crate::Msg::Preview(crate::PreviewMsg::ChipToggle(3))),
                ],
            )
        );

        let removable = ui!(arena, t =>
            Chips(
                [
                    ChipItem::new("tag:release", true)
                        .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                        .on_remove(crate::previews::ACT_PREVIEW_SECONDARY),
                    ChipItem::new("target:wasm32", true)
                        .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                        .on_remove(crate::previews::ACT_PREVIEW_SECONDARY),
                    ChipItem::new("gpu:wgpu", true)
                        .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                        .on_remove(crate::previews::ACT_PREVIEW_SECONDARY),
                ],
            )
        );

        vec![
            self.example_frame(
                arena,
                "Interactive Filter Chips",
                "Click chips to toggle active filter state in place.",
                filters,
            ),
            self.example_frame(
                arena,
                "Removable Tag Pills",
                "Chips with trailing close icons for multi-value editors.",
                removable,
            ),
        ]
    }

    pub(super) fn examples_multi_select(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let sel = self.preview.multiselect_selected;

        let targets = ui!(arena, t =>
            MultiSelect(
                [
                    MultiSelectOption::new(
                        "Metal (macOS)",
                        sel[0],
                        crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                    MultiSelectOption::new(
                        "Vulkan (Linux)",
                        sel[1],
                        crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                    MultiSelectOption::new(
                        "WebGPU (Browser)",
                        sel[2],
                        crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                    MultiSelectOption::new(
                        "WebGL2 Fallback",
                        sel[3],
                        crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                ],
                false,
                crate::previews::ACT_PREVIEW_SECONDARY,
                width: 360.0,
            )
        );

        let expanded = ui!(arena, t =>
            MultiSelect(
                [
                    MultiSelectOption::new("Docs", sel[0], crate::previews::ACT_PREVIEW_SECONDARY),
                    MultiSelectOption::new(
                        "Blocks",
                        sel[1],
                        crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                    MultiSelectOption::new(
                        "Charts",
                        sel[2],
                        crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                    MultiSelectOption::new(
                        "Themes",
                        sel[3],
                        crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                ],
                true,
                crate::previews::ACT_PREVIEW_SECONDARY,
                width: 360.0,
            )
        );

        vec![
            self.example_frame(
                arena,
                "Collapsed Tag Summary",
                "Compact trigger summarizing selected targets with interactive toggle.",
                targets,
            ),
            self.example_frame(
                arena,
                "Expanded Checklist Popover",
                "Toggle multiple options without closing the dropdown menu.",
                expanded,
            ),
        ]
    }

    pub(super) fn examples_dropzone(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let shader_dz = ui!(arena, t =>
            Dropzone(
                "Drop .wgsl shaders or .ttf fonts here (max 10 MB)",
                crate::Msg::Preview(crate::PreviewMsg::Primary),
                // The preview above has the same browse action.
                zone: 1,
            )
        );
        let shader_wrap = ui!(arena, t => Column(w: 440.0, child: shader_dz));

        let compact_dz = ui!(arena, t =>
            Dropzone("Upload team avatar (PNG, WebP, SVG)", crate::previews::ACT_PREVIEW_SECONDARY)
        );
        let meta = ui!(arena, t =>
            Row(
                w_full,
                items_center,
                justify_between,
                children: [
                    Text(
                        "Accepted: .png, .webp, .svg",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                    ),
                    Badge("Ready", tone: BadgeTone::Success),
                ],
            )
        );
        let upload_card = Card::new("Asset Uploader")
            .subtitle("Drag files onto the dropzone or click to pick from disk.")
            .children([compact_dz, meta])
            .width(440.0)
            .build(arena, t);

        vec![
            self.example_frame(
                arena,
                "Shader & Font Drop Target",
                "Full-width dashed drop area with hover emphasis.",
                shader_wrap,
            ),
            self.example_frame(
                arena,
                "Embedded Inside an Upload Card",
                "Pairs Dropzone with format rules and status badge inside Card.",
                upload_card,
            ),
        ]
    }
}
