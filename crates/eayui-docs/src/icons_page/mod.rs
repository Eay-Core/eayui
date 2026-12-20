//! Dedicated `/icons` gallery page with 47-category sidebar, live HSV customizer, two-tone, gradients, and 3-mode copy.

mod grid;
mod paint_state;
mod parts;
mod picker_ui;
mod presets;
mod sidebar;

use crate::{DocsApp, FocusedField, SCROLL_MAIN, copy_to_clipboard};
use eayui_components::{
    Badge, BadgeTone, Icon, IconCategory, IconKind, IconStyle, slider_value_from_ratio,
};
use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div, text_bold, text_mono};
use std::cell::Cell;

pub(super) use paint_state::{
    DuotoneSlot, IconGradientKind, IconPaintMode, IconPaintState, rgba_to_hex_u32,
};
pub(super) use presets::{ICON_COLOR_PRESETS, ICON_DUOTONE_PRESETS, ICON_GRADIENT_PRESETS};

pub(super) const SCROLL_ICONS_GRID: u64 = SCROLL_MAIN + 107;
pub(super) const SCROLL_ICONS_SIDEBAR: u64 = SCROLL_MAIN + 108;

pub(crate) const ACT_ICONS_SEARCH_FOCUS: ActionId = 16_000;
pub(crate) const ACT_ICONS_SEARCH_CLEAR: ActionId = 16_001;
pub(crate) const ACT_ICONS_STYLE_OUTLINE: ActionId = 16_002;
pub(crate) const ACT_ICONS_STYLE_FILL: ActionId = 16_003;
pub(crate) const ACT_ICONS_SIZE_BASE: ActionId = 16_004; // +0..4 (16, 20, 24, 32)
pub(crate) const ACT_ICONS_COPY_MODE: ActionId = 16_008;
pub(crate) const ACT_ICONS_STROKE_BASE: ActionId = 16_009; // +0..4 (Auto, 1.5, 2.0, 2.5)
pub(crate) const ACT_ICONS_STYLE_DUOTONE: ActionId = 16_014;
pub(crate) const ACT_ICONS_RESET: ActionId = 16_015;
pub(crate) const ACT_ICONS_COPY_INSPECTOR: ActionId = 16_016;
pub(crate) const ACT_ICONS_VIEW_TOGGLE: ActionId = 16_017;
pub(crate) const ACT_ICONS_COLOR_BASE: ActionId = 16_020; // +0..12 solid color presets
pub(crate) const ACT_ICONS_DUOTONE_BASE: ActionId = 16_032; // +0..6 two-tone pairs
pub(crate) const ACT_ICONS_GRADIENT_BASE: ActionId = 16_090; // +0..8 gradient presets
pub(crate) const ACT_ICONS_CAT_ALL: ActionId = 16_040;
pub(crate) const ACT_ICONS_CAT_BASE: ActionId = 16_041; // +0..47 icon categories
pub(crate) const ACT_ICONS_PICK_BASE: ActionId = 16_100; // +0..IconKind::ALL.len()

// Custom HSV / Two-Tone / Gradient editor actions (17_200..17_340)
pub(crate) const ACT_ICONS_PAINT_SOLID: ActionId = 17_200;
pub(crate) const ACT_ICONS_PAINT_DUOTONE: ActionId = 17_201;
pub(crate) const ACT_ICONS_PAINT_GRADIENT: ActionId = 17_202;
pub(crate) const ACT_ICONS_DUO_SLOT_PRIMARY: ActionId = 17_203;
pub(crate) const ACT_ICONS_DUO_SLOT_SECONDARY: ActionId = 17_204;
pub(crate) const ACT_ICONS_DUO_SWAP: ActionId = 17_205;
pub(crate) const ACT_ICONS_GRAD_REVERSE: ActionId = 17_210;
pub(crate) const ACT_ICONS_DRAG_OPACITY: ActionId = 17_220;
pub(crate) const ACT_ICONS_DRAG_ANGLE: ActionId = 17_221;
pub(crate) const ACT_ICONS_DRAG_RADIUS: ActionId = 17_222;
pub(crate) const ACT_ICONS_CF_BASE: ActionId = 17_240; // reserves 48 IDs (17_240..17_288)
pub(crate) const ACT_ICONS_GRAD_KIND_BASE: ActionId = 17_290; // +0..3 (Linear, Radial, Conic)
pub(crate) const ACT_ICONS_GRAD_COUNT_BASE: ActionId = 17_294; // +0..4 (2, 3, 4, 5 colors)
pub(crate) const ACT_ICONS_GRAD_STOP_BASE: ActionId = 17_300; // +0..5 (stop 0..4)
pub(crate) const ACT_ICONS_GRAD_DIR_BASE: ActionId = 17_310; // +0..8 (8-way compass)

pub(super) const ICON_SIZES: [f32; 4] = [16.0, 20.0, 24.0, 32.0];
pub(super) const GRADIENT_DIRECTIONS: [(f32, IconKind); 8] = [
    (0.0, IconKind::ArrowUp),
    (45.0, IconKind::ArrowUpRight),
    (90.0, IconKind::ArrowRight),
    (135.0, IconKind::ArrowDownRight),
    (180.0, IconKind::ArrowDown),
    (225.0, IconKind::ArrowDownLeft),
    (270.0, IconKind::ArrowLeft),
    (315.0, IconKind::ArrowUpLeft),
];
pub(super) const STROKE_PRESETS: [(Option<f32>, &str); 4] = [
    (None, "Auto"),
    (Some(1.45), "1.5"),
    (Some(1.95), "2.0"),
    (Some(2.45), "2.5"),
];

/// Output format copied to the clipboard when clicking an icon on `/icons`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CopyMode {
    /// Builder API call (`Icon::new(IconKind::...).size(...).build(arena, theme)`).
    Builder,
    /// Declarative `ui!` macro call (`Icon(IconKind::..., size: ...)`).
    UiMacro,
    /// Raw enum variant (`IconKind::...`).
    Enum,
}

impl CopyMode {
    /// Cycles `Builder -> UiMacro -> Enum -> Builder`.
    pub(super) const fn next(self) -> Self {
        match self {
            Self::Builder => Self::UiMacro,
            Self::UiMacro => Self::Enum,
            Self::Enum => Self::Builder,
        }
    }

    /// Short button label for the active copy format.
    pub(super) const fn button_label(self) -> &'static str {
        match self {
            Self::Builder => "Copy: Builder",
            Self::UiMacro => "Copy: ui!",
            Self::Enum => "Copy: Enum",
        }
    }
}

/// Interactive filter, style, category, stroke, custom paint, and copy state for `/icons`.
#[derive(Debug, Clone)]
pub(crate) struct IconsPageState {
    pub query: String,
    pub style: IconStyle,
    pub size_idx: usize,
    pub stroke_idx: usize,
    pub paint: IconPaintState,
    pub show_labels: bool,
    pub category: Option<IconCategory>,
    pub copy_mode: CopyMode,
    pub copied_idx: Option<usize>,
    pub selected_idx: usize,
    pub last_copied_snippet: Option<String>,
    pub pending_scroll_reset: Cell<bool>,
}

impl Default for IconsPageState {
    fn default() -> Self {
        let default_idx = IconKind::ALL
            .iter()
            .position(|&k| k == IconKind::Settings2)
            .unwrap_or(0);
        Self {
            query: String::new(),
            style: IconStyle::Outline,
            size_idx: 2, // 24px default
            stroke_idx: 0,
            paint: IconPaintState::default(),
            show_labels: false,
            category: None,
            copy_mode: CopyMode::Builder,
            copied_idx: None,
            selected_idx: default_idx,
            last_copied_snippet: None,
            pending_scroll_reset: Cell::new(false),
        }
    }
}

impl IconsPageState {
    pub(super) fn active_size(&self) -> f32 {
        ICON_SIZES[self.size_idx % ICON_SIZES.len()]
    }

    pub(super) fn active_stroke(&self) -> Option<f32> {
        STROKE_PRESETS[self.stroke_idx % STROKE_PRESETS.len()].0
    }

    pub(super) fn has_custom_paint(&self) -> bool {
        self.paint.is_custom()
    }

    pub(super) fn resolve_color(&self, theme: &EayTheme) -> Rgba {
        self.paint.resolve_primary(theme)
    }

    pub(super) fn has_customizations(&self) -> bool {
        self.paint.is_custom()
            || self.size_idx != 2
            || self.stroke_idx != 0
            || self.style != IconStyle::Outline
    }

    pub(super) fn reset_customizer(&mut self) {
        self.paint = IconPaintState::default();
        self.size_idx = 2;
        self.stroke_idx = 0;
        self.style = IconStyle::Outline;
    }

    /// Returns whether `kind` matches a pre-lowercased search query `q`.
    pub(super) fn matches_query(kind: IconKind, q: &str) -> bool {
        if q.is_empty() {
            return true;
        }
        let slug = kind.slug();
        if slug.contains(q) {
            return true;
        }
        let name_lc = format!("{kind:?}").to_ascii_lowercase();
        let cat_lc = kind.category().label().to_ascii_lowercase();
        name_lc.contains(q) || cat_lc.contains(q)
    }

    pub(super) fn snippet_for(&self, kind: IconKind) -> String {
        let size = self.active_size();
        let p = &self.paint;
        match self.copy_mode {
            CopyMode::Enum => format!("IconKind::{kind:?}"),
            CopyMode::UiMacro => {
                let mut args = vec![format!("IconKind::{kind:?}")];
                match self.style {
                    IconStyle::Outline => {}
                    IconStyle::Fill => args.push("style: IconStyle::Fill".to_string()),
                    IconStyle::Duotone => args.push("style: IconStyle::Duotone".to_string()),
                }
                if let Some(sw) = self.active_stroke() {
                    args.push(format!("stroke_width: {sw:.1}"));
                }
                match p.mode {
                    IconPaintMode::Gradient => {
                        args.push(format!("gradient: {}", p.gradient_rust_expr()));
                    }
                    IconPaintMode::TwoTone => {
                        let p_hex = rgba_to_hex_u32(p.duo_primary.to_rgba());
                        let s_hex = rgba_to_hex_u32(p.duo_secondary.to_rgba());
                        args.push(format!("color: Rgba::hex(0x{p_hex:06X})"));
                        args.push(format!("secondary_color: Rgba::hex(0x{s_hex:06X})"));
                        if (p.duo_opacity - 0.24).abs() > 0.015 {
                            args.push(format!("secondary_opacity: {:.2}", p.duo_opacity));
                        }
                    }
                    IconPaintMode::Solid => match p.solid_preset_idx {
                        Some(idx) => {
                            let preset = &ICON_COLOR_PRESETS[idx % ICON_COLOR_PRESETS.len()];
                            if let Some(hex) = preset.hex_u32 {
                                args.push(format!("color: Rgba::hex(0x{hex:06X})"));
                            } else if preset.use_accent {
                                args.push("color: theme.colors.accent".to_string());
                            }
                        }
                        None => {
                            let hex = rgba_to_hex_u32(p.solid_hsv.to_rgba());
                            args.push(format!("color: Rgba::hex(0x{hex:06X})"));
                        }
                    },
                }
                args.push(format!("size: {size:.1}"));
                format!("Icon({})", args.join(", "))
            }
            CopyMode::Builder => {
                let mut s = match self.style {
                    IconStyle::Outline => format!("Icon::new(IconKind::{kind:?})"),
                    IconStyle::Fill => format!("Icon::filled(IconKind::{kind:?})"),
                    IconStyle::Duotone => format!("Icon::duotone(IconKind::{kind:?})"),
                };
                if let Some(sw) = self.active_stroke() {
                    s.push_str(&format!(".stroke_width({sw:.1})"));
                }
                match p.mode {
                    IconPaintMode::Gradient => {
                        s.push_str(&format!(".gradient({})", p.gradient_rust_expr()));
                    }
                    IconPaintMode::TwoTone => {
                        let p_hex = rgba_to_hex_u32(p.duo_primary.to_rgba());
                        let s_hex = rgba_to_hex_u32(p.duo_secondary.to_rgba());
                        s.push_str(&format!(
                            ".color(Rgba::hex(0x{p_hex:06X})).secondary_color(Rgba::hex(0x{s_hex:06X}))"
                        ));
                        if (p.duo_opacity - 0.24).abs() > 0.015 {
                            s.push_str(&format!(".secondary_opacity({:.2})", p.duo_opacity));
                        }
                    }
                    IconPaintMode::Solid => match p.solid_preset_idx {
                        Some(idx) => {
                            let preset = &ICON_COLOR_PRESETS[idx % ICON_COLOR_PRESETS.len()];
                            if let Some(hex) = preset.hex_u32 {
                                s.push_str(&format!(".color(Rgba::hex(0x{hex:06X}))"));
                            } else if preset.use_accent {
                                s.push_str(".color(theme.colors.accent)");
                            }
                        }
                        None => {
                            let hex = rgba_to_hex_u32(p.solid_hsv.to_rgba());
                            s.push_str(&format!(".color(Rgba::hex(0x{hex:06X}))"));
                        }
                    },
                }
                s.push_str(&format!(".size({size:.1}).build(arena, theme)"));
                s
            }
        }
    }

    pub(super) fn make_icon(&self, kind: IconKind, style: IconStyle, size: f32) -> Icon {
        let mut icon = Icon::new(kind).style(style).size(size);
        if let Some(sw) = self.active_stroke() {
            icon = icon.stroke_width(sw);
        }
        match self.paint.mode {
            IconPaintMode::Gradient => {
                if let Some(g) = self.paint.active_gradient() {
                    icon = icon.gradient(g);
                }
            }
            IconPaintMode::TwoTone => {
                icon = icon
                    .color(self.paint.duo_primary.to_rgba())
                    .secondary_color(self.paint.duo_secondary.to_rgba())
                    .secondary_opacity(self.paint.duo_opacity);
            }
            IconPaintMode::Solid => {
                if self.paint.solid_preset_idx.is_none() {
                    icon = icon.color(self.paint.solid_hsv.to_rgba());
                }
            }
        }
        icon
    }
}

impl DocsApp {
    /// Handles drag events from the `/icons` HSV picker, opacity slider, and gradient angle slider.
    pub(crate) fn handle_icons_drag(
        &mut self,
        action_id: ActionId,
        ratio_x: f32,
        ratio_y: f32,
    ) -> bool {
        if self
            .icons
            .paint
            .handle_cf_drag(ACT_ICONS_CF_BASE, action_id, ratio_x, ratio_y)
        {
            return true;
        }
        match action_id {
            ACT_ICONS_DRAG_OPACITY => {
                self.icons.paint.duo_opacity =
                    slider_value_from_ratio(ratio_x, 0.08, 0.80, Some(0.02));
                true
            }
            ACT_ICONS_DRAG_ANGLE => {
                self.icons.paint.grad_angle_deg =
                    slider_value_from_ratio(ratio_x, 0.0, 360.0, Some(5.0));
                self.icons.paint.grad_preset_idx = None;
                true
            }
            ACT_ICONS_DRAG_RADIUS => {
                self.icons.paint.grad_radius =
                    slider_value_from_ratio(ratio_x, 0.35, 1.20, Some(0.02));
                self.icons.paint.grad_preset_idx = None;
                true
            }
            _ => false,
        }
    }

    /// Handles click actions originating from `/icons`.
    pub(crate) fn handle_icons_action(&mut self, action_id: ActionId) -> bool {
        if !(16_000..=18_500).contains(&action_id) {
            return false;
        }
        if self
            .icons
            .paint
            .handle_cf_click(ACT_ICONS_CF_BASE, action_id)
        {
            return true;
        }
        let theme = self.theme;
        let st = &mut self.icons;
        match action_id {
            ACT_ICONS_SEARCH_FOCUS => {
                self.focused_field = Some(FocusedField::IconsSearch);
            }
            ACT_ICONS_SEARCH_CLEAR => {
                st.query.clear();
                st.copied_idx = None;
                st.pending_scroll_reset.set(true);
            }
            ACT_ICONS_STYLE_OUTLINE => st.style = IconStyle::Outline,
            ACT_ICONS_STYLE_FILL => st.style = IconStyle::Fill,
            ACT_ICONS_STYLE_DUOTONE => st.style = IconStyle::Duotone,
            ACT_ICONS_PAINT_SOLID => st.paint.mode = IconPaintMode::Solid,
            ACT_ICONS_PAINT_DUOTONE => {
                st.paint.mode = IconPaintMode::TwoTone;
                if st.style == IconStyle::Outline {
                    st.style = IconStyle::Duotone;
                }
            }
            ACT_ICONS_PAINT_GRADIENT => st.paint.mode = IconPaintMode::Gradient,
            ACT_ICONS_DUO_SLOT_PRIMARY => st.paint.duo_slot = DuotoneSlot::Primary,
            ACT_ICONS_DUO_SLOT_SECONDARY => st.paint.duo_slot = DuotoneSlot::Secondary,
            ACT_ICONS_DUO_SWAP => st.paint.swap_duotone(),
            ACT_ICONS_GRAD_REVERSE => st.paint.reverse_gradient(),
            id if (ACT_ICONS_GRAD_KIND_BASE
                ..ACT_ICONS_GRAD_KIND_BASE + IconGradientKind::ALL.len() as u64)
                .contains(&id) =>
            {
                let i = (id - ACT_ICONS_GRAD_KIND_BASE) as usize;
                st.paint.grad_kind = IconGradientKind::ALL[i];
                st.paint.grad_preset_idx = None;
            }
            id if (ACT_ICONS_GRAD_COUNT_BASE..ACT_ICONS_GRAD_COUNT_BASE + 4).contains(&id) => {
                st.paint
                    .set_grad_count(2 + (id - ACT_ICONS_GRAD_COUNT_BASE) as usize);
            }
            id if (ACT_ICONS_GRAD_STOP_BASE..ACT_ICONS_GRAD_STOP_BASE + 5).contains(&id) => {
                st.paint
                    .select_grad_stop((id - ACT_ICONS_GRAD_STOP_BASE) as usize);
            }
            id if (ACT_ICONS_GRAD_DIR_BASE
                ..ACT_ICONS_GRAD_DIR_BASE + GRADIENT_DIRECTIONS.len() as u64)
                .contains(&id) =>
            {
                let i = (id - ACT_ICONS_GRAD_DIR_BASE) as usize;
                st.paint.grad_angle_deg = GRADIENT_DIRECTIONS[i].0;
                st.paint.grad_preset_idx = None;
            }
            id if (ACT_ICONS_SIZE_BASE..ACT_ICONS_SIZE_BASE + ICON_SIZES.len() as u64)
                .contains(&id) =>
            {
                st.size_idx = (id - ACT_ICONS_SIZE_BASE) as usize;
            }
            ACT_ICONS_COPY_MODE => st.copy_mode = st.copy_mode.next(),
            ACT_ICONS_VIEW_TOGGLE => st.show_labels = !st.show_labels,
            id if (ACT_ICONS_STROKE_BASE..ACT_ICONS_STROKE_BASE + STROKE_PRESETS.len() as u64)
                .contains(&id) =>
            {
                st.stroke_idx = (id - ACT_ICONS_STROKE_BASE) as usize;
            }
            ACT_ICONS_RESET => st.reset_customizer(),
            id if (ACT_ICONS_COLOR_BASE
                ..ACT_ICONS_COLOR_BASE + ICON_COLOR_PRESETS.len() as u64)
                .contains(&id) =>
            {
                st.paint
                    .select_solid_preset((id - ACT_ICONS_COLOR_BASE) as usize, &theme);
            }
            id if (ACT_ICONS_DUOTONE_BASE
                ..ACT_ICONS_DUOTONE_BASE + ICON_DUOTONE_PRESETS.len() as u64)
                .contains(&id) =>
            {
                st.paint
                    .select_duotone_preset((id - ACT_ICONS_DUOTONE_BASE) as usize);
                st.style = IconStyle::Duotone;
            }
            id if (ACT_ICONS_GRADIENT_BASE
                ..ACT_ICONS_GRADIENT_BASE + ICON_GRADIENT_PRESETS.len() as u64)
                .contains(&id) =>
            {
                st.paint
                    .select_gradient_preset((id - ACT_ICONS_GRADIENT_BASE) as usize);
            }
            ACT_ICONS_CAT_ALL => {
                st.category = None;
                st.pending_scroll_reset.set(true);
            }
            id if (ACT_ICONS_CAT_BASE..ACT_ICONS_CAT_BASE + IconCategory::ALL.len() as u64)
                .contains(&id) =>
            {
                let ci = (id - ACT_ICONS_CAT_BASE) as usize;
                st.category = Some(IconCategory::ALL[ci]);
                st.pending_scroll_reset.set(true);
            }
            ACT_ICONS_COPY_INSPECTOR => {
                let kind = IconKind::ALL[st.selected_idx % IconKind::ALL.len()];
                let snip = st.snippet_for(kind);
                copy_to_clipboard(&snip);
                st.copied_idx = Some(st.selected_idx);
                st.last_copied_snippet = Some(snip);
            }
            id if id >= ACT_ICONS_PICK_BASE
                && (id - ACT_ICONS_PICK_BASE) < IconKind::ALL.len() as u64 =>
            {
                let idx = (id - ACT_ICONS_PICK_BASE) as usize;
                let kind = IconKind::ALL[idx];
                let snippet = st.snippet_for(kind);
                copy_to_clipboard(&snippet);
                st.selected_idx = idx;
                st.copied_idx = Some(idx);
                st.last_copied_snippet = Some(snippet);
            }
            _ => return false,
        }
        true
    }

    /// Renders the dedicated `/icons` searchable GPU SDF icon gallery.
    pub(crate) fn render_icons_page(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let st = &self.icons;
        if st.pending_scroll_reset.replace(false) {
            arena.set_scroll_offset(SCROLL_ICONS_GRID, 0.0);
        }
        let vw = arena.viewport_width;
        let show_sidebar = vw >= 860.0;
        let total = IconKind::ALL.len();
        let is_search_focused = self.focused_field == Some(FocusedField::IconsSearch);

        let (grid, shown) = self.render_icons_grid(arena);
        let active_title = st.category.map_or("All icons", IconCategory::label);
        let header_row = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(10.0)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(10.0)
                    .children([
                        text_bold(arena, active_title, c.text, 24.0),
                        Badge::new(format!("{shown} icons"))
                            .tone(BadgeTone::Accent)
                            .build(arena, t),
                    ])
                    .build(arena),
                text_mono(
                    arena,
                    format!(
                        "{total} GPU SDF icons · {} categories · {}",
                        IconCategory::ALL.len(),
                        st.paint.summary_label(),
                    ),
                    c.text_muted,
                    11.0,
                ),
            ])
            .build(arena);

        let search_bar = self.render_icons_search_bar(arena, is_search_focused);
        let inspector = self.render_icons_inspector(arena);

        let main_pad = if vw < 960.0 { t.space.md } else { t.space.lg };
        let mut main_children = vec![header_row, search_bar];
        if !show_sidebar {
            main_children.push(self.render_icons_customizer_panel(arena));
            main_children.push(self.render_icons_compact_categories(arena, total));
        }
        main_children.push(inspector);
        main_children.push(grid);

        let main_inner = div()
            .col()
            .w_full()
            .gap(t.space.md)
            .p(main_pad)
            .children(main_children)
            .build(arena);

        let body_h = (arena.viewport_height - self.chrome_h()).max(120.0);
        if show_sidebar {
            let sidebar = self.render_icons_sidebar(arena, total);
            let rail_sep = div()
                .w(1.0)
                .min_w(1.0)
                .h_full()
                .shrink_0()
                .bg(c.border)
                .build(arena);
            let main_scroll = div()
                .col()
                .grow(1.0)
                .min_w(0.0)
                .h_full()
                .min_h(0.0)
                .clip()
                .pt(self.glass_top())
                .scroll_y(SCROLL_ICONS_GRID)
                .child(main_inner)
                .build(arena);
            let columns = div()
                .row()
                .w_full()
                .h_full()
                .min_w(0.0)
                .min_h(0.0)
                .max_w(1440.0)
                .grow(1.0)
                .children([sidebar, rail_sep, main_scroll])
                .build(arena);
            div()
                .row()
                .w_full()
                .h(body_h)
                .min_h(0.0)
                .clip()
                .justify_center()
                .child(columns)
                .build(arena)
        } else {
            div()
                .col()
                .w_full()
                .h(body_h)
                .min_h(0.0)
                .clip()
                .pt(self.glass_top())
                .scroll_y(SCROLL_ICONS_GRID)
                .child(main_inner)
                .build(arena)
        }
    }
}
