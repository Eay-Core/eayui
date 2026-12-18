#![allow(unused_imports)]
use crate::anchors::*;
use crate::catalog::COMPONENTS;
use crate::previews::{
    ACT_PREVIEW_AVATAR_CLOSE_POPUP, ACT_PREVIEW_AVATAR_IMAGE_TOGGLE,
    ACT_PREVIEW_AVATAR_SHAPE_TOGGLE, AVATAR_PROFILES, avatar_badge_label, avatar_custom_badge,
    avatar_custom_tint, avatar_tint_label,
};
use crate::{DocsApp, Route};
use eayui_components::{
    AlertDialog, AnimatePreset, AnimatedSwitcher, Avatar, AvatarDetailPopup, AvatarFallback,
    AvatarImage, AvatarShape, AvatarSize, Button, ButtonVariant, CommandPalette, ControlSize,
    DialogTone, DrawerSide, IconKind, Kbd, Modal, ModalDialog, Sheet, SidebarSide, SplitDrawer,
    filter_commands, resolve_sidebar_resize,
};
use eayui_core::{Easing, Gradient, NodeId, UiArena, div, text};

/// `AnimatedSwitcher` id for the article area's route-change transition.
const ROUTE_MOTION_ID: u64 = 0x0052_4F55_5445;

impl DocsApp {
    pub(crate) fn render_root_view(&self, arena: &mut UiArena) -> NodeId {
        match self.blocks.motion_mode {
            1 => {
                arena.motion_time_scale = 0.25;
                arena.reduced_motion = false;
            }
            2 => {
                arena.motion_time_scale = 1.0;
                arena.reduced_motion = true;
            }
            3 => {
                arena.motion_time_scale = 2.0;
                arena.reduced_motion = false;
            }
            _ => {
                arena.motion_time_scale = 1.0;
                arena.reduced_motion = arena.prefers_reduced_motion;
            }
        }
        arena.chart_tooltips_enabled = self.preview.charts.tooltips_enabled;
        if let Some((scroll_id, anchor)) = self.pending_toc_anchor.take() {
            arena.scroll_to_anchor(scroll_id, anchor);
        }
        if let Some(mults) = self.pending_glass_tune_cell.take() {
            crate::blocks::Tune::write_multipliers(arena, mults);
        }
        let active_tune = crate::blocks::Tune::read(arena);
        self.last_tune_cell.set(active_tune);

        let navbar = self.render_navbar(arena);

        let body_start = arena.nodes.len();
        let body = match self.route {
            Route::Home => self.render_home_landing(arena),
            Route::Blocks => self.render_blocks_page(arena),
            Route::Charts => self.render_charts_page(arena),
            Route::Icons => self.render_icons_page(arena),
            Route::Benchmarks => self.render_benchmarks_page(arena),
            _ => {
                let route_key = self.route_motion_key();
                let vw = arena.viewport_width;
                let show_left = vw >= 820.0 && self.detail_ui.sidebar_open;
                let show_right = vw >= 1120.0;
                let main_pad = if vw < 960.0 {
                    self.theme.space.md
                } else {
                    self.theme.space.xl
                };

                let route_scroll_id = self.current_main_scroll_id();
                let body_h = (arena.viewport_height - self.chrome_h()).max(120.0);
                let main_content = match self.route {
                    Route::Home
                    | Route::Blocks
                    | Route::Charts
                    | Route::Icons
                    | Route::Benchmarks => {
                        unreachable!()
                    }
                    Route::Docs => self.render_docs_intro(arena),
                    Route::ComponentsIndex => self.render_components_index(arena),
                    Route::ComponentDetail(id) => self.render_component_detail(arena, id),
                    Route::Typeset => self.render_typeset_page(arena),
                    Route::Motion => self.render_motion_page(arena),
                    Route::Themes => self.render_themes_page(arena),
                    Route::Ai => self.render_ai_page(arena),
                    Route::Changelog => self.render_changelog_page(arena),
                    Route::Skills => self.render_skills_page(arena),
                };
                // Only the article slides in; the sidebars stay put between routes.
                let main_content = AnimatedSwitcher::new(ROUTE_MOTION_ID, route_key, main_content)
                    .preset(AnimatePreset::SlideUp)
                    .distance(10.0)
                    .motion(self.theme.motion)
                    .build(arena);
                let mut scroll_kids = Vec::with_capacity(2);
                if vw >= 820.0
                    && !self.detail_ui.sidebar_open
                    && !matches!(self.route, Route::ComponentDetail(_))
                {
                    let reopen_btn = Button::new("Sidebar")
                        .leading_icon(IconKind::PanelLeftOpen)
                        .variant(ButtonVariant::Outline)
                        .size(ControlSize::Sm)
                        .on_click(ACT_TOGGLE_DOCS_SIDEBAR)
                        .build(arena, &self.theme);
                    scroll_kids.push(div().row().w_full().pb(10.0).child(reopen_btn).build(arena));
                }
                scroll_kids.push(main_content);
                let main_scroll = div()
                    .col()
                    .grow(1.0)
                    .min_w(0.0)
                    .h_full()
                    .min_h(0.0)
                    .clip()
                    .p(main_pad)
                    .pt(main_pad + self.glass_top())
                    .scroll_y(route_scroll_id)
                    .children(scroll_kids)
                    .build(arena);

                let left_rs = resolve_sidebar_resize(
                    arena,
                    0xD0C5_512E_0001,
                    252.0,
                    212.0,
                    380.0,
                    SidebarSide::Left,
                    None,
                );
                let left_open_t = arena
                    .animate_spring(0xD0C5_51DB_0001, if show_left { 1.0 } else { 0.0 })
                    .clamp(0.0, 1.0);
                let left_w = if left_rs.dragging && show_left {
                    left_rs.width
                } else {
                    left_rs.width * left_open_t
                };

                let mut col_children = Vec::with_capacity(4);
                if left_w > 2.0 {
                    col_children.push(self.render_left_sidebar(arena, left_w, left_open_t, left_rs));
                }
                col_children.push(main_scroll);
                if show_right {
                    col_children.push(self.render_right_sidebar(arena));
                }

                let columns = div()
                    .row()
                    .w_full()
                    .h_full()
                    .min_w(0.0)
                    .min_h(0.0)
                    .max_w(1440.0)
                    .grow(1.0)
                    .children(col_children)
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
            }
        };

        let body_end = arena.nodes.len();
        if self.nav.glass && self.route != Route::Home {
            crate::glass_popover::glassify_page_surfaces(
                arena,
                body_start..body_end,
                &self.theme,
                active_tune,
            );
        }

        // Glass mode: the header floats over the page so content scrolls under it.
        let mut root_children = if self.nav.glass {
            let overlay = div()
                .absolute()
                .inset(Some(0.0), Some(0.0), None, Some(0.0))
                .z_index(50)
                .child(navbar)
                .build(arena);
            vec![body, overlay]
        } else {
            vec![navbar, body]
        };

        let overlays_start = arena.nodes.len();

        {
            let info = text(
                arena,
                "This SplitDrawer is rendered natively by eayui-components using z-layered overlay ordering and GPU spring physics.",
                self.theme.colors.text_muted,
                self.theme.type_scale.body,
            );
            if let Some(drawer) = SplitDrawer::new("Component Inspector", ACT_CLOSE_DRAWER)
                .side(DrawerSide::Right)
                .width(340.0)
                .child(info)
                .build_animated(
                    arena,
                    &self.theme,
                    self.preview.drawer_open,
                    0x5350_4C49_5401,
                )
            {
                root_children.push(drawer);
            }
        }

        {
            let body_txt = text(
                arena,
                "This Modal uses MODAL_Z_INDEX (250) with a smooth GPU spring open/close transition, backdrop scrim, Esc dismissal, and footer actions.",
                self.theme.colors.text_muted,
                self.theme.type_scale.body,
            );
            let cancel = Button::new("Cancel")
                .variant(ButtonVariant::Secondary)
                .size(ControlSize::Sm)
                .on_click(ACT_CLOSE_MODAL)
                .build(arena, &self.theme);
            let confirm = Button::new("Confirm")
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Sm)
                .on_click(ACT_CLOSE_MODAL)
                .build(arena, &self.theme);
            if let Some(modal) = Modal::new("Confirm Release", ACT_CLOSE_MODAL)
                .description("Publish eayui v0.1.0 with all GPU-rendered components.")
                .child(body_txt)
                .footer_actions([cancel, confirm])
                .build_animated(
                    arena,
                    &self.theme,
                    self.preview.modal_open,
                    0x4D4F_4441_4C01,
                )
            {
                root_children.push(modal);
            }
        }

        {
            if let Some(dlg) = AlertDialog::new(
                "Are you absolutely sure?",
                "This action cannot be undone. This will permanently delete your workspace data.",
                ACT_CLOSE_ALERT_DIALOG,
                ACT_CLOSE_ALERT_DIALOG,
            )
            .build_animated(
                arena,
                &self.theme,
                self.preview.alert_dialog_open,
                0x414C_5254_0001,
            ) {
                root_children.push(dlg);
            }
        }

        {
            let body_txt = text(
                arena,
                "This Sheet anchors to Left, Right, Top, or Bottom with smooth GPU spring slide-over transitions and backdrop scrim dismissal.",
                self.theme.colors.text_muted,
                self.theme.type_scale.body,
            );
            let done_btn = Button::new("Done")
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Sm)
                .on_click(ACT_CLOSE_SHEET)
                .build(arena, &self.theme);
            if let Some(sheet) = Sheet::new("Workspace Sheet", ACT_CLOSE_SHEET)
                .side(self.preview.sheet_side)
                .description("Pure Rust GPU slide-over overlay panel.")
                .child(body_txt)
                .footer_actions([done_btn])
                .build_animated(
                    arena,
                    &self.theme,
                    self.preview.sheet_open,
                    0x5348_4554_0001,
                )
            {
                root_children.push(sheet);
            }
        }

        {
            let (dlg_title, dlg_desc, dlg_badge, dlg_icon, confirm_label, confirm_var) =
                match self.preview.mdialog_tone {
                    DialogTone::Neutral => (
                        "Workspace Settings",
                        "Configure pure Rust GPU rendering defaults for your workspace.",
                        "Config",
                        IconKind::Settings,
                        "Save Changes",
                        ButtonVariant::Primary,
                    ),
                    DialogTone::Info => (
                        "Publish WASM Bundle",
                        "Deploy all eayui components compiled to wasm32-unknown-unknown.",
                        "v0.22",
                        IconKind::Info,
                        "Publish Now",
                        ButtonVariant::Primary,
                    ),
                    DialogTone::Warning => (
                        "Rebuild Shader Cache",
                        "Clearing cached WGSL pipelines will recompile shaders on next frame.",
                        "Warning",
                        IconKind::AlertTriangle,
                        "Rebuild Cache",
                        ButtonVariant::Primary,
                    ),
                    DialogTone::Destructive => (
                        "Reset Workspace State",
                        "This permanently clears local token overrides and custom presets.",
                        "Danger",
                        IconKind::AlertTriangle,
                        "Confirm Reset",
                        ButtonVariant::Danger,
                    ),
                };
            let body_copy = text(
                arena,
                "ModalDialog supports Sm/Md/Lg/Xl widths, semantic tones, framed GPU icon emblems, scrollable bodies, split footers, RTL mirroring, and spring open/close transitions.",
                self.theme.colors.text_muted,
                self.theme.type_scale.body,
            );
            let esc_hint = div()
                .row()
                .items_center()
                .gap(6.0)
                .children([
                    Kbd::new("Esc").build(arena, &self.theme),
                    text(
                        arena,
                        "to close",
                        self.theme.colors.text_muted,
                        self.theme.type_scale.caption,
                    ),
                ])
                .build(arena);
            let cancel_btn = Button::new("Cancel")
                .variant(ButtonVariant::Secondary)
                .size(ControlSize::Sm)
                .on_click(ACT_CLOSE_MODAL_DIALOG)
                .build(arena, &self.theme);
            let confirm_btn = Button::new(confirm_label)
                .variant(confirm_var)
                .size(ControlSize::Sm)
                .on_click(ACT_CLOSE_MODAL_DIALOG)
                .build(arena, &self.theme);
            if let Some(mdlg) = ModalDialog::new(dlg_title, ACT_CLOSE_MODAL_DIALOG)
                .description(dlg_desc)
                .badge(dlg_badge)
                .icon(dlg_icon)
                .size(self.preview.mdialog_size)
                .tone(self.preview.mdialog_tone)
                .dismiss_on_scrim(self.preview.mdialog_dismiss_scrim)
                .child(body_copy)
                .footer_left(esc_hint)
                .footer_actions([cancel_btn, confirm_btn])
                .build_animated(
                    arena,
                    &self.theme,
                    self.preview.mdialog_open,
                    0x4D44_4C47_0001,
                )
            {
                root_children.push(mdlg);
            }
        }

        self.render_animated_overlays(arena, &mut root_children);

        if self.palette_open {
            if self.palette_scroll_sync.replace(false) {
                let row_h = 50.0_f32;
                let row_top = self.palette_selected as f32 * row_h;
                let row_bottom = row_top + row_h;
                let cur = arena.scroll_offset(SCROLL_COMMAND_PALETTE);
                let view_h = 300.0_f32;
                if self.palette_selected == 0 {
                    arena.set_scroll_offset(SCROLL_COMMAND_PALETTE, 0.0);
                } else if row_top < cur {
                    arena.set_scroll_offset(SCROLL_COMMAND_PALETTE, row_top);
                } else if row_bottom > cur + view_h {
                    arena.set_scroll_offset(SCROLL_COMMAND_PALETTE, (row_bottom - view_h).max(0.0));
                }
            }
            let items = self.palette_items();
            let palette = CommandPalette::new(
                &self.palette_query,
                &items,
                self.palette_selected,
                ACT_CLOSE_PALETTE,
            )
            .scroll_y(SCROLL_COMMAND_PALETTE)
            .field_id(crate::fields::FIELD_PALETTE)
            .build(arena, &self.theme);
            root_children.push(palette);
        }

        // Smooth spring-animated AvatarDetailPopup (always evaluated so open & close animate).
        {
            let prof = AVATAR_PROFILES[self.preview.avatar_popup_user % AVATAR_PROFILES.len()];
            let tint = avatar_custom_tint(self.preview.avatar_tint_idx);
            let mut preview_img =
                AvatarImage::new(prof.src, prof.handle).loaded(self.preview.avatar_show_image);
            if let Some(col) = tint {
                preview_img = preview_img.tint(col);
            }
            let mut large_av = Avatar::new(prof.name)
                .custom_size(64.0)
                .shape(self.preview.avatar_shape)
                .image(preview_img)
                .fallback(AvatarFallback::new(prof.initials))
                .ring(self.preview.avatar_ring_enabled);
            if let Some(col) = tint {
                large_av = large_av.ring_color(col);
                if !self.preview.avatar_show_image {
                    large_av = large_av.bg(col.with_alpha(0.24));
                }
            }
            if let Some(badge) = avatar_custom_badge(self.preview.avatar_badge_mode) {
                large_av = large_av.badge(badge.size(18.0));
            }
            let large_av_node = large_av.build(arena, &self.theme);

            let mode_btn = Button::new(if self.preview.avatar_show_image {
                "Fallback"
            } else {
                "Image"
            })
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_AVATAR_IMAGE_TOGGLE)
            .build(arena, &self.theme);
            let shape_btn = Button::new(match self.preview.avatar_shape {
                AvatarShape::Circle => "Rounded",
                AvatarShape::RoundedSquare => "Circle",
            })
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(ACT_PREVIEW_AVATAR_SHAPE_TOGGLE)
            .build(arena, &self.theme);
            let done_btn = Button::new("Close")
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Sm)
                .on_click(ACT_PREVIEW_AVATAR_CLOSE_POPUP)
                .build(arena, &self.theme);

            let size_label = match self.preview.avatar_size {
                AvatarSize::Sm => "Sm (24px)",
                AvatarSize::Default => "Default (32px)",
                AvatarSize::Lg => "Lg (40px)",
            };
            let shape_label = match self.preview.avatar_shape {
                AvatarShape::Circle => "Circle",
                AvatarShape::RoundedSquare => "RoundedSquare",
            };
            let mode_label = if self.preview.avatar_show_image {
                "AvatarImage (GPU)"
            } else {
                "AvatarFallback"
            };
            let ring_label = if self.preview.avatar_ring_enabled {
                format!("On ({})", avatar_tint_label(self.preview.avatar_tint_idx))
            } else {
                format!("Off ({})", avatar_tint_label(self.preview.avatar_tint_idx))
            };

            if let Some(popup_node) = AvatarDetailPopup::new(
                self.preview.avatar_popup_open,
                prof.name,
                prof.handle,
                large_av_node,
                ACT_PREVIEW_AVATAR_CLOSE_POPUP,
            )
            .role(prof.role)
            .bio(prof.bio)
            .status(prof.status_text, prof.status_tone)
            .property("Size", size_label)
            .property("Shape", shape_label)
            .property("Render Mode", mode_label)
            .property("Badge", avatar_badge_label(self.preview.avatar_badge_mode))
            .property("Ring / Tint", ring_label)
            .property(
                "Click Popup",
                if self.preview.avatar_popup_enabled {
                    "Enabled"
                } else {
                    "Disabled"
                },
            )
            .footer_actions([mode_btn, shape_btn, done_btn])
            .build(arena, &self.theme)
            {
                root_children.push(popup_node);
            }
        }

        let overlays_end = arena.nodes.len();
        if self.nav.glass && overlays_end > overlays_start {
            crate::glass_popover::glassify_overlay_surfaces(
                arena,
                overlays_start..overlays_end,
                &self.theme,
                active_tune,
            );
        }

        if let Some(lightbox) = self.build_image_lightbox_overlay(arena) {
            root_children.push(lightbox);
        }
        if let Some(menu) = self.render_nav_menu(arena) {
            root_children.push(menu);
        }
        if let Some(popover) = self.render_glass_popover(arena, active_tune) {
            root_children.push(popover);
        }
        if let Some(theme_pop) = self.render_theme_studio_popover(arena, active_tune) {
            root_children.push(theme_pop);
        }
        if let Some(wave) = self.render_theme_wave(arena) {
            root_children.push(wave);
        }

        // Decorative backdrop: painted first so every page/overlay sits on top.
        root_children.insert(0, self.render_backdrop(arena));

        div()
            .col()
            .w_full()
            .grow(1.0)
            .bg(self.theme.colors.canvas)
            .children(root_children)
            .build(arena)
    }

    /// Stable key for the current route; a change replays the page transition.
    fn route_motion_key(&self) -> u64 {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut h = DefaultHasher::new();
        self.route.hash(&mut h);
        h.finish()
    }

    /// Soft accent glows + a faint top wash so the canvas is not a flat fill.
    fn render_backdrop(&self, arena: &mut UiArena) -> NodeId {
        let c = &self.theme.colors;
        let luma = (0.299 * c.canvas.r + 0.587 * c.canvas.g + 0.114 * c.canvas.b).clamp(0.0, 1.0);
        let strength = 1.0 - 0.4 * luma;
        let glow = |center: [f32; 2], radius: f32, color: eayui_core::Rgba, a: f32| {
            div()
                .absolute()
                .inset_all(0.0)
                .bg_gradient(Gradient::radial_stops(
                    center,
                    radius,
                    &[color.with_alpha(a * strength), color.with_alpha(0.0)],
                ))
        };
        let mut layers = vec![
            glow([0.12, 0.0], 0.55, c.accent, if self.nav.glass { 0.24 } else { 0.16 }).build(arena),
            glow([0.92, 0.08], 0.45, c.info, if self.nav.glass { 0.18 } else { 0.10 }).build(arena),
            glow([0.55, 1.05], 0.6, c.accent, if self.nav.glass { 0.14 } else { 0.06 }).build(arena),
        ];
        if self.nav.glass {
            layers.push(glow([0.78, 0.56], 0.5, c.success, 0.12).build(arena));
            layers.push(glow([0.22, 0.68], 0.48, c.warning, 0.10).build(arena));
        }
        div()
            .absolute()
            .inset_all(0.0)
            .clip()
            .children(layers)
            .build(arena)
    }
}
