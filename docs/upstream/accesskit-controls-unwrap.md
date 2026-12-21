# Draft issue for AccessKit (not filed; the user decides)

**Repository:** https://github.com/AccessKit/accesskit
**Title:** `NodeRef::controls()` panics when a `controls` target isn't in the tree (crashes the app under a screen reader)

---

### Summary

`accesskit_consumer::NodeRef::controls()` unwraps the lookup of every target:

```rust
// accesskit_consumer/src/node.rs (main, 0e67cb5; also 0.39.3)
pub fn controls(&self) -> impl DoubleEndedIterator<Item = NodeRef<'a>> + use<'a> {
    ...
    data.controls()
        .iter()
        .map(move |control_id| state.node_by_id(id.with_same_tree(*control_id)).unwrap())
}
```

If a tree update contains a node whose `controls` names a node that isn't in the tree, the process panics. The panic happens in the platform adapter, on the UI thread, while a screen reader or another UIA client is attached.

`active_descendant()` handles the same situation gracefully: it uses `and_then`, and a missing target becomes `None`.

### How we hit it

We were building an editable combobox on egui 0.38 with `accesskit_windows` 0.35.3:
- While its popup is open, the input sets `controls` to the listbox.
- On the frame the popup opens, egui runs an invisible sizing pass for the new `Area`, and exposes no node for the listbox in that frame.
- For that one frame, `controls` names a missing node.

With no UIA client nothing happens. With one attached (our UIA probe, and presumably Narrator or NVDA), `adapters/windows/src/node.rs` diffs old and new `controls()` when `ControllerFor` is listened to, and the app panics:

```
thread 'main' panicked at accesskit_consumer-0.39.3/src/node.rs:999:85:
called `Option::unwrap()` on a `None` value
```

We fixed our side: we no longer point at a node that isn't in the same frame's tree. But a one-frame inconsistency in app code taking down the whole app only when assistive technology is running seems harsh, and it is very hard for app developers to notice in testing.

### Suggestion

Filter missing targets in `controls()` the way `active_descendant()` does:

```rust
.filter_map(move |control_id| state.node_by_id(id.with_same_tree(*control_id)))
```

A debug assertion or a log line could still flag the inconsistency in development. Other explicit relation accessors may deserve the same treatment; `labelled_by`'s explicit iterator also resolves ids.

### Versions
- accesskit_consumer 0.39.3, accesskit_windows 0.35.3 (via egui/eframe 0.38.1); still present on main at 0e67cb5
- Windows 11

---

*Before filing:* reproduce on AccessKit's own example (a node with `controls` pointing at a removed node, plus a UIA client listening to `ControllerFor`), so the report doesn't depend on egui. Our record: `docs/changes/0014-valid-tree-every-frame.md`.
