# 0066: Tree: controls in nodes, the reference tests

- **Date:** 2026-12-24
- **Phase:** 2, coverage plan step 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0066-*`

## What

Controls in a node (a button, a field to rename it) now work as in React Aria:

- They are Tab stops only while their node is current. Before, every button in every node was one.
- A press on one is not a press on the node, also when it is disabled. The node becomes current.
- Shift+Tab, Escape, and Enter that ends a field go back to that node, not to the selected one.
- When a control that has the focus goes, the tree takes the focus.
- `TreeRow::entered` says that the focus is on a control in the node.

New: `TreeNode::description`, `Tree::keep_on_escape`.

The ledger `spec/ported/tree.tsv`: 230 reference tests, none open.

## Why

- Coverage plan, step 2. The tree's tests had nodes with text only, so nobody noticed what a button in one did.

## How

- As the grid does for a cell: the node opens a scope for its controls, whose items are Tab stops while the tree or one of them has the focus. Tab has moved the focus on by the time a node is drawn, so the tree also counts as focused when it was a frame ago.
- A field isn't in that scope; egui's list of widgets says whether the focused one is in the node.

## Tested

- `tests/tree_cases.rs` (11); matrix TC1-6. Planted bugs: group `tree-cases` (7).
- Not tested with a real screen reader or touch screen.

## Learned

- 0065 gave every item a description, but a tree node had no way to be given one.

## Follow-ups

- Not built: dragging nodes, nodes that are links, named sections, a disabled node whose controls still work (React Spectrum's `disabledBehavior`), rows with cells (treegrid).
- A focused field that is scrolled out of view in `show_rows` gives the focus to the tree, as in the grid.

## References

- APG tree view; React Aria `Tree`; React Spectrum `TreeView`. Ledger in `spec/ported/`.
