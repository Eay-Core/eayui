//! Dedicated `Motion` documentation page (`/motion`): easing, tweens, springs,
//! entrance presets, presence (enter/exit), keyed switchers, and ambient loops.

mod content;
mod demos;

use crate::{
    ACT_NAV_HOME, ACT_NAV_MOTION, ANCHOR_MOTION_EASING, ANCHOR_MOTION_ENTRANCE,
    ANCHOR_MOTION_GUIDE, ANCHOR_MOTION_LOOPS, ANCHOR_MOTION_OVERVIEW, ANCHOR_MOTION_PRESENCE,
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
pub(crate) const ACT_MOTION_EASING_BASE: ActionId = 9010;
pub(crate) const ACT_MOTION_PRESET_BASE: ActionId = 9020;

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
            BreadcrumbItem::link("Home", ACT_NAV_HOME),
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
                presence, switcher, loops, guide,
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
