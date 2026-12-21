//! Accessibility gate: every clickable node in a catalog preview needs a role and a label (#109).
//!
//! Docs portal chrome (sidebar, navbar, table of contents) is shared by every page, so it is
//! excluded: a clickable action is chrome when it is unlabelled on every catalog page. Anything
//! else unlabelled on a preview page fails the gate.

use crate::DocsApp;
use crate::anchors::ACT_SELECT_COMPONENT_BASE;
use crate::catalog::COMPONENTS;
use eayui_core::{AUTO_ACTION, EayApp, EayTheme, UiArena};
use std::collections::{BTreeMap, BTreeSet};

/// Action ids of clickable nodes in `arena` that have no accessible role or label.
fn unlabelled_actions(arena: &UiArena) -> BTreeSet<u64> {
    arena
        .nodes
        .iter()
        .filter_map(|node| {
            let action = node
                .on_click
                .filter(|&a| a != AUTO_ACTION)
                .or(node.on_drag)?;
            let labelled = node
                .accessible
                .as_ref()
                .is_some_and(|info| !info.label.is_empty());
            (!labelled).then_some(action)
        })
        .collect()
}

#[test]
fn catalog_previews_label_every_clickable_node() {
    let mut app = DocsApp::default();
    let mut arena = UiArena::default();
    let theme = EayTheme::dark();
    let mut per_page: BTreeMap<&str, BTreeSet<u64>> = BTreeMap::new();
    for (idx, doc) in COMPONENTS.iter().enumerate() {
        app.handle_action(ACT_SELECT_COMPONENT_BASE + idx as u64);
        arena.clear();
        let _ = app.view(&mut arena, &theme);
        per_page.insert(doc.slug, unlabelled_actions(&arena));
    }

    let mut chrome = per_page.values().next().cloned().unwrap_or_default();
    for set in per_page.values() {
        chrome = chrome.intersection(set).copied().collect();
    }

    let failures: Vec<String> = per_page
        .iter()
        .filter_map(|(slug, set)| {
            let residual = set.difference(&chrome).count();
            (residual > 0).then(|| format!("{slug}: {residual}"))
        })
        .collect();
    assert!(
        failures.is_empty(),
        "catalog previews with clickable nodes missing a role or label: {failures:?}"
    );
}
