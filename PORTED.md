# Ported behavior and tests

Where each Bisque behavior and test comes from, so the suites can be re-synced with their sources.
Local copies of the source repos live in `../bisque-refs/` (shallow clones, Dec 2026).

| Bisque | Source | License |
|---|---|---|
| `bisque-core/src/press.rs` (machine + tests) | adobe/react-spectrum `packages/react-aria/src/interactions/usePress.ts` and its tests: press start/end/up order, cancel on release outside, re-press on re-enter, ignore key repeat, Space-only for checkboxes, virtual click | Apache-2.0 (see NOTICE) |
| `bisque-core/src/modality.rs` | react-spectrum `useFocusVisible.ts`: modality tracking, modifier/shortcut keys ignored, focus visible unless pointer | Apache-2.0 |
| `bisque-core/src/combobox.rs` + `combobox/tests.rs` | W3C APG combobox pattern keyboard table (list autocomplete); react-spectrum `useComboBox` / `useComboBoxState` and `ComboBox.test.js`: open on type, open-with-arrow shows all items, focus selected key on open, revert on Escape/blur, allowsCustomValue, shouldFocusWrap default false, select only on change | W3C document license; Apache-2.0 |
| `bisque-core/src/combobox.rs` Tab / Caret / Escape keys | react-spectrum `useComboBox.ts` (Tab, Escape, ArrowLeft/Right handlers) and `useComboBoxState.ts` (`commit`, `revert`) | Apache-2.0 |
| `spec/keyboard.md` | W3C APG patterns (`aria-practices/content/patterns/*`), React Aria where APG leaves a choice | W3C; Apache-2.0 |
| `bisque-core/src/position.rs` + `position/tests.rs` | floating-ui `packages/core/src` (`computePosition`, `computeCoordsFromPlacement`, `detectOverflow`, middleware `offset`/`flip`/`shift`+`limitShift`/`size`/`arrow`/`hide`), `packages/utils`; tests from `computeCoordsFromPlacement.test.ts`, `computePosition.test.ts`, and the visual `packages/dom/test/functional/*` scenarios as numbers. `Config::popup` from base-ui `useAnchorPositioning.ts` | MIT |
| `bisque-core/src/typeahead.rs` + tests | react-spectrum `useTypeSelect.ts`, `ListKeyboardDelegate.getKeyForSearch`; tests from react-aria-components `Select.test.js` (typeahead block) | Apache-2.0 |
| `bisque-core/src/selection.rs` + tests | react-stately `SelectionManager.ts` (+ `SelectionManager.test.js`), react-aria `useSelectableItem.ts` (`onSelect`), `useSelectableCollection.ts` (`navigateToKey`, Home/End, Ctrl+A, Escape); tests from react-aria-components `ListBox.test.js` | Apache-2.0 |
| `bisque-core/src/collection.rs` `Collection` | React Aria collections (keys, sections, `getKeyRange`) | Apache-2.0 |
| `bisque-core/src/layer.rs` + tests | radix-ui/primitives `dismissable-layer.tsx` (+ its tests); Floating UI tree semantics; react-aria `useOverlay.test.js` | MIT; Apache-2.0 |
| `bisque-core/src/focus_scope.rs` + tests | react-aria `focus/FocusScope.tsx` (containment, restore incl. tab-out walk, auto focus, FocusManager) and `test/focus/FocusScope.test.js` | Apache-2.0 |
| `bisque-core/src/navigation.rs` | APG listbox/menu keyboard rules; react-spectrum `ListKeyboardDelegate` (skip disabled, page up/down) | W3C; Apache-2.0 |
| `bisque-ui/tests/combobox.rs` | APG combobox ARIA requirements (role, `aria-expanded`, `aria-controls`, `aria-activedescendant`, `aria-haspopup=listbox`, `aria-autocomplete=list`); react-spectrum `ComboBox.test.js` interaction cases | W3C; Apache-2.0 |
| `bisque-core/src/hover.rs` (`HoverIntent`, safe area) + `hover/tests.rs` | mui/base-ui `utils/popups/interactions/safePolygon.ts` + `safePolygon.test.ts` (trough, opposite-side close, landed, slow-cursor and 40 ms intent rules, nested child); floating-ui `hooks/useHover.ts` + `test/unit/useHover.test.tsx` (open/close delay, `restMs` with tremor threshold, touch, `mouseOnly`, click-like opens not closed by hover); radix-ui `menu.tsx` pointer grace (siblings ignore hover while moving to a submenu) and `tooltip.tsx` (`getHull`, Andrew's monotone chain). **Deviation:** the safe area is the convex hull of a ±0.5 pt square at the exit point and the popup's corners (Base UI: a quadrilateral to the near edge), so every straight path into the popup is safe; the exit point is where the pointer crossed the trigger's edge between frames | MIT |
| `bisque-core/src/hover.rs` `DelayGroup` | floating-ui `components/FloatingDelayGroup.tsx` + `FloatingDelayGroup.test.tsx`; base-ui TooltipProvider (timeout 400 ms); react-aria tooltip warm-up/cool-down | MIT; Apache-2.0 |
| `bisque-core/src/announce.rs` | react-spectrum `live-announcer/LiveAnnouncer.tsx` (polite + assertive regions, 7 s clear, `clearAnnouncer`). AccessKit-specific: latest batch only, alternating no-break space so repeats are spoken, batch capped | Apache-2.0 |
| `bisque-ui/src/overlay.rs`, `host.rs` | radix-ui `dismissable-layer.tsx` (Escape to top, outside press, focus outside, trigger counted inside), `focus-scope.tsx`, `presence.tsx` (mounted while exiting); react-aria `FocusScope.tsx` (tab-out after the trigger, restore only if focus was inside), `useOverlay`/`useModal`; base-ui dialog/popover; APG dialog-modal and alertdialog. egui-specific: modal layer set last (it lags a frame), focus re-restore, `set_sublayer` for children | MIT; Apache-2.0; W3C |
| `bisque-ui/src/host.rs` live regions | react-spectrum `live-announcer/LiveAnnouncer.tsx` (two regions present before use) | Apache-2.0 |
| `bisque-ui/src/a11y.rs` | AccessKit `Node` API; WAI-ARIA properties as used by react-aria hooks | MIT/Apache-2.0 |
| `bisque-core/tests/battle_hover.rs`, `fuzz.rs`, `bisque-ui/tests/battle_*.rs`, `stress.rs` | Own tests; requirement sources per row in `spec/test-matrix.md` | — |
| `bisque-ui/tests/press.rs` | react-spectrum `usePress.test.js`, `useCheckbox` tests; APG button and checkbox keyboard rules | Apache-2.0; W3C |

Rules: keep this table current; when porting a test, name the source test in a comment.
