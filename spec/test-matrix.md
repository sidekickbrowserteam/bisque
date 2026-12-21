# Test matrix

Each requirement is linked to its source and to the test that proves it. When a component lands,
its rows go here, and a row is "done" only when the named test exists and passes. Sources:

- **WCAG**: WCAG 2.2 success criteria.
- **APG**: WAI-ARIA Authoring Practices.
- **RA**: React Aria (`usePress`, `useComboBox`, `FocusScope`, ...).
- **Radix** / **Base UI** / **FUI** (Floating UI).
- **Plat**: platform convention (Windows / macOS / GTK).
- **egui**: a hazard specific to egui (immediate mode, multi-pass, ids, input model).

Files: `bp` = `bisque-ui/tests/battle_press.rs`, `bc` = `bisque-ui/tests/battle_combobox.rs`,
`st` = `bisque-ui/tests/stress.rs`, `fz` = `bisque-core/tests/fuzz.rs`, `cb` =
`bisque-ui/tests/combobox.rs`, `pr` = `bisque-ui/tests/press.rs`, and unit tests in `bisque-core/src`.

## Press (Button, Checkbox, options)

| ID | Requirement | Source | Test |
|---|---|---|---|
| P1 | Activation is on release; releasing outside cancels | WCAG 2.5.2 | bp `wcag_2_5_2_releasing_outside_cancels` |
| P2 | Leaving and coming back while held still activates | RA usePress | bp `usepress_leaving_and_coming_back_still_activates` |
| P3 | Down outside, up inside does nothing | WCAG 2.5.2 | bp `wcag_2_5_2_down_outside_then_release_inside_does_nothing` |
| P4 | Only the primary button activates | Plat | bp `only_the_primary_button_activates` |
| P5 | Double click = two presses; N fast clicks = N presses, also several per frame | Plat, egui | bp `a_double_click_is_two_presses`, st `two_hundred_fast_clicks…`, `ten_clicks_inside_one_slow_frame…` |
| P6 | Pointer leaving the window cancels | RA | bp `pointer_leaving_the_window_cancels` |
| P7 | Held Space/Enter activates once, on release, whatever the auto-repeat | APG, RA | bp `holding_space_activates_once_on_release`, st `holding_space…`, `holding_enter…` |
| P8 | A modifier pressed mid-press doesn't leave it stuck | egui | bp `a_modifier_pressed_during_a_key_press…` |
| P9 | Ctrl/Cmd/Alt+Space/Enter are shortcuts, not presses | Plat | bp `command_shortcuts_do_not_activate` |
| P10 | Focus moving mid-press cancels; the next control ignores the stray release | RA | bp `moving_focus_mid_press…` |
| P11 | The window losing focus cancels key and pointer presses | Plat | bp `losing_window_focus_mid_key_press…`, `…mid_pointer_press…` |
| P12 | Keys a control doesn't use reach the app | egui | bp `keys_a_button_does_not_use_still_reach_the_app` |
| P13 | Disabled: no input, not in Tab order, reported disabled | WCAG 4.1.2 | bp `disabled_button_ignores_every_input…` |
| P14 | Multi-pass frames never double activate | egui | bp `multi_pass_frames_do_not_double_activate` |
| P15 | Same-label controls have separate identity and Tab stops | egui | bp `buttons_with_the_same_label_are_independent` |
| P16 | A popup on top takes the press | egui | bp `a_popup_on_top_takes_the_press` |
| P17 | Hit testing holds at 2× scale | Plat | bp `hit_testing_holds_at_2x_scale` |
| P18 | Focus ring only for keyboard focus; a click focuses without a ring | WCAG 2.4.7, RA | bp `wcag_2_4_7_focus_ring_follows_the_input_modality` |
| P19 | Accessible name matches the visible label | WCAG 2.5.3 | bp `wcag_2_5_3_accessible_names…` |
| P20 | Checkbox: Space toggles once, Enter goes to the app | APG | bp `checkbox_space_toggles_once…` |
| P21 | AT click toggles once per action, state reported | WCAG 4.1.2 | bp `checkbox_assistive_click…` |
| P22 | Hover doesn't flicker over the label text | egui | pr (record 0002) |
| P23 | Look on/off alternates, matches `is_pressed`, Start/End paired, for any input sequence | own | fz `press_events_stay_consistent` |
| P24 | At most one activation per gesture (AT click during a press replaces it) | own | fz `at_most_one_activation_per_gesture`, unit `virtual_click_during_a_pointer_press_replaces_it` |
| P25 | Blur + cancel release everything; nothing fires late | own | fz `blur_and_cancel_release_everything` |
| P26 | Random input storms: no panic, nothing stuck, tree stays valid | own | st `random_input_storm…` |

## Combobox

| ID | Requirement | Source | Test |
|---|---|---|---|
| C1 | APG keyboard table (Down/Up/Alt+Down/Alt+Up/Enter/Escape/PgUp/PgDn) | APG | cb, core `combobox::tests` |
| C2 | Home/End/Left/Right move the caret, drop the highlight | APG, RA | cb, bc `home_moves_the_caret_not_the_highlight` |
| C3 | Escape: close, then restore text; passes through when there's nothing to undo; focus stays | APG, Plat | cb, bc `escape_reaches_the_app_only…` |
| C4 | Enter on a closed list reaches the app (form submit) | APG | bc `enter_reaches_the_app_only_on_a_closed_list` |
| C5 | Tab / Shift+Tab choose the highlight and move on; no trap | WCAG 2.1.2, 2.4.3, RA | bc `tab_and_shift_tab_choose_and_move_on` |
| C6 | Ctrl+A then typing replaces the text | Plat | bc `select_all_then_typing_replaces_the_text` |
| C7 | Several characters in one frame | egui | bc `many_characters_in_one_frame…` |
| C8 | Outside click closes and restores | APG, RA | bc `clicking_outside_closes…` |
| C9 | Wheel / scrollbar inside the list keep it open; a scrollbar click isn't a choice | RA | bc `scrolling_the_list…` |
| C10 | Option press released outside chooses nothing | WCAG 2.5.2 | bc `wcag_2_5_2_option_press…` |
| C11 | Keyboard highlight scrolled into view (also when held down) | APG | bc `keyboard_highlight_is_scrolled_into_view`, st `holding_arrow_down…` |
| C12 | The list stays in the window on resize (flip, shrink) | FUI, Base UI | bc `the_list_stays_in_the_window…`, cb positioning |
| C13 | Disabled: skipped by Tab, reported disabled, AT Expand ignored | WCAG 4.1.2 | bc `disabled_combobox…` |
| C14 | Voice control (SetValue) types into the input | WCAG 2.5.3, 4.1.2 | bc `voice_control_set_value…` |
| C15 | The listbox is named | APG | bc `the_listbox_is_named…` |
| C16 | Enter confirming an IME composition doesn't choose | Plat (CJK) | bc `enter_that_confirms_an_ime_composition…` |
| C17 | Same-label comboboxes are independent | egui | bc `two_comboboxes_with_the_same_label…` |
| C18 | Highlight always visible+enabled and only when open; selections only enabled; text restored on blur | own | fz `combobox_invariants` |
| C19 | Held arrows / PgDn mashing stay in range, many repeats per frame all count | own | st `many_repeats_in_one_frame…`, `page_down_mashing…` |
| C20 | Fast typing keeps the list consistent; open/close spam settles | own | st `fast_typing…`, `opening_and_closing_spam…` |
| C21 | Active descendant exists even when scrolled out of the virtualized view | APG, RA | bc `scrolling_the_list…` (lint) |
| C22 | 10k items: frame < 8 ms with the list open, < 40 ms while typing | own | st `a_frame_with_an_open_ten_thousand…`, `typing_into…` |

## Positioning, typeahead, selection, layers, focus scopes (core)

| ID | Requirement | Source | Test |
|---|---|---|---|
| X1 | Floating UI middleware semantics (offset, flip, shift, size, arrow, hide) | FUI | `position::tests` |
| X2 | Inside the boundary whenever it fits; translation invariant; RTL mirror | own | `position::tests` properties, fz `positioning_*` |
| X3 | Typeahead: 1 s buffer, same letter cycles, wraps, skips disabled, accent folding | RA | `typeahead::tests` |
| X4 | Selection: toggle/replace, ranges from anchor, disabled never selected, disallow-empty | RA | `selection::tests` |
| X5 | Escape to the top layer only; outside press rules with modal blocking | Radix, FUI | `layer::tests` |
| X6 | Focus contain/restore/auto focus/tab out | RA FocusScope | `focus_scope::tests` |

## Lint (`bisque_test::assert_accessible`, run after every frame in the battle tests)

Interactive nodes have names (scrollbars excepted: ARIA doesn't require one), `controls` and
`active_descendant` point at existing nodes. Planned: minimum target size (WCAG 2.5.8).
