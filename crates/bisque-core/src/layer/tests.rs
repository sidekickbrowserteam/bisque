//! Layer stack tests. "Radix": `primitives/packages/react/dismissable-layer/src/dismissable-layer.test.tsx`;
//! "RA": `react-spectrum/packages/react-aria/test/overlays/useOverlay.test.js`. Cases about DOM
//! plumbing (refs, shadow DOM, iOS click listeners, IME composition) have no counterpart here.

use super::*;

fn stack(layers: &[(u32, Option<u32>, LayerConfig)]) -> LayerStack<u32> {
    let mut s = LayerStack::new();
    for &(id, parent, config) in layers {
        s.push(id, parent, config);
    }
    s
}

const MODAL_POPUP: LayerConfig = LayerConfig { modal: true, ..LayerConfig::POPUP };

// --- Radix -------------------------------------------------------------------------------------

#[test]
fn radix_dismisses_on_an_outside_press_but_not_inside() {
    let s = stack(&[(1, None, LayerConfig::POPUP)]);
    assert_eq!(s.press(None).dismiss, [1]);
    assert_eq!(s.press(Some(1)).dismiss, Vec::<u32>::new());
}

#[test]
fn radix_dismisses_on_focus_outside_but_not_inside() {
    let s = stack(&[(1, None, LayerConfig::POPUP)]);
    assert_eq!(s.focus_moved(None), [1]);
    assert!(s.focus_moved(Some(1)).is_empty());
}

#[test]
fn radix_a_branch_counts_as_inside() {
    // 'does not dismiss when interacting with a branch': the caller reports the trigger as the layer.
    let s = stack(&[(1, None, LayerConfig::POPUP)]);
    let trigger_hit = Some(1);
    assert!(s.press(trigger_hit).dismiss.is_empty());
}

#[test]
fn radix_touch_defers_mouse_and_pen_do_not() {
    // 'defers touch pointer down outside dismissal until click', 'dismisses immediately on
    // non-primary mouse/pen pointer down outside'
    assert!(!dismiss_on_press(PointerType::Touch));
    assert!(dismiss_on_press(PointerType::Mouse));
    assert!(dismiss_on_press(PointerType::Pen));
}

#[test]
fn radix_a_modal_child_dismisses_alone() {
    // 'does not dismiss a deferred parent when a child layer dismisses first' and the touch
    // variant (#3461): both disable outside pointer events; only the child gets the press.
    let s = stack(&[(1, None, MODAL_POPUP), (2, None, MODAL_POPUP)]);
    assert_eq!(s.press(None).dismiss, [2]);
}

#[test]
fn radix_nested_layer_in_a_modal_parent_is_interactive() {
    // 'enables pointer events on the nested layer when both mount in the same update / in a portal'
    let s = stack(&[(1, None, MODAL_POPUP), (2, Some(1), LayerConfig::POPUP)]);
    assert!(s.is_interactive(Some(2)) && s.is_interactive(Some(1)));
    assert!(!s.is_interactive(None));
}

#[test]
fn radix_a_modal_nested_layer_disables_its_parent() {
    // 'disables pointer events on the parent when the nested layer also disables them'
    let s = stack(&[(1, None, MODAL_POPUP), (2, Some(1), MODAL_POPUP)]);
    assert!(!s.is_interactive(Some(1)));
    assert!(s.press(Some(1)).blocked);
}

#[test]
fn radix_escape_dismisses_the_nested_layer_first() {
    let s = stack(&[(1, None, LayerConfig::POPUP), (2, Some(1), LayerConfig::POPUP)]);
    assert_eq!(s.escape(), Some(2));
}

#[test]
fn radix_focus_moving_into_the_parent_dismisses_the_nested_layer() {
    let s = stack(&[(1, None, LayerConfig::POPUP), (2, Some(1), LayerConfig::POPUP)]);
    assert_eq!(s.focus_moved(Some(1)), [2]);
    assert_eq!(s.focus_moved(None), [2, 1], "outside all layers: both, top first");
}

// --- React Aria useOverlay ----------------------------------------------------------------------

#[test]
fn ra_outside_press_respects_is_dismissable() {
    let s = stack(&[(1, None, LayerConfig { outside_press: false, ..LayerConfig::POPUP })]);
    assert!(s.press(None).dismiss.is_empty());
}

#[test]
fn ra_escape_still_hides_when_not_dismissable_by_press() {
    let s = stack(&[(1, None, LayerConfig { outside_press: false, ..LayerConfig::POPUP })]);
    assert_eq!(s.escape(), Some(1));
}

#[test]
fn ra_only_the_top_most_overlay_hides_when_they_are_modal() {
    // 'should only hide the top-most overlay' (React Aria overlays are modal)
    let mut s = stack(&[(1, None, LayerConfig::DIALOG), (2, None, LayerConfig::DIALOG)]);
    assert_eq!(s.press(None).dismiss, [2]);
    s.remove(2);
    assert_eq!(s.press(None).dismiss, [1]);
}

// --- tree, modality, stack upkeep -----------------------------------------------------------------

#[test]
fn a_press_in_a_submenu_keeps_its_parent_open() {
    let s = stack(&[(1, None, LayerConfig::POPUP), (2, Some(1), LayerConfig::POPUP), (3, Some(2), LayerConfig::POPUP)]);
    assert!(s.press(Some(3)).dismiss.is_empty());
    assert_eq!(s.press(Some(1)).dismiss, [3, 2], "pressing the root menu closes the submenus");
}

#[test]
fn unrelated_non_modal_popups_both_close() {
    // Differs from React Aria (top-most only); matches Radix and Floating UI.
    let s = stack(&[(1, None, LayerConfig::POPUP), (2, None, LayerConfig::POPUP)]);
    assert_eq!(s.press(None).dismiss, [2, 1]);
    assert_eq!(s.press(Some(1)).dismiss, [2]);
}

#[test]
fn a_press_below_a_modal_is_blocked_and_closes_the_modal_if_it_allows() {
    let s = stack(&[(1, None, LayerConfig::POPUP), (2, None, LayerConfig::DIALOG)]);
    let out = s.press(None);
    assert!(out.blocked);
    assert_eq!(out.dismiss, [2], "backdrop press closes the dialog, not the popup under it");
    assert!(s.press(Some(1)).blocked, "the popup under the dialog is inert too");
    assert!(!s.press(Some(2)).blocked);
}

#[test]
fn apg_alert_dialog_closes_on_escape_but_not_on_outside_press() {
    // APG alertdialog uses the modal dialog's keys; Radix AlertDialog prevents only outside
    // interaction; React Spectrum keeps keyboard dismiss on.
    let s = stack(&[(1, None, LayerConfig::ALERT_DIALOG)]);
    assert_eq!(s.escape(), Some(1));
    let out = s.press(None);
    assert!(out.dismiss.is_empty() && out.blocked);
}

#[test]
fn escape_does_not_fall_through_to_lower_layers() {
    let must_answer = LayerConfig { escape: false, ..LayerConfig::ALERT_DIALOG };
    let s = stack(&[(1, None, LayerConfig::POPUP), (2, None, must_answer)]);
    assert_eq!(s.escape(), None);
    assert_eq!(LayerStack::<u32>::new().escape(), None);
}

#[test]
fn tooltips_ignore_presses_and_focus() {
    let s = stack(&[(1, None, LayerConfig::TOOLTIP)]);
    assert!(s.press(None).dismiss.is_empty());
    assert!(s.focus_moved(None).is_empty());
    assert_eq!(s.escape(), Some(1));
}

#[test]
fn remove_takes_descendants_top_first() {
    let mut s = stack(&[(1, None, LayerConfig::POPUP), (2, Some(1), LayerConfig::POPUP), (3, None, LayerConfig::POPUP), (4, Some(2), LayerConfig::POPUP)]);
    assert_eq!(s.remove(1), [4, 2, 1]);
    assert_eq!(s.ids().collect::<Vec<_>>(), [3]);
    assert!(s.remove(99).is_empty());
}

#[test]
fn reopening_keeps_the_place_and_updates_the_config() {
    let mut s = stack(&[(1, None, LayerConfig::POPUP), (2, None, LayerConfig::POPUP)]);
    s.push(1, None, LayerConfig::DIALOG);
    assert_eq!(s.ids().collect::<Vec<_>>(), [1, 2]);
    assert_eq!(s.top(), Some(2));
    assert!(!s.is_interactive(None));
}

mod props {
    use super::*;
    use proptest::prelude::*;

    fn config() -> impl Strategy<Value = LayerConfig> {
        (any::<bool>(), any::<bool>(), any::<bool>(), any::<bool>()).prop_map(|(modal, escape, outside_press, focus_outside)| LayerConfig {
            modal,
            escape,
            outside_press,
            focus_outside,
        })
    }

    proptest! {
        /// An outside press never closes the layer it landed in or any ancestor of it, never
        /// reaches below the highest modal layer, lists top first, and `remove` leaves no orphans.
        #[test]
        fn press_and_remove_invariants(
            layers in prop::collection::vec((prop::option::of(0..8u32), config()), 0..8),
            hit in prop::option::of(0..8u32),
            remove in 0..8u32,
        ) {
            let mut s = LayerStack::new();
            for (i, (parent, config)) in layers.iter().enumerate() {
                let parent = parent.filter(|p| (*p as usize) < i);
                s.push(i as u32, parent, *config);
            }
            let hit = hit.filter(|h| s.contains(*h));
            let out = s.press(hit);
            let order: Vec<u32> = s.ids().collect();
            let modal = order.iter().rposition(|&id| layers[id as usize].1.modal);
            for id in &out.dismiss {
                prop_assert!(hit.is_none_or(|h| !s.is_self_or_ancestor(*id, h)));
                let at = order.iter().position(|x| x == id).unwrap();
                prop_assert!(modal.is_none_or(|m| at >= m));
            }
            let positions: Vec<usize> = out.dismiss.iter().map(|id| order.iter().position(|x| x == id).unwrap()).collect();
            prop_assert!(positions.windows(2).all(|w| w[0] > w[1]), "top first");

            s.remove(remove);
            for id in s.ids() {
                let parent = s.layers.iter().find(|l| l.id == id).unwrap().parent;
                prop_assert!(parent.is_none_or(|p| s.contains(p)), "orphan {id}");
            }
        }
    }
}
