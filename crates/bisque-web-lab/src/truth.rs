//! What egui says of its controls, before anything is changed for the browser: what `components.rs` compares with.

use std::cell::RefCell;

use egui::accesskit::{Action, Invalid, Node, NodeId, Toggled, TreeUpdate};
use serde_json::{json, Value};

thread_local! {
    static TREE: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Before the plugin that changes the tree.
pub struct Keep;

impl egui::Plugin for Keep {
    fn debug_name(&self) -> &'static str {
        "lab_truth"
    }

    fn output_hook(&mut self, _ctx: &egui::Context, output: &mut egui::FullOutput) {
        if let Some(update) = &output.platform_output.accesskit_update {
            keep(update);
        }
    }
}

fn keep(update: &TreeUpdate) {
    let find = |id: &NodeId| update.nodes.iter().find(|n| n.0 == *id).map(|n| &n.1);
    let nodes: Vec<Value> = update.nodes.iter().map(|(id, n)| about(*id, n, &find)).collect();
    TREE.set(json!({"focus": update.focus.0.to_string(), "nodes": nodes}).to_string());
}

pub fn tree() -> String {
    TREE.with_borrow(Clone::clone)
}

fn about<'a>(id: NodeId, n: &Node, find: &impl Fn(&NodeId) -> Option<&'a Node>) -> Value {
    let words = |ids: &[NodeId]| -> String { ids.iter().filter_map(find).filter_map(|n| n.label().or_else(|| n.value())).collect::<Vec<_>>().join(" ") };
    let toggled = n.toggled().map(|t| match t {
        Toggled::False => "false",
        Toggled::True => "true",
        Toggled::Mixed => "mixed",
    });
    json!({
        // Too long for a number in JavaScript.
        "id": id.0.to_string(),
        "children": n.children().iter().map(|c| c.0.to_string()).collect::<Vec<_>>(),
        "role": format!("{:?}", n.role()),
        "name": n.label().map_or_else(|| words(n.labelled_by()), str::to_owned),
        "value": n.value(),
        "description": n.description().map_or_else(|| words(n.described_by()), str::to_owned),
        "toggled": toggled,
        "selected": n.is_selected(),
        "expanded": n.is_expanded(),
        "disabled": n.is_disabled(),
        "readonly": n.is_read_only(),
        "required": n.is_required(),
        "invalid": n.invalid().is_some_and(|i| !matches!(i, Invalid::Grammar | Invalid::Spelling)),
        "multiselectable": n.is_multiselectable(),
        "busy": n.is_busy(),
        "modal": n.is_modal(),
        "hidden": n.is_hidden(),
        "now": n.numeric_value(),
        "min": n.min_numeric_value(),
        "max": n.max_numeric_value(),
        "level": n.level(),
        "place": n.position_in_set(),
        "focusable": n.supports_action(Action::Focus),
    })
}
