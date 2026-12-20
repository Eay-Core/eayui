//! Helpers that switch a component to uncontrolled mode when the app gave it no
//! action (or [`AUTO_ACTION`]): state lives in the arena (`UiArena::auto_bool`,
//! `auto_int`, `auto_ratio`) and the node gets a reserved action the runner applies.

use eayui_core::{
    AUTO_ACTION, ActionId, UiArena, auto_drag_action, auto_set_action, auto_step_action,
    auto_toggle_action,
};
use std::hash::{DefaultHasher, Hash, Hasher};

/// `true` when `action` means "uncontrolled".
pub(crate) fn is_auto(action: Option<ActionId>) -> bool {
    action.is_none_or(|a| a == AUTO_ACTION)
}

/// Stable key for the next uncontrolled widget identified by `seed`.
pub(crate) fn key(arena: &mut UiArena, seed: impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    seed.hash(&mut h);
    arena.auto_state_key(h.finish())
}

/// Uncontrolled bool: replaces `value` with the arena state and `action` with its toggle.
pub(crate) fn bool_opt(
    arena: &mut UiArena,
    action: &mut Option<ActionId>,
    value: &mut bool,
    seed: impl Hash,
) {
    if is_auto(*action) {
        let k = key(arena, seed);
        *value = arena.auto_bool(k, *value);
        *action = Some(auto_toggle_action(k));
    }
}

/// [`bool_opt`] for components whose action is required.
pub(crate) fn bool_req(
    arena: &mut UiArena,
    action: &mut ActionId,
    value: &mut bool,
    seed: impl Hash,
) {
    let mut a = Some(*action);
    bool_opt(arena, &mut a, value, seed);
    *action = a.unwrap_or(*action);
}

/// Uncontrolled integer in `min..=max`; returns its key for building set/step actions.
pub(crate) fn int(
    arena: &mut UiArena,
    value: &mut i64,
    min: i64,
    max: i64,
    seed: impl Hash,
) -> u64 {
    let k = key(arena, seed);
    *value = arena.auto_int(k, *value, min, max);
    k
}

/// Click action that sets uncontrolled integer `k` to `value`.
pub(crate) fn set(k: u64, value: usize) -> ActionId {
    auto_set_action(k, value.min(u16::MAX as usize) as u16)
}

/// Click action that steps uncontrolled integer `k` by `delta`.
pub(crate) fn step(k: u64, delta: i64) -> ActionId {
    auto_step_action(k, delta.clamp(i16::MIN.into(), i16::MAX.into()) as i16)
}

/// Uncontrolled ratio `0..=1`: replaces `ratio` and returns the drag action.
pub(crate) fn ratio(arena: &mut UiArena, ratio: &mut f32, seed: impl Hash) -> ActionId {
    let k = key(arena, seed);
    *ratio = arena.auto_ratio(k, *ratio);
    auto_drag_action(k)
}

/// Uncontrolled single-select: when every action is auto, `selected` lives in the
/// arena and action `i` selects index `i`.
pub(crate) fn pick(
    arena: &mut UiArena,
    actions: Vec<&mut ActionId>,
    selected: &mut Option<usize>,
    seed: impl Hash,
) {
    if actions.is_empty() || !actions.iter().all(|a| is_auto(Some(**a))) {
        return;
    }
    // 0 = nothing selected, i + 1 = index i.
    let mut v = selected.map_or(0, |i| i as i64 + 1);
    let k = int(arena, &mut v, 0, actions.len() as i64, seed);
    *selected = (v > 0).then(|| v as usize - 1);
    for (i, a) in actions.into_iter().enumerate() {
        *a = set(k, i + 1);
    }
}

/// Uncontrolled select popup: the open flag and the single selection share one
/// integer (`sel * 2 + open`), so picking an option also closes the menu.
pub(crate) fn select_popup(
    arena: &mut UiArena,
    toggle: &mut Option<ActionId>,
    dismiss: &mut Option<ActionId>,
    options: Vec<&mut ActionId>,
    open: &mut bool,
    selected: &mut Option<usize>,
    seed: impl Hash,
) {
    if !is_auto(*toggle) || !options.iter().all(|a| is_auto(Some(**a))) {
        return;
    }
    let code = selected.map_or(0, |i| i + 1);
    let mut v = (code * 2 + usize::from(*open)) as i64;
    let max = (options.len() * 2 + 1) as i64;
    let k = int(arena, &mut v, 0, max, seed);
    let (code, is_open) = (v as usize / 2, v % 2 == 1);
    *open = is_open;
    *selected = code.checked_sub(1);
    *toggle = Some(set(k, code * 2 + usize::from(!is_open)));
    *dismiss = Some(set(k, code * 2));
    for (i, a) in options.into_iter().enumerate() {
        *a = set(k, (i + 1) * 2);
    }
}

fn all_auto(actions: impl IntoIterator<Item = ActionId>) -> bool {
    actions.into_iter().all(|a| is_auto(Some(a)))
}

/// Uncontrolled [`crate::Menubar`]: clicking a menu opens it, clicking it again closes.
pub(crate) fn menubar(
    arena: &mut UiArena,
    menus: &mut [crate::MenubarMenu<'_>],
    active: &mut Option<usize>,
) {
    if menus.is_empty() || !all_auto(menus.iter().map(|m| m.on_toggle)) {
        return;
    }
    let labels: Vec<String> = menus.iter().map(|m| m.label.to_string()).collect();
    // 0 = closed, i + 1 = menu i open.
    let mut open = active.map_or(0, |i| i as i64 + 1);
    let k = int(
        arena,
        &mut open,
        0,
        menus.len() as i64,
        ("menubar", &labels),
    );
    *active = (open > 0).then(|| open as usize - 1);
    for (i, m) in menus.iter_mut().enumerate() {
        m.on_toggle = set(k, if open == i as i64 + 1 { 0 } else { i + 1 });
    }
}

/// Uncontrolled [`crate::MultiSelect`]: open state and each option toggle themselves.
pub(crate) fn multi_select(
    arena: &mut UiArena,
    options: &mut [crate::MultiSelectOption<'_>],
    open: &mut bool,
    on_toggle_open: &mut ActionId,
) {
    let labels: Vec<String> = options.iter().map(|o| o.label.to_string()).collect();
    bool_req(arena, on_toggle_open, open, ("multi-select", &labels));
    for o in options {
        let seed = ("multi-select-option", &labels, o.label.to_string());
        bool_req(arena, &mut o.on_toggle, &mut o.selected, seed);
    }
}

/// Uncontrolled [`crate::Chips`]: chips toggle active, and `on_remove(AUTO_ACTION)` hides them.
pub(crate) fn chips(arena: &mut UiArena, items: &mut Vec<crate::ChipItem<'_>>) {
    let labels: Vec<String> = items.iter().map(|c| c.label.to_string()).collect();
    items.retain_mut(|c| {
        let label = c.label.to_string();
        bool_opt(
            arena,
            &mut c.on_click,
            &mut c.active,
            ("chip", &labels, &label),
        );
        if c.on_remove == Some(AUTO_ACTION) {
            let mut removed = false;
            bool_opt(
                arena,
                &mut c.on_remove,
                &mut removed,
                ("chip-x", &labels, &label),
            );
            return !removed;
        }
        true
    });
}

/// Uncontrolled [`crate::TreeView`]: branches expand/collapse, leaves single-select.
pub(crate) fn tree(arena: &mut UiArena, nodes: &mut [crate::TreeNode<'_>]) {
    fn walk_auto(nodes: &[crate::TreeNode<'_>]) -> bool {
        nodes
            .iter()
            .all(|n| is_auto(Some(n.on_click)) && walk_auto(&n.children))
    }
    fn first_selected(nodes: &[crate::TreeNode<'_>], next: &mut i64) -> Option<i64> {
        for n in nodes {
            if n.children.is_empty() {
                *next += 1;
                if n.selected {
                    return Some(*next);
                }
            } else if let Some(i) = first_selected(&n.children, next) {
                return Some(i);
            }
        }
        None
    }
    fn apply(
        arena: &mut UiArena,
        nodes: &mut [crate::TreeNode<'_>],
        k: u64,
        sel: i64,
        next: &mut i64,
    ) {
        for n in nodes {
            if n.children.is_empty() {
                *next += 1;
                n.selected = *next == sel;
                n.on_click = set(k, *next as usize);
            } else {
                bool_req(
                    arena,
                    &mut n.on_click,
                    &mut n.expanded,
                    ("tree-branch", k, n.label.to_string()),
                );
                apply(arena, &mut n.children, k, sel, next);
            }
        }
    }
    if nodes.is_empty() || !walk_auto(nodes) {
        return;
    }
    let mut sel = first_selected(nodes, &mut 0).unwrap_or(0);
    let labels: Vec<String> = nodes.iter().map(|n| n.label.to_string()).collect();
    let k = int(arena, &mut sel, 0, i64::from(u16::MAX), ("tree", &labels));
    apply(arena, nodes, k, sel, &mut 0);
}

/// Uncontrolled [`crate::Sidebar`]: links single-select; items with children expand.
pub(crate) fn sidebar(arena: &mut UiArena, groups: &mut [crate::SidebarGroup<'_>]) {
    let items = || groups.iter().flat_map(|g| g.items.iter());
    let auto = items()
        .all(|it| is_auto(Some(it.on_click)) && all_auto(it.children.iter().map(|c| c.on_click)));
    if !auto || items().next().is_none() {
        return;
    }
    let labels: Vec<String> = items().map(|it| it.label.to_string()).collect();
    // Links numbered from 1 in order (items, then their children); 0 = none.
    let mut n = 0;
    let mut initial = 0;
    for it in items() {
        n += 1;
        if it.active && it.children.is_empty() && initial == 0 {
            initial = n;
        }
        for c in &it.children {
            n += 1;
            if c.active && initial == 0 {
                initial = n;
            }
        }
    }
    let mut sel = initial;
    let k = int(arena, &mut sel, 0, n, ("sidebar", &labels));
    let mut n = 0;
    for it in groups.iter_mut().flat_map(|g| g.items.iter_mut()) {
        n += 1;
        if it.children.is_empty() {
            it.active = sel == n;
            it.on_click = set(k, n as usize);
        } else {
            bool_req(
                arena,
                &mut it.on_click,
                &mut it.expanded,
                ("sidebar-group", k, it.label.to_string()),
            );
        }
        for c in &mut it.children {
            n += 1;
            c.active = sel == n;
            c.on_click = set(k, n as usize);
        }
        if !it.children.is_empty() {
            it.active = it.children.iter().any(|c| c.active);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Pagination, Switch};
    use eayui_core::{AUTO_ACTION, ActionId, EayTheme, UiArena};

    /// Builds one frame and returns every click action in it.
    fn frame(arena: &mut UiArena, build: impl Fn(&mut UiArena)) -> Vec<ActionId> {
        arena.clear();
        build(arena);
        arena.nodes.iter().filter_map(|n| n.on_click).collect()
    }

    #[test]
    fn switch_without_action_toggles_itself() {
        let t = EayTheme::dark();
        let mut arena = UiArena::default();
        let ui = |a: &mut UiArena| {
            Switch::new("Wi-Fi", false).build(a, &t);
        };
        let first = frame(&mut arena, ui);
        assert_eq!(first.len(), 1);
        assert!(arena.auto_state_action(first[0]));
        let mut on = false;
        arena.clear();
        super::bool_opt(&mut arena, &mut None, &mut on, ("switch", "Wi-Fi"));
        assert!(on, "state flipped and survives the next frame");
    }

    #[test]
    fn auto_pagination_steps_and_clamps() {
        let t = EayTheme::dark();
        let mut arena = UiArena::default();
        let ui = |a: &mut UiArena| {
            Pagination::new(
                1,
                3,
                eayui_core::Action::from_id(AUTO_ACTION),
                eayui_core::Action::from_id(AUTO_ACTION),
                AUTO_ACTION,
            )
            .build(a, &t);
        };
        // Page buttons + prev/next all carry arena actions, never AUTO_ACTION itself.
        let actions = frame(&mut arena, ui);
        assert!(!actions.is_empty() && !actions.contains(&AUTO_ACTION));
        // Same seed + first occurrence in a fresh frame = the pager's key.
        arena.clear();
        let mut page = 1;
        let k = super::int(&mut arena, &mut page, 1, 3, ("pagination", 3usize));
        for _ in 0..5 {
            arena.auto_state_action(super::step(k, 1));
        }
        arena.clear();
        let mut page = 1;
        super::int(&mut arena, &mut page, 1, 3, ("pagination", 3usize));
        assert_eq!(page, 3);
    }

    #[test]
    fn select_popup_opens_picks_and_closes() {
        let mut arena = UiArena::default();
        let run = |arena: &mut UiArena| {
            arena.clear();
            let (mut toggle, mut dismiss) = (None, None);
            let mut opts = [AUTO_ACTION, AUTO_ACTION];
            let (mut open, mut sel) = (false, None);
            super::select_popup(
                arena,
                &mut toggle,
                &mut dismiss,
                opts.iter_mut().collect(),
                &mut open,
                &mut sel,
                "s",
            );
            (toggle.unwrap(), opts, open, sel)
        };
        let (toggle, _, open, _) = run(&mut arena);
        assert!(!open);
        arena.auto_state_action(toggle);
        let (_, opts, open, sel) = run(&mut arena);
        assert!(open && sel.is_none());
        arena.auto_state_action(opts[1]);
        let (_, _, open, sel) = run(&mut arena);
        assert_eq!((open, sel), (false, Some(1)), "picking closes the menu");
    }

    #[test]
    fn pick_only_takes_over_when_all_actions_are_auto() {
        let mut arena = UiArena::default();
        let mut wired = [7, AUTO_ACTION];
        let mut sel = Some(0);
        super::pick(&mut arena, wired.iter_mut().collect(), &mut sel, "p");
        assert_eq!(wired, [7, AUTO_ACTION]);
        let mut auto = [AUTO_ACTION, AUTO_ACTION];
        super::pick(&mut arena, auto.iter_mut().collect(), &mut sel, "q");
        arena.auto_state_action(auto[1]);
        arena.clear();
        let mut auto = [AUTO_ACTION, AUTO_ACTION];
        super::pick(&mut arena, auto.iter_mut().collect(), &mut sel, "q");
        assert_eq!(sel, Some(1));
    }
}
