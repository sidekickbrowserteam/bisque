//! What TalkBack gets of a page with a modal dialog. AccessKit tells Android nothing of `modal`, so TalkBack would go on
//! reading what is behind it.

use std::collections::HashMap;

use egui::accesskit::{NodeId, TreeUpdate};
use egui::{Context, WidgetRect};

/// Hides what is in the layers below the modal one. `update` is a whole tree, as egui always gives.
pub(crate) fn hide_what_is_behind(ctx: &Context, update: &mut TreeUpdate) {
    if ctx.memory(|m| m.top_modal_layer().is_none()) {
        return;
    }
    // Each widget is in a layer, which is either to be used now or behind.
    let mut behind = HashMap::new();
    for (layer, ids) in ctx.viewport(|v| v.prev_pass.widgets.layers().map(|(layer, w)| (*layer, ids(w))).collect::<Vec<_>>()) {
        let is_behind = !ctx.memory(|m| m.allows_interaction(layer));
        behind.extend(ids.into_iter().map(|id| (id, is_behind)));
    }
    let places: HashMap<NodeId, usize> = update.nodes.iter().enumerate().map(|(i, (id, _))| (*id, i)).collect();
    let Some(root) = update.tree.as_ref().map(|t| t.root) else { return };
    // What isn't a widget, a part of a text for example, is where its parent is.
    let (mut order, mut open) = (Vec::new(), vec![(root, true)]);
    while let Some((id, parent)) = open.pop() {
        let Some(&i) = places.get(&id) else { continue };
        let node = &update.nodes[i].1;
        let own = *behind.entry(id).or_insert(parent && !node.is_modal());
        order.push(i);
        open.extend(node.children().iter().map(|c| (*c, own)));
    }
    // Hidden goes for everything inside, so what holds something that stays has to stay. Parents are before their
    // children: from the end, each finds its own decided.
    for &i in order.iter().rev() {
        let (id, node) = &update.nodes[i];
        if node.children().iter().any(|c| behind.get(c) == Some(&false)) {
            behind.insert(*id, false);
        }
    }
    for (id, node) in &mut update.nodes {
        if behind.get(id) == Some(&true) && *id != update.focus {
            node.set_hidden();
        }
    }
}

fn ids(widgets: &[WidgetRect]) -> Vec<NodeId> {
    widgets.iter().map(|w| w.id.accesskit_id()).collect()
}
