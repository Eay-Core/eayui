//! Turns an AccessKit tree into hidden DOM elements with ARIA attributes, and works out what
//! changed since the last frame (#190). Pure data, so it is tested without a browser;
//! `web_access.rs` applies the result.

use super::access_tree::ROOT;
use accesskit::{
    Action, AriaCurrent, Invalid, Live, Node, NodeId, Role, SortDirection, Toggled, TreeUpdate,
};
use std::collections::{BTreeMap, HashMap};

/// What one element should look like. Every element is a `<div>`.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Element {
    pub(super) attrs: BTreeMap<&'static str, String>,
    /// Text content. Elements with text have no children.
    pub(super) text: String,
    pub(super) children: Vec<NodeId>,
}

/// One change to the DOM. Applying a list in order never refers to a missing element.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Op {
    Create(NodeId),
    SetAttr(NodeId, &'static str, String),
    RemoveAttr(NodeId, &'static str),
    SetText(NodeId, String),
    SetChildren(NodeId, Vec<NodeId>),
    Remove(NodeId),
}

fn aria_role(role: Role) -> Option<&'static str> {
    Some(match role {
        Role::Button => "button",
        Role::TextInput | Role::PasswordInput | Role::MultilineTextInput => "textbox",
        Role::CheckBox => "checkbox",
        Role::Switch => "switch",
        Role::RadioButton => "radio",
        Role::ComboBox => "combobox",
        Role::ListBoxOption => "option",
        Role::Slider => "slider",
        Role::SpinButton => "spinbutton",
        Role::Group => "group",
        Role::Region => "region",
        Role::Dialog => "dialog",
        Role::AlertDialog => "alertdialog",
        Role::Alert => "alert",
        Role::Status => "status",
        Role::Tooltip => "tooltip",
        Role::Menu => "menu",
        Role::MenuBar => "menubar",
        Role::MenuItem => "menuitem",
        Role::Tab => "tab",
        Role::TabList => "tablist",
        Role::TabPanel => "tabpanel",
        Role::Tree => "tree",
        Role::TreeItem => "treeitem",
        Role::Link => "link",
        Role::Navigation => "navigation",
        Role::Toolbar => "toolbar",
        Role::Image => "img",
        Role::Table => "table",
        Role::Row => "row",
        Role::ColumnHeader => "columnheader",
        Role::Cell => "cell",
        Role::List => "list",
        Role::ListItem => "listitem",
        Role::ProgressIndicator => "progressbar",
        Role::Article => "article",
        Role::Figure => "figure",
        // `Label` is plain text and the window is the canvas itself.
        _ => return None,
    })
}

/// Roles a screen reader reads by their content. Live regions announce only content changes,
/// never a changed `aria-label`.
fn reads_content(role: Role) -> bool {
    matches!(
        role,
        Role::Label | Role::Alert | Role::Status | Role::Tooltip | Role::Cell | Role::ListItem
    )
}

/// Values come from `f32`; without rounding, 0.54 would be read as 0.5400000214576721.
fn number(value: f64) -> String {
    ((value * 1e4).round() / 1e4).to_string()
}

/// The element for one accessibility node.
pub(super) fn element(node: &Node) -> Element {
    let role = node.role();
    let mut out = Element {
        children: node.children().to_vec(),
        ..Element::default()
    };
    let mut set = |name, value: Option<String>| {
        out.attrs.extend(value.map(|v| (name, v)));
    };
    let flag = |on: bool| on.then(|| "true".to_string());

    set("role", aria_role(role).map(Into::into));
    let label = node.label().filter(|l| !l.is_empty()).unwrap_or_default();
    let as_content = reads_content(role) && node.children().is_empty();
    set(
        "aria-label",
        (!as_content && !label.is_empty()).then(|| label.to_string()),
    );
    set("aria-description", node.description().map(Into::into));
    set("aria-disabled", flag(node.is_disabled()));
    set("aria-readonly", flag(node.is_read_only()));
    set("aria-expanded", node.is_expanded().map(|v| v.to_string()));
    let on = node.toggled().map(|t| t == Toggled::True);
    match role {
        Role::RadioButton => {
            set(
                "aria-checked",
                node.is_selected().or(on).map(|v| v.to_string()),
            );
        }
        Role::Button => {
            set("aria-pressed", on.map(|v| v.to_string()));
            set("aria-selected", node.is_selected().map(|v| v.to_string()));
        }
        _ => {
            set("aria-checked", on.map(|v| v.to_string()));
            set("aria-selected", node.is_selected().map(|v| v.to_string()));
        }
    }
    set("aria-invalid", flag(node.invalid() == Some(Invalid::True)));
    set(
        "aria-current",
        flag(node.aria_current() == Some(AriaCurrent::True)),
    );
    set("aria-modal", flag(node.is_modal()));
    set("aria-multiline", flag(role == Role::MultilineTextInput));
    set(
        "aria-live",
        (node.live() == Some(Live::Polite)).then(|| "polite".into()),
    );
    set(
        "aria-sort",
        node.sort_direction().map(|s| match s {
            SortDirection::Ascending => "ascending".into(),
            SortDirection::Descending => "descending".into(),
            SortDirection::Other => "other".into(),
        }),
    );
    set("aria-valuenow", node.numeric_value().map(number));
    set("aria-valuemin", node.min_numeric_value().map(number));
    set("aria-valuemax", node.max_numeric_value().map(number));
    // Focusable by assistive technology and scripts; Tab stays with the engine.
    set(
        "tabindex",
        node.supports_action(Action::Focus).then(|| "-1".into()),
    );

    let value = node.value().unwrap_or_default();
    if as_content {
        out.text = [label, value]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
    } else if node.numeric_value().is_some() {
        out.attrs
            .extend((!value.is_empty()).then(|| ("aria-valuetext", value.to_string())));
    } else if node.children().is_empty() {
        // The content of a text box or combo box is its value.
        out.text = value.to_string();
    }
    out
}

/// The tree as last written to the DOM.
#[derive(Default)]
pub(super) struct Mirror {
    elements: HashMap<NodeId, Element>,
}

impl Mirror {
    /// Changes that turn the last tree into `update`. An unchanged tree gives none.
    pub(super) fn update(&mut self, update: &TreeUpdate) -> Vec<Op> {
        let next: HashMap<NodeId, Element> = update
            .nodes
            .iter()
            .map(|(id, node)| {
                let element = if *id == ROOT {
                    Element {
                        children: node.children().to_vec(),
                        ..Element::default()
                    }
                } else {
                    element(node)
                };
                (*id, element)
            })
            .collect();
        let mut ops = Vec::new();
        // Tree order, so the list is the same for the same change.
        let ids = || update.nodes.iter().map(|(id, _)| *id);
        ops.extend(
            ids()
                .filter(|id| *id != ROOT && !self.elements.contains_key(id))
                .map(Op::Create),
        );
        let blank = Element::default();
        for id in ids() {
            let (old, new) = (self.elements.get(&id).unwrap_or(&blank), &next[&id]);
            for (name, value) in &new.attrs {
                if old.attrs.get(name) != Some(value) {
                    ops.push(Op::SetAttr(id, name, value.clone()));
                }
            }
            let gone = old
                .attrs
                .keys()
                .filter(|name| !new.attrs.contains_key(*name));
            ops.extend(gone.map(|name| Op::RemoveAttr(id, name)));
            if old.text != new.text {
                ops.push(Op::SetText(id, new.text.clone()));
            }
        }
        // After texts: setting text drops the children an element had before.
        for id in ids() {
            let (old, new) = (self.elements.get(&id).unwrap_or(&blank), &next[&id]);
            if old.children != new.children {
                ops.push(Op::SetChildren(id, new.children.clone()));
            }
        }
        let mut removed: Vec<NodeId> = self
            .elements
            .keys()
            .filter(|id| !next.contains_key(id))
            .copied()
            .collect();
        removed.sort_unstable_by_key(|id| id.0);
        ops.extend(removed.into_iter().map(Op::Remove));
        self.elements = next;
        ops
    }

    /// The element written for `id`, if it is in the tree.
    #[cfg(target_arch = "wasm32")]
    pub(super) fn get(&self, id: NodeId) -> Option<&Element> {
        self.elements.get(&id)
    }
}

#[cfg(test)]
mod tests {
    use super::super::access_tree::build_tree;
    use super::*;
    use crate::element::{AccessRole, Accessible, Action as Click, UiArena, div};

    fn arena(controls: Vec<(u64, Accessible)>) -> UiArena {
        let mut arena = UiArena::default();
        let nodes: Vec<_> = controls
            .into_iter()
            .map(|(id, info)| {
                div()
                    .on_click(Click::from_id(id))
                    .accessible(info)
                    .build(&mut arena)
            })
            .collect();
        let root = div().children(nodes).build(&mut arena);
        arena.root_node = Some(root);
        arena
    }

    fn one(info: Accessible) -> Element {
        let update = build_tree(&arena(vec![(1, info)]), "T");
        element(&update.nodes[1].1)
    }

    fn attrs(e: &Element) -> Vec<(&str, &str)> {
        e.attrs.iter().map(|(k, v)| (*k, v.as_str())).collect()
    }

    #[test]
    fn controls_become_aria_elements() {
        let button = one(Accessible::new(AccessRole::Button, "Save").disabled(true));
        assert_eq!(
            attrs(&button),
            [
                ("aria-disabled", "true"),
                ("aria-label", "Save"),
                ("role", "button")
            ]
        );
        let password = one(Accessible::new(AccessRole::TextInput, "Password").password(true));
        assert_eq!(
            attrs(&password),
            [
                ("aria-label", "Password"),
                ("role", "textbox"),
                ("tabindex", "-1")
            ]
        );
        let fixed = one(Accessible::new(AccessRole::TextInput, "Id").read_only(true));
        assert!(attrs(&fixed).contains(&("aria-readonly", "true")));
        let field = one(Accessible::new(AccessRole::MultilineTextInput, "Bio")
            .value("hi")
            .invalid(true));
        assert_eq!(field.text, "hi");
        assert_eq!(
            attrs(&field),
            [
                ("aria-invalid", "true"),
                ("aria-label", "Bio"),
                ("aria-multiline", "true"),
                ("role", "textbox"),
                ("tabindex", "-1")
            ]
        );
        let slider = one(Accessible::new(AccessRole::Slider, "Volume")
            .value("50%")
            .numeric_range(50.0, 0.0, 100.0));
        for (name, value) in [
            ("aria-valuenow", "50"),
            ("aria-valuemin", "0"),
            ("aria-valuemax", "100"),
            ("aria-valuetext", "50%"),
        ] {
            assert_eq!(slider.attrs.get(name).map(String::as_str), Some(value));
        }
        assert_eq!(slider.text, "");
        assert_eq!(number(f64::from(0.54_f32)), "0.54");
    }

    #[test]
    fn state_uses_the_attribute_each_role_allows() {
        let state = |info: Accessible, name: &str| one(info).attrs.get(name).cloned();
        let on = |role| Accessible::new(role, "x").checked(true);
        assert_eq!(
            state(on(AccessRole::CheckBox), "aria-checked").as_deref(),
            Some("true")
        );
        assert_eq!(
            state(on(AccessRole::Button), "aria-pressed").as_deref(),
            Some("true")
        );
        assert_eq!(state(on(AccessRole::Button), "aria-checked"), None);
        let radio = Accessible::new(AccessRole::RadioButton, "x").selected(false);
        assert_eq!(state(radio, "aria-checked").as_deref(), Some("false"));
        let tab = Accessible::new(AccessRole::Tab, "x").selected(true);
        assert_eq!(state(tab, "aria-selected").as_deref(), Some("true"));
    }

    #[test]
    fn announcements_are_content_so_that_changes_are_read() {
        let toast = one(Accessible::new(AccessRole::Status, "Saved").live(true));
        assert_eq!(toast.text, "Saved");
        assert_eq!(attrs(&toast), [("aria-live", "polite"), ("role", "status")]);
        let label = one(Accessible::new(AccessRole::Label, "Email"));
        assert_eq!(
            (label.text.as_str(), label.attrs.get("role")),
            ("Email", None)
        );
    }

    #[test]
    fn only_changes_are_written() {
        let button = |label: &str| Accessible::new(AccessRole::Button, label);
        let (one, two, three) = (NodeId(1), NodeId(2), NodeId(3));
        let mut mirror = Mirror::default();
        let mut step = |controls| mirror.update(&build_tree(&arena(controls), "T"));

        let first = step(vec![(1, button("Save")), (2, button("Quit"))]);
        assert_eq!(first[..2], [Op::Create(one), Op::Create(two)]);
        assert_eq!(first.last(), Some(&Op::SetChildren(ROOT, vec![one, two])));
        assert_eq!(step(vec![(1, button("Save")), (2, button("Quit"))]), []);

        let renamed = step(vec![
            (1, button("Saving").disabled(true)),
            (2, button("Quit")),
        ]);
        assert_eq!(
            renamed,
            [
                Op::SetAttr(one, "aria-disabled", "true".into()),
                Op::SetAttr(one, "aria-label", "Saving".into()),
                Op::RemoveAttr(one, "tabindex"),
            ]
        );
        // Ids come from actions, so a control keeps its element when others move around it.
        let moved = step(vec![
            (3, button("New")),
            (1, button("Saving").disabled(true)),
        ]);
        assert_eq!(moved[0], Op::Create(three));
        assert_eq!(
            moved[moved.len() - 2..],
            [Op::SetChildren(ROOT, vec![three, one]), Op::Remove(two)]
        );
        assert!(
            !moved
                .iter()
                .any(|op| matches!(op, Op::SetAttr(id, ..) if *id == one))
        );
    }
}
