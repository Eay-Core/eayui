//! Hidden DOM tree for screen readers in web builds (#190).
//!
//! Follows the four rules in `docs/ARCHITECTURE.md` section 6 ("Web DOM Scope"). The elements are
//! fallback content inside the `<canvas>`: browsers expose it to assistive technology and never
//! draw it or hit-test it, so it needs no styling. Key events on an element bubble to the canvas,
//! so typing works the same whether the canvas or a mirrored control has focus.
//!
//! shortcut: fallback content has no position, so touch exploration on phones cannot find a
//! control by its place on screen (swiping through controls works); position the elements over
//! the canvas if that is needed.

use super::UserEvent;
use super::access_dom::{Element as Wanted, Mirror, Op};
use super::access_tree::{ROOT, build_tree};
use crate::element::{AccessRequest, UiArena};
use accesskit::NodeId;
use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Document, Event, HtmlElement};
use winit::event_loop::EventLoopProxy;

/// Attribute that carries the accessibility id of a mirrored control.
const ID_ATTR: &str = "data-eayui-id";

/// Runner-owned mirror of one canvas.
pub(super) struct WebAccess {
    doc: Document,
    canvas: HtmlElement,
    mirror: Mirror,
    elements: HashMap<NodeId, HtmlElement>,
    /// Focus last written to the DOM.
    focus: NodeId,
    /// Set while this code moves DOM focus, so the event is not taken for a user request.
    moving_focus: Rc<Cell<bool>>,
}

impl WebAccess {
    /// Attaches the mirror to `canvas` and forwards activation and focus to `proxy`.
    pub(super) fn install(canvas: HtmlElement, proxy: EventLoopProxy<UserEvent>) -> Option<Self> {
        let doc = web_sys::window()?.document()?;
        let root = new_element(&doc)?;
        canvas.append_child(&root).ok()?;
        let moving_focus = Rc::new(Cell::new(false));

        let forward = |request: AccessRequest, muted: Option<Rc<Cell<bool>>>| {
            let proxy = proxy.clone();
            Closure::<dyn FnMut(Event)>::new(move |ev: Event| {
                if muted.as_ref().is_some_and(|m| m.get()) {
                    return;
                }
                if let Some(id) = ev
                    .target()
                    .and_then(|t| t.dyn_into::<HtmlElement>().ok())
                    .and_then(id_of)
                {
                    let _ = proxy.send_event(UserEvent::WebAccess(id, request.clone()));
                }
            })
        };
        for (name, on_event) in [
            ("click", forward(AccessRequest::Click, None)),
            (
                "focusin",
                forward(AccessRequest::Focus, Some(moving_focus.clone())),
            ),
        ] {
            let _ = root.add_event_listener_with_callback(name, on_event.as_ref().unchecked_ref());
            on_event.forget();
        }
        Some(Self {
            doc,
            canvas,
            mirror: Mirror::default(),
            elements: HashMap::from([(ROOT, root)]),
            focus: ROOT,
            moving_focus,
        })
    }

    /// Brings the DOM in line with the frame in `arena`.
    pub(super) fn publish(&mut self, arena: &UiArena) {
        let update = build_tree(arena, "");
        for op in self.mirror.update(&update) {
            self.apply(op);
        }
        if update.focus != self.focus {
            self.focus = update.focus;
            // A focused text field keeps DOM focus on the input helper, which types into it.
            if arena.focused_auto_field().is_none() {
                self.move_focus();
            }
        }
    }

    /// What the mirror shows for the focused control.
    pub(super) fn focused(&self) -> Option<&Wanted> {
        self.mirror.get(self.focus).filter(|_| self.focus != ROOT)
    }

    fn move_focus(&self) {
        let target = match self.elements.get(&self.focus) {
            Some(el) if self.focus != ROOT => el,
            _ => &self.canvas,
        };
        self.moving_focus.set(true);
        let _ = target.focus();
        self.moving_focus.set(false);
    }

    fn apply(&mut self, op: Op) {
        match op {
            Op::Create(id) => {
                if let Some(el) = new_element(&self.doc) {
                    let _ = el.set_attribute(ID_ATTR, &id.0.to_string());
                    self.elements.insert(id, el);
                }
            }
            Op::SetAttr(id, name, value) => {
                if let Some(el) = self.elements.get(&id) {
                    let _ = el.set_attribute(name, &value);
                }
            }
            Op::RemoveAttr(id, name) => {
                if let Some(el) = self.elements.get(&id) {
                    let _ = el.remove_attribute(name);
                }
            }
            Op::SetText(id, text) => {
                if let Some(el) = self.elements.get(&id) {
                    el.set_text_content(Some(&text));
                }
            }
            Op::SetChildren(id, children) => {
                let Some(parent) = self.elements.get(&id) else {
                    return;
                };
                // Moving an element that holds focus drops the focus, so only touch what is
                // out of place.
                let mut next = parent.first_child();
                for child in children.iter().filter_map(|c| self.elements.get(c)) {
                    if next.as_ref().is_some_and(|n| n.is_same_node(Some(child))) {
                        next = child.next_sibling();
                    } else {
                        let _ = parent.insert_before(child, next.as_ref());
                    }
                }
            }
            Op::Remove(id) => {
                if let Some(el) = self.elements.remove(&id) {
                    el.remove();
                }
            }
        }
    }
}

fn new_element(doc: &Document) -> Option<HtmlElement> {
    doc.create_element("div").ok()?.dyn_into().ok()
}

fn id_of(el: HtmlElement) -> Option<NodeId> {
    el.get_attribute(ID_ATTR)?.parse().ok().map(NodeId)
}
