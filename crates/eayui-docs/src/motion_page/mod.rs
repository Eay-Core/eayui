//! Dedicated `Motion` documentation page (`/motion`): easing, tweens, springs,
//! entrance presets, presence (enter/exit), keyed switchers, and ambient loops.

mod content;
mod demos;
mod demos_micro_layout;
mod demos_scroll_components;

use crate::{
    ACT_NAV_MOTION, ANCHOR_MOTION_COMPONENTS, ANCHOR_MOTION_EASING, ANCHOR_MOTION_ENTRANCE,
    ANCHOR_MOTION_GUIDE, ANCHOR_MOTION_KEYFRAMES, ANCHOR_MOTION_LAYOUT, ANCHOR_MOTION_LOOPS,
    ANCHOR_MOTION_MICRO, ANCHOR_MOTION_OVERVIEW, ANCHOR_MOTION_PRESENCE, ANCHOR_MOTION_REVEAL,
    ANCHOR_MOTION_SPRINGS, ANCHOR_MOTION_SWITCHER, ANCHOR_MOTION_TWEENS, DocsApp, Route,
};
use eayui_components::{
    AnimatePreset, Badge, BadgeTone, Breadcrumb, BreadcrumbItem, Easing, Separator, Typeset,
    TypesetPreset,
};
use eayui_core::{ActionId, NodeId, UiArena, div, text, text_bold};

pub(crate) const ACT_MOTION_REPLAY: ActionId = 9000;
pub(crate) const ACT_MOTION_TWEEN_TOGGLE: ActionId = 9001;
pub(crate) const ACT_MOTION_SPRING_TOGGLE: ActionId = 9002;
pub(crate) const ACT_MOTION_PRESENCE_TOGGLE: ActionId = 9003;
pub(crate) const ACT_MOTION_SWITCHER_NEXT: ActionId = 9004;
pub(crate) const ACT_MOTION_SWITCHER_PREV: ActionId = 9005;
pub(crate) const ACT_MOTION_LOOPS_TOGGLE: ActionId = 9006;
pub(crate) const ACT_MOTION_SHUFFLE: ActionId = 9007;
pub(crate) const ACT_MOTION_REDUCED: ActionId = 9008;
pub(crate) const ACT_MOTION_BUMP: ActionId = 9009;
pub(crate) const ACT_MOTION_KEYFRAMES: ActionId = 9040;
// One id per `Easing::ALL` entry; kept clear of the other ranges so the list can grow.
pub(crate) const ACT_MOTION_EASING_BASE: ActionId = 9050;
pub(crate) const ACT_MOTION_PRESET_BASE: ActionId = 9020;
// The preset ids must end before the next id, and the easing ids start after it.
const _: () = assert!(
    ACT_MOTION_PRESET_BASE + AnimatePreset::ALL.len() as u64 <= ACT_MOTION_KEYFRAMES
        && ACT_MOTION_KEYFRAMES < ACT_MOTION_EASING_BASE
);

/// Interactive state for the `/motion` demos.
pub(crate) struct MotionState {
    /// Bumped by "Replay"; mixed into entrance keys so they restart.
    replay: u64,
    tween_on: bool,
    /// Index into [`Easing::ALL`] used by the tween demo.
    easing_idx: usize,
    spring_on: bool,
    presence_visible: bool,
    /// Index into [`AnimatePreset::ALL`] used by the presence demo.
    preset_idx: usize,
    switcher_step: u64,
    switcher_forward: bool,
    loops_paused: bool,
    /// Bumped by "Shuffle"; seeds the layout-animation demo order.
    shuffle: u64,
    /// Bumped by "New values"; drives the motion-components demo.
    bump: u64,
    /// Bumped by "Play"; replays the keyframe presets.
    kf_play: u64,
    /// Reduce-motion override; `None` follows the platform preference.
    pub(crate) reduced: Option<bool>,
    /// Platform preference mirrored from the arena by `view` (actions can't see the arena).
    pub(crate) prefers: std::cell::Cell<bool>,
}

impl Default for MotionState {
    fn default() -> Self {
        Self {
            replay: 0,
            tween_on: false,
            easing_idx: 4,
            spring_on: false,
            presence_visible: true,
            preset_idx: 6,
            switcher_step: 0,
            switcher_forward: true,
            loops_paused: false,
            shuffle: 0,
            bump: 0,
            kf_play: 0,
            reduced: None,
            prefers: std::cell::Cell::new(false),
        }
    }
}

impl MotionState {
    fn easing(&self) -> Easing {
        Easing::ALL[self.easing_idx.min(Easing::ALL.len() - 1)]
    }

    fn preset(&self) -> AnimatePreset {
        AnimatePreset::ALL[self.preset_idx.min(AnimatePreset::ALL.len() - 1)]
    }
}

impl DocsApp {
    pub(crate) fn handle_motion_actions(&mut self, action_id: ActionId) -> bool {
        let m = &mut self.motion;
        match action_id {
            ACT_NAV_MOTION => self.navigate_to(Route::Motion),
            ACT_MOTION_REPLAY => m.replay += 1,
            ACT_MOTION_TWEEN_TOGGLE => m.tween_on = !m.tween_on,
            ACT_MOTION_SPRING_TOGGLE => m.spring_on = !m.spring_on,
            ACT_MOTION_PRESENCE_TOGGLE => m.presence_visible = !m.presence_visible,
            ACT_MOTION_SWITCHER_NEXT => {
                m.switcher_step = (m.switcher_step + 1) % 3;
                m.switcher_forward = true;
            }
            ACT_MOTION_SWITCHER_PREV => {
                m.switcher_step = (m.switcher_step + 2) % 3;
                m.switcher_forward = false;
            }
            ACT_MOTION_LOOPS_TOGGLE => m.loops_paused = !m.loops_paused,
            ACT_MOTION_SHUFFLE => m.shuffle += 1,
            ACT_MOTION_BUMP => m.bump += 1,
            ACT_MOTION_KEYFRAMES => m.kf_play += 1,
            ACT_MOTION_REDUCED => m.reduced = Some(!m.reduced.unwrap_or(m.prefers.get())),
            id if (ACT_MOTION_EASING_BASE..ACT_MOTION_EASING_BASE + Easing::ALL.len() as u64)
                .contains(&id) =>
            {
                m.easing_idx = (id - ACT_MOTION_EASING_BASE) as usize;
            }
            id if (ACT_MOTION_PRESET_BASE
                ..ACT_MOTION_PRESET_BASE + AnimatePreset::ALL.len() as u64)
                .contains(&id) =>
            {
                m.preset_idx = (id - ACT_MOTION_PRESET_BASE) as usize;
            }
            _ => return false,
        }
        true
    }

    /// Renders the `/motion` documentation page.
    pub(crate) fn render_motion_page(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let crumb = Breadcrumb::new([
            BreadcrumbItem::link("Home", crate::Msg::Nav(crate::Nav::Home)),
            BreadcrumbItem::current("Motion"),
        ])
        .build(arena, t);
        let title = text_bold(arena, "Motion & Transitions", c.text, t.type_scale.title);
        let badge = Badge::new("New").tone(BadgeTone::Accent).build(arena, t);
        let title_row = div()
            .row()
            .wrap()
            .items_center()
            .gap(t.space.sm)
            .anchor(ANCHOR_MOTION_OVERVIEW)
            .children([title, badge])
            .build(arena);
        let subtitle = text(
            arena,
            "Easing curves, CSS-style tweens, spring physics, enter/exit presence, keyed switchers, and ambient loops — all evaluated per frame on the GPU arena, identical on native and WebAssembly.",
            c.text_muted,
            t.type_scale.body,
        );
        let sep = Separator::horizontal().margin(4.0).build(arena, t);
        let overview = self.motion_md(arena, content::OVERVIEW_MD);

        let easing_demo = self.demo_easing(arena);
        let easing = self.motion_section(
            arena,
            ANCHOR_MOTION_EASING,
            content::EASING_MD,
            easing_demo,
            content::EASING_CODE,
        );
        let tween_demo = self.demo_tween(arena);
        let tweens = self.motion_section(
            arena,
            ANCHOR_MOTION_TWEENS,
            content::TWEEN_MD,
            tween_demo,
            content::TWEEN_CODE,
        );
        let spring_demo = self.demo_springs(arena);
        let springs = self.motion_section(
            arena,
            ANCHOR_MOTION_SPRINGS,
            content::SPRING_MD,
            spring_demo,
            content::SPRING_CODE,
        );
        let entrance_demo = self.demo_entrance(arena);
        let entrance = self.motion_section(
            arena,
            ANCHOR_MOTION_ENTRANCE,
            content::ENTRANCE_MD,
            entrance_demo,
            content::ENTRANCE_CODE,
        );
        let presence_demo = self.demo_presence(arena);
        let presence = self.motion_section(
            arena,
            ANCHOR_MOTION_PRESENCE,
            content::PRESENCE_MD,
            presence_demo,
            content::PRESENCE_CODE,
        );
        let switcher_demo = self.demo_switcher(arena);
        let switcher = self.motion_section(
            arena,
            ANCHOR_MOTION_SWITCHER,
            content::SWITCHER_MD,
            switcher_demo,
            content::SWITCHER_CODE,
        );
        let loops_demo = self.demo_loops(arena);
        let loops = self.motion_section(
            arena,
            ANCHOR_MOTION_LOOPS,
            content::LOOPS_MD,
            loops_demo,
            content::LOOPS_CODE,
        );
        let micro_demo = self.demo_micro(arena);
        let micro = self.motion_section(
            arena,
            ANCHOR_MOTION_MICRO,
            content::MICRO_MD,
            micro_demo,
            content::MICRO_CODE,
        );
        let layout_demo = self.demo_layout(arena);
        let layout = self.motion_section(
            arena,
            ANCHOR_MOTION_LAYOUT,
            content::LAYOUT_MD,
            layout_demo,
            content::LAYOUT_CODE,
        );
        let reveal_demo = self.demo_reveal(arena);
        let reveal = self.motion_section(
            arena,
            ANCHOR_MOTION_REVEAL,
            content::REVEAL_MD,
            reveal_demo,
            content::REVEAL_CODE,
        );
        let components_demo = self.demo_components(arena);
        let components = self.motion_section(
            arena,
            ANCHOR_MOTION_COMPONENTS,
            content::COMPONENTS_MD,
            components_demo,
            content::COMPONENTS_CODE,
        );
        let keyframes_demo = self.demo_keyframes(arena);
        let keyframes = self.motion_section(
            arena,
            ANCHOR_MOTION_KEYFRAMES,
            content::KEYFRAMES_MD,
            keyframes_demo,
            content::KEYFRAMES_CODE,
        );
        let guide_md = self.motion_md(arena, content::GUIDE_MD);
        let guide = div()
            .col()
            .w_full()
            .anchor(ANCHOR_MOTION_GUIDE)
            .child(guide_md)
            .build(arena);

        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children([
                crumb, title_row, subtitle, sep, overview, easing, tweens, springs, entrance,
                presence, switcher, loops, micro, layout, reveal, components, keyframes, guide,
            ])
            .build(arena)
    }

    fn motion_md(&self, arena: &mut UiArena, md: &str) -> NodeId {
        Typeset::markdown(md)
            .preset(TypesetPreset::Docs)
            .build(arena, &self.theme)
    }

    /// Prose, then the live demo panel, then the code snippet.
    fn motion_section(
        &self,
        arena: &mut UiArena,
        anchor: u64,
        prose: &str,
        demo: NodeId,
        code: &str,
    ) -> NodeId {
        let t = &self.theme;
        let prose = self.motion_md(arena, prose);
        let panel = div()
            .col()
            .w_full()
            .gap(t.space.md)
            .p(t.space.lg)
            .bg(t.colors.surface)
            .border(1.0, t.colors.border)
            .rounded(t.radius.lg)
            .clip()
            .child(demo)
            .build(arena);
        let code = self.motion_md(arena, code);
        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .pt(t.space.lg)
            .anchor(anchor)
            .children([prose, panel, code])
            .build(arena)
    }
}
