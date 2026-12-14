use crate::DocsApp;
use crate::previews::{
    ACT_PREVIEW_CHIP_TOGGLE_BASE, ACT_PREVIEW_COLOR_BASE, ACT_PREVIEW_MULTISELECT_OPT_BASE,
    ACT_PREVIEW_PRIMARY, ACT_PREVIEW_SECONDARY, ACT_PREVIEW_SELECT_TOGGLE,
};
use eayui_components::{
    Badge, BadgeTone, Card, ChipItem, Chips, ColorFieldVariant, ColorPicker, ColorSwatch, Dropzone,
    MultiSelect, MultiSelectOption,
};
use eayui_core::{NodeId, Rgba, UiArena, div, text};

impl DocsApp {
    pub(super) fn examples_color_picker(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let brand = ColorPicker::new(
            [
                ColorSwatch::new("Zinc", c.text),
                ColorSwatch::new("Cobalt", Rgba::hex(0x3B82F6)),
                ColorSwatch::new("Violet", Rgba::hex(0x8B5CF6)),
                ColorSwatch::new("Emerald", Rgba::hex(0x10B981)),
                ColorSwatch::new("Rose", Rgba::hex(0xF43F5E)),
                ColorSwatch::new("Amber", Rgba::hex(0xF59E0B)),
            ],
            self.preview.color.selected,
            ACT_PREVIEW_COLOR_BASE,
        )
        .label("Brand Accent Palette")
        .build(arena, t);

        let neutrals = ColorPicker::new(
            [
                ColorSwatch::new("Obsidian", Rgba::hex(0x09090B)),
                ColorSwatch::new("Graphite", Rgba::hex(0x18181B)),
                ColorSwatch::new("Slate", Rgba::hex(0x3F3F46)),
                ColorSwatch::new("Pewter", Rgba::hex(0x71717A)),
                ColorSwatch::new("Silver", Rgba::hex(0xD4D4D8)),
                ColorSwatch::new("Paper", Rgba::hex(0xFAFAFA)),
            ],
            self.preview.color.selected,
            ACT_PREVIEW_COLOR_BASE,
        )
        .label("Monochrome Surface Scale")
        .build(arena, t);

        let panel = self.color_field_demo(arena, 0, ColorFieldVariant::Panel);
        let compact = self.color_field_demo(arena, 1, ColorFieldVariant::Compact);
        let sliders = self.color_field_demo(arena, 2, ColorFieldVariant::Sliders);
        let popover = self.color_field_demo(arena, 3, ColorFieldVariant::Popover);
        // Room below the trigger so the floating panel isn't clipped by the frame.
        let popover = div().col().h(470.0).child(popover).build(arena);
        let brand_wrap = div().col().w(360.0).child(brand).build(arena);
        let neut_wrap = div().col().w(360.0).child(neutrals).build(arena);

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

        let filters = Chips::new([
            ChipItem::new("All Crates", self.preview.chips_active[0])
                .on_click(ACT_PREVIEW_CHIP_TOGGLE_BASE),
            ChipItem::new("No-Std Ready", self.preview.chips_active[1])
                .on_click(ACT_PREVIEW_CHIP_TOGGLE_BASE + 1),
            ChipItem::new("WebGPU", self.preview.chips_active[2])
                .on_click(ACT_PREVIEW_CHIP_TOGGLE_BASE + 2),
            ChipItem::new("WCAG AA", self.preview.chips_active[3])
                .on_click(ACT_PREVIEW_CHIP_TOGGLE_BASE + 3),
        ])
        .build(arena, t);

        let removable = Chips::new([
            ChipItem::new("tag:release", true)
                .on_click(ACT_PREVIEW_CHIP_TOGGLE_BASE)
                .on_remove(ACT_PREVIEW_CHIP_TOGGLE_BASE),
            ChipItem::new("target:wasm32", true)
                .on_click(ACT_PREVIEW_CHIP_TOGGLE_BASE + 1)
                .on_remove(ACT_PREVIEW_CHIP_TOGGLE_BASE + 1),
            ChipItem::new("gpu:wgpu", true)
                .on_click(ACT_PREVIEW_CHIP_TOGGLE_BASE + 2)
                .on_remove(ACT_PREVIEW_CHIP_TOGGLE_BASE + 2),
        ])
        .build(arena, t);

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

        let targets = MultiSelect::new(
            [
                MultiSelectOption::new("Metal (macOS)", sel[0], ACT_PREVIEW_MULTISELECT_OPT_BASE),
                MultiSelectOption::new(
                    "Vulkan (Linux)",
                    sel[1],
                    ACT_PREVIEW_MULTISELECT_OPT_BASE + 1,
                ),
                MultiSelectOption::new(
                    "WebGPU (Browser)",
                    sel[2],
                    ACT_PREVIEW_MULTISELECT_OPT_BASE + 2,
                ),
                MultiSelectOption::new(
                    "WebGL2 Fallback",
                    sel[3],
                    ACT_PREVIEW_MULTISELECT_OPT_BASE + 3,
                ),
            ],
            false,
            ACT_PREVIEW_SELECT_TOGGLE,
        )
        .width(360.0)
        .build(arena, t);

        let expanded = MultiSelect::new(
            [
                MultiSelectOption::new("Docs", sel[0], ACT_PREVIEW_MULTISELECT_OPT_BASE),
                MultiSelectOption::new("Blocks", sel[1], ACT_PREVIEW_MULTISELECT_OPT_BASE + 1),
                MultiSelectOption::new("Charts", sel[2], ACT_PREVIEW_MULTISELECT_OPT_BASE + 2),
                MultiSelectOption::new("Themes", sel[3], ACT_PREVIEW_MULTISELECT_OPT_BASE + 3),
            ],
            true,
            ACT_PREVIEW_SELECT_TOGGLE,
        )
        .width(360.0)
        .build(arena, t);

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

        let shader_dz = Dropzone::new(
            "Drop .wgsl shaders or .ttf fonts here (max 10 MB)",
            ACT_PREVIEW_PRIMARY,
        )
        .build(arena, t);
        let shader_wrap = div().col().w(440.0).child(shader_dz).build(arena);

        let compact_dz =
            Dropzone::new("Upload team avatar (PNG, WebP, SVG)", ACT_PREVIEW_SECONDARY)
                .build(arena, t);
        let meta = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                text(
                    arena,
                    "Accepted: .png, .webp, .svg",
                    c.text_muted,
                    t.type_scale.caption,
                ),
                Badge::new("Ready").tone(BadgeTone::Success).build(arena, t),
            ])
            .build(arena);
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
