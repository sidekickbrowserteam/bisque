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
| PR1 | Activation is on release; releasing outside cancels | WCAG 2.5.2 | bp `wcag_2_5_2_releasing_outside_cancels` |
| PR2 | Leaving and coming back while held still activates | RA usePress | bp `usepress_leaving_and_coming_back_still_activates` |
| PR3 | Down outside, up inside does nothing | WCAG 2.5.2 | bp `wcag_2_5_2_down_outside_then_release_inside_does_nothing` |
| PR4 | Only the primary button activates | Plat | bp `only_the_primary_button_activates` |
| PR5 | Double click = two presses; N fast clicks = N presses, also several per frame | Plat, egui | bp `a_double_click_is_two_presses`, st `two_hundred_fast_clicks…`, `ten_clicks_inside_one_slow_frame…` |
| PR6 | Pointer leaving the window cancels | RA | bp `pointer_leaving_the_window_cancels` |
| PR7 | Held Space/Enter activates once, on release, whatever the auto-repeat | APG, RA | bp `holding_space_activates_once_on_release`, st `holding_space…`, `holding_enter…` |
| PR8 | A modifier pressed mid-press doesn't leave it stuck | egui | bp `a_modifier_pressed_during_a_key_press…` |
| PR9 | Ctrl/Cmd/Alt+Space/Enter are shortcuts, not presses | Plat | bp `command_shortcuts_do_not_activate` |
| PR10 | Focus moving mid-press cancels; the next control ignores the stray release | RA | bp `moving_focus_mid_press…` |
| PR11 | The window losing focus cancels key and pointer presses | Plat | bp `losing_window_focus_mid_key_press…`, `…mid_pointer_press…` |
| PR12 | Keys a control doesn't use reach the app | egui | bp `keys_a_button_does_not_use_still_reach_the_app` |
| PR13 | Disabled: no input, not in Tab order, reported disabled | WCAG 4.1.2 | bp `disabled_button_ignores_every_input…` |
| PR14 | Multi-pass frames never double activate | egui | bp `multi_pass_frames_do_not_double_activate` |
| PR15 | Same-label controls have separate identity and Tab stops | egui | bp `buttons_with_the_same_label_are_independent` |
| PR16 | A popup on top takes the press | egui | bp `a_popup_on_top_takes_the_press` |
| PR17 | Hit testing holds at 2× scale | Plat | bp `hit_testing_holds_at_2x_scale` |
| PR18 | Focus ring only for keyboard focus; a click focuses without a ring | WCAG 2.4.7, RA | bp `wcag_2_4_7_focus_ring_follows_the_input_modality` |
| PR19 | Accessible name matches the visible label | WCAG 2.5.3 | bp `wcag_2_5_3_accessible_names…` |
| PR20 | Checkbox: Space toggles once, Enter goes to the app | APG | bp `checkbox_space_toggles_once…` |
| PR21 | AT click toggles once per action, state reported | WCAG 4.1.2 | bp `checkbox_assistive_click…` |
| PR22 | Hover doesn't flicker over the label text | egui | pr (record 0002) |
| PR23 | Look on/off alternates, matches `is_pressed`, Start/End paired, for any input sequence | own | fz `press_events_stay_consistent` |
| PR24 | At most one activation per gesture (AT click during a press replaces it) | own | fz `at_most_one_activation_per_gesture`, unit `virtual_click_during_a_pointer_press_replaces_it` |
| PR25 | Blur + cancel release everything; nothing fires late | own | fz `blur_and_cancel_release_everything` |
| PR26 | Random input storms: no panic, nothing stuck, tree stays valid | own | st `random_input_storm…` |
| PR27 | A finger that scrolls the page presses nothing, though the control goes along with it; also in one slow frame, and on every page of the gallery | Pointer Events `pointercancel` | `touch_scroll.rs`, `a_finger_that_scrolls_presses_nothing_on_any_page`, `the_page_scrolls_by_finger_from_any_control` |
| PR28 | A shaky tap still presses; where nothing scrolls, a finger that moves within the control does too | egui, Plat | `touch_scroll.rs` |
| PR29 | In a browser, where eframe tells of the press before its finger: a finger outside closes a popup when it is lifted, one that scrolls begins no range, one that is held does (0145) | own | bp `in_a_browser_a_touch_outside_dismisses_on_the_tap_too`; `touch_scroll.rs`, `range_calendar.rs` |
| PR30 | A finger that the system takes away: a held stepper stops and asks for no more frames, a popup stays (0145) | Pointer Events `pointercancel` | `a_finger_that_is_cancelled_steps_no_more`, bp `in_a_browser_a_touch_outside_dismisses_on_the_tap_too` |

Planted bugs: group `touch-scroll` (6), group `touch-browser` (4).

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
| C22 | 10k items: frame < 8 ms with the list open, < 40 ms while typing | own | st `speed_a_frame_with_an_open_ten_thousand…`, `typing_into…` |

## Positioning, typeahead, selection, layers, focus scopes (core)

| ID | Requirement | Source | Test |
|---|---|---|---|
| X1 | Floating UI middleware semantics (offset, flip, shift, size, arrow, hide) | FUI | `position::tests` |
| X2 | Inside the boundary whenever it fits; translation invariant; RTL mirror | own | `position::tests` properties, fz `positioning_*` |
| X3 | Typeahead: 1 s buffer, same letter cycles, wraps, skips disabled, accent folding | RA | `typeahead::tests` |
| X4 | Selection: toggle/replace, ranges from anchor, disabled never selected, disallow-empty | RA | `selection::tests` |
| X5 | Escape to the top layer only; outside press rules with modal blocking | Radix, FUI | `layer::tests` |
| X6 | Focus contain/restore/auto focus/tab out | RA FocusScope | `focus_scope::tests` |

## Hover intent and announcer (core, step 4)

Files: `h` = `bisque-core/src/hover/tests.rs`, `bh` = `bisque-core/tests/battle_hover.rs`,
`an` = unit tests in `bisque-core/src/announce.rs`.

| ID | Requirement | Source | Test |
|---|---|---|---|
| H1 | Open/close delays fire exactly; leaving before the open delay cancels it; returning during the close delay keeps it | FUI useHover | h `delay_open_waits_exactly`, `leaving_before_the_open_delay…`, `delay_close…`, `coming_back…` |
| H2 | `rest`: opens once the pointer rests, jitter ignored; with a delay, whichever first | FUI | h `rest_*` |
| H3 | Touch opens at once; `mouse_only` ignores touch (tooltips) | FUI, Radix | h `touch_opens_at_once…` |
| H4 | Trough keeps it open, also standing still; leaving away from the popup closes at once | Base UI | h `base_ui_keeps_open…`, `base_ui_standing_still…`, `base_ui_closes_when_moving_away…`, bh `leaving_away…` |
| H5 | Inside the diagonal area stays open, just outside closes | Base UI | h `base_ui_stays_open_inside_the_diagonal…` |
| H6 | Standing still or moving slowly in the area closes (40 ms, 0.1 px/ms) | Base UI | h `base_ui_closes_after_the_intent_timeout`, `moving_slowly…`, bh `stopping_in_the_open_closes_soon` |
| H7 | A nested child open keeps the parent open | Base UI | h `base_ui_does_not_close_while_a_nested_child_is_open` |
| H8 | After landing, leaving the popup closes | Base UI | h `after_landing…` |
| H9 | Any straight move from the trigger into the popup never closes it (any geometry, frame rate 30–240 Hz, 0.3–4 px/ms) | own | bh `a_straight_move_into_the_popup_never_closes_it` (3000 cases; 100k checked once) |
| H10 | Diagonal move to a submenu across siblings: stays open, siblings don't take the highlight | Radix Menu | h `radix_diagonal…`, bh `diagonal_moves_to_a_submenu…` (4 frame rates × 3 speeds × 3 targets) |
| H11 | Moving down the menu instead closes the submenu | Radix | bh `moving_down_the_menu_instead…` |
| H12 | Hoverable, persistent tooltip content | WCAG 1.4.13 | h `wcag_1_4_13_hoverable…` |
| H13 | Dismissed (Escape) content doesn't return until the pointer leaves, also with `rest` | WCAG 1.4.13 | h `wcag_1_4_13_dismissed…` (2) |
| H14 | Opened by click/keyboard: hover doesn't close it | FUI | h `opened_by_click…` |
| H15 | Repaints without movement aren't slow movement; a 200 ms hitch while moving doesn't close | egui | h `frames_without_movement…`, `a_stalled_frame…` |
| H16 | A frame that jumps past the trigger's edge uses the crossing point | egui | h `a_frame_that_jumps_past_the_edge…` |
| H17 | Deadlines always in the future (no busy repaint loop), none when idle; effects alternate; settles closed when the pointer leaves | own | h `deadlines_are_cleared…`, bh `storms_keep_the_machine_sane` |
| H18 | Delay group: instant while warm, previous closes at once, at most one open; timeout window | FUI, Base UI, RA | h `floating_ui_*`, bh `a_delay_group…`, `sweeping_across_a_toolbar…` |
| H19 | Update cost < 2 µs (measured ~70 ns) | own | bh `speed_hover_updates_are_cheap` |
| H20 | A popup overlapping its trigger doesn't flicker (every side) | Floating UI #1910 | bh `floating_ui_a_popup_overlapping_its_trigger…` |
| H21 | The pointer leaving the window cancels a pending open | Floating UI | bh `floating_ui_the_pointer_leaving_the_window…` |
| A1 | Polite and assertive regions; cleared after 7 s | RA LiveAnnouncer | an `announces_into…`, `react_aria_clears…` |
| A2 | The same message twice is spoken twice (the name changes) | AccessKit | an `the_same_message_twice…` |
| A3 | Only the latest batch is shown: nothing read twice; same-frame messages together | AccessKit | an `a_later_message_replaces…`, `messages_in_one_frame…` |
| A4 | Floods bounded (last 3), 200k announcements < 500 ms | own | an `a_flood…`, bh `speed_announcing_is_cheap…` |
| A5 | Never stale text, revision bumps with every change, deadlines in the future | own | bh `the_announcer_stays_clean` |

## Overlay host, focus manager, announcer, AT actions (egui, step 5)

File: `bisque-ui/tests/battle_overlay.rs`. Every step runs the accessibility lint.

| ID | Requirement | Source | Test |
|---|---|---|---|
| O1 | Opening a dialog moves focus inside (first focusable, or `initial_focus`) | APG dialog, RA FocusScope | `apg_dialog_moves_focus_inside_on_open` |
| O2 | Tab and Shift+Tab wrap inside a modal dialog | APG, WCAG 2.1.2 | `apg_dialog_traps_tab_and_shift_tab` |
| O3 | Escape closes and returns focus to the trigger; so does a Close button | APG, WCAG 2.4.3 | `apg_escape_closes…`, `closing_with_a_button…` |
| O4 | Escape used by an overlay isn't seen by the app; with nothing open it is | Radix | `escape_is_not_leaked…` |
| O5 | Under a modal the page is inert; an outside press closes the dialog without activating the page | Radix Dialog | `a_click_on_the_page_below_a_modal…` |
| O6 | The page is interactive again the frame after close (egui's modal layer lags a frame) | egui | `the_page_is_interactive_again…` |
| O7 | Dialog node: role, name, modal, bounds | APG, WCAG 4.1.2 | `dialog_semantics_role_name_modal` |
| O8 | Alert dialog: an outside press doesn't close it (focus stays in), Escape does (APG keys, Radix, React Spectrum); "must answer" variant without Escape pulls focus back in | APG alertdialog | `apg_alert_dialog_ignores_outside_presses…`, `a_must_answer_alert_dialog…` |
| O9 | Escape closes only the top layer; focus goes back step by step | Radix DismissableLayer | `radix_escape_closes_only_the_top_layer` |
| O10 | A press in a child isn't outside its dialog; a press in the dialog closes only the child (and still activates) | Radix | `radix_a_press_in_a_child…`, `radix_a_press_in_the_dialog…` |
| O11 | A child stays drawn above its dialog when the dialog is raised | egui | `the_child_stays_above_its_dialog…` |
| O12 | Closing a dialog closes its children; focus restored once | Radix | `closing_the_dialog_closes_its_child…` |
| O13 | Focus returns to a trigger drawn after the dialog (Escape and app close) | egui | `focus_returns_to_a_trigger_drawn_after_the_dialog` |
| O14 | Escape goes to the top layer even when a lower one is drawn first | own | `escape_closes_the_top_layer_even_when…` |
| O15 | A combobox list in a dialog is part of it; Escape: list, then dialog | Radix, APG | `a_combobox_list_in_a_dialog_is_part_of_it` |
| O16 | Clicking the trigger of an open popover toggles it (no close + reopen) | Radix, RA useOverlayTrigger | `clicking_the_trigger…`, `clicking_a_trigger_fast…` |
| O17 | Tab out of a popover goes after its trigger, Shift+Tab before it; it closes | RA FocusScope | `react_aria_tab_out…`, `react_aria_shift_tab_out…` |
| O18 | Focus moved elsewhere (AT) closes a popover; focus stays | Radix | `focus_moved_elsewhere_by_assistive_technology…` |
| O19 | Outside click closes a popover and still activates its target | Radix | `an_outside_click_closes_the_popover…` |
| O20 | An overlay no longer shown is pruned; focus restored; no stale layer | own, egui | `an_overlay_whose_owner_stops_showing_it…` |
| O21 | Exit animation: inert, AT-hidden, not modal, then unmounted; reopen during exit | Radix Presence, Base UI | `radix_presence_an_exiting_dialog…`, `reopening_during_the_exit…` |
| O22 | Multi-pass frames: open, trap and close once | egui | `multi_pass_frames_open_trap_and_close_cleanly` |
| O23 | Stress: 200 open/close rounds; 40 random storms × 60 steps with invariants (stack = app state, no orphan child, focus kept in the dialog), page usable after | own | `open_close_spam…`, `random_storms_over_nested_overlays…` |
| O24 | 50 nested popovers < 8 ms per frame (measured 1.1 ms); 50 Escapes close one each | own | `speed_a_frame_with_fifty_nested_popovers_stays_fast` |
| A6 | Live regions exist (empty) before the first announcement | RA LiveAnnouncer | `react_aria_live_regions_exist…` |
| A7 | Through egui: a repeat changes the name; text clears after 7 s | AccessKit | `announcements_go_out_are_repeated…` |
| T1 | AT actions per node: counts, `SetValue` data, NaN ignored | AccessKit | `at_actions_are_read_per_node…` |
| HV1 | Hover opens after its delay with no input; egui is asked to wake at the deadline | FUI useHover | `hover_opens_after_its_delay…` |
| O25 | A dialog with nothing focusable takes focus itself; Tab stays on it | APG, Radix, RA | `apg_a_dialog_with_nothing_focusable…` |
| O26 | Assistive-technology focus and click on the page under a modal: pulled back in / dropped | ARIA `aria-modal`, `inert` | `aria_modal_screen_reader_focus…`, `aria_modal_screen_reader_click…` |
| O27 | An alert dialog's message is its description | APG alertdialog | `apg_alert_dialog_has_its_message…` |
| O28 | Restored focus shows the ring after keyboard use only | WCAG 2.4.7 | `wcag_2_4_7_restored_focus…` |
| O29 | Opening with the mouse also moves focus in; a mouse close restores | APG, Base UI | `opening_with_the_mouse…` |
| O30 | `initial_focus` picks the element | APG, Base UI | `apg_initial_focus…` |
| O31 | The Tab trap skips disabled widgets, also when wrapping | RA FocusScope | `react_aria_the_tab_trap_skips_disabled…` |
| O32 | A modal closed by an outside press returns focus to its trigger | Floating UI | `floating_ui_a_modal_closed_by_an_outside_press…` |
| O33 | A dialog opened from a popover item restores to the popover's trigger (restore chain) | RA FocusScope | `react_aria_a_dialog_opened_from_a_popover_item…` |
| O34 | Restore target removed while open: focus goes nowhere, no repaint loop, Tab restarts | RA | `react_aria_restore_target_removed_while_open` |
| O35 | The focused widget inside a dialog disappears: focus recovers inside | Radix, Base UI | `radix_when_the_focused_widget_inside…` |
| O36 | Restore target disabled while open: never focused | egui | `restore_target_disabled_while_open` |
| O37 | After an outside close, a reopened dialog restores normally | Ariakit | `ariakit_after_an_outside_close…` |
| O38 | AT actions (increment) on page widgets under a modal are dropped | ARIA `inert` | `aria_modal_screen_reader_actions_on_page_widgets_are_dropped` |
| O39 | The wheel doesn't scroll the page under a modal (but does without one) | Radix (scroll lock) | `radix_wheel_over_the_page_under_a_modal…` |
| O40 | Live regions stay exposed and working under a modal | RA, Base UI markOthers | `react_aria_live_regions_stay_exposed…` |
| O41 | The combobox button controls the list while open | APG combobox | `apg_the_combobox_button_controls_the_list…` |
| O42 | Touch outside dismisses on the tap, not on touch-down | Radix | `radix_a_touch_outside_dismisses_on_the_tap…` |
| O43 | A touch that comes back inside doesn't dismiss | Radix | `radix_a_touch_that_comes_back_inside…` |
| O44 | A modal backdrop closes on release, not press | Base UI, Radix Dialog | `base_ui_a_modal_backdrop_closes_on_release…` |
| O45 | A drag from inside a dialog released outside doesn't close it | Base UI, Ariakit | `base_ui_a_drag_from_inside_a_dialog…` |
| O46 | A press on the backdrop released inside doesn't close it | Base UI | `a_press_on_the_backdrop_released_inside…` |
| O47 | A drag from inside a popover released outside doesn't close it | Base UI | `a_drag_from_inside_a_popover…` |
| O48 | Right and middle presses outside dismiss | Radix | `radix_a_right_or_middle_press_outside…` |
| O49 | A page press closes a dialog and its non-modal child together | Radix | `radix_a_page_press_closes_a_dialog_and_its_non_modal_child…` |
| O50 | Exempt areas (toasts): presses and focus there aren't outside; unexempt areas are | Floating UI, Ariakit | `floating_ui_presses_on_an_exempt_area…` |
| O51 | Vetoed dismissals keep it open (Escape, outside); the app can still close it | Ariakit, Floating UI | `ariakit_a_vetoed_dialog…` |
| O52 | Escape during an IME composition doesn't close; after it, it does | Floating UI, Radix | `floating_ui_escape_during_an_ime_composition…` |
| O53 | Window blur and refocus don't dismiss a popover | Radix | `radix_window_blur_and_refocus…` |
| O54 | Focus is inside a dialog after the window comes back | RA | `react_aria_focus_returns_inside_a_dialog_after_the_window…` |
| O55 | An overlay opened by hover doesn't take focus; Escape still closes it | Base UI, Floating UI | `base_ui_a_popover_opened_by_hover…` |
| O56 | `final_focus` | Base UI, Floating UI | `base_ui_final_focus…` |
| O57 | Tab skips a popover that is animating out | Base UI | `base_ui_tab_skips_a_popover_that_is_animating_out` |
| O58 | An overlay open on the first frame closes cleanly | RA | `react_aria_an_overlay_open_on_the_first_frame…` |
| O59 | A popover opened while nothing has focus tabs out safely (both ways) | RA | `react_aria_a_popover_opened_while_nothing_has_focus…` |
| O60 | Two modals closed out of order: the page stays inert until both are gone | RA ariaHideOutside | `ra_two_modals_closed_out_of_order…` |
| U1 | Every A11y property lands on the node | AccessKit | `a11y::tests::every_property_lands_on_the_node` |
| U2 | Unset properties are left alone; `active_descendant(None)` clears | own | `unset_properties…`, `active_descendant_none_clears_it` |
| U4 | A position counts from 1 in the builder and is written from 0; position 0 isn't written; the size goes on the container | ARIA 1.2, AccessKit | `aria_invalid_positions_are_not_written` |
| U5 | NaN/∞ values, `min > max`, steps ≤ 0 aren't written | ARIA 1.2 | `nonsense_numbers_are_not_written` |

## Locale: direction, RTL arrows, plurals, strings (core + egui, step 6)

Files: `lt` = `bisque-core/src/locale/tests.rs`, `bl` = `bisque-core/tests/battle_locale.rs`,
`ul` = `bisque-ui/tests/battle_locale.rs`.

| ID | Requirement | Source | Test |
|---|---|---|---|
| L1 | RTL languages and scripts; explicit script decides; CLDR likely scripts by language + region (`pa-PK`, `az-IR`; `ku` LTR) | React Aria isRTL, Zag, CLDR | lt `react_aria_is_rtl_languages`, `an_explicit_script_decides`, `cldr_likely_scripts…` |
| L2 | Any tag: no panic; case, `_`/`-`, `-u-` extensions and private use don't change it | own | bl `direction_never_panics…`, `unicode_extensions…`, lt `extensions_and_private_use…` |
| L3 | Any RTL script → RTL, any LTR script → LTR, whatever the language | Intl.Locale | bl `an_rtl_script…`, `a_ltr_script…` |
| L4 | Left/Right swap along rows in RTL, never along columns; `inline_end` is forward | APG, RA ListKeyboardDelegate | lt `apg_rtl_arrows…`, bl `rtl_mirrors_ltr_exactly…`, ul `apg_arrows_flip_along_a_row…` |
| L5 | CLDR plural categories for whole numbers (23 rule families) | CLDR 44 | lt `cldr_*` |
| L6 | Plurals: in-set for every language, periodic every 100, English `one` only for 1, no panic | CLDR | bl `categories_stay…`, `cldr_rules_repeat…`, `plural_never_panics…` |
| L7 | Strings override one method at a time; zero is "No results." | RA | lt `react_aria_english_messages`, `an_override_changes_only…` |
| L8 | Translated announcements, trigger name, painted empty state | RA LocalizedStringDictionary | ul `react_aria_translated_announcements…`, `cldr_arabic_plural_forms…`, `results_arriving_while_open…` |
| L9 | Live regions carry language and text direction | AccessKit, WCAG 3.1.2 | ul `live_regions_carry…`, `an_explicit_direction_overrides…` |
| L10 | "Start" placements align to the right edge in RTL | Floating UI | ul `floating_ui_start_aligns_…` (2) |
| L11 | Locale switches apply immediately; switching every frame while typing never mixes or goes stale | own | ul `switching_the_locale…`, `switching_locales_every_frame…` |
| L12 | Direction + plural lookup < 2 µs, no allocation (measured ~150 ns) | own | bl `speed_locale_lookups_are_cheap` |
| L13 | Home/End/PageUp/PageDown never flip in RTL | React Spectrum Slider | ul `react_spectrum_home_end_and_page_keys…` |

## Test kit (`bisque-test`, step 7)

The kit's own tests: `bisque-test/tests/{lint,sr,snapshot}.rs`, plus `bisque-ui/tests/{driver,screen_reader}.rs` with real widgets.

### Lint

Every frame of every battle test runs the lint, and so does every `User` call.

| ID | Case | Source | Test |
|---|---|---|---|
| LT1 | Unnamed dialogs fail; hidden or exiting ones don't | ARIA 1.2, APG | `apg_dialogs_need_a_name` |
| LT2 | Alert dialogs need a description | APG | `apg_alert_dialogs_need_their_message…` |
| LT3 | `modal` only on dialogs | ARIA 1.2 | `aria_modal_belongs_on_dialogs_only` |
| LT4 | No hidden live regions | own | `hidden_live_regions_are_reported` |
| LT5 | Problems carry a rule id; `Lint::allow` silences one rule | own | `problems_carry_their_rule_id…` |
| LT6 | Hidden subtrees aren't checked: not exposed, so not wrong | ARIA 1.2 | `a_hidden_subtree_is_not_checked` |
| LT7 | WCAG 2.5.8: targets of 24×24 pass anywhere | WCAG 2.5.8 | `wcag_2_5_8_big_targets_pass` |
| LT8 | WCAG 2.5.8: small targets pass when spaced (24 circles don't intersect) or alone | WCAG 2.5.8 spacing exception | `wcag_2_5_8_small_targets_pass_when_spaced` |
| LT9 | WCAG 2.5.8: crowded small targets fail, also next to a big one | WCAG 2.5.8 | `wcag_2_5_8_crowded_small_targets_fail` |
| LT10 | WCAG 2.5.8: disabled targets and scroll bars are exempt | WCAG 2.5.8 (user agent control) | `wcag_2_5_8_disabled_and_scrollbars…` |
| LT14 | WCAG 2.5.8: a target in a modal dialog and one behind it are not beside each other (0139) | WCAG 2.5.8 | `wcag_2_5_8_what_is_behind_a_modal_dialog_is_not_beside_it` |
| LT12 | What says expanded or collapsed offers Collapse or Expand, unless disabled | AccessKit `is_invocable`, UIA | `something_that_expands_must_offer_expand_or_collapse` |
| LT11 | Property: a flagged target is always undersized; all-big layouts never fail | own | `wcag_2_5_8_only_undersized_targets…` (48 cases) |

### Virtual screen reader

| ID | Case | Source | Test |
|---|---|---|---|
| SR1 | NVDA order: name, role, states, value, position, description | NVDA, guidepup | `nvda_order_name_role_states…` |
| SR2 | Role words and states: check box (checked, not checked, half checked), switch on/off, toggle button pressed, unavailable, heading level, slider value, empty edit "blank", read only, required | NVDA, ARIA-AT | `role_words_and_states` |
| SR3 | Static text isn't read twice; whitespace and NBSP collapse; NaN isn't read | own | `static_text_is_read_once…`, `a_nan_value_is_not_read` |
| SR4 | Focus moves are spoken; staying put is silent | NVDA | `focus_moves_are_spoken…` |
| SR5 | State changes on the focused control are spoken alone ("checked", "expanded") | NVDA | `state_changes_on_the_focused_control…` |
| SR6 | Entering a dialog reads the dialog first, once | NVDA focus ancestry | `entering_a_dialog_reads_the_dialog_first_once` |
| SR7 | The active descendant is read as it moves | APG combobox, ARIA-AT | `the_active_descendant_is_read_as_it_moves` |
| SR8 | Live regions: changes are read; first text, clearing and unchanged text are silent; the NBSP repeat is read | NVDA, Safari, React Aria announcer | `live_regions_read_changes…` |
| SR9 | Hidden live regions are silent; assertive is read before polite | ARIA 1.2 | `hidden_live_regions_are_silent`, `assertive_regions_are_read_before_polite_ones` |
| SR10 | `read_all`: reading order, hidden and empty containers skipped, button text not read twice (presentational children) | ARIA 1.2 | `read_all_walks_in_order…`, `the_page_reads_in_order` |
| SR11 | Storm: 4 seeds × 250 random driver steps (keys, typing, clicks, taps, AT clicks) with the reader listening. Every phrase is well formed, and focus never sits on the page under the modal | own | `a_random_storm_with_the_screen_reader_listening…` |
| SR12 | Cost: `observe` under 5 ms and `read_all` under 20 ms on a 10,000-item list (measured 6 µs and 42 µs) | own | `speed_listening_to_a_big_open_list_is_cheap` |

### Sessions with real widgets

Each session has a speech snapshot in `bisque-ui/tests/snapshots/`, and its key phrases are also asserted.

| ID | Case | Source | Test |
|---|---|---|---|
| SS1 | Dialog: "Settings, dialog, <description>" then the first control; Tab wraps without re-announcing; Escape reads the trigger | APG dialog, ARIA-AT | `apg_dialog_session` |
| SS2 | Alert dialog: "alert dialog" with its message; the choice returns to the trigger | APG alertdialog | `apg_alert_dialog_session` |
| SS3 | Popover: its panel is a non-modal dialog, then its content; Escape back to the trigger | Base UI, React Aria | `popover_session` |
| SS4 | Checkbox: "checked" / "not checked" on Space and on a screen-reader click | APG checkbox, ARIA-AT | `checkbox_session` |
| SS5 | Combobox: "collapsed, blank"; typing says "expanded" and the count; options read "Banana, option, 1 of 2"; disabled options are skipped; Enter says "collapsed" | APG combobox, ARIA-AT | `apg_combobox_session` |
| SS6 | Opening with the mouse gives the same words, after the trigger | own | `shift_tab_and_mouse_reach_the_same_words` |
| SS7 | The app's translations are spoken (Arabic dual form) | CLDR | `arabic_announcements_are_spoken_in_arabic` |
| SS8 | Tree snapshots: open combobox and open dialog (modal and description shown) | own | `tree_snapshot_while_open`, `tree_of_an_open_dialog` |

### Snapshots and the driver

| ID | Case | Test |
|---|---|---|
| SN1 | A missing snapshot is written and then matches; CRLF matches | `a_missing_snapshot_is_written…` |
| SN2 | A missing snapshot fails on CI | `a_missing_snapshot_fails_on_ci` |
| SN3 | A difference fails with a diff, writes `.snap.new`, and leaves the file untouched; `update` accepts it | `a_difference_fails_with_a_diff…` |
| SN4 | A match removes a stale `.snap.new`; names can't escape the folder | `a_match_removes_a_stale_new_file`, `names_cannot_escape_the_folder` |
| SN5 | The diff shows 2 lines of context, removals before additions, and skips the rest | `the_diff_shows_context…` |
| SN6 | Property: the edit script rebuilds both sides; equal texts give an empty diff; the diff is no longer than both texts | `the_diff_rebuilds_both_sides`, `the_diff_is_never_longer…` |
| DR1 | Controls are found by name; a button's own text isn't a second match | `controls_are_found_by_name…` |
| DR2 | An ambiguous or missing name fails with the candidates and the tree; an unreachable `tab_to` fails instead of looping | `an_ambiguous_name…`, `a_missing_name…`, `tab_to_something_unreachable…` |
| DR3 | Held keys with repeats; taps (and a mouse is a mouse again after a tap); drags; AT actions | `a_held_arrow…`, `a_tap_outside…`, `after_a_tap_the_mouse…`, `a_drag_out_of_a_dialog…`, `screen_reader_actions…` |
| DR4 | Every step is linted; `new_unchecked` skips the lint | `the_driver_lints_every_step`, `unchecked_skips_the_lint` |
| DR5 | Every frame in between is linted too, not only the settled one | `the_driver_lints_frames_in_between_too` |
| DV12 | Dangling `controls`, `labelled_by` and `described_by` are reported without calling AccessKit's panicking accessor | `dangling_relations_are_reported_without_panicking` |

### Every frame is a valid tree (0014)

| ID | Case | Test |
|---|---|---|
| EF1 | The first frames of the probe fixture are valid | `the_first_frames_are_valid` |
| EF2 | The probe's whole sequence (toggle, expand, collapse, dialog, modal, alert) is valid on every frame | `the_probe_sequence_is_valid_on_every_frame` |
| EF3 | Every way of opening and closing the combobox is valid on every frame: typing, Down, Alt+Down, the trigger, Escape, Enter, Tab, outside | `every_way_of_opening_the_combobox…` |

## Local gate and platform probe (step 8)

### `cargo xtask`

| ID | Case | Test |
|---|---|---|
| XT1 | Mutants are matched ignoring whitespace, so formatting doesn't make them stale | `whitespace_is_ignored_when_matching` |
| XT2 | Stale and ambiguous mutants are reported, never planted | `stale_and_ambiguous_mutants_are_reported` |
| XT3 | The mutants file format parses: groups, empty replacements, duplicate names refused | `the_file_format_parses` |
| XT4 | Every mutant in `xtask/mutants.txt` still finds its code, on every `cargo test` | `the_real_mutants_file_parses_and_none_is_stale` |
| XT5 | Test names in the docs are picked out of Markdown: prefixes with `…`, and `module::tests::name` | `test_names_are_picked_out_of_markdown` |
| XT6 | Prefix and exact names resolve to real functions | `prefixes_and_exact_names_resolve` |
| XT7 | Change records need their sections; Tested from 0004 on | `records_need_their_sections` |
| XT9 | `--shard I/N` parses, counted from one | `shards_parse_and_are_counted_from_one` |
| XT10 | A mutant copy follows edits, new files and removals, leaves equal files alone (warm builds) | `a_mirror_follows_edits_new_files_and_removals_and_leaves_equal_files_alone` |
| XT8 | The gate's own mutants are caught (group `xtask`) | `cargo xtask mutants --group xtask` |
| XT13 | A release: its tag, `Cargo.toml`, README and changelog name the same version, and the changelog tells what is in it (0133) | `a_section_ends_where_the_next_begins`, `a_version_that_was_forgotten_somewhere_is_found`, `only_the_tag_of_this_version_has_notes` |
| XT11 | A mutant run that was cut short says so and stops: never "not caught" | `a_run_cut_short_is_not_a_missed_mutant` |
| XT12 | An ID in this matrix is one row only | `an_id_is_one_row` |

### L2 probe: UI Automation and AT-SPI (`bisque-probe`)

`.github/workflows/probe.yml` runs it on `main` and on pull requests that change it; by hand it opens a window on your own screen. Results go to `target/probe-report.txt`. What needs the focus is "not checked" while another window is in front: neither passed nor failed.

| ID | Case | Source |
|---|---|---|
| P0 | The window is found through UI Automation by process and title | UIA |
| P1 | A plain Button (Cut) is a UIA Button: named, keyboard focusable, Invoke pattern | Core-AAM button |
| P2 | A Checkbox is a UIA CheckBox. Toggle() reaches the app, and the state follows (Off to On) | Core-AAM checkbox |
| P3 | A Combobox is a UIA ComboBox with ARIA role `combobox`. Expand() shows 4 list items: the first is 1 of 4, Blueberry disabled. Collapse() removes them | Core-AAM combobox, APG |
| P4 | The announcer's live regions have LiveSetting Polite and Assertive | Core-AAM `aria-live` |
| P5 | A modal dialog is a UIA Window with IsDialog, WindowPattern.IsModal and FullDescription; focus moves inside | Core-AAM dialog, APG |
| P6 | Under the modal, Invoke on a page button does nothing, and the dialog stays open | ARIA `aria-modal`, 0011 |
| P7 | Closing the dialog returns focus to its trigger | APG dialog |
| P8 | An alert dialog has ARIA role `alertdialog` and its message as FullDescription; focus inside; its actions work | APG alertdialog |
| P9 | A ToggleButton is a UIA Button with the Toggle pattern; Toggle() reaches the app | Core-AAM `aria-pressed` |
| P10 | A Switch is a UIA Button with AriaRole `switch` and the Toggle pattern | Core-AAM switch |
| P11 | A RadioGroup is a UIA Group (`radiogroup`) of RadioButtons with positions; SelectionItem.Select() checks one and only one | Core-AAM radio |
| P12 | A Link is a UIA Hyperlink: Invoke() follows it once, Value gives the URL | Core-AAM link |
| P13 | Tabs are a UIA Tab (`tablist`) of TabItems with positions; SelectionItem.Select() picks one, IsSelected follows | Core-AAM tab |
| P14 | A Toolbar is a UIA ToolBar (`toolbar`); Invoke on a button inside reaches the app once | Core-AAM toolbar |
| P15 | A Disclosure trigger has the ExpandCollapse pattern: Collapsed, Expand() opens, Collapse() closes | Core-AAM `aria-expanded` |
| P16 | A Separator is a UIA Separator | Core-AAM separator |
| P17 | A Slider is a UIA Slider with RangeValue (0..100, small 1, large 10); SetValue(40.4) reaches the app as 40 | Core-AAM slider |
| P18 | A NumberField is a UIA Spinner (`spinbutton`) with RangeValue 0..10; SetValue(6.7) gives 7; Invoke on Increase gives 8 | Core-AAM spinbutton |
| P19 | A ProgressBar is a UIA ProgressBar (`progressbar`) with RangeValue 40, IsReadOnly | Core-AAM progressbar |
| P20 | A Dialog trigger: AriaProperties `haspopup=dialog`; ExpandCollapse Collapsed, Expanded while open; focus back after Close | Core-AAM aria-haspopup, aria-expanded |
| P22 | A MenuButton: `haspopup=menu`, Collapsed; Expand() opens a UIA Menu (`menu`), Expanded, focus on its first item (1 of 3); Invoke chooses, closes, focus back | Core-AAM menu |
| P23 | A checkbox item: `menuitemcheckbox`; Toggle() reaches the app and closes the menu | Core-AAM menuitemcheckbox |
| P24 | A submenu item: `haspopup=menu`, ExpandCollapse; choosing inside closes both menus | Core-AAM aria-expanded |
| P25 | A ContextMenu: focus its target through UIA, Shift+F10 opens a UIA Menu on its first item | platform |
| P26 | A Menubar: UIA MenuBar (`menubar`) of MenuItems that Expand() into Menus | Core-AAM menubar |
| P27 | A multiple ListBox: UIA List (`listbox`), CanSelectMultiple; ListItems with AddToSelection, RemoveFromSelection, SetFocus | Core-AAM listbox |
| P28 | A Select: UIA ComboBox with its value; Expand() opens a List with focus on its first option; Select() on an option chooses and closes | Core-AAM combobox |
| P29 | A multiple Combobox: its List has CanSelectMultiple; AddToSelection on two options chooses both and leaves it open; the input's FullDescription names them; Collapse closes | Core-AAM combobox, listbox |
| P30 | An Autocomplete: Expand opens its List; Invoke on a suggestion fills in the value and closes; suggestions aren't SelectionItems | Core-AAM combobox |
| P31 | A ScrollArea is a named Pane without ScrollBar elements; ScrollItem.ScrollIntoView works on an item beyond its edge | UIA |
| P21 | A toast: Group "Notifications" > Window "Welcome back" (`dialog`); Invoke on its action closes it, the region goes | Core-AAM region, dialog |
| P32 | A Tree: UIA Tree of TreeItems with level and position; Expand(), Select() and Collapse() reach the app, and the focus goes to the parent when it closes | Core-AAM tree |
| P33 | A Grid: UIA DataGrid; Invoke on a header sorts (`sort=ascending`); Select() on a cell chooses its row, takes the focus, and its description names the row | Core-AAM grid, `aria-sort` |
| P34 | A TagGroup: UIA DataGrid; AddToSelection() chooses a tag; Invoke on its button removes it and the focus goes to the next | Core-AAM grid |
| P35 | A SearchList: UIA Edit (`searchbox`) whose ControllerFor is its List; focus on the first ListItem, after Down on the second, 2 of 3; Invoke runs it once and the focus stays; options aren't SelectionItems | Core-AAM searchbox, `aria-activedescendant` |
| P36 | A Combobox option wider than its field: the List is wider too, the option is inside it, and the List inside the window | UIA BoundingRectangle, 0097 |

These are the Windows names. On Linux the same checks go through AT-SPI (0099), as AccessKit maps it:

| Windows | Linux |
|---|---|
| Invoke, Toggle, Expand, Collapse | the action `click`, after `GrabFocus`; an Autocomplete and a Tree open with the arrow keys |
| AddToSelection, RemoveFromSelection | `Selection.SelectChild`, `DeselectChild` |
| ToggleState | the states Checked and Pressed |
| LiveSetting | an `Announcement` event for a polite and an assertive message |
| PositionInSet, SizeOfSet | the attributes `posinset`, `setsize` |
| Focus | the state Focused and the last `focused` event |
| Dialog, alert dialog, radio group, region, tab list, grid | Dialog with Modal, Alert with Modal, Panel, Landmark, PageTabList, Table |

What AT-SPI doesn't get from AccessKit isn't checked. The report lists it at its end, as that run saw it.

The probe itself, tested without a window on any machine (0095, 0099):

| ID | Case | Test |
|---|---|---|
| PRB1 | P1 to P36 still expect what the components do: the same fixture and steps, read from the AccessKit tree | `the_checks_still_expect_what_the_components_do` |
| PRB2 | A focus that couldn't be seen, or a failure after the window lost it, is "not checked"; anything else that is wrong is a failure | `a_check_that_could_not_be_made_is_neither_passed_nor_failed` |
| PRB3 | Exit code 0 only if every check was made and passed; a wrong component comes before any other reason | `only_a_run_with_every_check_passed_exits_with_0` |
| PRB4 | The report says what failed, what wasn't checked and what was never reached | `the_report_names_what_failed_and_what_was_not_checked` |
| PRB5 | The summary has a table only of what needs a look, and no text breaks it | `the_summary_is_a_short_table_that_no_text_can_break` |
| PRB6 | What a failed check left open is closed before the next one | `after_a_failure_what_was_open_is_closed_for_the_next_check` |
| PRB7 | A click alone opens and closes what Windows expands and collapses; an Autocomplete and a Tree need the keys | `a_click_is_enough_where_a_platform_has_no_expand` |
| PRB8 | What the platform doesn't show is listed once, with its checks, and is no failure | `what_the_platform_does_not_show_is_listed_once_and_is_no_failure` |
| PRB9 | A wide option has to be wide, inside its list, and the list inside the window | `a_wide_option_has_to_be_wide_and_inside` |
| PRB10 | Linux: an element is found by role, name and what it is in, however deep | `an_element_is_found_by_role_and_name_and_by_what_it_is_in` |
| PRB11 | Linux: a Combobox's button is the next one after its field | `the_button_of_a_combobox_is_the_next_one_after_its_field` |
| PRB12 | Linux: parents that form a circle don't hang the probe | `parents_in_a_circle_end` |
| PRB13 | Linux: in AT-SPI's cache "short name" is the name and "name" the description | `the_cache_swaps_name_and_description` |

Planted bugs: group `probe` (12, two of them only on Linux).

## Phase 2, group 1: ToggleButton, Switch, Link, RadioGroup (0015)

Sources: APG (radio, switch, button, link), React Aria (RAC, RSP, usePress/useLink), Radix,
Base UI. See the record for where they disagree and which way we went.

### RadioGroup (core)

| ID | Case | Test |
|---|---|---|
| RC1 | Tab stop: the focused radio, else the checked one, else the first enabled; disabled and stale positions skipped | `tab_stop_prefers_focused_then_checked_then_first_enabled` |
| RC2 | Arrows move, check and wrap | `arrows_move_check_and_wrap` |
| RC3 | RTL swaps Left/Right only | `rtl_swaps_left_and_right_only` |
| RC4 | Disabled radios are skipped | `disabled_radios_are_skipped` |
| RC5 | Space checks only when unchecked | `space_checks_only_when_unchecked` |
| RC6 | Read-only moves but never checks | `read_only_moves_but_never_checks` |
| RC7 | An arrow on a lone enabled radio checks it | `a_lone_radio_is_checked_by_an_arrow` |
| RC8 | Focus on a disabled or missing radio does nothing | `focus_on_a_disabled_or_missing_radio_does_nothing` |

### RadioGroup (egui)

| ID | Case | Source | Test |
|---|---|---|---|
| RG1 | Tab enters on the first radio when none is checked | APG | `tab_enters_on_the_first_radio_when_none_is_checked` |
| RG2 | Tab enters on the checked radio | APG | `tab_enters_on_the_checked_radio` |
| RG3 | One Tab stop: Tab and Shift+Tab never walk through the radios | RSP, RAC | `tab_does_not_walk_through_the_radios` |
| RG4 | Shift+Tab with nothing checked lands on the first radio | APG, Radix, Base UI (RA differs) | `shift_tab_with_nothing_checked_lands_on_the_first_radio` |
| RG5 | A disabled checked radio sends Tab to the first enabled one and stays checked | Base UI | `a_disabled_checked_radio_sends_tab_to_the_first_enabled_one` |
| RG6 | A disabled first radio sends Tab to the next | RSP | `a_disabled_first_radio_sends_tab_to_the_next_enabled_one` |
| RG7 | A disabled group is skipped by Tab | Base UI | `a_disabled_group_is_skipped_by_tab` |
| RG8 | A value set from outside moves the Tab stop | RSP, Base UI | `a_value_changed_from_outside_moves_the_tab_stop` |
| RG9 | A value set from outside leaves focus where it is | Base UI | `a_value_changed_from_outside_keeps_focus_where_it_is` |
| RG10 | Removing the focused radio: Tab finds the checked one | Base UI | `removing_the_focused_radio_lets_tab_find_the_checked_one` |
| RG11 | Arrows move, check and wrap, in all four directions | APG, RSP | `arrows_move_check_and_wrap` |
| RG12 | Both axes work whatever the orientation | Radix | `both_axes_work_whatever_the_orientation` |
| RG13 | Disabled radios (several in a row) are skipped | RSP, ariakit | `disabled_radios_are_skipped` |
| RG14 | RTL swaps Left/Right, never Up/Down | RSP, Base UI | `rtl_swaps_left_and_right` |
| RG15 | Ctrl, Alt or Cmd + arrow do nothing; Shift+arrow moves | Base UI | `arrows_with_ctrl_alt_or_cmd_do_nothing_but_shift_still_moves` |
| RG16 | Holding an arrow keeps moving | RAC | `holding_an_arrow_keeps_moving` |
| RG17 | An arrow on a lone enabled radio checks it | browsers | `an_arrow_on_a_lone_enabled_radio_checks_it` |
| RG18 | Space checks on release, not on press; Space on the checked radio changes nothing | APG, Base UI | `space_checks_the_focused_radio_on_release` |
| RG19 | Enter doesn't check | Base UI, Radix | `enter_does_not_check` |
| RG20 | A click checks and focuses; clicking again doesn't uncheck or report | RSP, Radix | `a_click_checks_and_focuses_and_a_second_click_keeps_it_checked` |
| RG21 | A disabled radio ignores clicks | RSP, Radix | `a_click_on_a_disabled_radio_does_nothing` |
| RG22 | A tap checks | ours | `a_tap_checks` |
| RG23 | Screen reader Focus moves without checking; Click checks | Radix | `screen_reader_click_checks_and_focus_moves_focus_without_checking` |
| RG24 | Screen reader actions on a disabled radio do nothing | ours | `screen_reader_actions_on_a_disabled_radio_do_nothing` |
| RG25 | Semantics: radiogroup with name, orientation, required, invalid, read-only, disabled; radios are its children with checked state and N of M | APG, RSP, RAC | `semantics_group_and_radios` |
| RG26 | The screen reader hears the group, then "Medium, radio button, checked, 2 of 3" | NVDA | `screen_reader_hears_the_group_then_the_radio` |
| RG27 | Read-only: focus moves; arrows, Space, clicks and AT never change the value | RAC, Base UI | `read_only_moves_focus_but_never_changes_the_value` |
| RG28 | Hiding the group with a radio focused, then showing it, is clean | ours | `hiding_the_group_while_a_radio_has_focus_drops_focus_cleanly` |
| RG29 | An empty group is valid and skipped | ours | `an_empty_group_is_valid_and_skipped` |
| RG30 | A value that isn't an item checks nothing | ours | `a_value_that_is_not_an_item_checks_nothing` |
| RG31 | 100 arrow presses at once land exactly | ours | `a_hundred_arrow_presses_in_one_frame_land_exactly` |
| RG32 | 1000 radios stay cheap | ours | `speed_a_thousand_radios_stay_cheap` |
| RG33 | Random arrows, Space, clicks and disabling against a hand-written model (12 seeds × 40 steps): value, focus, checked states, Tab re-entry | ours | `random_use_matches_a_model` |

### ToggleButton, Switch, Link

| ID | Case | Source | Test |
|---|---|---|---|
| TGL1 | A toggle button is a button with a pressed state, exposed even when not pressed | APG | `toggle_button_semantics` |
| TGL2 | A click toggles both ways | RAC, RSP | `toggle_button_click_toggles_both_ways` |
| TGL3 | Enter and Space toggle | APG | `toggle_button_enter_and_space_toggle` |
| TGL4 | A held Space toggles once | RAC | `toggle_button_held_space_toggles_once` |
| TGL5 | Controlled: the change is reported, but the state follows the app | RSP | `controlled_toggle_reports_but_does_not_change` |
| TGL6 | A switch has role switch and on/off | APG | `switch_semantics` |
| TGL7 | Space and Enter turn a switch on and off (RA leaves Enter to forms) | APG, Base UI | `switch_space_and_enter_turn_it_on_and_off` |
| TGL8 | A click and a tap toggle a switch | ariakit | `switch_click_and_tap_toggle` |
| TGL9 | Ctrl+Space / Ctrl+Enter don't toggle | ours | `shortcuts_with_ctrl_do_not_toggle` |
| TGL10 | Read-only: focusable, announced, never changes by click, keys or AT | RAC, RSP, Base UI | `read_only_is_focusable_announced_and_never_changes` |
| TGL11 | Disabled toggle, switch and link: skipped by Tab, inert to clicks and AT | RAC, Radix, useLink | `disabled_is_skipped_and_inert` |
| TGL12 | Screen reader activation toggles | ours | `screen_reader_activation_toggles` |
| TGL13 | The screen reader says "toggle button, not pressed" and "switch, on" | NVDA | `screen_reader_hears_the_states` |
| TGL14 | Fast clicking toggles exactly once per click | ours | `fast_clicking_toggles_exactly_once_per_click` |
| TGL15 | Dragging off before release cancels | React Aria usePress | `drag_off_cancels_the_toggle` |
| TGL16 | Disabling during a press cancels it | ours | `toggling_disabled_while_pressed_cancels` |
| TGL17 | Each control has one node with its own role | ours | `each_control_has_one_node_with_its_own_role` |
| LK1 | A link has role link and its URL | APG, useLink | `link_semantics` |
| LK2 | Enter follows a link; Space doesn't | usePress | `link_enter_follows_space_does_not` |
| LK3 | A click, a tap and AT activation each follow once | RAC | `link_click_tap_and_screen_reader_follow` |
| LK4 | A held Enter follows once | ours | `link_held_enter_follows_once` |

Every one of these tests runs through `User`, so every frame of every test is also linted (0014).
Planted bugs: group `phase2-toggles` in `xtask/mutants.txt` (15).


## Phase 2, group 2: Tabs, Toolbar, Disclosure, Accordion, Separator (0016)

Sources: APG (tabs, toolbar, disclosure, accordion), React Aria (RAC, S1), Radix, Base UI,
ariakit. The record lists where they disagree.

### Roving focus (core)

| ID | Case | Test |
|---|---|---|
| RV1 | Horizontal: Left/Right only | `horizontal_moves_with_left_and_right_only` |
| RV2 | Vertical: Up/Down only, never swapped | `vertical_moves_with_up_and_down_only_and_never_swaps` |
| RV3 | RTL swaps horizontal arrows | `rtl_swaps_horizontal_arrows` |
| RV4 | Home/End skip disabled | `home_and_end_skip_disabled` |
| RV5 | Stop and wrap at the ends, skipping disabled | `stop_and_wrap_at_the_ends_skipping_disabled` |
| RV6 | Tab stop: focused, else preferred, else first enabled | `tab_stop_order` |

### Tabs

| ID | Case | Source | Test |
|---|---|---|---|
| TB1 | tablist named; tabs with selected and N of M; panel labelled by its tab; only the selected tab controls a panel | APG, Base UI | `semantics_tablist_tabs_and_panel` |
| TB2 | Vertical tabs announce their orientation; horizontal doesn't | Base UI, RAC | `vertical_tabs_announce_their_orientation` |
| TB3 | Nothing selected: the first enabled tab, set silently | Base UI | `nothing_selected_selects_the_first_enabled_tab` |
| TB4 | An explicit disabled selection is kept but isn't the Tab stop | Base UI | `an_explicit_disabled_selection_is_honoured_but_is_not_the_tab_stop` |
| TB5 | Removing the selected tab selects the first enabled | S1 | `removing_the_selected_tab_selects_the_first_enabled` |
| TB6 | Tab: selected tab, then the panel, then out; Shift+Tab back onto the selected tab | APG, S1 | `tab_enters_on_the_selected_tab_then_goes_to_the_panel` |
| TB7 | A panel can leave the Tab order | S1 | `a_panel_that_starts_with_a_control_can_leave_the_tab_order` |
| TB8 | All tabs disabled: Tab goes to the panel | RAC, S1 | `when_every_tab_is_disabled_tab_goes_to_the_panel` |
| TB9 | Automatic: arrows move, select and wrap | APG | `automatic_arrows_move_select_and_wrap` |
| TB10 | Home/End | APG, S1 | `home_and_end_jump` |
| TB11 | Wrapping can be turned off | RAC, Base UI | `wrapping_can_be_turned_off` |
| TB12 | Horizontal tabs ignore Up/Down | Radix | `horizontal_tabs_ignore_up_and_down` |
| TB13 | Vertical tabs: Up/Down only | Base UI | `vertical_tabs_use_up_and_down_only` |
| TB14 | RTL swaps Left/Right | RAC, S1 | `rtl_swaps_left_and_right` |
| TB15 | Disabled tabs are skipped, also when wrapping | RAC, S1 | `disabled_tabs_are_skipped_also_when_wrapping` |
| TB16 | Ctrl/Alt/Cmd+arrow and PageUp/PageDown do nothing | Base UI, RAC | `arrows_with_ctrl_alt_or_cmd_do_nothing_and_page_keys_do_nothing` |
| TB17 | Holding an arrow keeps moving | ours | `holding_an_arrow_keeps_moving` |
| TB18 | Manual: arrows move focus; Enter/Space select | APG, RAC, Base UI | `manual_arrows_move_focus_and_enter_or_space_select` |
| TB19 | Manual: Tab returns to the selected tab | APG | `in_manual_mode_tab_returns_to_the_selected_tab_not_the_focused_one` |
| TB20 | A press selects on pointer down, focuses, reports once | Radix, ariakit | `a_press_selects_on_pointer_down_and_focuses` |
| TB21 | Secondary click and Ctrl+click don't select | Base UI, Radix | `a_secondary_click_or_ctrl_click_does_not_select` |
| TB22 | Clicking the selected tab reports nothing | Base UI | `clicking_the_selected_tab_reports_nothing` |
| TB23 | A disabled tab ignores clicks and AT actions | Base UI, S1 | `a_disabled_tab_ignores_clicks_and_screen_reader_actions` |
| TB24 | Screen reader focus never selects; Click does | ariakit | `screen_reader_focus_never_selects_but_click_does` |
| TB25 | The screen reader hears the list, then "General, tab, selected, 1 of 3" | NVDA | `screen_reader_hears_the_list_and_the_tab` |
| TB26 | A selection set from outside moves the stop when focus is outside | S1, Base UI | `a_selection_changed_from_outside_moves_the_tab_stop_when_focus_is_outside` |
| TB27 | ...and leaves focus alone when it's inside; arrows continue from focus | Base UI | `a_selection_changed_from_outside_leaves_focus_and_arrows_continue_from_it` |
| TB28 | Inserting a tab before the focused one keeps focus | ours | `inserting_a_tab_before_the_focused_one_keeps_focus_on_it` |
| TB29 | Disabling the focused tab: Tab finds the first enabled | ours | `disabling_the_focused_tab_drops_focus_and_tab_finds_the_selection` |
| TB30 | 100 tabs, 100 presses in one go | ours | `a_hundred_tabs_and_a_hundred_presses` |
| TB31 | Random arrows, Home/End, clicks and disabling against a model (10 seeds × 40 steps) | ours | `random_use_matches_a_model` |

### Toolbar

| ID | Case | Source | Test |
|---|---|---|---|
| TL1 | toolbar named with orientation; items and a vertical separator are its children | APG, RAC, Base UI | `semantics_toolbar_items_and_separator` |
| TL2 | One Tab stop in and out | APG | `one_tab_stop_in_and_out` |
| TL3 | Arrows move, wrap and cross the separator | APG, RAC | `arrows_move_wrap_and_cross_the_separator` |
| TL4 | Home/End | APG, ariakit | `home_and_end` |
| TL5 | Wrapping can be turned off | Base UI | `wrapping_can_be_turned_off` |
| TL6 | The other axis and shortcuts do nothing; vertical uses Up/Down | RAC, ariakit | `the_other_axis_and_shortcuts_do_nothing` |
| TL7 | RTL swaps Left/Right | RAC, Base UI | `rtl_swaps_left_and_right` |
| TL8 | Disabled items are skipped | Radix, RAC | `disabled_items_are_skipped` |
| TL9 | A disabled first item gives the stop to the next | Base UI | `a_disabled_first_item_gives_the_tab_stop_to_the_next` |
| TL10 | Re-entry returns to the last focused item | RAC, APG | `re_entry_returns_to_the_last_focused_item` |
| TL11 | A click moves the stop and activates once | APG, Radix | `a_click_moves_the_tab_stop` |
| TL12 | Items keep their activation keys; focus stays | RAC | `items_keep_their_own_activation_keys` |
| TL13 | Removing the focused item recovers | ariakit | `removing_the_focused_item_recovers` |
| TL14 | Removing an item before the focused one keeps focus | ours | `removing_an_item_before_the_focused_one_keeps_focus` |
| TL15 | A radio group inside is one item and uses Up/Down | APG toolbar example | `a_radio_group_inside_is_one_item_and_uses_up_and_down` |
| TL16 | A text field inside keeps its arrows and Home | Base UI, ariakit | `a_text_field_inside_keeps_its_arrows` |
| TL17 | A screen reader can focus and press any item | ours | `screen_reader_can_focus_and_press_any_item` |
| TL18 | The screen reader hears the toolbar, then the item | NVDA | `screen_reader_hears_the_toolbar_then_the_item` |
| TL19 | Held arrows and 50 presses at once | ours | `held_arrows_and_fast_presses` |

### Disclosure, Accordion, Separator

| ID | Case | Source | Test |
|---|---|---|---|
| DC1 | Enter, Space and click toggle | APG, ariakit | `disclosure_enter_space_and_click_toggle` |
| DC2 | A held key toggles once | RAC | `disclosure_held_key_toggles_once` |
| DC3 | Expanded state; `controls` only while open; the panel exists only while open, labelled by the trigger; the trigger sits in a heading | APG, Radix, Base UI, RAC | `disclosure_semantics_closed_and_open` |
| DC4 | Tab reaches the panel's content | APG | `disclosure_tab_reaches_the_panel_content` |
| DC5 | Disabled: inert, out of the Tab order, an open panel stays | Base UI, RAC | `disabled_disclosure_is_inert_but_an_open_panel_stays` |
| DC6 | Controlled: reports, but follows the app | Radix, Base UI | `controlled_disclosure_reports_but_follows_the_app` |
| DC7 | Nested disclosures are independent | RAC | `nested_disclosures_are_independent` |
| DC8 | Closing with focus inside the panel gives it to the trigger | ours | `closing_while_focus_is_inside_the_panel_gives_it_to_the_trigger` |
| DC9 | The screen reader hears "collapsed", then "expanded" | NVDA | `screen_reader_hears_heading_and_state` |
| DC10 | A screen reader's Expand/Collapse toggle; a locked header offers no Collapse | UIA, AT-SPI | `screen_reader_expand_and_collapse` |
| DC11 | Expand on a disabled disclosure does nothing | ours | `screen_reader_expand_on_a_disabled_disclosure_does_nothing` |
| ACC1 | Headers in h3; expanded; `controls`; region labelled by its header | APG | `accordion_semantics` |
| ACC2 | Single mode: opening one closes the other | Radix, RAC, Base UI | `single_mode_opens_one_and_closes_the_other` |
| ACC3 | Single collapsible closes on a second press | Radix, RAC | `single_collapsible_closes_on_a_second_press` |
| ACC4 | Not collapsible: the open item stays, announced disabled, still focusable | Radix, APG | `single_not_collapsible_keeps_the_open_item_and_marks_it_disabled` |
| ACC5 | Multiple mode keeps others open | Radix, RAC, Base UI | `multiple_mode_keeps_others_open` |
| ACC6 | Single mode trims an over-full value | ours | `single_mode_trims_an_over_full_value` |
| ACC7 | Tab through headers and open panels; arrows do nothing | APG, S1 | `tab_moves_through_headers_and_open_panels_and_arrows_do_nothing` |
| ACC8 | A disabled item, and a disabled accordion | Base UI, S1 | `disabled_item_and_disabled_accordion` |
| ACC9 | Fast clicking | ours | `fast_clicking_an_accordion` |
| SP1 | Separator: role, not focusable, orientation only when vertical; decorative is hidden | RAC, Radix, Base UI | `separator_is_exposed_or_decorative` |

### Stable ids, test-kit queries, every frame

| ID | Case | Test |
|---|---|---|
| ID1 | Adding or removing controls above a focused one keeps focus (Button, Checkbox, Switch, Link) | `adding_and_removing_controls_above_keeps_focus` |
| ID2 | A press in progress survives a control appearing above | `a_press_in_progress_survives_a_control_appearing_above` |
| ID3 | Twins with the same label stay distinct | `twins_with_the_same_label_stay_distinct` |
| TGL18 | A toggle marks `response.changed()`; hover and focus don't | `a_toggle_marks_the_response_changed_as_egui_widgets_do` |
| EF4 | Tabs, Disclosure, Accordion and Toolbar are valid on every frame, also with an invalid value set from outside | `group_2_widgets_are_valid_on_every_frame` |

Planted bugs: group `phase2-structure` (22) and `control` (4) in `xtask/mutants.txt`; the
test-kit driver plants were updated for the new `find` (7).

## Phase 2, group 3: numeric core and Slider (0017)

Sources: APG slider and multi-thumb slider, React Aria/Spectrum (RA, RSt, S1, RAC), Radix,
Base UI (BU). The record lists where they disagree.

### Numeric core (unit + property tests, 2000 cases each)

| ID | Case | Test |
|---|---|---|
| NC1 | Snap counts steps from min and never passes max | `snap_counts_steps_from_min_and_never_passes_max` |
| NC2 | Float steps land on round numbers (0.1+0.2 = 0.3) | `float_steps_land_on_round_numbers` |
| NC3 | Broken ranges (swapped, NaN, infinite, empty) are repaired | `broken_ranges_are_repaired` |
| NC4 | Page is a tenth of the range in whole steps (S1) | `page_is_a_tenth_in_whole_steps` |
| NC5 | Fractions round-trip | `fractions_round_trip`, `fraction_round_trips` |
| NC6 | Thumbs never cross and keep their gap | `thumbs_never_cross_and_keep_their_gap`, `thumbs_stay_ordered_apart_and_inside` |
| NC7 | Normalize sorts, snaps, spreads | `normalize_sorts_snaps_and_spreads` |
| NC8 | Closest thumb; stacked ties (RA) | `closest_thumb_and_ties`, `closest_thumb_is_closest` |
| NC9 | Snap: finite, inside, on the grid, idempotent for any input | `snap_is_finite_inside_on_the_grid_and_idempotent` |
| NC10 | A step never goes the wrong way or skips a value | `a_step_up_never_goes_down_and_never_skips_a_value` |
| NC11 | Off-grid values step to the next grid point (Radix) | `an_off_grid_value_moves_to_the_next_grid_point_without_skipping` |
| NC12 | Fractional and tiny minimums keep their precision (Radix) | `fractional_min_keeps_its_precision` |
| NC13 | Slider keys: RTL swaps Left/Right only; Shift/Page = page; Home/End = thumb bounds | `up_and_right_increase_left_swaps_in_rtl_up_never_does`, `shift_arrows_and_page_keys_move_a_page_home_end_go_to_the_bounds`, `apply_steps_pages_and_bounds` |
| NU1 | Separators by locale | `separators_by_locale` |
| NU2 | Parse in each locale: lone dot as decimal, Unicode minus, full-width digits, percent | `parse_in_each_locale` |
| NU3 | Non-numbers are rejected | `parse_rejects_non_numbers` |
| NU4 | Partial input while typing | `partial_input_while_typing` |
| NU5 | Format with grouping and decimals, no -0 | `format_with_grouping_and_decimals` |
| NU6 | format → parse round-trips in 10 locales | `format_and_parse_round_trip`, `format_then_parse_gives_the_number_back` |
| NU7 | Parsing never panics on any text | `parse_never_panics_and_is_finite` |
| NU8 | What parses was accepted while typing | `whatever_parses_was_a_valid_partial` |

### Slider

| ID | Case | Source | Test |
|---|---|---|---|
| SL1 | group + slider: value, min, max, step, jump, value text, orientation, actions | APG, BU | `semantics_single` |
| SL2 | Each thumb's min/max is its neighbour (+ gap) | APG multi-thumb | `semantics_range_each_thumb_is_bounded_by_its_neighbour` |
| SL3 | Default thumb names for several thumbs | ours | `default_thumb_names_for_several_thumbs` |
| SL4 | Value text: step decimals, locale grouping, custom format | S1, BU | `value_text_uses_the_step_decimals_or_a_custom_format` |
| SL5 | Vertical announces its orientation | BU | `vertical_announces_its_orientation` |
| SL6 | The reader hears "Volume, slider, 50", then the new value | NVDA | `screen_reader_hears_name_role_and_value` |
| SL7 | Arrows step, commit each time, keep focus | APG, S1 | `arrows_step_up_and_down_and_commit_each_time` |
| SL8 | Step size respected | S1 | `the_step_size_is_respected` |
| SL9 | At the ends keys do nothing and commit nothing | S1, Radix | `at_the_ends_keys_do_nothing_and_commit_nothing` |
| SL10 | RTL swaps Left/Right, not Up/Down | BU, S1 | `rtl_swaps_left_and_right_but_not_up_and_down` |
| SL11 | Vertical takes all four arrows | BU | `vertical_takes_all_four_arrows` |
| SL12 | Page keys and Shift+arrow: a tenth in whole steps | S1, Radix, BU | `page_keys_and_shift_arrows_move_a_tenth_in_whole_steps` |
| SL13 | Home/End | APG, BU | `home_and_end` |
| SL14 | Home/End on a range stop at the neighbour (+ gap) | APG, BU | `home_and_end_on_a_range_stop_at_the_neighbour` |
| SL15 | Thumbs never cross by keyboard; focus stays | APG, S1 | `thumbs_never_cross_by_keyboard` |
| SL16 | Ctrl/Alt/Cmd+arrow do nothing | ours | `modifier_arrows_do_nothing` |
| SL17 | Held arrow and Page keys repeat | RAC | `holding_an_arrow_or_page_key_repeats` |
| SL18 | Float steps land on round numbers | BU, S1 | `float_steps_land_on_round_numbers` |
| SL19 | Values from outside: clamped, ordered, NaN repaired, silently | S1, BU | `values_from_outside_are_put_in_range_and_order_silently` |
| SL20 | No step: any value; off-grid steps to the next point | Radix | `an_off_grid_value_steps_to_the_next_grid_point` |
| SL21 | Fractional minimum keeps its precision | Radix | `a_fractional_minimum_keeps_its_precision` |
| SL22 | Track press moves the thumb on press, focuses, commits on release | RAC, RA, BU | `pressing_the_track_moves_the_thumb_and_focuses_it` |
| SL23 | Dragging reports every move, commits once | RSt | `dragging_follows_the_pointer_and_commits_once_on_release` |
| SL24 | Grab offset kept | Radix, BU | `grabbing_a_thumb_off_centre_keeps_the_grab_point` |
| SL25 | Clicking a thumb changes and commits nothing, focuses | BU, RSt | `clicking_a_thumb_without_moving_changes_and_commits_nothing` |
| SL26 | A drag back to the start commits nothing | Radix | `a_drag_that_returns_to_the_start_commits_nothing` |
| SL27 | Dragging past the ends clamps | ours | `dragging_past_the_ends_clamps` |
| SL28 | Vertical: bottom is the minimum | RA | `vertical_drag_bottom_is_the_minimum` |
| SL29 | RTL track fills from the right | BU | `rtl_track_fills_from_the_right` |
| SL30 | Closest thumb moves and stops at its neighbour | RA, APG | `the_closest_thumb_moves_and_stops_at_its_neighbour` |
| SL31 | Stacked thumbs: before → lower, after → upper | RA | `stacked_thumbs_before_moves_the_lower_after_moves_the_upper` |
| SL32 | Right click and Ctrl+click do nothing | BU | `right_click_and_ctrl_click_do_nothing` |
| SL33 | Touch drags | S1 | `touch_drags_too` |
| SL34 | A vanished pointer still commits, once | Radix, BU | `a_pointer_that_vanishes_mid_drag_still_commits` |
| SL35 | Every thumb is a Tab stop, in order | RAC, BU | `every_thumb_is_a_tab_stop_in_order` |
| SL36 | Disabled ignores keys, pointer and AT; out of the Tab order | S1, BU | `disabled_ignores_everything_and_leaves_the_tab_order` |
| SL37 | AT Increment, Decrement, SetValue (number, text, nonsense) | UIA, S1, BU | `screen_reader_increment_decrement_and_set_value` |
| SL38 | AT SetValue respects neighbours | APG | `screen_reader_set_value_respects_neighbours` |
| SL39 | AT Focus | ours | `screen_reader_focus` |
| SL40 | Minimum gap holds for keys, pointer and AT | Radix, BU | `min_steps_between_thumbs_holds_for_keys_pointer_and_screen_reader` |
| SL41 | 100 presses at once, 30 fast clicks | ours | `a_hundred_presses_in_one_frame_and_fast_clicks` |
| SL42 | Range changed (shrunk, swapped, NaN step, no thumbs) under it | ours | `a_range_that_changes_under_the_slider_stays_valid` |
| SL43 | Random keys (against a model), clicks, drags, AT: invariants every step (8 seeds × 40) | ours | `random_use_keeps_every_invariant_and_matches_a_key_model` |
| EF5 | A range slider is valid on every frame, also with bad values from outside | ours | `a_range_slider_is_valid_on_every_frame` |

Planted bugs: group `phase2-values` (21); test-kit driver plants (9).

### NumberField core (unit + property tests)

| ID | Case | Test |
|---|---|---|
| NFC1 | Bounds repaired (swapped, NaN, bad step) | `bounds_are_repaired` |
| NFC2 | Commit rounds to the step from min and clamps (S1: step 5 → 6→5, 8→10, −8→−10) | `commit_rounds_to_the_step_from_min_and_clamps` |
| NFC3 | Empty commits to no value; garbage reverts | `commit_empty_and_garbage` |
| NFC4 | From empty: min going up, max going down, else 0 (S1) | `stepping_from_empty_starts_at_min_max_or_zero` |
| NFC5 | Steps snap, clamp, never skip; no -0 | `stepping_snaps_clamps_and_never_skips` |
| NFC6 | Page size | `page_size` |
| NFC7 | Can step at the limits | `can_step_at_the_limits` |
| NFC8 | Text with the step's decimals | `text_uses_the_step_decimals` |
| NFC9 | A minus only when min allows | `negatives_only_when_min_allows` |
| NFC10 | Hold schedule: none at 399 ms, one at 400, +60; touch 600; f64 boundaries | `hold_repeats_after_400_ms_then_every_60` |
| NFC11 | Snap inside and idempotent for any bounds | `snap_is_inside_and_idempotent` |
| NFC12 | Committing the shown text gives the value back (5 locales, grouping) | `committing_the_shown_text_gives_the_value_back` |
| NFC13 | A step moves at most one step, the right way | `a_step_moves_at_most_one_step_the_right_way` |
| NC14 | A max just off the grid snaps to the last step below it | `a_max_just_off_the_grid_snaps_to_the_last_step_below_it` |

### NumberField

| ID | Case | Source | Test |
|---|---|---|---|
| NF1 | spinbutton with value, min, max, step, jump, Increment/Decrement; labelled buttons | APG | `semantics_spinbutton_and_steppers` |
| NF2 | The buttons are not Tab stops | APG | `the_buttons_are_not_tab_stops` |
| NF3 | An empty field has no value | S1, BU | `an_empty_field_has_no_value` |
| NF4 | The reader hears "Quantity, spin button" and the value | NVDA | `screen_reader_hears_name_role_and_value` |
| NF5 | Up/Down step and stop at the limits; focus stays | RA, APG | `up_and_down_step_and_stop_at_the_limits` |
| NF6 | Page keys and Shift+arrows move a page; unbounded: 10 steps | ours | `page_keys_and_shift_arrows_move_a_page` |
| NF7 | Home/End to the limits only when there are limits, else the caret | BU | `home_and_end_go_to_the_limits_when_there_are_limits` |
| NF8 | Held arrow repeats | RAC | `holding_an_arrow_repeats` |
| NF9 | Ctrl/Alt+arrow do nothing | ours | `modifier_arrows_do_nothing` |
| NF10 | Typing commits on Enter, not per key; Enter keeps focus | S1 | `typing_commits_on_enter_not_on_each_key` |
| NF11 | Leaving the field commits | S1, BU | `leaving_the_field_commits` |
| NF12 | Keyboard focus selects the text | S1 | `keyboard_focus_selects_the_text_so_typing_replaces_it` |
| NF13 | Bad keys refused one by one; a bad paste refused whole; one decimal point | S1 | `characters_that_cannot_make_a_number_are_refused` |
| NF14 | A minus only when the minimum allows it | S1, RA | `a_minus_only_when_the_minimum_allows_it` |
| NF15 | Partial or invalid text reverts on blur, silently | S1 | `partial_or_invalid_text_reverts_on_blur` |
| NF16 | Clearing the field empties the value | S1, BU | `clearing_the_field_empties_the_value` |
| NF17 | Commit snaps to the step and clamps | S1 | `commit_snaps_to_the_step_and_clamps` |
| NF18 | A decimal can start with a point | S1 | `a_decimal_starts_with_a_point` |
| NF19 | Locale decimals and grouping; a lone dot is a decimal point | BU, S1 | `locale_decimals_and_grouping` |
| NF20 | Percent input | BU | `percent_input` |
| NF21 | Typed text then a step steps from the typed value | BU | `typed_text_then_a_step_steps_from_the_typed_value` |
| NF22 | Stepping from empty starts at the min or max (or 0) | S1 | `stepping_from_empty_starts_at_the_min_or_max` |
| NF23 | A value from outside shows even while focused, repaired silently (grid, NaN, huge) | ours | `a_value_from_outside_shows_even_while_focused_and_is_repaired_silently` |
| NF24 | Absurd input (26 and 400 nines) stays finite | ours | `absurd_input_is_handled` |
| NF25 | A button steps once on press and focuses the input | S1 | `a_button_press_steps_once_on_press_and_focuses_the_input` |
| NF26 | Holding: none before 400 ms, then every 60 ms; stops on release | S1, BU | `holding_a_button_repeats_after_400_ms_then_every_60` |
| NF27 | Holding stops at the limit; the button disables | S1, APG | `holding_stops_at_the_limit` |
| NF28 | Leaving pauses; coming back steps again | BU | `leaving_the_button_pauses_and_coming_back_steps_again` |
| NF29 | Right click does nothing; touch steps, doesn't focus, waits 600 ms | BU, RS | `right_click_and_touch_on_the_buttons` |
| NF30 | Buttons disabled at the limits | APG | `the_buttons_are_disabled_at_the_limits` |
| NF31 | Wheel only while focused and over it; Ctrl+wheel ignored | S1, BU | `the_wheel_steps_only_while_focused_and_ignores_zoom` |
| NF32 | Disabled: inert, out of the Tab order | S1 | `disabled_is_inert_and_out_of_the_tab_order` |
| NF33 | Read-only: focusable, unchangeable | S1 | `read_only_is_focusable_but_unchangeable` |
| NF34 | AT Increment, Decrement, SetValue (number, text, garbage), Click on a button | UIA, S1 | `screen_reader_increment_decrement_and_set_value` |
| NF35 | 100 keys at once, 20 fast clicks | ours | `a_hundred_keys_at_once_and_fast_clicks` |
| NF36 | Random keys, typing, commits, buttons, wheel, AT (8 seeds × 40): value valid, node and text in sync | ours | `random_use_keeps_the_value_valid_and_the_text_in_sync` |
| EF6 | A number field is valid on every frame, also with bad values from outside | ours | `a_number_field_is_valid_on_every_frame` |

Planted bugs: group `phase2-numberfield` (20).

### Meter and ProgressBar

| ID | Case | Source | Test |
|---|---|---|---|
| MT1 | meter: labelled, value, min, max, "25%", read-only, not focusable | APG, RA | `meter_semantics` |
| MT2 | progress bar: labelled, value, "40%", read-only | RA | `progress_semantics` |
| MT3 | Indeterminate (none, NaN, ±∞): range, no value, no value text | RA, RAC, BU | `indeterminate_progress_has_a_range_but_no_value` |
| MT4 | Values outside are clamped; a NaN meter reads its minimum | S1, BU | `values_outside_are_clamped` |
| MT5 | Custom and negative ranges (−5..5: 0 → 50%) | S1, RAC | `a_custom_range_and_negative_values` |
| MT6 | An empty range reads 0%, not NaN (also with a non-zero bound) | RAC, BU | `an_empty_range_reads_zero_percent_not_nan` |
| MT7 | A broken range (swapped, NaN, infinite) is repaired | ours | `a_broken_range_is_repaired` |
| MT8 | Custom value text; locale grouping in percentages | S1, BU | `custom_value_text_and_locale_percent` |
| MT9 | Progress complete at or past max; a meter never | BU | `progress_is_complete_at_its_maximum` |
| MT10 | Neither is a Tab stop | APG | `neither_is_a_tab_stop` |
| MT11 | The reader says "Disk, meter, 25%", "Upload, progress bar, 40%" in order | NVDA | `screen_reader_reads_them_in_order` |
| MT12 | 200 frames of changing values stay consistent | ours | `changing_values_every_frame_stays_consistent` |
| MT13 | The percentage rounds (33.7 → 34%, 2 of 3 → 67%) | RA | `the_percentage_rounds_to_the_nearest_whole` |
| EF7 | Valid on every frame with NaN, ∞, empty, swapped and NaN ranges | ours | `meters_and_progress_bars_are_valid_on_every_frame` |

Planted bugs: group `phase2-meter` (10).

## Phase 2, group 4: Dialog, AlertDialog, Popover, Tooltip, Toast (0018)

Sources: APG (dialog-modal, alertdialog), Radix (RX), Base UI (BU), React Aria / React Spectrum (RA, RAC, S1, RS), Ariakit (AK), WCAG 1.4.13 and 2.2.1. The overlay host underneath is covered in the Phase 1 rows (`battle_overlay`).

### Toast queue and tooltip machine (core)

| ID | Case | Test |
|---|---|---|
| TQ1 | Newest first; only `max_visible` shown; closing shows the next | `newest_first_and_only_max_visible_shown` |
| TQ2 | A timed toast closes at its time, not before | `a_timed_toast_closes_after_its_time_and_not_before` |
| TQ3 | Timeouts at least 5 s (also NaN, negative); `None` stays | `the_timeout_is_at_least_five_seconds_and_none_stays` |
| TQ4 | Pausing keeps the time left | `pausing_keeps_the_time_left` |
| TQ5 | A toast pushed back keeps its time; one never shown waits with all of it | `a_waiting_toast_gets_its_full_time_once_shown` |
| TQ6 | One tick closes everything due, in order; a late tick starts the next toast at the tick | `one_tick_closes_everything_due_in_order_and_starts_the_next` |
| TQ7 | `max_visible` at least 1 | `max_visible_is_at_least_one` |
| TQ8 | Model test: closes exactly when shown, unpaused time reaches the timeout; bounded; newest first; time left matches | `the_toast_queue_matches_a_simple_model` (property) |
| TC1 | Hover opens after the delay; leaving closes | `hover_opens_after_the_delay_and_leaving_closes` |
| TC2 | Leaving before the delay restarts it | `leaving_before_the_delay_restarts_it` |
| TC3 | Warm opens at once | `warm_opens_at_once` |
| TC4 | Keyboard focus opens at once; blur closes | `keyboard_focus_opens_at_once_and_blur_closes` |
| TC5 | Closed by the group while focused: stays closed until focus comes again | `closed_by_the_group_while_focused_it_stays_closed_until_focus_comes_again` |
| TC6 | Hovered and focused: whichever ends first closes (S1) | `hovered_and_focused_whichever_ends_first_closes` |
| TC7 | Escape and a press close and hold until leave | `escape_and_press_close_and_hold_until_leave` |
| TC8 | A press before the delay cancels the open (BU) | `a_press_before_the_delay_cancels_the_open` |
| TC9 | Escape while closed holds nothing | `escape_while_closed_is_not_a_suppression` |
| TC10 | Disabled or window blur: closed, nothing held (RX) | `disabled_or_window_blur_closes_without_holding` |
| TC11 | The group: one open, warm for 400 ms | `the_group_keeps_one_open_and_stays_warm_briefly` |
| TC12 | Invariants over any input: open only while hovered or focused, never disabled or blurred, hover opens only after the delay or warm, held after press/Escape | `tooltip_invariants` (property) |

### Dialog, AlertDialog, Popover

| ID | Case | Source | Test |
|---|---|---|---|
| DG1 | Trigger: `haspopup=dialog`, expanded; `controls` only while open (and never the first, invisible frame) | RX, BU, RA | `the_trigger_says_it_opens_a_dialog_and_controls_it_only_while_open` |
| DG2 | Title → labelled-by and name; every description → described-by; modal | RX, BU, APG | `the_title_names_it_and_descriptions_describe_it` |
| DG3 | No title: named by the trigger (dialog and popover) | RAC, RX | `without_a_title_the_trigger_names_it` |
| DG4 | The reader hears "Delete file?, alert dialog" and the message; focus on Cancel | APG | `the_screen_reader_hears_the_name_role_and_message` |
| DG5 | Dialog focuses its first part; alert dialog its cancel part (also when Delete comes first, by pointer too) | RX, AK, APG | `a_dialog_focuses_its_first_part_and_an_alert_dialog_its_cancel` |
| DG6 | Nothing focusable: the dialog focuses itself and keeps it on Tab | BU, S1 | `a_dialog_with_nothing_focusable_focuses_itself` |
| DG7 | Close, cancel, `request_close` and actions close it; not a dismissal; focus back | BU, S1, AK | `close_and_cancel_parts_close_it_and_focus_goes_back` |
| DG8 | Escape closes a dialog and an alert dialog; focus back | APG, RX, BU, AK | `escape_closes_a_dialog_and_an_alert_dialog` |
| DG20 | The focused control goes or is disabled and the dialog keeps its size: the focus is back without input (O35), and nothing asks for frames for ever | Radix, Base UI | `radix_the_focus_of_a_control_that_goes_is_back_without_input`, `a_focus_that_goes_nowhere_asks_for_no_frames` |
| DG9 | A press outside closes a dialog, not an alert dialog; the page below is inert | BU, S1 | `a_press_outside_closes_a_dialog_but_not_an_alert_dialog` |
| DG10 | A right click outside closes nothing modal | BU, RX | `right_click_outside_does_nothing` |
| DG11 | Tab and Shift+Tab cycle inside | APG | `tab_and_shift_tab_stay_inside_a_modal_dialog` |
| DG12 | Vetoed: stays open; its close part still closes it | BU | `a_vetoed_dialog_stays_open_but_its_close_part_still_closes_it` |
| DG13 | A disabled trigger doesn't open (pointer or AT) | BU | `a_disabled_trigger_does_not_open` |
| DG14 | AT Click opens and closes; focus to the trigger though nothing was focused | ours | `screen_reader_click_opens_and_closes` |
| DG15 | Popover toggles on its trigger; `controls` while open; focus to its first part | BU, S1, RX | `a_popover_toggles_on_its_trigger` |
| DG16 | Popover closes on Escape, outside press, Tab past its end (focus after the trigger) | AK, BU | `a_popover_closes_on_escape_outside_press_and_tabbing_out` |
| DG17 | A modal popover traps focus and blocks the page | BU, RX | `a_modal_popover_traps_focus_and_blocks_the_page` |
| DG18 | 30 fast open/close cycles: nothing left open or modal | ours | `fast_toggling_never_leaves_it_half_open` |
| DG19 | Model test (6 seeds × 60 random keys, clicks, AT actions): flags, tree and focus agree | ours | `random_use_keeps_one_consistent_state` |

### Tooltip

| ID | Case | Source | Test |
|---|---|---|---|
| TT1 | Hover opens at 600 ms, not at 550 | BU | `hover_opens_after_600_ms_not_before` |
| TT2 | Role tooltip; the trigger is described by it only while shown (relation and text) | RX, S1, APG | `it_is_a_tooltip_that_describes_its_trigger_only_while_shown` |
| TT3 | Hoverable: the gap, the tooltip and back keep it; away closes | WCAG 1.4.13, RA, BU | `leaving_closes_but_moving_onto_the_tooltip_keeps_it` |
| TT4 | Every point of the gap keeps it; beside the strip closes | WCAG 1.4.13, RX | `every_point_of_the_gap_keeps_it_open` |
| TT5 | Next trigger at once while warm; cold again after 400 ms; one at a time | RX, BU, S1 | `moving_to_the_next_trigger_shows_it_at_once_one_at_a_time` |
| TT6 | One open by focus closes when another opens by hover (no flip-flop) | S1, RS, BU | `one_open_by_focus_closes_when_another_opens_by_hover` |
| TT7 | Keyboard focus opens at once; moving on closes | S1, AK | `keyboard_focus_opens_at_once_and_blur_closes` |
| TT8 | Click focus doesn't open it; the press closes it until the pointer leaves | RX, RA, BU | `a_click_focus_does_not_open_it_and_the_press_closes_it` |
| TT9 | A press before the delay cancels it | BU | `a_press_before_the_delay_cancels_it` |
| TT10 | Activating by key closes it | S1 | `activating_by_key_closes_it` |
| TT11 | Escape closes it, focus stays; the next focus shows the next | AK, S1 | `escape_closes_it_and_focus_stays` |
| TT12 | In a dialog: the first Escape closes only the tooltip | BU | `in_a_dialog_the_first_escape_closes_only_the_tooltip` |
| TT13 | Escape is for the tooltip only while it shows | ours | `escape_without_a_tooltip_is_left_for_others` |
| TT14 | Touch never opens it; nor a finger dragged onto the trigger | BU, RX | `touch_never_opens_it`, `a_finger_dragged_onto_the_trigger_does_not_open_it` |
| TT15 | Disabled doesn't open; becoming disabled closes | BU, S1 | `disabled_does_not_open_and_becoming_disabled_closes` |
| TT16 | Empty text never opens | ours | `an_empty_tooltip_never_opens` |
| TT17 | Window blur closes; hover works again without leaving | RX | `window_blur_closes_and_hover_works_again_without_leaving` |
| TT18 | Takes no focus and no presses | APG | `it_takes_no_focus_and_no_presses` |
| TT19 | 120 fast moves across triggers: never two | ours | `a_fast_sweep_never_shows_two` |

### Toast

| ID | Case | Source | Test |
|---|---|---|---|
| TS1 | Announced politely; high priority assertively | BU, RX | `a_toast_is_announced_politely_and_an_urgent_one_assertively` |
| TS2 | Region "Notifications" only with toasts; toast `dialog` (high: `alertdialog` with its text as description), non-modal; "Close" buttons; newest first | RAC, BU | `the_region_and_toast_semantics` |
| TS3 | Closes at 5 s, not at 4.9; the region goes | BU, RAC | `it_closes_after_five_seconds_and_not_before` |
| TS4 | Short timeouts raised to 5 s; `None` stays | S1, BU | `short_timeouts_are_raised_to_five_seconds_and_none_stays` |
| TS5 | Hover pauses; leaving resumes with the time left | RAC, BU, WCAG 2.2.1 | `hovering_pauses_and_leaving_resumes_with_the_time_left` |
| TS6 | Focus inside and a background window pause too | RAC, BU, RX | `focus_inside_and_a_background_window_pause_too` |
| TS7 | At most three; the rest wait and then get their whole time | RS, BU | `at_most_three_show_and_the_rest_wait_their_turn` |
| TS8 | F6 to the region and back; ignored with no toasts; Tab into toasts | RAC, BU | `f6_goes_to_the_region_and_back` |
| TS9 | Escape closes the focused toast; focus to the one left, then back | RX, RAC | `escape_closes_the_focused_toast_and_focus_moves_on_then_back` |
| TS10 | Escape outside the toasts is left for others | ours | `escape_outside_the_toasts_is_left_alone` |
| TS11 | Close, action, AT Click and programmatic close | BU, S1, RAC | `close_and_action_buttons_close_it` |
| TS12 | Closing a focused toast with its button moves focus on | RAC | `closing_a_focused_toast_with_its_button_moves_focus_on` |
| TS13 | A press on a toast doesn't close a popover | ours | `a_press_on_a_toast_does_not_close_a_popover` |
| TS14 | 60 toasts at once: three shown, each closes once | ours | `a_flood_of_toasts_stays_bounded_and_drains_in_order` |
| EF8 | Dialogs, popovers (animated), a tooltip and a toast are valid on every frame | ours | `dialogs_popovers_tooltips_and_toasts_are_valid_on_every_frame` |

Planted bugs: group `phase2-overlays` (33).

## Gallery (0019)

The demo app as an integration test: every component on one screen, the tree linted after every frame (`crates/bisque-gallery/tests/gallery.rs`).

| Id | What | Source | Test |
|---|---|---|---|
| GA1 | Every page renders with one page panel | ours | `every_page_renders_with_a_valid_tree` |
| GA2 | The sidebar tab list: Down through the pages, Home | APG | `the_sidebar_is_a_tab_list_driven_by_arrows` |
| GA3 | Tab through every page: several stops, no trap | WCAG 2.1.2 | `tabbing_through_every_page_never_traps_or_breaks` |
| GA4 | Dialog, alert dialog and four popovers open, trap and close | APG | `dialogs_open_trap_and_close` |
| GA5 | Toasts outlive a page switch, three show, all close | ours | `toasts_stay_across_pages_and_drain` |
| GA6 | A toolbar button's tooltip shows on focus | APG | `a_tooltip_shows_in_the_gallery` |
| GA7 | Locale and theme switches on three pages | ours | `theme_and_locale_switch_without_breaking_anything` |
| GA8 | Random keys and clicks on every page | ours | `random_input_on_every_page_keeps_the_tree_valid` |
| GA9 | No control under the side panels at 1180, 900, 760 px | ours | `no_control_hides_under_the_side_panels_at_any_width` |
| GA11 | The theme: Inter first, semibold headings, the accent in both palettes (0021) | ours | `the_theme_installs_inter_headings_and_both_palettes` |
| GA15 | Every target is 24 by 24 points or has room around it: every page, in two widths and right-to-left, and what opens from it (0085) | WCAG 2.5.8 | `every_target_is_large_enough_to_press` |
| GA16 | The check itself: what lies on top takes its part of a target; circles of 24 points | WCAG 2.5.8 | `the_target_check_measures_as_wcag_words_it` |
| GA17 | A press beside a small mark, or on the middle of a stepper's sign, is a press on it | WCAG 2.5.8 | `a_press_near_a_small_mark_is_a_press_on_it` |

## Phase 2, group 5, step 1: MenuButton and Menu (0020)

Sources: APG Menu Button and Menu (APG), React Aria `useMenuTrigger` / `useMenu` / `useMenuItem` tests (RX), Radix `DropdownMenu` (RS), Base UI `Menu` (BU).

### Menu core (unit + property)

| Id | What | Source | Test |
|---|---|---|---|
| MC1 | Keyboard and screen readers open on the first item; pointers on none | RX | `keyboard_and_screen_readers_land_on_the_first_item_pointers_on_none` |
| MC2 | First/last skip disabled items; none when all are disabled | RX, RS | `targets_skip_disabled_items` |
| MC3 | Space keeps checkable items open; everything else closes; keep_open wins | APG | `space_keeps_checkable_items_open_and_everything_else_closes` |
| MC4 | Property: the target is the first/last enabled item, in range | ours | `a_menu_opens_on_its_first_or_last_enabled_item` |

### MenuButton and Menu

| Id | What | Source | Test |
|---|---|---|---|
| MN1 | Trigger: haspopup=menu, expanded, controls only while open; the menu is named by it | APG, RX | `the_trigger_says_it_opens_a_menu_and_controls_it_only_while_open` |
| MN2 | Enter, Space, Down open on the first item; Up on the last | APG, RX | `enter_space_and_down_open_on_the_first_item_and_up_on_the_last` |
| MN3 | A mouse press opens with no item focused; its release doesn't close; Down/Up enter | RX, RS | `a_mouse_press_opens_with_no_item_focused_and_arrows_then_enter_the_menu` |
| MN4 | A second click on the trigger closes it | RS, BU | `clicking_the_trigger_again_closes_it` |
| MN5 | Arrows skip disabled items and wrap; Home/End | APG, RX | `arrows_move_skip_disabled_items_and_wrap_and_home_end_go_to_the_ends` |
| MN6 | `wrap(false)` stops at the ends | RX, RS | `without_wrap_the_ends_stop` |
| MN7 | Enter chooses, closes, focus back on the trigger | APG | `enter_chooses_an_item_closes_the_menu_and_focus_returns_to_the_trigger` |
| MN8 | Space on checkbox/radio items keeps the menu open; Enter closes; Space on an action closes | APG | `space_on_a_checkbox_or_radio_item_keeps_the_menu_open_and_enter_closes_it` |
| MN9 | A click chooses; a disabled item does nothing | RS, RX | `a_click_chooses_and_a_disabled_item_does_nothing` |
| MN10 | Press on the trigger, drag, release on an item chooses it | RS, BU | `press_on_the_trigger_drag_to_an_item_and_release_chooses_it` |
| MN11 | A drag released on a disabled item chooses nothing; then disarmed | ours | `a_drag_released_on_a_disabled_item_or_off_the_menu_chooses_nothing` |
| MN12 | The pointer moving onto an item focuses it without a ring; disabled items don't | RS, RX | `the_pointer_moving_onto_an_item_makes_it_current_without_a_focus_ring` |
| MN13 | A menu opening under a resting pointer highlights nothing | RS | `a_menu_opening_under_a_resting_pointer_highlights_nothing` |
| MN14 | Escape closes, focus back on the trigger; a second Escape passes | APG | `escape_closes_and_returns_focus_to_the_trigger` |
| MN15 | Tab / Shift+Tab close and move on from the trigger | APG, RX | `tab_closes_the_menu_and_moves_on_as_if_it_followed_its_trigger` |
| MN16 | Tab from a mouse-opened menu skips its items | ours | `tab_from_a_mouse_opened_menu_skips_its_items` |
| MN17 | A press outside closes; a press on another menu button switches | RS | `a_press_outside_closes_and_a_press_on_another_menu_button_switches` |
| MN18 | Typeahead jumps, cycles, skips disabled; Space is part of a search | APG, RX | `typeahead_jumps_cycles_skips_disabled_and_space_is_part_of_a_search` |
| MN19 | Typeahead from the trigger of a mouse-opened menu | RX | `typeahead_works_from_the_trigger_of_a_mouse_opened_menu` |
| MN20 | A screen reader's click opens on the first item and chooses items | RX | `a_screen_reader_click_opens_on_the_first_item_and_chooses_items` |
| MN21 | Roles, positions, set size, checked states, a named group, a separator | APG | `items_have_roles_positions_states_and_groups` |
| MN22 | A disabled trigger never opens | RX | `a_disabled_trigger_never_opens` |
| MN23 | `keep_open` menus stay open after choosing | RX | `keep_open_menus_stay_open_after_choosing` |
| MN24 | The screen reader hears the items and their roles | ours | `the_screen_reader_hears_the_menu_and_each_item` |
| MN25 | Fifty open/close rounds in five ways leave no overlay behind | ours | `opening_and_closing_fifty_times_in_every_way_leaves_nothing_behind` |
| MN26 | Holding Down cycles without breaking | ours | `holding_down_cycles_the_menu_without_breaking` |
| MN27 | 300 random keys and clicks: at most one menu, a valid tree | ours | `mashing_keys_and_clicks_keeps_one_menu_at_most_and_a_valid_tree` |
| MB1 | Model: 40 random menus × 40 random keys, focus/open/choices match the model | ours | `keys_on_random_menus_match_the_model` |
| MB2 | Model: typeahead on random menus lands on the enabled item for the letter | ours | `typeahead_on_random_menus_lands_on_an_enabled_item_starting_with_the_letter` |
| MB3 | Model: random pointer sweeps focus only enabled items; leaving keeps focus | ours | `pointer_sweeps_over_random_menus_focus_only_enabled_items` |
| EF9 | Every way of opening, moving and closing a menu is valid on every frame | ours | `menus_are_valid_on_every_frame` |
| GA10 | The gallery's menus page: open, choose, log | ours | `the_menus_page_opens_and_chooses` |

Planted bugs: group `phase2-menu` (33).

### Submenus and ContextMenu (0022)

Sources: APG Menu, Radix `DropdownMenu.Sub` / `ContextMenu` (RS), React Aria `SubmenuTrigger` (RX), Base UI / Floating UI `safePolygon` (BU, FU). Tests: `crates/bisque-ui/tests/submenu.rs`.

| ID | What | Source | Test |
|---|---|---|---|
| SM1 | A submenu item: haspopup=menu, expanded, controls only while open | APG | `a_submenu_item_says_it_opens_a_menu_and_controls_it_while_open` |
| SM2 | Right opens on the first item; Left and Escape close and focus the item | APG | `right_opens_on_the_first_item_left_and_escape_close_and_focus_the_item_again` |
| SM3 | Left in the top menu does nothing; Right on a plain item opens nothing | APG | `left_in_the_top_menu_does_nothing` |
| SM4 | Enter and Space open a submenu instead of choosing | APG, RX | `enter_and_space_open_a_submenu_instead_of_choosing` |
| SM5 | Choosing in a submenu closes every menu, focus back on the trigger | APG, RS | `choosing_in_a_submenu_closes_every_menu_and_focus_returns_to_the_trigger` |
| SM6 | Three levels by keys; choosing at the bottom closes all, nothing left on the stack | ours | `three_levels_open_with_keys_and_choosing_at_the_bottom_closes_them_all` |
| SM7 | RTL: Left opens, Right closes, the submenu opens to the left | APG, RS | `in_right_to_left_layouts_left_opens_right_closes_and_the_submenu_opens_to_the_left` |
| SM8 | Resting 100 ms opens it; focus stays on the item; into it, items take focus | RS, BU | `resting_on_a_submenu_item_opens_it_after_a_moment_without_moving_focus_in` |
| SM9 | Moving straight to another item closes it | BU | `moving_straight_to_another_item_closes_the_submenu` |
| SM10 | Diagonal travel across items keeps it open; crossed items don't take focus (a shared edge too) | FU safePolygon | `moving_diagonally_towards_the_submenu_across_other_items_keeps_it_open` |
| SM11 | A click opens a submenu; a click inside chooses | RS | `a_click_on_a_submenu_item_opens_it_and_a_click_inside_chooses` |
| SM12 | Press, drag through a submenu, release: chooses | ours | `press_drag_through_a_submenu_and_release_chooses` |
| SM13 | Focus moving to a sibling closes the submenu | APG | `moving_focus_to_another_item_of_the_parent_closes_the_submenu` |
| SM14 | Tab in a submenu closes every menu | RS | `tab_in_a_submenu_closes_every_menu` |
| SM15 | A screen reader's click on a submenu item opens on its first item | RX | `a_screen_reader_click_on_a_submenu_item_opens_it_on_its_first_item` |
| SM16 | Positions count per menu; typeahead inside submenus | APG | `submenu_items_count_in_their_own_menu_and_typeahead_reaches_them` |
| SM17 | The pointer leaving for empty space closes a hover-opened submenu; focus stays | BU | `the_pointer_leaving_for_empty_space_closes_a_hover_opened_submenu` |
| SM18 | A menu hidden with its submenu open comes back closed, and so does the submenu | ours | `a_menu_hidden_with_its_submenu_open_comes_back_closed` |
| CX1 | A right-click opens at the pointer on release, nothing focused; Down, Enter | RS, RX | `a_right_click_opens_the_context_menu_at_the_pointer_with_nothing_focused` |
| CX2 | Shift+F10 and the Menu key open on the first item; Escape returns focus | RS, WAI | `shift_f10_and_the_menu_key_open_it_on_the_first_item_and_escape_returns_focus` |
| CX3 | The ShowContextMenu action is offered and opens it | AccessKit | `a_screen_reader_can_show_the_context_menu` |
| CX4 | A second right-click moves it; a click outside closes it | RS | `a_second_right_click_moves_it_and_a_click_outside_closes_it` |
| CX5 | A right-click elsewhere or a disabled context menu opens nothing | ours | `a_right_click_elsewhere_or_a_disabled_context_menu_opens_nothing` |
| CX6 | Context menus have submenus; choosing returns focus to the target | RS | `a_context_menu_has_submenus_too` |
| SB1 | Battle: 12 seeds x 120 random keys through nested and context menus: one chain, focus inside, Escapes close all | ours | `random_keys_through_nested_menus_keep_one_chain_and_focus_inside_it` |
| SB2 | Battle: 8 seeds x 150 random pointer moves over open menus: one chain, nothing chosen | ours | `random_pointer_wandering_over_open_menus_keeps_one_chain` |
| EF10 | Nested and context menus are valid on every frame | ours | `nested_and_context_menus_are_valid_on_every_frame` |
| GA12 | The gallery's submenus and context menu | ours | `submenus_and_the_context_menu_work_in_the_gallery` |

Planted bugs: group `phase2-submenu` (27); `phase2-menu` updated for the shared menu body.

### Menubar (0023)

Sources: APG Menubar (Navigation and Editor Menubar examples), Radix `Menubar` (RS), React Aria (RX). Tests: `crates/bisque-ui/tests/menubar.rs`.

| ID | What | Source | Test |
|---|---|---|---|
| MBR1 | A named menubar of menuitems with haspopup=menu; disabled shows | APG | `the_bar_is_a_named_menubar_of_menuitems_that_open_menus` |
| MBR2 | One Tab stop that remembers the last item | APG | `the_bar_is_one_tab_stop_that_remembers_the_last_item` |
| MBR3 | Arrows, Home, End on the bar skip disabled and wrap | APG | `arrows_home_and_end_move_on_the_bar_skipping_disabled_and_wrapping` |
| MBR4 | Down, Enter, Space open on the first item; Up on the last | APG | `down_enter_and_space_open_on_the_first_item_and_up_on_the_last` |
| MBR5 | Right/Left inside a menu open the neighbour on its first item; Escape and a choice focus that menu's bar item | APG | `right_and_left_inside_a_menu_open_the_neighbouring_menu_on_its_first_item` |
| MBR6 | Right on a submenu item opens it; Right inside it goes to the next menu | APG | `right_on_a_submenu_item_opens_it_and_right_inside_it_goes_to_the_next_menu` |
| MBR7 | Escape closes the menu and focuses its bar item | APG | `escape_closes_the_menu_and_focuses_its_bar_item` |
| MBR8 | Choosing closes; focus on the bar item | APG | `choosing_closes_and_focus_returns_to_the_bar_item` |
| MBR9 | With a menu open, arrows on the bar switch it | APG, RS | `with_a_menu_open_arrows_on_the_bar_switch_the_open_menu` |
| MBR10 | Hover alone opens nothing; a click toggles; sliding along the bar switches; disabled menus don't | RS | `a_click_toggles_and_the_pointer_moving_along_the_bar_switches_menus` |
| MBR11 | Press on the bar, drag into the menu, release: chooses | ours | `press_on_the_bar_drag_into_the_menu_and_release_chooses` |
| MBR12 | RTL: the arrows are mirrored | APG | `in_right_to_left_layouts_the_arrows_are_mirrored` |
| MBR13 | wrap(false): the ends stop, on the bar and between menus | APG | `without_wrap_the_ends_stop` |
| MBR14 | Space on a checkbox item keeps the menu open | APG | `space_on_a_checkbox_item_keeps_the_menu_open` |
| MBR15 | A screen reader's click opens a bar menu on its first item | RX | `a_screen_reader_click_opens_a_bar_menu_on_its_first_item` |
| MBR16 | A bar hidden with a menu open comes back closed | ours | `a_bar_hidden_with_a_menu_open_comes_back_closed` |
| MBR17 | A press outside closes the open menu | APG | `a_press_outside_closes_the_open_menu` |
| MBR18 | The output names the open menu on every frame of a switch | ours | `the_output_names_the_open_menu_on_every_frame_of_a_switch` |
| MBR19 | A menu disabled while open closes | ours | `a_menu_disabled_while_open_closes` |
| MBB1 | Battle: 12 seeds x 150 random keys (RTL, no wrap mixed): one chain, never the disabled menu, focus in the bar or its menus, Escapes close all | ours | `random_keys_on_the_bar_keep_at_most_one_menu_chain_and_focus_in_the_bar_or_its_menus` |
| MBB2 | Battle: 8 seeds x 100 random clicks and hovers: one menu, never the disabled one, the output agrees, nothing chosen | ours | `random_pointer_moves_and_clicks_on_the_bar_keep_one_menu` |
| EF11 | Menubars are valid on every frame | ours | `menubars_are_valid_on_every_frame` |
| GA13 | The gallery's menubar: move, open, Right to the next menu, choose | ours | `the_gallery_menubar_moves_opens_and_chooses` |

Planted bugs: group `phase2-menubar` (25); seven older plants widened to stay unique.

### The safe triangle in nested menus (0024)

Property: any straight move faster than a crawl from a submenu's item into its open submenu keeps the chain on every frame, lets nothing crossed take focus, and ends on the item under the pointer. Tests: `crates/bisque-ui/tests/safe_triangle.rs` (`SAFE_TRIANGLE_SCALE=N` for more trials).

| ID | What | Source | Test |
|---|---|---|---|
| ST1 | Dives from the top left (submenus open right), 3 levels, 30/60/144 fps | FU safePolygon | `dives_from_the_top_left_where_submenus_open_to_the_right` |
| ST2 | Dives from the top right (submenus flip left) | FU | `dives_from_the_top_right_where_submenus_flip_to_the_left` |
| ST3 | Dives from the bottom left (menus open upwards, submenus shift) | FU | `dives_from_the_bottom_left_where_menus_open_upwards_and_submenus_shift` |
| ST4 | Dives from the bottom right (everything flips) | FU | `dives_from_the_bottom_right_where_everything_flips` |
| ST5 | Dives from the middle | FU | `dives_from_the_middle` |
| ST6 | Dives in right-to-left layouts | FU, APG | `dives_in_right_to_left_layouts` |
| ST7 | Dives in context menus opened at the edges | RS | `dives_in_context_menus_opened_at_the_edges` |
| ST8 | Dives in narrow windows (level 3 flips over level 1) | ours | `dives_in_narrow_windows_where_submenus_overlap_their_ancestors` |
| ST9 | Dives in a menubar, LTR and RTL | RS | `dives_in_a_menubar` |
| ST10 | Stopping on a sibling closes the submenu and focuses the sibling at once | FU, RS | `stopping_on_a_sibling_on_the_way_closes_the_submenu_and_focuses_the_sibling` |
| ST11 | Turning away closes it at once | FU | `turning_away_from_the_submenu_closes_it_at_once` |
| ST12 | A crawl isn't heading for it | FU | `crawling_towards_the_submenu_is_not_heading_for_it` |
| ST13 | From level 3 back to a level-1 item closes both | ours | `heading_from_level_three_back_to_a_level_one_sibling_closes_both_submenus` |
| ST14 | Keyboard focus in level 2 keeps it when the pointer wanders | RS | `the_keyboard_inside_a_submenu_keeps_it_when_the_pointer_wanders_off` |
| ST15 | Keyboard focus two levels down keeps the whole chain | ours | `keyboard_focus_two_levels_down_keeps_the_whole_chain_when_the_pointer_wanders_off` |
| ST16 | 30 round trips between levels leave nothing open | ours | `many_round_trips_between_levels_never_leave_a_menu_behind` |

Planted bugs: group `phase2-safe-triangle` (6).

### Crisp gallery text (0025)

| ID | What | Source | Test |
|---|---|---|---|
| GA14 | No sub-pixel binning; every text style a whole number of pixels at 100/125/150/175 % | ours | `text_is_crisp_no_subpixel_binning_and_whole_pixel_sizes_at_any_scale` |

### Group 5 closed: what is heard, long press, Expand (0026)

Tests: `crates/bisque-ui/tests/{menu,submenu,menubar,at_expand}.rs`; snapshots in `tests/snapshots/` (four `sr_*`, four `tree_*`).

| ID | What | Source | Test |
|---|---|---|---|
| MS1 | A menu button session, heard | APG, ARIA-AT | `apg_menu_button_session` |
| MS2 | Submenus, heard | APG | `apg_submenu_session` |
| MS3 | A context menu, heard | ours | `context_menu_session` |
| MS4 | A menubar, heard | APG | `apg_menubar_session` |
| MS5 | Trees: menu, submenu, context menu, menubar | APG | `tree_of_an_open_menu`, `tree_of_open_submenus`, `tree_of_an_open_context_menu`, `tree_of_a_menubar_with_a_menu_open` |
| CX7 | A long press opens at the finger; holding on and lifting change nothing; a tap then chooses | RX, RS | `a_long_press_opens_the_context_menu_under_the_finger_and_lifting_chooses_nothing` |
| CX8 | A tap, a drag, a press elsewhere, a disabled menu: nothing opens | RX | `a_tap_or_a_finger_that_moves_away_opens_no_context_menu` |
| CX9 | A tap outside closes it, five times over | ours | `a_long_press_menu_closes_on_a_tap_outside_and_opens_again` |
| CX10 | A long mouse press isn't a long press | RS | `a_long_mouse_press_is_not_a_long_press` |
| AE1 | Expand opens a menu (button, bar) on its first item, Collapse closes it; the state it has already changes nothing | UIA ExpandCollapse | `expand_opens_a_menu_on_its_first_item_and_collapse_closes_it` |
| AE2 | Expand and Collapse on a submenu item; focus comes back to it | UIA | `expand_and_collapse_work_on_a_submenu_item` |
| AE3 | Expand on a dialog's trigger | UIA | `expand_opens_a_dialog_through_its_trigger` |
| AE4 | Expand and Collapse on a combobox's button | UIA | `expand_and_collapse_work_on_a_comboboxs_button` |
| AE5 | Disabled things neither offer nor obey it | ours | `disabled_things_do_not_expand` |
| AE6 | Under a modal dialog the page ignores Expand and ShowContextMenu | ARIA `aria-modal` | `nothing_on_the_page_expands_under_a_modal_dialog` |
| AE7 | Stress: 100 mixed requests: one menu at most, nothing left | ours | `a_hundred_mixed_expand_and_collapse_requests_leave_nothing_open` |

Planted bugs: group `expand-action` (8).

## Phase 2, group 6, step 1: ListBox (0027)

Tests: `crates/bisque-ui/tests/listbox.rs`, `crates/bisque-core/src/listbox/tests.rs`; snapshots `sr_*` and `tree_*` in `tests/snapshots/`.

| ID | What | Source | Test |
|---|---|---|---|
| LB1 | Roles, names, selected, position, multiselectable; an action list has no selected state | APG | `apg_the_list_and_its_options_say_what_they_are` |
| LB2 | Sections are named groups; positions count over the whole list; headings are hidden | APG grouped | `apg_grouped_options_sit_in_named_groups_and_count_over_the_whole_list` |
| LB3 | A disabled list: no Tab stop, ignores everything | ours | `a_disabled_list_is_no_tab_stop_and_ignores_everything` |
| LB4 | One Tab stop, entering on the selection or the first | APG | `apg_one_tab_stop_that_enters_on_the_selection_or_the_first_option` |
| LB5 | Arrows, Home, End; disabled skipped; ends; wrap | APG, RS | `apg_arrows_home_and_end_move_skip_disabled_and_stop_at_the_ends` |
| LB6 | Space and Enter select and deselect; `disallow_empty` | RS | `space_and_enter_select_and_deselect_in_a_single_list` |
| LB7 | Selection follows focus, not on entering | APG | `selection_follows_focus_when_asked_but_not_on_entering` |
| LB8 | Multiple, recommended model | APG | `apg_multiple_selection_with_the_recommended_model` |
| LB9 | Shift+Space | APG | `apg_shift_space_selects_from_the_last_selected_option` |
| LB10 | Multiple, alternative model | APG | `apg_the_alternative_model_moves_the_selection_and_ctrl_keeps_it` |
| LB11 | A range whose anchor was removed | Base UI | `a_range_goes_on_after_its_anchor_was_removed` |
| LB12 | Typeahead: find, cycle, Space inside a search, shortcuts aren't typing | APG, RS | `typeahead_finds_cycles_and_takes_space_into_the_search` |
| LB13 | Horizontal, RTL | APG, RS | `a_horizontal_list_also_takes_left_and_right_swapped_in_rtl` |
| LB14 | Page keys move by what is in view | RS | `page_keys_move_by_what_is_in_view` |
| LB15 | Actions: Enter, double click | RS | `enter_and_a_double_click_run_the_action_and_a_click_selects` |
| LB16 | An action list | RS | `an_action_list_acts_on_every_kind_of_press` |
| LB17 | Unused keys reach the app | RS | `keys_the_list_does_not_use_reach_the_app` |
| LB18 | Select on release, cancel outside, focus, ring | WCAG 2.5.2 | `a_click_selects_on_release_and_focuses_the_list` |
| LB19 | Ctrl+click, Shift+click | RS | `react_aria_ctrl_click_toggles_and_shift_click_selects_a_range` |
| LB20 | A tap selects, a scrolling finger doesn't | RS | `a_tap_selects_and_a_finger_that_scrolls_does_not` |
| LB21 | Hovering changes nothing | APG | `hovering_changes_nothing` |
| LB22 | Screen readers focus and choose any option | UIA SelectionItem | `a_screen_reader_can_focus_and_choose_any_option` |
| LB23 | Heard: a session, and groups said once | APG, ARIA-AT | `apg_listbox_session`, `a_grouped_list_says_each_group_once` |
| LB24 | The current option is removed, the list emptied, reordered | RS | `react_aria_a_removed_current_option_hands_over_to_the_next`, `reordering_keeps_the_current_option_and_the_selection` |
| LB25 | 10,000 rows: only those in view; the keyboard is followed, also while the wheel still turns; the current one stays in the tree | RS virtualizer | `a_long_list_shows_only_its_rows_and_follows_the_keyboard` |
| LB26 | A section's heading scrolls in with its first option | ours | `a_long_grouped_list_scrolls_a_sections_heading_in_with_its_first_option` |
| LB27 | Escape in a dialog: clear, then close | RS | `react_aria_escape_clears_first_and_closes_the_dialog_next` |
| LB28 | Two lists of one name; a list in a toolbar | ours | `two_lists_with_one_name_and_a_list_in_a_toolbar_stay_apart` |
| LB29 | Many keys in one frame; held keys | egui | `many_keys_in_one_frame_all_count_in_order`, `held_keys_move_on_but_select_once` |
| LB30 | Random keys on random lists match a model | ours | `keys_on_random_lists_match_the_model` |
| LB31 | A storm of every input and changing items | ours | `a_storm_of_input_keeps_the_tree_valid_and_the_selection_legal` |
| LB32 | 10,000 rows, all selected, under 8 ms a frame | ours | `speed_a_ten_thousand_row_list_stays_fast` |
| LB33 | How it was pressed is reported | RS | `how_it_was_pressed_is_reported` |
| LB34 | Every frame is a valid tree while rows come and go | 0014 | `a_virtualized_grouped_listbox_is_valid_on_every_frame` |
| LB35 | Core: 2000 random sessions keep the current option usable and the selection legal | ours | `the_current_option_is_always_usable_and_the_selection_always_legal` |
| LB36 | Rows and options map both ways for every arrangement of sections | ours | `rows_and_options_map_both_ways_whatever_the_sections` |
| LB37 | Selection fixes: move onto a selected item, lost anchor, select all in an empty list | RS | `a_plain_move_onto_a_selected_item_selects_only_it`, `a_range_whose_anchor_is_gone_starts_anew`, `select_all_with_nothing_to_select_selects_nothing_later_either` |
| LB38 | The gallery page | ours | `the_list_box_page_selects_opens_and_scrolls` |
| LT13 | Lint: options may sit in a group, only inside a listbox | ARIA 1.2 | `options_may_sit_in_a_group_but_only_inside_a_listbox` |

Planted bugs: groups `phase2-listbox` (39) and `phase2-listbox-lint` (1).

## Phase 2, group 6, step 2: Select (0028)

Tests: `crates/bisque-ui/tests/select.rs`; snapshots `sr_*` and `tree_*` in `tests/snapshots/`.

| ID | What | Source | Test |
|---|---|---|---|
| SE1 | Combobox role, value, haspopup, expanded, controls; the tree | APG | `apg_the_trigger_is_a_combobox_with_its_value_and_its_list` |
| SE2 | Placeholder; a value that isn't an option | RS | `react_aria_the_placeholder_shows_until_something_is_chosen` |
| SE3 | Disabled or empty: never opens, closes if it was open | RS | `a_disabled_or_empty_select_never_opens` |
| SE4 | Every key that opens it, where it starts, Escape back | APG, RS | `apg_keys_on_the_closed_trigger_open_the_list` |
| SE5 | Enter, Space, Alt+Up choose and close | APG | `apg_enter_space_and_alt_up_choose_and_close` |
| SE6 | Choosing the chosen option closes | RS | `choosing_the_chosen_option_again_closes_and_keeps_it` |
| SE7 | Tab and Shift+Tab choose and move on | APG | `apg_tab_chooses_the_current_option_and_moves_on` |
| SE8 | Typing on the closed trigger | RS | `react_aria_typing_on_the_closed_trigger_chooses_without_opening` |
| SE9 | Space inside a search | RS | `space_inside_a_search_does_not_open` |
| SE10 | Typing in the open list | APG | `typing_in_the_open_list_moves_and_chooses_only_with_enter` |
| SE11 | Keys in the frame that opens it | egui | `keys_in_the_very_frame_that_opens_it_are_not_lost`, `a_key_pressed_and_released_in_one_frame_only_opens_it`, `keys_after_a_choice_in_the_same_frame_do_not_change_it` |
| SE12 | Held keys act once | egui | `holding_a_key_opens_or_chooses_once` |
| SE13 | Unused keys reach the app | RS | `keys_the_select_does_not_use_reach_the_app` |
| SE14 | Click opens on the way down, click chooses; keys right after | Base UI | `a_click_opens_and_a_click_chooses`, `keys_work_right_after_a_click_opened_it` |
| SE15 | Press, drag, release: chooses, stays on a disabled option, cancels outside | Base UI | `base_ui_press_drag_and_release_on_an_option_chooses_it` |
| SE16 | A press on the open trigger, or outside, closes | Base UI | `a_press_on_the_open_trigger_closes_and_one_outside_too` |
| SE17 | Hovering moves the current option, a resting pointer doesn't | Base UI | `hovering_moves_the_current_option_but_a_resting_pointer_does_not` |
| SE18 | Touch | RS | `touch_opens_and_chooses_with_taps` |
| SE19 | Multiple selection; `keep_open` | RS | `react_aria_multiple_selection_stays_open_and_joins_the_labels`, `react_aria_keep_open_overrides_both_ways` |
| SE20 | Screen readers open, choose, close | UIA | `a_screen_reader_can_open_choose_and_close` |
| SE21 | Heard | APG, ARIA-AT | `apg_select_session` |
| SE22 | As wide as the trigger; flips, shrinks to the room | Floating UI | `the_popup_is_as_wide_as_the_trigger_and_fits_the_window` |
| SE23 | 10,000 options: opens with the chosen one in view; under 8 ms a frame | ours | `a_long_list_opens_with_the_chosen_option_in_view`, `speed_a_ten_thousand_option_select_stays_fast_open_and_closed` |
| SE24 | It disappears, or its options change, while open | RS | `a_select_that_disappears_while_open_leaves_nothing_behind`, `options_that_change_while_open_keep_the_list_usable` |
| SE25 | In a dialog, in a toolbar | Base UI | `base_ui_in_a_dialog_escape_closes_the_list_first`, `in_a_toolbar_it_is_one_item` |
| SE26 | Random keys match a model; focus is never lost | ours | `random_keys_match_the_model` |
| SE27 | A storm of every input leaves nothing open | ours | `a_storm_of_input_keeps_the_tree_valid_and_leaves_nothing_open` |
| SE28 | Every frame is a valid tree | 0014 | `a_select_is_valid_on_every_frame` |
| SE29 | How it was chosen; the gallery page | RS | `how_it_was_chosen_is_reported`, `the_select_page_opens_chooses_and_types` |
| LB39 | Core: where a popup's list starts; choosing again is reported | APG | `opening_starts_at_the_selection_or_the_asked_end`, `choosing_the_selected_option_again_is_reported_though_nothing_changed` |
| C30 | Combobox: an arrow key right after the wheel keeps the option in view | egui | `an_arrow_key_right_after_the_wheel_keeps_the_option_in_view` |

Planted bugs: group `phase2-select` (33).

### Positions in a set (0029)

| ID | Case | Source | Test |
|---|---|---|---|
| SPS1 | Read as AccessKit's adapters do: from 0 on the item, the size on an ancestor, never the item's own | AccessKit | `accesskit_positions_count_from_zero_and_the_container_has_the_size` |
| SPS2 | Combobox, ListBox, menus, radios and tabs say "N of M" that way | Core-AAM | `options_carry_position_selection_and_disabled_state`, `items_have_roles_positions_states_and_groups`, probe P3, P11, P13, P22, P27 |

Planted bugs: group `set-position` in `xtask/mutants.txt` (16).

### Combobox: multiple selection and sections (0030)

| ID | Case | Source | Test |
|---|---|---|---|
| CM1 | Enter toggles, the list stays open, arrows go on from there; `aria-multiselectable`, `aria-selected`; the input is described by the choice | RA, Base UI | `react_aria_multiple_selection_toggles_and_stays_open`, core `react_aria_multiple_enter_toggles_and_the_list_stays_open` |
| CM2 | A click, a tap and AT Click toggle; focus stays in the input; disabled options don't | RA | `a_click_a_tap_and_a_screen_reader_toggle_and_focus_stays_in_the_input`, core `multiple_disabled_options_are_not_toggled` |
| CM3 | Choosing while filtering empties the text and shows the whole list, with the option in view; the wheel is free afterwards | Base UI, own | `base_ui_choosing_while_filtering_empties_the_input`, `choosing_while_filtering_keeps_the_option_in_view_of_the_whole_list` |
| CM4 | Tab and Shift+Tab choose nothing and move on | RA | `react_aria_tab_chooses_nothing_and_moves_on` |
| CM5 | The choice survives editing and every way of closing; closing empties the text | RA, Base UI | `react_aria_the_choice_survives_editing_and_every_way_of_closing`, core `multiple_the_text_is_only_a_search` |
| CM6 | Ctrl+A selects the text, not the options | RA | `react_aria_select_all_in_the_input_selects_text_not_options` |
| CM7 | Custom text and the choice are independent | RA | `react_aria_custom_text_stays_beside_the_choice` |
| CM8 | Opens on the first chosen option that can be highlighted | RA | `react_aria_it_opens_on_the_first_chosen_option`, core `multiple_opens_on_the_first_chosen_option` |
| CM9 | Sections are named groups around their options; "N of M" counts over the list; headings can't be chosen | APG listbox | `sections_are_named_groups_and_options_count_over_the_whole_list` |
| CM10 | Sections without a match disappear; the others keep their id | Base UI | `base_ui_sections_without_a_match_disappear` (core and ui) |
| CM11 | A section's first option brings its heading into view | own | `the_first_option_of_a_section_brings_its_heading_into_view` |
| CM12 | Automatic highlight: works with multiple selection; a caret key drops it until the text changes | Base UI, RA | `base_ui_auto_highlight_works_in_a_multiple_list`, `a_caret_key_drops_an_automatic_highlight_so_tab_chooses_nothing`, core `caret_keys_drop_an_automatic_highlight_until_the_text_changes` |
| CM13 | What a screen reader hears; the tree | own | `screen_reader_hears_the_choice_and_the_groups`, `the_open_tree_with_sections` |
| CM14 | Any input: the choice only changes by toggles of enabled options; sections cover the options shown | own | fz `multiple_combobox_invariants`, `a_storm_of_input_only_changes_the_choice_by_toggles` |
| CM15 | Valid on every frame | egui | `a_multiple_combobox_with_sections_is_valid_on_every_frame` |
| CM16 | 10k options in 100 sections, none or all chosen: < 8 ms moving, < 40 ms typing | own | st `speed_a_multiple_combobox_with_ten_thousand_options_in_sections_stays_fast` |
| CM17 | The gallery page | own | `the_combobox_page_chooses_in_sections_and_several` |

Planted bugs: group `phase2-combobox` (22).

### Autocomplete (0031)

| ID | Case | Source | Test |
|---|---|---|---|
| AC1 | An editable combobox without a trigger; suggestions have positions and no selected state | APG, ARIA | `it_is_an_editable_combobox_without_a_trigger` |
| AC2 | `aria-autocomplete` says what it does | ARIA | `aria_autocomplete_says_what_it_does` |
| AC3 | Typing opens the matches; Enter, a click, a tap and AT Click fill the field; each change is reported | RA | `react_aria_typing_opens_the_matches_and_choosing_fills_the_input`, `react_aria_a_press_a_tap_and_a_screen_reader_choose`, core `free_text_is_the_value_and_a_suggestion_fills_it_in` |
| AC4 | No list without a match or without text | RA | `react_aria_no_list_without_a_match_or_without_text`, core `free_text_no_list_shows_without_suggestions_and_none_for_no_text` |
| AC5 | Arrows open the whole list, on the suggestion the text names | RA, own | `react_aria_arrows_open_the_whole_list`, core `free_text_opens_on_the_suggestion_it_names` |
| AC6 | Enter without a highlight submits, once while held, not with Ctrl; the app may clear the text then | Base UI, own | `base_ui_enter_without_a_highlight_submits_the_text`, `holding_enter_submits_once`, `the_app_can_clear_the_text_when_it_is_submitted` |
| AC7 | Escape closes and keeps the text; the next one is the app's | Base UI | `escape_closes_the_list_keeps_the_text_and_then_belongs_to_the_app`, core `free_text_takes_enter_only_with_a_highlight_and_escape_only_while_open` |
| AC8 | Tab and leaving keep the typed text | Base UI | `base_ui_tab_and_leaving_keep_the_typed_text`, core `free_text_tab_and_leaving_keep_what_was_typed` |
| AC9 | Inline: the field follows the keyboard, not the pointer; the value and the filter stay with the typed text; Escape puts it back | Base UI | `base_ui_inline_shows_the_highlight_and_the_value_stays_what_was_typed`, core `base_ui_inline_the_text_follows_the_keyboard_and_filtering_the_typed_text`, `inline_page_keys_complete_and_opening_completes_too` |
| AC10 | Inline: accepted by Enter, Tab, leaving, a caret key and editing | APG, own | `inline_a_suggestion_is_accepted_by_enter_tab_a_click_elsewhere_and_a_caret_key`, `base_ui_inline_typing_goes_on_after_the_suggestion`, `apg_backspace_after_a_suggestion_edits_it`, core `inline_a_completion_is_accepted_by_tab_leaving_a_caret_key_and_editing` |
| AC11 | A value set by the app replaces a completion, which also goes with its option | Base UI | `base_ui_a_value_set_by_the_app_replaces_the_suggestion`, core `inline_a_completion_goes_when_its_option_does_or_the_caller_sets_the_value` |
| AC12 | Suggestions that arrive later open the list, unless Enter, Escape, Tab or leaving called it off | Base UI | `base_ui_suggestions_that_arrive_later_open_the_list`, core `free_text_enter_escape_tab_and_blur_call_off_a_waiting_list` |
| AC13 | Automatic highlight: Enter chooses the first, the typing isn't overwritten, also for suggestions that arrive after a caret key | Base UI | `base_ui_auto_highlight_makes_enter_choose_the_first`, core `inline_an_automatic_highlight_does_not_overwrite_the_typing`, `an_automatic_highlight_takes_suggestions_that_arrive_after_a_caret_key_and_typing` |
| AC14 | Enter that commits IME text neither chooses nor submits | Base UI | `base_ui_enter_that_commits_ime_text_neither_chooses_nor_submits` |
| AC15 | Disabled; sections; what a screen reader hears | RA, own | `react_aria_disabled_takes_nothing`, `sections_group_the_suggestions`, `screen_reader_hears_an_autocomplete` |
| AC16 | Any input: the value changes only as above, and every change is reported | own | fz `free_text_invariants`, `a_storm_of_input_reports_every_change` |
| AC17 | Valid on every frame; 10k suggestions: < 8 ms moving, < 40 ms typing; the gallery cards | egui, own | `an_autocomplete_is_valid_on_every_frame`, st `speed_an_autocomplete_over_ten_thousand_suggestions_stays_fast`, `the_autocompletes_suggest_complete_and_search` |
| C31 | Combobox and Autocomplete: typing goes on at the end of a text that was filled in | egui | `typing_goes_on_at_the_end_after_a_choice`, `typing_goes_on_at_the_end_of_a_suggestion` |
| C32 | Combobox: Backspace and Delete in an empty input do nothing | egui | `backspace_and_delete_in_an_empty_input_do_nothing` |

Planted bugs: group `phase2-autocomplete` (30).

## Phase 2, group 7, step 1: ScrollArea (0032)

| ID | Case | Source | Test |
|---|---|---|---|
| SA1 | The thumb shows how much there is and where; content that shrinks keeps the offset in range | Base UI, Radix | `base_ui_the_thumb_shows_how_much_there_is_and_where`, core pp `the_thumb_and_the_offset_agree` |
| SA2 | No bar and no Tab stop without overflow, unless the bars always show | Radix, Base UI | `radix_no_bar_without_overflow_unless_always` |
| SA3 | The content doesn't change width when it starts to overflow | CSS `scrollbar-gutter` | `the_content_does_not_jump_when_it_starts_to_overflow` |
| SA4 | Dragging the thumb: from where it is held, beside the track, to both ends | Base UI | `base_ui_dragging_the_thumb_scrolls_and_stops_at_the_ends` |
| SA5 | A press on the track jumps there and drags on; a quick click within one frame counts; other buttons do nothing | Base UI | `base_ui_a_press_on_the_track_jumps_there_and_can_be_dragged_on`, `base_ui_other_buttons_do_nothing_on_a_bar` |
| SA6 | A press on a bar leaves focus where it is, also in a text field | Base UI, native bars | `base_ui_pressing_a_bar_leaves_focus_where_it_is`, `dragging_a_bar_leaves_a_text_field_editing` |
| SA7 | The wheel, over the content and over the bar | Base UI | `the_wheel_scrolls_over_the_content_and_over_the_bar` |
| SA8 | At an end the wheel goes on to the area around it | Base UI | `base_ui_the_wheel_goes_on_to_the_area_around_it_at_an_end` |
| SA9 | Every scrolling key; sideways; several in one frame; a key stops what is left of a wheel turn | WCAG 2.1.1, browsers, egui | `wcag_2_1_1_every_scrolling_key`, `keys_scroll_sideways`, `several_keys_in_one_frame_all_count`, `a_key_stops_what_is_left_of_a_wheel_turn` |
| SA10 | A key that moves nothing is the app's | browsers | `a_key_that_moves_nothing_is_left_for_the_app` |
| SA11 | A click on the content focuses it, touch doesn't; it can be left out of the Tab order | browsers | `a_click_on_the_content_focuses_it_for_the_keyboard`, `a_touch_drag_scrolls_the_content`, `not_focusable_if_the_app_says_so` |
| SA12 | A control that gets focus scrolls into view, once, and no further than it has to | WCAG 2.4.11 | `wcag_2_4_11_a_control_that_gets_focus_scrolls_into_view` |
| SA13 | Bars that come and go: with the pointer or with scrolling, held while used; a hidden bar takes no presses | Radix | `radix_hover_bars_come_with_the_pointer_and_go_after_a_while`, `radix_scroll_bars_come_with_scrolling_and_stay_while_used`, `a_hidden_bar_does_not_eat_presses_on_the_content`, core pp `overlay_bars_never_stay_or_vanish_early` |
| SA14 | `scrolling` is only the user's, and ends; what is hidden beyond each edge | Base UI | `base_ui_scrolling_is_only_the_users_and_ends`, `base_ui_what_is_hidden_beyond_each_edge` |
| SA15 | Two bars leave the corner free | Radix, Base UI | `base_ui_two_bars_leave_the_corner_free` |
| SA16 | Right-to-left: starts at the right, bar on the left, page keys mirrored | Base UI, browsers | `base_ui_right_to_left` |
| SA17 | Role, name, position, possible actions; the bars aren't in the tree | ARIA, Base UI | `it_is_a_named_scroll_view_with_its_position`, `screen_reader_hears_a_scroll_area` |
| SA18 | Assistive-technology scrolling: page, line, exact offset, never another area, not under a modal or disabled | AccessKit, egui | `a_screen_reader_scrolls_it`, `a_modal_dialog_keeps_requests_and_keys_from_it`, `disabled_nothing_scrolls_it` |
| SA19 | An item beyond the edge can be brought into view | UIA ScrollItem | `a_screen_reader_brings_an_item_into_view` |
| SA20 | Below the fold of another scroll area it keeps its height | egui | `below_the_fold_of_another_area_it_keeps_its_height` |
| SA21 | Any input: offset and thumb in range | own | `a_storm_of_input_never_leaves_the_range` |
| SA22 | Only rows in view are laid out; 10k rows: < 8 ms per frame; valid on every frame; the gallery page | egui, own | `rows_out_of_view_are_not_laid_out`, st `speed_scrolling_ten_thousand_rows_stays_fast`, `a_scroll_area_is_valid_on_every_frame`, `the_scroll_area_page_scrolls_by_keyboard` |

Planted bugs: group `phase2-scroll-area` (38).

### Several clicks or keys in one slow frame (0033)

| ID | Case | Source | Test |
|---|---|---|---|
| SF1 | Every click on a button is counted | browsers | st `ten_clicks_inside_one_slow_frame_all_count` |
| SF2 | Two clicks on a checkbox, switch or disclosure cancel out, three don't; a panel that must stay open does | browsers | st `two_clicks_on_a_checkbox_in_one_slow_frame_cancel_out`, st `clicks_in_one_slow_frame_on_a_switch_and_a_disclosure` |
| SF3 | Every arrow key counts in a combobox, a list box, a radio group and a slider | browsers | st `many_repeats_in_one_frame_all_count`, `many_keys_in_one_frame_all_count_in_order`, `a_hundred_arrow_presses_in_one_frame_land_exactly`, `a_hundred_presses_in_one_frame_and_fast_clicks` |

Planted bugs: group `phase2-slow-frames` (6).

## Phase 2, group 7, step 2: Tree (0034)

| ID | Case | Source | Test |
|---|---|---|---|
| TR1 | Roles, name, level, place in its set, expanded only on parents, selected, disabled; a group is as large as its nodes | APG | `apg_the_tree_and_its_nodes_say_what_they_are`, core `nodes_know_their_place` |
| TR2 | Children are grouped inside their parent | APG | `apg_children_are_grouped_inside_their_parent` (snapshot) |
| TR3 | One Tab stop; enters on the selected node, the closed one around it, or the first | APG | `apg_one_tab_stop_that_enters_on_the_selection_or_the_first_node`, core `apg_entering_goes_to_the_selected_node_or_the_closed_one_around_it` |
| TR4 | Right opens, then goes in; Left goes out, then closes; neither selects | APG, React Aria | `apg_right_opens_then_enters_and_left_leaves_then_closes`, core `apg_right_…`, `apg_left_…` |
| TR5 | Right-to-left | React Aria | `react_aria_left_and_right_swap_in_rtl` |
| TR6 | Down, Up, Home, End among what shows; disabled skipped | APG, React Aria | `react_aria_arrows_home_and_end_go_through_what_shows`, core `apg_moving_skips_what_does_not_show_and_what_is_disabled` |
| TR7 | `*` opens the siblings, not what is in them | APG | `apg_asterisk_opens_every_sibling`, core `apg_star_opens_the_siblings_only` |
| TR8 | Typeahead finds only what shows | APG, React Aria | `react_aria_typeahead_finds_only_what_shows` |
| TR9 | With selection, Enter, Space and a click select and open nothing | React Aria | `react_aria_enter_and_space_select_and_open_nothing`, `a_click_on_the_node_selects_it_and_keeps_focus` |
| TR10 | With an action Enter runs it; the arrows still open | React Aria | `react_aria_with_an_action_enter_acts_and_opens_nothing` |
| TR11 | Without either, Enter and a click open a parent and run an end node | APG navigation | `apg_without_selection_enter_and_a_click_open_a_parent_and_run_an_end_node` |
| TR12 | Ranges over what shows; closing deselects nothing; Ctrl+A takes closed nodes, and deselecting one keeps them | APG | `apg_multiple_selection_over_open_and_closed_nodes`, core `apg_select_all_…`, `a_range_runs_over_what_shows` |
| TR13 | Selection follows focus; opening isn't moving | APG | `selection_follows_focus_when_asked` |
| TR14 | Unused keys and Alt combinations are the app's | own | `keys_the_tree_does_not_use_reach_the_app` |
| TR15 | The toggle opens and closes, selects nothing, never runs the action; a press that leaves it does nothing | React Aria | `react_aria_the_toggle_opens_and_closes_without_selecting`, `a_double_click_on_a_toggle_opens_and_closes_and_never_acts`, `a_press_that_leaves_the_toggle_for_its_node_does_nothing` |
| TR16 | A finger that scrolls neither selects nor opens | own | `a_finger_that_scrolls_neither_selects_nor_opens` |
| TR17 | Assistive technology: expand, collapse, focus, choose; asking for what it already is does nothing | AccessKit | `a_screen_reader_can_open_close_focus_and_choose`, P32 |
| TR18 | What a screen reader says, with the level | NVDA | `apg_tree_session` (snapshot) |
| TR19 | Children loaded when their node opens | React Aria | `react_aria_children_loaded_when_a_node_opens` |
| TR20 | Closing around or removing the current node; an empty tree keeps focus | React Aria | `react_aria_closing_or_removing_around_the_current_node_keeps_a_current_node` |
| TR21 | A disabled tree; a disabled parent the app opened | own | `a_disabled_tree_is_no_tab_stop_and_ignores_everything`, `a_disabled_parents_toggle_does_nothing`, core `a_parent_without_children_yet_opens_and_a_disabled_one_does_not` |
| TR22 | Only rows in view are laid out, inside their parents, which still answer; the keyboard scrolls | own | `a_long_tree_shows_only_its_rows_with_their_parents_and_follows_the_keyboard`, `a_parent_scrolled_out_of_view_still_answers_a_screen_reader` |
| TR23 | Two trees with one name; a tree in a toolbar | own | `two_trees_with_one_name_and_a_tree_in_a_toolbar_stay_apart` |
| TR24 | Several keys or toggle clicks in one slow frame; held keys | browsers | `many_keys_in_one_frame_all_count_in_order`, `two_clicks_on_a_toggle_in_one_frame_cancel_out`, `held_keys_walk_in_and_out_but_select_once` |
| TR25 | Random trees match a model; any input keeps it consistent and valid | own | `keys_on_random_trees_match_the_model`, core pp `any_keys_keep_the_tree_consistent`, st `a_storm_of_input_keeps_the_tree_valid_and_the_selection_legal` |
| TR26 | Valid on every frame; 10k nodes < 8 ms per frame; 100k levels deep; the gallery page | egui, own | `a_tree_is_valid_on_every_frame`, st `speed_a_ten_thousand_node_tree_stays_fast`, core `a_very_deep_tree_is_fine`, `the_tree_page_opens_selects_and_runs` |

Planted bugs: group `phase2-tree` (43).

## Phase 2, group 7, step 3: Grid (0035)

| ID | Case | Source | Test |
|---|---|---|---|
| GR1 | Roles, name, counts, place, selected, disabled, sort direction | APG | `apg_the_grid_its_rows_and_cells_say_what_they_are` |
| GR2 | Cells are inside their rows, the header first | APG | `apg_tree_of_a_grid` (snapshot) |
| GR3 | What a screen reader says: the column when moving sideways, the row when moving up or down, a new sort | NVDA | `apg_grid_session` (snapshot) |
| GR4 | One Tab stop; enters on the selected row or the first, in the column it was in | APG | `apg_one_tab_stop_that_enters_on_the_selected_row_or_the_first` |
| GR5 | Arrows, Home, End, Ctrl+Home, Ctrl+End; stop at the edges | APG | `apg_arrows_move_by_cell_and_stop_at_the_edges`, core tests |
| GR6 | Right-to-left: keys and columns | React Aria | `react_aria_right_to_left_mirrors_the_arrows_and_the_columns`, `right_to_left_starts_at_the_first_column` |
| GR7 | Page keys; only the rows in view are laid out; the header stays | APG | `page_keys_and_ctrl_end_scroll_the_rows` |
| GR8 | Up to a header that sorts; Space, Enter and a click sort, and again the other way | APG, React Aria | `react_aria_up_goes_to_a_header_that_sorts_and_space_sorts`, `react_aria_clicking_a_header_sorts_by_it` |
| GR9 | Rows are selected from any cell, with ranges, Ctrl+A and Escape | APG, React Aria | `space_and_enter_select_the_row_from_any_cell` |
| GR10 | Selection follows focus between rows only | own | `selection_follows_focus_between_rows_not_along_them` |
| GR11 | Typeahead finds rows and keeps the column | React Aria | `react_aria_typeahead_finds_rows_and_keeps_the_column` |
| GR12 | Actions with Enter and a click | React Aria | `react_aria_rows_with_an_action_run_it` |
| GR13 | Controls in cells are no Tab stops until entered; a click on one is only its own | APG, React Aria | `controls_in_cells_are_no_tab_stops_until_entered`, `react_aria_clicking_a_control_presses_it_and_not_the_row` |
| GR14 | Enter and F2 go in, Escape and F2 come back | APG | `apg_enter_and_f2_go_into_a_cell_and_escape_and_f2_come_back`, `enter_goes_in_once_and_the_keys_after_it_are_the_controls` |
| GR15 | Editing in place: F2, Tab and a click elsewhere keep it, Escape doesn't | APG | `apg_a_cell_is_edited_in_place_and_f2_keeps_what_was_typed`, `apg_escape_gives_up_an_edit_and_leaving_keeps_it` |
| GR16 | An edited cell scrolled away, past the header, keeps focus | own | `an_edited_cell_stays_when_it_is_scrolled_away`, `a_focused_control_that_goes_away_gives_focus_back_to_the_grid`, `a_click_in_the_field_of_a_cell_is_the_fields` |
| GR17 | Unused keys and Alt combinations are the app's | own | `keys_the_grid_does_not_use_reach_the_app` |
| GR18 | A click anywhere in a cell; a finger that scrolls | own | `a_click_selects_the_row_makes_the_cell_current_and_keeps_focus`, `a_finger_that_scrolls_selects_nothing` |
| GR19 | Column widths; scrolling sideways with the headers | own | `columns_share_the_room_and_scroll_sideways_with_their_headers` |
| GR20 | The current cell stays in the tree when scrolled away | AccessKit | `the_current_cell_stays_in_the_tree_when_scrolled_away` |
| GR21 | Sorting, removing rows and columns, an empty grid, an empty cell | React Aria | `react_aria_sorting_and_removing_rows_keep_the_current_cell`, `an_empty_cell_is_fine_and_says_its_column` |
| GR22 | Assistive technology: focus, choose, sort | AccessKit | `a_screen_reader_can_focus_choose_and_sort`, `how_it_was_pressed_is_reported`, P33 |
| GR23 | A disabled grid | own | `a_disabled_grid_is_no_tab_stop_and_ignores_everything` |
| GR24 | Two grids with one name; a grid in a toolbar | own | `two_grids_with_one_name_and_a_grid_in_a_toolbar_stay_apart` |
| GR25 | Several keys or clicks in one slow frame; held keys | browsers | `many_keys_in_one_frame_all_count_in_order`, `two_clicks_on_a_header_in_one_frame_both_count`, `held_keys_move_on_but_act_once` |
| GR26 | Random grids match a model; any input keeps it valid | own | `keys_on_random_grids_match_the_model`, core pp `any_keys_keep_a_usable_current_cell`, st `a_storm_of_input_keeps_the_tree_valid_and_the_selection_legal` |
| GR27 | Valid on every frame; 100k rows < 8 ms per frame; the gallery page | egui, own | `a_grid_is_valid_on_every_frame`, `only_the_rows_in_view_are_laid_out`, st `speed_a_hundred_thousand_row_grid_stays_fast`, `the_grid_page_sorts_selects_edits_and_prints` |

Planted bugs: group `phase2-grid` (62).

## Phase 2, group 7, step 4: TagGroup and Combobox chips (0036)

| ID | Case | Source | Test |
|---|---|---|---|
| TG1 | Roles, names, place, selected, disabled | React Aria | `react_aria_the_group_and_its_tags_say_what_they_are` (snapshot) |
| TG2 | A tag's description is joined with the hint | React Aria | `react_aria_a_description_is_joined_with_the_hint_to_remove` |
| TG3 | What a screen reader says | NVDA | `react_aria_tag_group_session` (snapshot) |
| TG4 | One Tab stop, then the current tag's button; back again | React Aria | `react_aria_one_tab_stop_then_the_current_tags_button`, `an_arrow_on_the_button_goes_back_to_the_tags` |
| TG5 | Arrows go round, Home, End, typeahead, RTL | React Aria | `react_aria_arrows_go_round_and_up_and_down_work_too` |
| TG6 | Removing moves on; after the last the group keeps focus | React Aria | `react_aria_removing_moves_on_and_the_last_one_leaves_focus_on_the_group`, `react_aria_when_the_rest_is_disabled_the_group_keeps_focus` |
| TG7 | The button removes; the next tag becomes current | React Aria | `react_aria_the_button_removes_and_the_next_tag_becomes_current`, `a_press_on_a_button_the_app_ignores_changes_nothing_else` |
| TG8 | Holding the key goes on removing; several keys in one slow frame | React Aria, browsers | `react_aria_holding_the_key_goes_on_removing`, `holding_enter_or_space_acts_once`, `several_presses_in_one_slow_frame_remove_one_after_the_other` |
| TG9 | Disabled tags and groups | React Aria | `react_aria_disabled_tags_cannot_be_removed`, `a_disabled_tag_looks_neither_hovered_nor_pressed_and_does_nothing` |
| TG10 | Delete takes all selected ones, the button only its own | React Aria | `a_selected_tag_takes_the_others_along_but_its_button_does_not` |
| TG11 | Selection, actions, hover and press looks | React Aria | `react_aria_tags_can_be_selected`, `react_aria_actions_run_on_a_press_or_on_enter_and_a_double_click`, `react_aria_only_tags_that_do_something_look_hovered_and_pressed`, `a_finger_that_moves_away_and_back_presses_nothing` |
| TG12 | Assistive technology: focus, choose, remove | AccessKit | `a_screen_reader_can_focus_choose_and_remove`, `a_screen_readers_click_takes_the_focus_along`, P34 |
| TG13 | Unused keys are the app's | own | `keys_the_group_does_not_use_reach_the_app` |
| TG14 | Wrapping, both directions; never a frame in the wrong place | egui | `tags_wrap_and_are_never_shown_in_the_wrong_place` |
| TG15 | In a toolbar; two groups with one name | own | `a_group_in_a_toolbar_is_one_of_its_items_and_two_with_one_name_stay_apart` |
| TG16 | Random keys match a model; any input keeps it valid | own | `keys_on_random_tags_match_the_model`, core property test, st `a_storm_of_input_keeps_the_tree_valid` |
| TG17 | Valid on every frame; 300 tags < 16 ms per frame; the gallery page | egui, own | `tags_and_chips_are_valid_on_every_frame`, st `speed_three_hundred_tags_stay_fast`, `the_tags_page_removes_chooses_and_acts` |
| CH1 | Arrows from the input through the chips and back, RTL | Base UI | `base_ui_arrows_go_to_the_chips_through_them_and_back`, `base_ui_the_arrows_are_mirrored_in_rtl` |
| CH2 | Only from the start of the text | Base UI | `base_ui_only_from_the_start_of_the_text` |
| CH3 | Backspace in the empty input | Base UI | `base_ui_backspace_in_the_empty_input_removes_the_last_chip` |
| CH4 | Delete and Backspace on a chip | Base UI | `base_ui_delete_and_backspace_remove_a_chip_and_go_to_the_next` |
| CH5 | Enter, Space, Down, Up and typing go back | Base UI | `base_ui_enter_space_arrows_and_typing_go_back_to_the_input` |
| CH6 | No Tab stop | Base UI | `the_chips_are_no_tab_stop` |
| CH7 | A press focuses the input, keeps list and highlight | Base UI | `base_ui_a_press_on_the_chips_focuses_the_input_and_keeps_the_list` |
| CH8 | A press on a popup over the chips is the popup's | egui | `a_press_on_a_popup_over_the_chips_is_not_theirs` |
| CH9 | A chip the filter hides | Base UI | `base_ui_a_filtered_out_chip_can_be_removed` |
| CH10 | Disabled | Base UI | `base_ui_a_disabled_combobox_has_disabled_chips` |
| CH11 | Screen readers | AccessKit | `a_screen_reader_can_remove_a_chip_and_hears_them` (snapshot), `a_screen_reader_that_removes_a_chip_from_elsewhere_lands_in_the_input` |
| CH12 | Other widgets keep their state when chips come and go | egui | `chips_that_come_and_go_change_no_other_state` |
| CH13 | Several keys in one slow frame | browsers | `several_keys_in_one_slow_frame_all_count` |
| CH14 | What is around the chips is in its place on the first frame, on a page and in a dialog: when they appear, with one more, with fewer | ours | `what_is_around_the_chips_is_in_its_place_on_the_first_frame` |

Planted bugs: group `phase2-tags` (66).

## Heights of lists (0037)

| ID | Case | Source | Test |
|---|---|---|---|
| LH1 | A Grid, ListBox and Tree keep their height low in the window, in a flowing layout and in a small window | egui, user report | `lists_keep_their_height_wherever_they_are` |

Planted bugs: group `list-heights` (3).

## Steady looks (0038)

| ID | Case | Source | Test |
|---|---|---|---|
| STL1 | Hovering or focusing a control moves nothing, on every gallery page | user report | `nothing_moves_when_a_control_is_hovered_or_focused` |
| STL2 | A section's heading is nearer to its own options, in ListBox, Select and Combobox | user report | `a_heading_is_nearer_to_its_own_options`, `a_default_heading_stands_next_to_its_own_options` |

Planted bugs: group `steady-look` (7).

## What an eye finds (0126)

| ID | Case | Source | Test |
|---|---|---|---|
| VIS1 | Every page at rest, with the focus on a control and with each popup open: no words cut short or cut off, too weak, over each other, wider than their control or beside its middle; no popup out of the window. Dark, light, narrow, German, right to left | WCAG 1.4.3, 1.4.10, user reports | `nothing_looks_wrong_in_the_dark`, `nothing_looks_wrong_in_the_light`, `nothing_looks_wrong_in_a_narrow_window`, `nothing_looks_wrong_in_german`, `nothing_looks_wrong_from_right_to_left` |
| VIS2 | The popups of every component are found | own | `the_scenes_have_the_popups_of_every_component` |
| VIS3 | Each rule finds what it is for | own | `the_rules_find_what_is_wrong` |

Planted bugs: group `visual` (5).

## Layout of the library (0039)

31 plain components, each in 6 places: alone, 120 points wide, right-to-left, in a line, in a scroll area, with scroll bars that take room.

| ID | Case | Source | Test |
|---|---|---|---|
| LY1 | The first frame shown is already right | BU (hidden until placed) | `nothing_jumps_after_the_first_frame` |
| LY2 | Focus, keys, hover, press and choice move nothing, on any frame | ours, user report | `no_state_moves_anything` |
| LY3 | A component stays in the width it has | egui, RA (`clientWidth`) | `nothing_sticks_out_of_its_room` |
| LY4 | Item content has the app's spacing, not the list's | ours | `content_keeps_the_apps_spacing` |
| LY5 | A popup is as wide as its field, starts where it starts, is in the window, doesn't jump | BU, Radix, RAC | `popups_line_up_and_do_not_jump` |
| LY6 | Right-to-left field: trigger left, text right | CSS logical properties | `a_field_is_mirrored_in_right_to_left` |
| LY7 | In a wrapping line, a field wraps before it shrinks | CSS inline layout | `a_field_wraps_before_it_shrinks` |
| LY8 | Popover, dialog and tooltip from each corner: in the window, no jump | FU | `overlays_do_not_jump_and_stay_in_the_window` |
| LY9 | Chips stay above their input in a line | ours | `chips_stay_above_the_input_in_a_line` |

Planted bugs: group `layout` (11).

## The test bench (0040)

31 plain components (`tests/bench_scene`), each through the parameters of `spec/coverage-plan.md`. A public component that isn't on the bench fails BN1.

| ID | Case | Source | Test |
|---|---|---|---|
| BN1 | Every public component is on the bench | ours | `every_component_is_on_the_bench` |
| BN2 | P1, P2: 12 places, with no width and endless width too: nothing overlaps or moves | egui `test_widgets.rs` | `sound_in_every_place` |
| BN3 | P3, P4: 11 texts, from none to one long word and mixed directions: nothing overlaps or sticks out | S2 stories | `sound_with_every_text` |
| BN4 | P5: a disabled component is as large as an enabled one | user report | `disabled_is_the_same_size` |
| BN5 | P6: text at 150 and 200% | WCAG 1.4.4 | `sound_with_large_text` |
| BN6 | P7: screen scales 1.25 to 2 | FU `zoom`, `decimal-size` | `the_screen_scale_changes_nothing` |
| BN7 | P12: after a change, all is where it would be from the start | BU, Zag | `a_change_leaves_nothing_behind` |
| BN8 | P8: fits a window 320 points wide | WCAG 1.4.10 | `it_fits_a_narrow_window` |
| BN9 | P3, P14: every text in open popups | S2 stories | `popups_hold_every_text` |
| BN10 | P15: the window, trigger or text changes while a popup is open | FU `autoUpdate` | `popups_follow_changes` |
| BN11 | P10: what Tab or an arrow goes to is in view | WCAG 2.4.11, browsers | `focus_is_in_view` |
| BN12 | Coming back to the same control brings it into view again | browsers | `coming_back_shows_it_again`, `coming_back_from_a_plain_control_shows_it_again` |
| BN13 | A click scrolls nothing | browsers | `a_click_scrolls_nothing` |
| BN14 | Focus in a menu or a popover doesn't scroll the page | browsers | `focus_in_a_popup_leaves_the_page_alone` |
| BN15 | The wheel can scroll the focused control out of view | browsers | `the_wheel_may_scroll_the_focus_away` |
| BN16 | Text higher than its row shows only in its own row | RA `VirtualizerItem` | `text_stays_in_its_row` |
| BN17 | A plain egui control in our ScrollArea is brought into view | browsers | `a_scroll_area_shows_any_focused_control` |

| BN18 | P5: invalid and busy (or loading), going on and off, move no part on any frame and leave the focus: alone, focused, hovered, pressed, disabled, in five places | user report | `invalid_and_busy_move_nothing` |
| BN19 | The same with a list of options open | ours | `invalid_and_busy_leave_an_open_list_where_it_is` |
| BN20 | A list that is loading is as large as with one option; when its options arrive the field stays, the list is as one opened with them | S2 stories | `a_list_that_was_loading_is_as_one_opened_with_its_options` |
| BN21 | Every component that can be invalid, busy or loading is tried in it | ours | `every_component_with_a_state_is_tried_in_it` |
| BN22 | P2: in a dialog, with every text, large text, disabled and with popups open | egui | BN2 to BN5 and BN9 |
| BN23 | P11: while a dialog, popover or hover card animates in, out or turns around, what is in it is where it is without an animation | Base UI | `nothing_moves_while_an_overlay_animates` |
| BN24 | A list or menu open in a dialog that animates out stays at its field or goes, and is gone with the dialog | Base UI | `a_popup_goes_with_the_dialog_it_is_in` |
| BN25 | A dialog, popover or hover card is where it stays from its first frame, opened for the first time or again, and the same both times | ours | `an_overlay_opens_where_it_stays`, `an_overlay_opens_again_where_it_stays` |

Planted bugs: group `bench` (19).

## Combobox: cases from the ledger (0041)

`spec/ported/combobox.tsv` lists every Combobox test of the reference libraries with a verdict.

| ID | Case | Source | Test |
|---|---|---|---|
| CL1 | A press on a section's heading keeps the list open and chooses nothing | RAC | `react_aria_a_press_on_a_heading_keeps_it_open_and_chooses_nothing` |
| CL2 | A press on the input keeps it open; the button closes and opens it again | RAC | `react_aria_a_press_on_the_input_keeps_it_open`, `react_aria_the_button_closes_and_opens_again` |
| CL3 | Typing scrolls the list back to the top | Zag, BU | `zag_typing_scrolls_the_list_back_to_the_top` |
| CL4 | Rows that move under a resting pointer keep the keyboard's highlight | Zag | `zag_a_resting_pointer_does_not_take_the_highlight` |
| CL5 | Keys in the same slow frame as the opening count | Zag | `zag_keys_in_the_frame_it_opens_count` |
| CL6 | Results that arrive later open it, not after Escape or leaving | RAC, RSt | `react_aria_results_that_arrive_later_open_the_list`, `react_aria_results_after_escape_or_leaving_do_not_open_it` |
| CL7 | The highlight goes to the first option when its own is removed | Zag | `zag_the_highlight_goes_to_the_first_when_its_option_is_removed` |
| CL8 | The list closes when its field is scrolled away; typing brings both back | RAC | `react_aria_it_does_not_stay_without_its_field`, `typing_brings_a_field_back_into_view` |
| CL9 | A menu, popover or tooltip closes when its trigger is scrolled away; the page stays | RA `useCloseOnScroll` | `react_aria_a_popup_closes_when_its_trigger_is_scrolled_away` |
| CL10 | A modal dialog stays | ours | `a_dialog_stays_when_its_trigger_is_scrolled_away` |

Planted bugs: group `ledger-combobox` (7).

### Second round: Base UI and Ariakit (0042)

| ID | Case | Source | Test |
|---|---|---|---|
| CL11 | Typing without accents finds accented options, however they are written | AK, RAC, BU | `ariakit_typing_without_accents_finds_accented_options` |
| CL12 | Results that change while open: none left, more, another order, chosen by the app | BU, AK, RSt | `base_ui_the_text_for_no_match_shows_only_without_one`, `base_ui_results_that_arrive_leave_a_moved_highlight_and_the_place`, `base_ui_the_highlight_follows_its_option_when_the_matches_are_reordered`, `react_stately_a_choice_by_the_app_while_open_shows_and_keeps_it_open` |
| CL13 | Typing: paste, Space, the caret in the middle, deleting, an IME | BU, AK | `base_ui_paste_opens_it_and_filters`, `base_ui_space_is_typed_with_and_without_a_highlight`, `base_ui_the_caret_stays_while_typing_in_the_middle`, `ariakit_deleting_text_opens_it_again`, `base_ui_arrows_during_a_composition_are_the_input_methods` |
| CL14 | The automatic highlight waits for typing, is in view, works after an IME | BU | `base_ui_an_automatic_highlight_waits_for_typing_and_is_in_view`, `base_ui_an_automatic_highlight_after_an_ime_commit` |
| CL15 | Several: the highlight stays on what was toggled, the search is emptied, the list says so | BU, RAC | `base_ui_the_highlight_stays_on_what_was_toggled_and_goes_on_from_there`, `base_ui_a_multiple_search_is_emptied_on_closing`, `react_aria_the_list_says_that_several_can_be_chosen` |
| CL16 | Chips: removing one keeps the list and the highlight, going to one closes the list | BU | `base_ui_removing_a_chip_keeps_the_list_and_the_highlight`, `base_ui_going_to_a_chip_closes_the_list` |
| CL17 | Long and grouped lists: the right option by key and click | BU, RAC | `base_ui_keys_and_clicks_choose_the_right_option_of_a_filtered_long_list`, `react_aria_arrows_go_over_the_sections_of_a_filtered_list` |
| CL18 | Enter without a highlight closes; arrows with modifiers don't | AK, BU | `ariakit_enter_without_a_highlight_closes_and_chooses_nothing`, `base_ui_arrows_with_modifiers_leave_it_open` |
| CL19 | Hovering doesn't scroll, opening doesn't scroll the page | AK | `ariakit_hovering_highlights_without_scrolling_and_the_highlight_stays_when_the_pointer_leaves`, `ariakit_opening_does_not_scroll_the_page` |
| CL20 | Focus moved by the app, a press beside the text, the list's width | AK, BU | `ariakit_focus_moved_by_the_app_closes_it_and_focus_alone_does_not_open_it`, `base_ui_a_press_beside_the_text_focuses_the_input`, `base_ui_the_list_is_as_wide_as_the_field` |
| CL21 | Typing over 10,000 accented options stays fast; plain text is found the same way | ours | `speed_typing_into_ten_thousand_accented_options_stays_fast`, `the_filter_finds_the_same_with_and_without_other_letters` |

Planted bugs: 3 more in `ledger-combobox`.

## Combobox and Autocomplete: states and extra buttons (0043)

| ID | Case | Source | Test |
|---|---|---|---|
| CBS1 | Read-only: opens and can be looked through; typing, pasting, keys, clicks and a screen reader change nothing | BU | `base_ui_read_only_opens_and_changes_nothing` |
| CBS2 | Read-only chips stay, with their buttons; the text can be copied | BU, ours | `base_ui_read_only_chips_stay`, `read_only_text_can_be_copied` |
| CBS3 | Read-only, required, invalid and the description are said | BU, RAC | `base_ui_states_are_said` |
| CBS4 | Clear button: empties it, focuses the input, reported once, keeps an open list | BU, Zag, AK | `base_ui_the_clear_button_empties_it_and_focuses_the_input`, `base_ui_clearing_keeps_an_open_list_and_shows_all_of_it` |
| CBS5 | Not when read-only or disabled | BU | `base_ui_a_locked_combobox_is_not_cleared` |
| CBS6 | It moves nothing, is no Tab stop, is on the other side in RTL | ours | `the_clear_button_moves_nothing_and_is_no_tab_stop` |
| CBS7 | A click or tap in the input opens it, when asked; a second one doesn't close it | BU, AK | `base_ui_a_click_in_the_input_opens_it_when_asked` |
| CBS8 | Loading is said and shown, once; the count only when it is final | RAC, BU | `react_aria_loading_is_said_and_shown_until_the_options_are_there` |
| CBS9 | Whatever the user does, read-only chooses nothing and loading says no count | ours | `combobox_invariants` |

On the bench as `combobox clearable`. Planted bugs: group `combobox-states` (20).

## Select with a search field; scrolling what grows (0044)

| ID | Case | Source | Test |
|---|---|---|---|
| SSF1 | The popup is a dialog the trigger controls; the field is named and controls the list | BU | `base_ui_the_popup_is_a_dialog_the_trigger_controls` |
| SSF2 | Opens with an empty field, focused, on the chosen option; the mouse opens and closes it | BU | `base_ui_it_opens_with_an_empty_field_on_the_first_chosen_option`, `base_ui_a_mouse_opens_it_with_the_field_focused_and_closes_it_onto_the_trigger` |
| SSF3 | A finger brings up no on-screen keyboard, until the field is tapped or a key is pressed | BU | `base_ui_a_finger_opens_it_without_the_on_screen_keyboard` |
| SSF4 | Typing filters, the first match is current; the app's own filter; sections without a match go | BU, ours | `typing_leaves_the_matching_options_the_first_of_them_current`, `the_app_can_replace_the_filter`, `sections_without_a_match_go` |
| SSF5 | Choosing closes and empties the search; Escape drops it and keeps the choice | BU | `base_ui_choosing_closes_and_the_next_search_starts_empty`, `base_ui_escape_drops_the_search_and_keeps_the_choice` |
| SSF6 | Several: choosing empties the search and stays, on the option chosen, in view; hidden choices stay, also after Ctrl+A | BU, ours | `base_ui_several_choosing_empties_the_search_and_stays`, `select_all_is_kept_apart_from_the_options_the_search_hides`, `the_chosen_option_is_brought_into_view_when_the_whole_list_is_back` |
| SSF7 | No match: said and shown, nothing to choose; the number of matches is said | ours | `no_match_says_so_and_nothing_can_be_chosen`, `the_number_of_matches_is_said` |
| SSF8 | Which keys are the field's and which the list's; many keys in one frame; an IME | ours | `the_field_keeps_the_keys_of_text_and_the_list_the_others`, `tab_chooses_the_current_option_and_moves_on`, `keys_that_come_faster_than_frames_all_count_and_in_order`, `an_input_method_keeps_its_keys` |
| SSF9 | Closed: typing chooses. Press, drag and release chooses | BU | `base_ui_typing_on_the_closed_trigger_chooses`, `base_ui_press_drag_and_release_on_an_option_chooses_it` |
| SSF10 | A screen reader opens, moves, chooses and closes it | ours | `an_assistive_technology_can_do_all_of_it` |
| SSF11 | The field stays where it is while the list gets shorter, below and above the trigger; both fit in a low window, under the trigger (a plain Select too) | ours | `the_field_does_not_move_while_the_list_gets_shorter`, `the_field_and_the_list_both_fit_in_a_low_window`, `the_popup_is_as_wide_as_the_trigger_and_fits_the_window` |
| SSF12 | 10,000 options within a frame; random input | ours | `speed_ten_thousand_options_are_searched_within_a_frame`, `a_storm_of_input_keeps_what_is_shown_and_chosen_right` |
| SSF13 | A list, tree, grid or combobox that grows and is scrolled in one frame stays there | egui hazard | `it_stays_at_the_end_it_was_sent_to_while_growing` |
| SSF14 | Tab brings what it focuses into view: every gallery page, both ways, in three window sizes | user report | `tab_brings_what_it_focuses_into_view` |

On the bench as `select search`. Planted bugs: group `select-search` (20).

## Combobox: the app's results and text, the drag, completing while typing (0045)

`tests/combobox_results.rs` unless said otherwise.

| ID | Requirement | Source | Test |
|---|---|---|---|
| CR1 | The app finds the options for `query`; a chosen name is no query; results are shown as given | Base UI | `base_ui_results_from_the_app_follow_the_query_and_come_back_after_a_choice`, `base_ui_results_are_shown_as_given_even_when_their_labels_do_not_match`, `base_ui_results_in_sections_come_and_go_with_the_query` |
| CR2 | The automatic highlight is on the best match; the user's stays on its option and in view | Base UI | `base_ui_reordered_results_highlight_the_best_match_not_the_old_first`, `base_ui_the_users_highlight_stays_on_its_option_when_results_are_reordered`, `base_ui_the_highlight_is_scrolled_to_when_results_move_it` |
| CR3 | Nothing old is highlighted while new results load; the highlight waits for the first ones | ours, Base UI | `old_results_are_not_highlighted_while_new_ones_load`, `base_ui_the_highlight_waits_for_results`, `a_moved_caret_keeps_the_automatic_highlight_away_when_results_change` |
| CR4 | What is chosen keeps its name and place without being in the results; its chip is there from the first frame | Base UI | `base_ui_what_is_chosen_keeps_its_name_when_results_do_not_hold_it`, `base_ui_a_choice_from_before_is_named_by_the_app_or_by_later_results`, `base_ui_several_choices_keep_their_chips_and_order_while_searching`, `chips_of_known_items_are_there_from_the_first_frame` |
| CR5 | The app's own filter sees the whole item | Base UI | `base_ui_a_filter_can_match_more_than_the_label` |
| CR6 | Custom text takes the place of the choice; unchanged text doesn't | React Aria | `react_aria_custom_text_takes_the_place_of_the_choice`, `react_aria_leaving_the_text_of_the_choice_alone_changes_nothing` |
| CR7 | Enter with custom text reaches the app at once; otherwise it only closes or chooses | Zag | `zag_enter_with_custom_text_reaches_the_app_on_the_first_press`, `zag_enter_without_custom_text_only_closes_the_list` |
| CR8 | The app reads, sets and empties the text | React Stately, Zag | `react_stately_the_app_can_set_the_text`, `a_text_the_app_starts_with_is_kept_beside_the_name_of_the_choice`, `zag_the_input_can_be_emptied_after_a_choice` |
| CR9 | The app knows why the list is open, what is highlighted and which options are in view | React Stately, Base UI, Spectrum | `react_stately_the_app_knows_why_the_list_is_open`, `base_ui_the_app_knows_which_option_is_highlighted`, `spectrum_more_options_can_be_loaded_near_the_end` |
| CR10 | The look knows the list's side and when nothing matches | Base UI | `base_ui_the_look_knows_the_side_of_the_list_and_when_it_is_empty` |
| CR11 | Press the button, drag to an option, release; near the button and away from it; fingers open on release | Base UI | `base_ui_press_drag_and_release_chooses`, `base_ui_a_drag_keeps_what_was_typed_out_of_the_way_and_a_disabled_option_is_not_chosen`, `a_shaky_click_on_the_edge_of_the_button_keeps_the_focus`, `base_ui_released_near_the_button_the_list_stays_and_farther_it_closes`, `base_ui_a_press_that_never_ended_does_not_spoil_the_next_drag`, `a_whole_click_on_the_button_in_one_frame_opens_and_the_next_closes` |
| CR12 | A press in the text drops the highlight; hovering a cut-off row doesn't scroll; long text; Alt+Down twice | Ariakit, React Aria | `ariakit_a_press_on_the_input_drops_the_highlight`, `hovering_a_row_cut_off_at_the_edge_does_not_scroll_it`, `react_aria_long_text_scrolls_in_the_input_without_closing_the_list`, `ariakit_alt_down_on_an_open_list_does_nothing` |
| CR13 | In a dialog: one Escape, one layer; it starts afresh; a drag out closes only the list; focus can go elsewhere | Base UI | `base_ui_in_a_dialog_a_choice_keeps_it_and_escape_closes_one_at_a_time`, `base_ui_a_dialog_can_close_with_the_choice_and_starts_afresh`, `base_ui_escape_on_a_closed_empty_multiple_is_left_for_the_dialog`, `a_press_on_the_button_dragged_out_of_a_dialog_only_closes_the_list`, `base_ui_the_app_can_send_the_focus_elsewhere_after_a_choice` |
| CR14 | `complete_typing`: the rest is selected, typed over, deleted, accepted, dropped (`tests/autocomplete.rs`) | APG, Ariakit | `ariakit_typing_completes_with_the_first_match_and_selects_the_rest`, `ariakit_typing_a_completion_to_its_end_keeps_it`, `ariakit_deleting_takes_the_completion_and_offers_no_new_one`, `ariakit_a_match_that_does_not_start_with_the_text_completes_nothing`, `completing_happens_only_at_the_end_of_the_text`, `completion_leaving_and_caret_keys_accept_escape_does_not`, `ariakit_shift_and_arrows_change_what_typing_replaces`, `ariakit_hovering_another_suggestion_puts_the_typed_text_back`, `completion_waits_for_suggestions_that_arrive_later`, `completion_counts_characters_and_ignores_case`, `fast_typing_several_letters_in_a_frame_completes_the_whole` |
| CR15 | Input methods: nothing is completed or chosen until the composition ends; an empty one | Ariakit, Base UI | `ariakit_a_composition_goes_on_while_results_change`, `base_ui_an_empty_composition_shows_everything_again_without_a_highlight`, `ariakit_a_composition_is_completed_when_it_ends` |
| CR16 | Chips: shortcuts, Backspace after a visit, none shown, removing while typing (`tests/combobox_chips.rs`) | Base UI, Ariakit | `base_ui_a_chip_keeps_the_focus_through_shortcuts`, `base_ui_backspace_removes_the_last_chip_after_coming_back_from_the_chips`, `base_ui_without_chips_left_stays_in_the_input_and_backspace_does_not_drop_a_hidden_choice`, `ariakit_removing_a_chip_keeps_what_is_being_typed` |
| CR17 | Random input | ours | `random_input_with_results_from_the_app`, `a_storm_of_input_reports_every_change`, `free_text_invariants` |

Planted bugs: group `combobox-app` (46).

## Select: what the app tells it, its own results, clearing (0046)

`tests/select_states.rs` unless said otherwise.

| ID | Requirement | Source | Test |
|---|---|---|---|
| SO1 | Read-only, required, invalid and the description are exposed, on the list too | Base UI | `base_ui_what_the_app_says_about_it_is_exposed` |
| SO2 | Read-only: opens and moves, chooses nothing by any way, not even for a frame | Base UI | `base_ui_a_read_only_select_opens_but_chooses_nothing`, `base_ui_a_read_only_select_ignores_typing_and_arrows_while_closed`, `a_read_only_choice_never_shows_as_changed_not_even_for_a_frame` |
| SO3 | The clear button: mouse, touch, screen reader; focus stays; an open list stays open; disabled | Zag, Base UI | `zag_the_clear_button_empties_it_and_keeps_the_focus`, `base_ui_clearing_keeps_an_open_list_open`, `a_disabled_select_can_not_be_cleared` |
| SO4 | Delete and Backspace clear, and are the app's when there is nothing to clear | ours | `delete_and_backspace_clear_the_closed_trigger` |
| SO5 | Left and Right choose on the closed trigger; a toolbar keeps them | React Aria, Zag | `react_aria_left_and_right_choose_on_the_closed_trigger`, `left_and_right_in_a_toolbar_are_the_toolbars` |
| SO6 | Typing: cycles, passes disabled options and groups, starts anew after a reset or a visit elsewhere | React Aria, Base UI, Zag | `react_aria_the_same_letter_cycles_and_passes_disabled_options`, `base_ui_a_reset_or_a_return_starts_a_new_search`, `zag_typing_cycles_in_the_order_of_the_groups` |
| SO7 | Loading: opens, says so, presents what arrives, can be left | Ariakit, Spectrum | `ariakit_it_opens_while_loading_and_presents_what_arrives`, `a_loading_list_can_be_left` |
| SO8 | The app answers the search; names of what is chosen stay | Base UI | `base_ui_the_app_answers_the_search_and_the_choice_keeps_its_name`, `names_of_what_was_chosen_before_come_from_the_app` |
| SO9 | Nothing is chosen from an old answer | ours | `an_answer_that_is_late_is_never_chosen_from_unseen` |
| SO10 | No answer says so; the next starts at its first; several: back to the option chosen, in view | ours, Base UI | `an_empty_answer_says_so_and_the_next_one_starts_at_its_first`, `an_answer_in_another_order_starts_at_its_own_first`, `choosing_several_from_answers_stays_at_the_option_when_the_whole_list_is_back` |
| SO11 | The app opens and closes it, sets the value, asks for focus | Base UI, Spectrum | `base_ui_the_app_can_open_and_close_it`, `base_ui_a_value_set_by_the_app_shows_at_once`, `react_spectrum_focus_can_be_asked_for` |
| SO12 | The app knows the current option and the list's side | Base UI | `base_ui_the_app_knows_the_current_option_and_the_side` |
| SO13 | The chosen option opens in the middle, without empty space at the ends | Ariakit | `ariakit_the_chosen_option_opens_in_the_middle`, `ariakit_a_long_list_opens_with_the_choice_in_the_middle` |
| SO14 | Several: Shift ranges; starts at the first chosen; an unchosen one stays current | React Aria, Base UI | `react_aria_shift_extends_a_range`, `base_ui_several_start_at_the_first_chosen_and_an_unchosen_one_stays_current` |
| SO15 | In a popover: Escape closes one layer, a press outside both; another window, a new window size and focus on the trigger close nothing | Base UI, Spectrum, Ariakit | `base_ui_in_a_popover_escape_closes_the_list_first_and_a_press_outside_closes_both`, `react_spectrum_another_window_does_not_close_it`, `ariakit_it_stays_open_when_the_window_changes_size`, `base_ui_focus_on_the_trigger_of_an_open_list_keeps_it_open`, `base_ui_a_press_in_the_popup_beside_the_list_closes_nothing` |
| SO16 | A press that slips a little; a release belongs to its press; a click after a search | Base UI | `base_ui_a_press_that_slips_a_little_keeps_it_open`, `base_ui_a_release_belongs_to_the_press_that_opened_it`, `base_ui_a_click_after_a_search_that_ends_in_a_space_chooses` |
| SO17 | Random input in every combination of these: read-only never changes, every change is told, closed means closed | ours | `random_input_keeps_every_promise` |

Planted bugs: group `select-states` (45).

## Menus: items that change, long menus, dialogs (0047)

`tests/menu_changes.rs`; ledger `spec/ported/menu.tsv`.

| ID | Requirement | Source | Test |
|---|---|---|---|
| MX1 | Focus stays on its item while others come, go, move and change | Ariakit | `ariakit_focus_stays_on_its_item_when_others_come_go_and_change` |
| MX2 | The current item goes or is disabled: its neighbour takes over; focus elsewhere is left alone | Ariakit (which takes the first) | `ariakit_when_the_focused_item_goes_or_is_disabled_another_takes_the_focus`, `an_item_that_just_got_the_focus_can_go_or_be_disabled_at_once`, `the_keys_work_at_once_after_the_current_item_moved_or_was_replaced`, `the_keys_work_at_once_after_the_only_item_changed_places`, `focus_that_went_elsewhere_is_not_pulled_back` |
| MX3 | Loading or empty: the first item that comes gets the focus; Escape and Tab leave | Ariakit, Base UI | `ariakit_the_first_item_that_arrives_gets_the_focus`, `an_empty_menu_can_be_left` |
| MX4 | The same in submenus and context menus | Ariakit | `ariakit_a_submenu_keeps_the_focus_when_its_parent_changes`, `a_context_menu_whose_items_change_keeps_a_focus_too` |
| MX5 | Longer than the window: every item is reached and seen by keys, typing and the wheel | Zag | `zag_every_item_of_a_long_menu_can_be_reached_and_seen`, `a_long_menu_scrolls_with_the_wheel`, `a_menu_longer_than_the_window_reaches_its_last_item` |
| MX6 | As high as the room, never over its button; context menus fit; submenus open far down | Zag, Floating UI | `zag_a_long_menu_is_as_high_as_the_room_beside_its_button`, `a_long_menu_without_room_beside_its_button_does_not_cover_it`, `a_long_context_menu_fits_the_window`, `a_submenu_far_down_a_long_menu_opens_beside_its_item`, `a_menu_that_grows_past_the_room_starts_to_scroll_with_its_item_in_view`, `a_short_menu_does_not_scroll` |
| MX7 | Scrolling moves no highlight, no page; the pointer scrolls nothing into view | Zag, Ariakit | `zag_scrolling_by_key_under_a_resting_pointer_keeps_the_keys_item`, `the_page_below_stays_where_it_is_while_a_menu_scrolls`, `ariakit_hovering_a_partly_visible_item_does_not_scroll_the_menu`, `ariakit_choosing_or_leaving_with_the_pointer_does_not_scroll_the_page` |
| MX8 | A dialog opened by an item (key, click, drag, screen reader) gets the focus and gives it back; the button may go | Base UI, Ariakit | `ariakit_a_dialog_opened_by_an_item_takes_the_focus_and_gives_it_back`, `base_ui_an_alert_dialog_opened_by_a_screen_reader_gives_the_focus_back`, `base_ui_a_dialog_keeps_the_focus_when_the_menus_button_goes` |
| MX9 | A dialog inside an open menu: Tab goes round in it, back to its item | Base UI, React Aria | `base_ui_a_dialog_inside_an_open_menu_holds_the_focus_and_gives_it_back_to_its_item`, `a_press_outside_a_dialog_inside_a_menu_closes_the_dialog_only`, `a_popups_controls_are_not_items_of_the_toolbar_it_is_shown_from` |
| MX10 | A menu in a dialog closes before the dialog | Ariakit | `ariakit_a_menu_in_a_dialog_closes_before_the_dialog` |
| MX11 | Random changes and keys: an open menu with an item to use always has the focus on one | ours | `random_changes_never_lose_the_focus` |

Planted bugs: group `menu-changes` (15).

## Menus: opened by the app and by hovering, vertical menubars, small cases (0048)

`tests/menu_cases.rs`; ledger `spec/ported/menu.tsv`.

| ID | Requirement | Source | Test |
|---|---|---|---|
| MZ1 | A search ends with the menu and after a pause; accents | Base UI, Spectrum | `base_ui_a_search_ends_with_the_menu_and_after_a_pause`, `base_ui_letters_with_accents_are_found_with_and_without_them` |
| MZ2 | Up in a menu the mouse opened starts at the last item | Base UI, Ariakit | `base_ui_up_in_a_menu_opened_by_the_mouse_starts_at_the_last_item` |
| MZ3 | Submenus: Escape closes a hovered one first; one delay; disabled; focus on its item | Base UI, Radix | `base_ui_escape_closes_a_submenu_opened_by_hovering_first`, `base_ui_a_submenu_waits_the_same_time_while_the_pointer_moves_over_its_item`, `radix_a_disabled_submenu_opens_by_no_way`, `base_ui_focus_on_the_item_of_an_open_submenu_keeps_it_open`, `a_press_on_a_disabled_item_leaves_the_keys_working` |
| MZ4 | A toolbar around it, a tooltip on its button, another window | Base UI, Ariakit, Radix | `base_ui_a_menus_arrow_keys_leave_the_toolbar_around_it_alone`, `ariakit_a_tooltip_on_a_menu_button_leaves_when_the_menu_opens`, `radix_menus_close_when_the_window_loses_focus` |
| MZ5 | The app opens and closes it; never while disabled | Radix, Spectrum | `radix_the_app_can_open_and_close_it`, `react_spectrum_it_can_be_open_from_the_start_and_never_while_disabled` |
| MZ6 | Hovering opens, leaving closes, the focus stays with what had it | Base UI, Ariakit | `base_ui_hovering_opens_it_and_leaving_closes_it`, `base_ui_leaving_gives_the_focus_back_to_what_had_it`, `base_ui_it_can_wait_before_it_closes`, `ariakit_a_disabled_button_and_a_finger_open_nothing_by_hovering` |
| MZ7 | Clicks, choices and keys on a hovered menu | Base UI | `base_ui_an_impatient_click_keeps_it_open_and_a_patient_one_closes_it`, `base_ui_what_hovering_did_not_open_it_does_not_close`, `base_ui_choosing_closes_a_hovered_menu_and_hovering_opens_it_again` |
| MZ8 | Menus in a context menu's area; long presses | Radix, Base UI | `radix_only_the_inner_of_two_context_menus_opens`, `radix_the_outer_context_menu_opens_where_the_inner_is_disabled`, `base_ui_a_menu_button_in_a_context_menus_area_is_its_own`, `base_ui_a_second_finger_ends_a_long_press` |
| MZ9 | Context menus: keys, a right click elsewhere, the app | Base UI, React Aria, Radix | `base_ui_the_keys_in_a_context_menu`, `react_aria_a_right_click_outside_closes_a_context_menu_and_inside_does_not`, `radix_the_app_can_open_close_and_forbid_a_context_menu` |
| MZ10 | A vertical menubar: keys, sides, right-to-left | Ariakit, Base UI | `ariakit_the_arrow_keys_of_a_vertical_menubar`, `ariakit_the_menus_of_a_vertical_menubar_open_beside_it` |
| MZ11 | A disabled menubar | Base UI | `base_ui_a_disabled_menubar_opens_nothing` |
| MZ12 | Fingers on a menubar; a press on another control; a button whose menu opens beside it | Base UI, ours | `base_ui_fingers_on_a_menubar`, `base_ui_a_press_on_another_control_closes_the_menubars_menu_and_has_the_focus`, `a_menu_button_can_be_placed_beside_and_still_opened_by_down` |

Planted bugs: group `menu-cases` (25).

## A search field in a menu (0049)

`tests/menu_search.rs`; ledger `spec/ported/menu.tsv`.

| ID | Requirement | Source | Test |
|---|---|---|---|
| MSF1 | Opened by key: in the field, first item current; by mouse: nothing current | Base UI | `a_key_opens_it_in_the_field_with_the_first_item_current`, `the_mouse_opens_it_in_the_field_with_nothing_current`, `what_opens_it_says_it_is_a_dialog` |
| MSF2 | Typing filters and makes the first match current; clearing it none; case and accents; a space changes nothing | Base UI | `typing_filters_and_makes_the_first_match_current`, `clearing_the_query_makes_nothing_current`, `accents_and_case_do_not_matter`, `a_space_after_the_query_changes_nothing`, `nothing_matches_and_enter_does_nothing`, `the_app_can_match_in_its_own_way` |
| MSF3 | The arrows go through the items and the field; Home, End and keys with modifiers are the text's | Base UI | `the_arrows_walk_the_list_and_stop_at_the_field_between_its_ends`, `home_and_end_are_the_texts_while_there_is_some`, `keys_with_modifiers_are_the_fields` |
| MSF4 | Right and Left open and close submenus only at the ends of the text; mirrored | Base UI | `right_opens_a_submenu_from_the_end_of_the_text_only_and_left_closes_it_from_the_start`, `right_opens_nothing_once_another_item_is_current`, `the_keys_across_are_mirrored_from_right_to_left`, `in_a_menubar_the_keys_across_change_menus_only_at_the_ends_of_the_text`, `in_a_menubar_right_opens_a_submenu_and_goes_on_from_any_other_item` |
| MSF5 | Submenus with and without a field of their own | Base UI | `a_submenu_without_a_field_is_an_ordinary_menu`, `a_field_in_a_submenu_of_an_ordinary_menu`, `a_click_on_a_submenus_item_goes_to_its_field`, `a_submenu_whose_item_no_longer_matches_closes` |
| MSF6 | Escape, Tab and Shift+Tab | Base UI | `escape_closes_a_submenu_then_the_menu_and_its_query_is_gone`, `tab_leaves_the_menu_and_closes_it`, `shift_tab_closes_it_and_goes_to_its_button` |
| MSF7 | The pointer makes an item current, the field keeps the focus; hovering in and out of submenus | Base UI | `the_pointer_makes_an_item_current_and_the_field_keeps_the_focus`, `a_submenu_opened_by_hovering_gets_the_focus_when_the_pointer_enters_it`, `leaving_a_submenu_that_was_typed_into_closes_it_and_forgets_the_query`, `a_key_goes_into_a_submenu_the_pointer_opened`, `opened_by_hovering_it_leaves_the_focus_alone_until_a_key` |
| MSF8 | Items that go, come or are disabled | Base UI | `a_current_item_that_goes_passes_it_to_its_neighbour`, `an_item_that_comes_leaves_the_current_one`, `a_press_on_a_disabled_item_leaves_the_field_the_focus` |
| MSF9 | Input methods and touch | Base UI | `enter_that_ends_a_composition_chooses_nothing`, `a_tap_opens_it_without_the_field_and_a_key_goes_to_it`, `a_tap_on_an_item_chooses_it_without_the_field` |
| MSF10 | Checkboxes, radio groups, dragging from the button, a press on it, a dialog around it | Base UI | `a_checkbox_is_changed_by_enter_and_by_a_click`, `a_group_and_its_radio_items_are_filtered`, `dragging_from_the_button_onto_an_item_chooses_it`, `a_press_on_its_button_closes_it`, `it_works_in_a_dialog` |
| MSF11 | A long list scrolls under the field | ours | `a_long_list_scrolls_under_the_field_to_the_current_item` |
| MSF12 | Random use matches a model | ours | `random_use_matches_the_model` |
| MSF13 | A group and the list say where they are (0135) | WCAG 4.1.2 | `a_group_and_the_list_say_where_they_are` |

Planted bugs: group `menu-search` (23).

## Grid: the reference tests (0050)

`tests/grid_cases.rs`; ledger `spec/ported/grid.tsv`.

| ID | Requirement | Source | Test |
|---|---|---|---|
| GC1 | Ranges by the pointer, Shift with the arrows and page keys, Ctrl+Shift+Home and End; disabled rows left out | React Spectrum | `spectrum_a_range_by_the_pointer_starts_at_the_last_click_and_skips_disabled_rows`, `spectrum_shift_and_the_keys_extend_the_selection`, `spectrum_shift_and_the_page_keys_extend_the_selection` |
| GC2 | Everything selected, one less, a range after it, cleared; new rows | React Spectrum, React Aria | `spectrum_everything_is_selected_and_cleared`, `spectrum_a_click_with_shift_after_selecting_everything`, `spectrum_new_rows_are_selected_after_select_all_and_not_after_selecting_each` |
| GC3 | Escape clears, then reaches the dialog around the grid | React Aria | `react_aria_escape_closes_the_dialog_when_there_is_nothing_to_clear` |
| GC4 | One row at most; replacing; Ctrl; choosing the chosen row again; a press outside | React Aria, React Spectrum, ours | `react_aria_only_one_row_is_chosen_at_a_time`, `react_aria_ctrl_a_does_nothing_when_one_row_can_be_chosen`, `spectrum_replacing_a_click_selects_one_row_and_with_ctrl_adds_it`, `react_aria_choosing_the_chosen_row_again_changes_nothing`, `a_press_outside_the_rows_selects_nothing`, `what_moves_the_selection_is_said_once` |
| GC5 | Actions by double click and Enter; taps; disabled rows do nothing and are not hovered | React Spectrum, React Aria | `spectrum_rows_with_an_action_run_it_by_double_click_tap_and_enter`, `spectrum_taps_toggle_rows`, `react_aria_a_row_that_can_not_be_used_is_not_hovered` |
| GC6 | Rows and columns that go, come or are disabled under the focus; no rows at all | React Spectrum, React Aria | `spectrum_the_row_below_takes_over_from_one_that_goes_else_the_one_above`, `spectrum_columns_come_and_go`, `spectrum_an_empty_grid_keeps_the_focus_and_works_again_with_rows`, `react_aria_rows_that_come_after_the_focus_left_do_not_take_it`, `react_aria_the_last_usable_row_that_goes_leaves_the_focus_on_the_grid`, `spectrum_a_row_disabled_while_it_is_current_can_be_left`, `spectrum_the_rows_are_numbered_anew_when_one_goes` |
| GC7 | Tab out and back; along the headers; scrolling | React Spectrum | `spectrum_tab_leaves_from_any_row_and_comes_back_to_the_same_cell`, `spectrum_the_arrows_go_along_the_headers`, `spectrum_rows_added_above_keep_the_current_cell_in_view`, `spectrum_going_to_a_header_does_not_scroll_the_rows` |
| GC8 | Typing: repeats, wraps, starts over, first column only | React Aria, React Spectrum | `react_aria_typing_repeats_wraps_and_starts_over_after_a_pause`, `spectrum_typing_matches_the_first_column_only_and_several_letters` |
| GC9 | A field and a menu in a cell keep their keys | React Aria, React Spectrum | `react_aria_keys_in_a_field_of_a_cell_are_the_fields`, `spectrum_a_menu_in_a_cell_is_opened_used_and_left_by_the_keys` |
| GC10 | Column widths: shared, at least, at most, flush, in line with the header | React Spectrum | `spectrum_columns_share_the_room_within_their_limits`, `spectrum_columns_stay_flush_at_any_width`, `columns_share_the_room_within_their_limits`, `random_columns_fill_the_room_and_keep_their_limits`, `long_text_stays_in_its_cell_and_the_header_in_line_when_scrolled` |
| GC11 | How many rows are selected is said | React Spectrum | `spectrum_how_many_rows_are_selected_is_said_when_it_is_more_than_the_current_one`, `spectrum_going_from_many_rows_to_one_is_said` |

Planted bugs: group `grid-cases` (16).

## NumberField: the reference tests (0051)

`tests/number_cases.rs` and unit tests of `number.rs` and `numberfield.rs`; ledger `spec/ported/numberfield.tsv`.

| ID | Requirement | Source | Test |
|---|---|---|---|
| NN1 | A refused character or paste changes neither text, caret nor selection; a paste goes to the caret | Base UI, ours | `a_refused_character_leaves_the_caret_where_it_was`, `base_ui_pasting_goes_to_the_caret_or_over_the_selection`, `base_ui_a_second_minus_only_over_the_first`, `base_ui_a_wrong_number_of_minus_or_letters_never_changes_the_value`, `spectrum_the_first_digit_before_a_separator_can_be_deleted` |
| NN2 | Digits, signs and separators of other scripts | Base UI, React Aria | `base_ui_digits_of_other_scripts`, `base_ui_the_digits_of_every_script_that_is_read` |
| NN3 | Another locale's separators; a lone dot; what is no number | Base UI | `base_ui_of_two_kinds_of_separators_the_last_is_the_decimal_point`, `base_ui_a_lone_dot_in_a_comma_locale`, `base_ui_what_is_not_a_number` |
| NN4 | Percents shown, typed and stepped as percents | React Spectrum, Base UI | `spectrum_percents_are_shown_typed_and_stepped_as_percents`, `base_ui_percents_are_hundredths_with_or_without_the_sign`, `percents_are_shown_as_they_are_typed` |
| NN5 | Any number, decimals, grouping; a value finer than its text | React Spectrum, Base UI | `spectrum_any_number_in_the_range_is_kept_without_snapping`, `base_ui_any_number_is_kept_and_the_step_is_for_stepping`, `base_ui_decimals_are_shown_and_what_is_typed_is_rounded_to_them`, `spectrum_without_grouping_none_is_shown_but_it_is_read`, `base_ui_a_value_finer_than_what_is_shown_survives_a_visit` |
| NN6 | Steps leave no float noise and never stall | Base UI | `base_ui_steps_of_cents_leave_no_float_noise`, `base_ui_fine_steps_and_large_values_move_exactly_one_step` |
| NN7 | The buttons follow what is typed; the focus and caret after a press | React Spectrum, Base UI | `spectrum_the_buttons_follow_what_is_typed`, `base_ui_a_press_on_a_button_puts_the_caret_at_the_end` |
| NN8 | A finger steps when lifted, not when it scrolls | React Aria, Base UI | `react_aria_a_finger_steps_when_it_is_lifted`, `react_aria_a_finger_that_scrolls_does_not_step` |
| NN9 | Disabled, or changed by the app, while a button is held; a sideways wheel | Base UI | `base_ui_a_field_disabled_while_a_button_is_held_stops_for_good`, `base_ui_a_value_the_app_sets_while_a_button_is_held_is_stepped_from`, `base_ui_a_wheel_that_turns_sideways_steps_nothing` |
| NN10 | A drag on a stepper marks no text; the press counts once | ours | `a_drag_on_a_stepper_marks_no_text` |

Planted bugs: group `number-cases` (26).

## Tooltip: the reference tests (0052)

`tests/tooltip_cases.rs`; ledger `spec/ported/tooltip.tsv`.

| ID | Requirement | Source | Test |
|---|---|---|---|
| TTR1 | A trigger that goes takes its tooltip along; the next waits its delay; coming back doesn't reopen it | Base UI | `base_ui_a_trigger_that_goes_takes_its_tooltip_and_the_next_waits`, `base_ui_a_trigger_that_comes_back_does_not_bring_its_tooltip`, `a_trigger_that_comes_back_under_the_pointer_waits_its_delay_anew`, `base_ui_one_open_by_focus_goes_with_its_trigger`, `base_ui_the_next_opens_at_once_also_when_the_last_trigger_went` |
| TTR2 | Of nested triggers the innermost opens, once; back and forth; the inner one disabled | Base UI | `base_ui_of_nested_triggers_only_the_inner_opens`, `base_ui_from_a_nested_trigger_to_its_parent_and_back`, `base_ui_a_nested_trigger_reached_before_the_delay_ends_cancels_the_outer`, `base_ui_a_nested_trigger_without_a_tooltip_leaves_it_to_the_parent` |
| TTR3 | A disabled trigger can say why, also to a screen reader without a pointer | Ariakit | `ariakit_a_disabled_button_says_why_if_asked_to`, `ariakit_an_enabled_button_is_described_only_while_the_tooltip_shows` |
| TTR4 | A key after a click, or coming back to the window, opens nothing | Ariakit, Base UI | `ariakit_a_key_after_a_click_does_not_open_it`, `after_a_click_the_keyboard_opens_it_again_once_the_focus_comes_back`, `base_ui_coming_back_to_the_window_does_not_reopen_it` |
| TTR5 | It follows its trigger while any of it is in view | Ariakit, Base UI | `base_ui_one_open_by_focus_follows_a_trigger_that_scrolls`, `ariakit_it_stays_while_its_trigger_is_partly_visible` |
| TTR6 | No delay; a delay cut short; a mouse after a finger; the pointer elsewhere; a disabled neighbour; hovering anew after a click | React Aria, React Spectrum, Ariakit, Base UI | `react_aria_without_a_delay_it_opens_at_once`, `spectrum_leaving_while_it_warms_up_starts_the_delay_anew`, `base_ui_a_mouse_opens_it_after_a_finger_was_there`, `ariakit_one_open_by_focus_stays_while_the_pointer_moves_elsewhere`, `base_ui_hovering_a_disabled_neighbour_closes_it`, `base_ui_once_a_click_closed_it_hovering_anew_opens_it` |

Planted bugs: group `tooltip-cases` (12).

## Popover and HoverCard: the reference tests (0053)

`tests/popover_cases.rs`, `tests/hover_card.rs`; ledger `spec/ported/popover.tsv`.

| ID | Requirement | Source | Test |
|---|---|---|---|
| PP1 | A menu, combobox, popover or tooltip in a popover closes by itself first; choosing keeps the popover | Base UI | `base_ui_a_menu_in_it_opens_and_closes_by_itself`, `base_ui_choosing_in_a_menu_in_it_keeps_it_open`, `base_ui_tabbing_on_from_a_combobox_in_it_closes_only_the_list`, `base_ui_a_popover_in_it_and_its_parent`, `base_ui_the_first_escape_closes_a_tooltip_in_it` |
| PP2 | Both opened at once; a modal one in another | Radix | `radix_both_open_in_the_same_frame`, `radix_a_modal_one_in_another_keeps_tab_inside` |
| PP3 | It turns modal, and back, while open | Ariakit, ours | `ariakit_it_becomes_modal_and_back_while_open`, `a_press_outside_one_that_became_modal_leaves_its_parent_open` |
| PP4 | Alone on the page; without a trigger; opened by the app; a dialog over it; no scrolling | Base UI, React Aria, Ariakit | `base_ui_alone_on_the_page_tab_does_not_get_lost`, `react_aria_without_a_trigger_it_opens_closes_and_gives_the_focus_back`, `base_ui_its_trigger_closes_one_the_app_opened`, `base_ui_a_press_in_a_dialog_that_was_open_before_closes_it`, `ariakit_opening_one_scrolls_nothing` |
| HC1 | Hover card: delays in and out, sweeping, a quick return, touch | Base UI, Radix, Ariakit | `base_ui_hover_opens_it_after_600_ms_and_leaving_closes_it_after_300`, `radix_leaving_before_the_delay_or_sweeping_across_opens_nothing`, `ariakit_a_pointer_that_quickly_returns_keeps_it`, `a_finger_never_opens_it` |
| HC2 | The way to it is safe, across other triggers too; the next one opens at once; never two | Ariakit, Base UI | `ariakit_the_way_to_the_card_leads_across_another_trigger`, `base_ui_going_on_to_another_trigger_opens_its_card_at_once`, `a_storm_of_input_leaves_at_most_one_card_per_layer`, `never_two_in_a_frame_going_to_and_fro` |
| HC3 | Keyboard: focus opens it, Tab goes in and out, Shift+Tab back | Base UI, Ariakit | `base_ui_focus_opens_it_after_the_delay_and_leaving_closes_it`, `ariakit_tab_goes_into_the_card_and_on_from_its_trigger`, `tab_out_of_one_the_pointer_opened_goes_on_from_its_trigger_not_from_the_focus_before`, `ariakit_with_nothing_to_focus_in_it_tab_goes_on` |
| HC4 | Escape and presses; the focus or a drag inside keeps it; it moves no focus | Ariakit, WCAG 1.4.13 | `ariakit_escape_closes_it_until_the_pointer_has_left`, `ariakit_a_press_on_the_trigger_leaves_it_open_and_one_outside_closes_it`, `ariakit_a_click_in_the_card_keeps_it_while_the_focus_is_there`, `ariakit_a_drag_that_starts_in_it_keeps_it_until_it_ends` |
| HC5 | A card in a card; a trigger that goes, is disabled, scrolls away; the window left | Base UI, Ariakit | `base_ui_a_card_in_a_card_keeps_the_outer_one`, `base_ui_the_focus_in_a_card_in_a_card_keeps_both`, `tab_from_the_end_of_a_card_in_a_card_goes_on_from_the_outer_trigger`, `base_ui_a_trigger_that_goes_or_is_disabled_takes_it_along`, `ariakit_it_goes_when_its_trigger_is_scrolled_away`, `base_ui_leaving_the_window_and_coming_back_opens_nothing` |
| HC6 | Named, controlled by its trigger, animated | ours | `it_is_a_named_dialog_that_its_trigger_controls`, `it_animates_out_and_comes_back_meanwhile` |
| PP5 | The focused control goes or is disabled, by the app or by its own press: the popover (also a dialog that isn't modal, a hover card) has the focus without input and stays open; Tab, Shift+Tab, Escape and arrows go on from there; it is no Tab stop afterwards; nothing goes on repainting | Base UI `restoreFocus="popup"` | `base_ui_the_focused_control_goes_and_the_popover_has_the_focus_without_input`, `a_tab_right_after_the_focused_control_went_goes_on_from_the_popover`, `a_control_that_goes_as_it_gets_the_focus_leaves_it_to_the_popover`, `base_ui_a_control_that_goes_when_it_is_pressed_leaves_the_popover_open_with_the_focus` |
| PP6 | Focus that the app moved, or that a press on text gave up, is not taken back | Base UI | `focus_that_was_moved_or_given_up_is_not_taken_back` |
| PP7 | It closes in the frame its control goes, or the next: the trigger has the focus | ours | `a_popover_that_closes_as_its_control_goes_gives_the_focus_to_its_trigger` |
| PP8 | A popover or dialog in a popover: the innermost takes the focus; when it closes and what opened it is gone, the one around it does | ours | `of_popovers_in_popovers_the_one_that_lost_the_control_has_the_focus` |
| HC7 | A press on text in a card that the focus opened, or that has the focus in it, by mouse or finger: it stays; leaving with the pointer, a press outside, Escape and disabling close it, and it stays closed | Radix, Ariakit, Base UI | `radix_a_press_on_text_in_a_card_the_focus_opened_keeps_it_until_the_pointer_leaves`, `a_finger_on_text_in_a_card_keeps_it_until_a_press_outside` |

Planted bugs: group `popover-cases` (44).

## Dialog and AlertDialog: the reference tests (0054)

`tests/dialog_cases.rs`; ledger `spec/ported/dialog.tsv`.

| ID | Requirement | Source | Test |
|---|---|---|---|
| DGR1 | Name and description follow what it shows | Radix, Base UI | `radix_its_name_and_description_follow_what_it_shows` |
| DGR2 | One after the other, from a menu, side by side: the focus and Escape | React Spectrum, Base UI | `react_spectrum_a_dialog_that_opens_the_next_one_gives_the_focus_back_to_the_first_trigger`, `base_ui_opened_from_a_menu_it_focuses_a_field_and_returns_to_the_menu_button`, `base_ui_two_that_are_side_by_side_close_one_per_escape` |
| DGR3 | "Discard changes?" on Escape and on a press outside | Ariakit, Base UI | `ariakit_it_asks_before_changes_are_lost` |
| DGR4 | Popovers, menus, comboboxes, tooltips and fields in it use Escape and presses first | React Spectrum, Ariakit | `react_spectrum_a_field_in_a_popover_in_it_can_be_clicked_and_typed_in`, `ariakit_a_menu_in_it_closes_first`, `ariakit_a_combobox_in_it_closes_before_its_tooltip_and_the_dialog`, `ariakit_escape_goes_to_a_field_that_uses_it_first` |
| DGR5 | The Tab loop: one stop per radio group, scrolling content, input methods | React Aria, Base UI, Radix | `react_aria_tab_goes_round_with_one_stop_for_a_radio_group`, `base_ui_what_scrolls_in_it_does_not_let_the_focus_out`, `radix_tab_belongs_to_the_input_method_while_it_composes`, `a_composition_that_never_ended_does_not_hold_the_keys` |
| DGR6 | Where the focus goes after closing, unless the user went elsewhere | React Aria | `react_aria_the_focus_goes_to_the_chosen_place_unless_the_user_went_elsewhere`, `react_aria_the_chosen_place_is_used_when_nothing_had_the_focus` |
| DGR7 | Input around opening and closing: the opening press, what follows the opening key, clicks while it fades | Base UI, Ariakit | `base_ui_opened_by_the_press_the_release_does_not_close_it`, `ariakit_keys_and_clicks_right_behind_the_key_that_opens_it_miss_the_page`, `ariakit_while_it_fades_out_the_page_takes_clicks` |
| DGR8 | Not modal; turning modal moves nothing | Base UI, ours | `base_ui_a_dialog_that_is_not_modal_leaves_the_page_usable`, `it_stays_where_it_is_when_it_turns_modal_or_back`, `it_stays_at_its_trigger_when_it_turns_modal` |

Planted bugs: group `dialog-cases` (12).

## Toasts: the reference tests (0055)

`tests/toast_cases.rs`; ledger `spec/ported/toast.tsv`.

| ID | Requirement | Source | Test |
|---|---|---|---|
| TSR1 | Updating one: said, its time again, not after it closed; a time given while paused | Base UI, Radix | `base_ui_updating_one_says_it_and_starts_its_time_again`, `radix_a_time_given_while_the_pointer_is_on_it_counts_after_it_leaves` |
| TSR2 | Closing all, the limit changing, one adding another, one at a time | Base UI, React Aria | `base_ui_closing_all_gives_the_focus_back`, `base_ui_the_limit_can_change_while_they_show`, `base_ui_closing_one_may_add_another`, `react_aria_one_at_a_time_the_focus_goes_to_the_next` |
| TSR3 | Beside a modal dialog: mouse, F6, Escape; Tab in the dialog passes them | Radix, Base UI, React Aria | `radix_they_work_while_a_modal_dialog_is_open`, `react_aria_tab_goes_round_in_a_modal_dialog_and_passes_them` |
| TSR4 | The focus after closing with the mouse or from code; F6, Tab and Shift+Tab out | Base UI, React Aria | `base_ui_closing_one_with_the_mouse_gives_the_focus_back_and_the_others_go_on`, `react_aria_closing_the_focused_one_from_code_moves_the_focus_on`, `base_ui_shift_tab_goes_back_to_where_f6_came_from_and_tab_goes_on_from_there`, `base_ui_the_focus_stays_in_one_while_another_closes_and_never_goes_to_a_disabled_button` |
| TSR5 | What holds the time: pointer, focus, the window in the background | Base UI, WCAG 2.2.1 | `base_ui_the_pointer_and_the_focus_each_hold_the_time`, `base_ui_one_added_in_the_background_waits_for_the_window` |
| TSR6 | Anything in any order | ours | `a_storm_keeps_the_focus_and_the_limit_in_order` |
| TSR7 | Several groups: F6 goes through them and back, Shift+F6 the other way round, beside a modal dialog too, past an empty one | React Aria `useLandmark` | `react_aria_f6_goes_through_every_group_of_toasts_and_back`, `f6_to_a_group_that_empties_in_the_same_frame_gives_the_focus_back`, `react_aria_shift_f6_goes_through_the_groups_backwards` |
| TSR8 | The region says where the toasts are, not how much room there was (0135) | WCAG 4.1.2 | `the_region_is_where_the_toasts_are` |

Planted bugs: group `toast-cases` (17).

## Coverage plan step 2: Slider (0056)

Ledger: `spec/ported/slider.tsv` (569 reference tests, none open). Tests: `tests/slider_cases.rs`.

| ID | Case | Source | Test |
|---|---|---|---|
| SC1 | Thumbs on one spot, also at the ends, of three, held by a gap, pressed from beside: the one that can move moves, and has the focus | Base UI, Radix, ours | `base_ui_thumbs_on_top_of_each_other_can_always_be_pulled_apart`, `base_ui_of_three_the_one_that_can_move_moves`, `thumbs_held_apart_by_a_gap_can_be_pulled_apart_too_and_the_focus_follows`, `a_press_beside_two_on_one_spot_can_go_either_way`, core `a_pull_takes_the_pressed_thumb_that_can_move` |
| SC2 | The dragged one stays the dragged one | Radix, Base UI | `base_ui_the_dragged_one_keeps_moving_after_it_has_met_another`, `once_one_has_moved_the_drag_never_changes_thumbs` |
| SC3 | During a drag: values come and go, disabled, resized, a second finger | Base UI, React Spectrum | `base_ui_values_that_come_and_go_during_a_drag`, `base_ui_disabled_during_a_drag_it_stops_and_loses_the_focus`, `base_ui_it_may_be_resized_while_dragged`, `react_spectrum_a_second_finger_changes_nothing` |
| SC4 | Exact numbers: tiny steps, gaps of fractional steps | Radix | `radix_tiny_and_scientific_steps_stay_exact`, `radix_a_gap_of_fractional_steps_stops_exactly` |
| SC5 | No range, no width, no values | Base UI, ours | `base_ui_without_a_range_nothing_breaks`, `a_slider_with_no_width_or_no_values_does_not_break` |
| SC6 | Thumbs inside the track at both ends, right to left, vertical; the fill ends at the thumb | Radix, Base UI | `radix_thumbs_can_stay_inside_the_track_at_both_ends` |
| SC7 | The ring is for the keyboard | Base UI, React Aria | `base_ui_the_ring_shows_for_the_keyboard_not_for_the_mouse` |
| SC8 | A number field with the same value: what is typed doesn't undo the press on the track | React Aria | `react_aria_text_still_being_typed_counts_before_a_press_on_the_track` |

Planted bugs: group `slider-cases` (12).

## Coverage plan step 2: Tabs (0057)

Ledger: `spec/ported/tabs.tsv` (418 reference tests, none open). Tests: `tests/tabs_cases.rs`.

| ID | Case | Source | Test |
|---|---|---|---|
| TBR1 | The focused tab is closed: the next takes focus and selection, from the last the one before; not a disabled one; in manual mode the selection stays; none left, new ones | Ariakit, Base UI | `ariakit_closing_the_focused_tab_goes_to_the_next_one_or_from_the_last_to_the_one_before`, `closing_the_focused_tab_passes_over_disabled_ones`, `base_ui_in_manual_mode_closing_a_focused_tab_keeps_the_selection` |
| TBR2 | A close mark or a button inside a tab is pressed for itself | Ariakit, Radix | `ariakit_a_close_mark_closes_and_leaves_focus_and_selection`, `radix_a_button_inside_a_tab_is_its_own` |
| TBR3 | The panel is a Tab stop only without one inside, also when that changes | React Aria, Ariakit | `react_aria_the_panel_is_a_tab_stop_only_without_one_inside` |
| TBR4 | What is being typed in the panel counts when another tab is pressed | Radix | `radix_what_is_being_typed_in_a_panel_counts_when_another_tab_is_pressed` |
| TBR5 | Something appears above: the focus stays | ours | `what_appears_above_the_tabs_takes_no_focus_from_them` |
| TBR6 | Tabs within tabs, with the same name; in a dialog, which opens on the selected tab | React Aria, Base UI | `react_aria_tabs_within_tabs_each_have_their_own_keys_and_names_may_repeat`, `base_ui_tabs_in_a_dialog`, `tabs_in_a_dialog_that_keeps_its_size` |
| TBR7 | A row that scrolls shows the focused tab | Ariakit | `ariakit_a_row_that_scrolls_brings_the_focused_tab_into_view` |
| TBR8 | Tabs opened and closed in any order | ours | `a_storm_of_closing_and_opening_never_loses_the_focus` |

Planted bugs: group `tabs-cases` (16).

## Coverage plan step 2: Checkbox and Switch (0058)

Ledger: `spec/ported/checkbox.tsv` (588 reference tests, none open). Tests: `tests/checkbox.rs`, core `toggle`.

| ID | Case | Source | Test |
|---|---|---|---|
| CB1 | Group, checkbox, mixed, which ones "all" stands for | APG | `apg_semantics_of_the_group_and_its_checkboxes` |
| CB2 | Tab, Space, not Enter, not with Ctrl; mouse, finger, screen reader | APG, Radix | `apg_tab_goes_from_one_to_the_next_and_space_toggles_enter_does_not`, `radix_mouse_finger_and_screen_reader_toggle_it` |
| CB3 | Mixed is the app's | Base UI | `base_ui_a_mixed_one_stays_mixed_until_the_app_says_otherwise` |
| CB4 | A group that is disabled, read-only, required, invalid, with help | React Aria | `react_aria_a_disabled_group_is_out_of_reach_the_rest_is_not`, `react_aria_read_only_ones_take_the_focus_and_never_change`, `react_aria_required_invalid_and_help_are_said` |
| CB5 | "All": all, none, the mix before; around locked ones; anew after another change; any order | Base UI | `base_ui_all_goes_round_all_none_and_the_mix_before`, `base_ui_all_leaves_disabled_ones_as_they_are`, `a_storm_of_clicks_keeps_all_and_its_parts_in_agreement`, core `all_goes_from_a_mix_to_all_none_and_back`, `all_leaves_locked_ones_and_goes_on_around_them`, `all_starts_anew_after_any_other_change`, `all_may_be_locked_and_unlocked_between_presses` |
| CB6 | Something appears above: the focus stays, also in radios, toolbars and menu bars | ours | `what_appears_above_takes_no_focus_from_a_group`, `what_appears_above_takes_no_focus_from_radios_toolbars_and_menu_bars` |
| CB7 | A switch that is required, with help | React Aria | `react_aria_a_switch_says_that_it_is_required_and_what_it_is_for` |

Planted bugs: group `checkbox-cases` (19).

## Coverage plan step 2: RadioGroup (0059)

Ledger: `spec/ported/radio.tsv` (363 reference tests, none open). Tests: `tests/radio_cases.rs`, beside `tests/radio.rs`.

| ID | Case | Source | Test |
|---|---|---|---|
| RCR1 | The group and each radio are described | React Aria, Base UI, Ariakit | `base_ui_the_group_and_each_radio_are_described` |
| RCR2 | A value taken away, a change the app takes back | Radix, Base UI | `radix_a_value_taken_away_unchecks_all_and_another_can_be_chosen`, `base_ui_the_app_may_refuse_a_change` |
| RCR3 | Radios disabled and enabled, also the focused one | Base UI | `base_ui_the_tab_stop_follows_what_can_be_used`, `base_ui_a_focused_one_that_is_disabled_leaves_the_keys_working` |
| RCR4 | Two groups of one name; a field in a radio | Ariakit | `ariakit_two_groups_of_the_same_name_are_kept_apart`, `ariakit_typing_into_a_field_beside_a_radio_changes_no_choice` |
| RCR5 | In a dialog | React Aria | `react_aria_in_a_dialog_the_focus_starts_on_the_chosen_one_and_tab_goes_round` |

Planted bugs: group `radio-cases` (5).

## Coverage plan step 2: Button, ToggleButton, ToggleGroup (0060)

Ledger: `spec/ported/button.tsv` (289 reference tests, none open). Tests: `tests/button_cases.rs`, beside `press.rs`, `battle_press.rs` and `toggle_link.rs`.

| ID | Case | Source | Test |
|---|---|---|---|
| BC1 | Unavailable: takes the focus, does nothing, says why; disabled wins | Base UI, Ariakit | `base_ui_an_unavailable_one_takes_the_focus_and_does_nothing`, `ariakit_its_tooltip_says_why`, `ariakit_one_disabled_while_its_tooltip_is_awaited_shows_none`, `base_ui_a_disabled_one_wins_over_unavailable`, `base_ui_an_unavailable_one_is_still_a_stop_for_a_toolbars_arrows` |
| BC2 | Busy: once, said once, keeps the focus | React Aria | `react_aria_a_busy_one_keeps_the_focus_says_so_once_and_can_not_be_pressed_again`, `react_aria_one_that_gets_busy_while_nobody_is_on_it_says_nothing` |
| BC3 | Disabled in the middle of a press | Base UI | `base_ui_one_that_becomes_unavailable_while_pressed_is_not_pressed` |
| BC4 | The group: name, one or several on, one that stays on | Base UI, Radix, React Aria | `base_ui_the_group_is_named_and_its_buttons_are_toggles`, `radix_one_at_a_time_the_other_goes_off_and_the_same_again_turns_it_off`, `radix_several_can_be_on`, `react_aria_the_last_one_can_be_made_to_stay_on` |
| BC5 | Its keys: arrows (both ways, both directions of writing), Home, End, Tab; in a toolbar | Base UI, Radix | `base_ui_arrows_home_and_end_move_and_press_nothing`, `radix_tab_enters_on_the_pressed_one_and_leaves_with_one_press`, `radix_with_several_tab_enters_first_on_a_pressed_one`, `radix_in_a_toolbar_they_are_the_toolbars` |
| BC6 | One goes, something appears above, a dialog opens | Base UI, Radix | `base_ui_one_that_goes_leaves_the_focus_to_the_next`, `react_aria_a_dialog_opens_on_the_pressed_one`, `a_dialog_that_keeps_its_size_opens_on_the_pressed_one` |
| BC7 | Anything in any order | ours | `a_storm_keeps_one_on_at_a_time_and_the_focus_inside` |

On the bench as `toggle group`. Planted bugs: group `button-cases` (21).

## Coverage plan step 2: Toolbar, Link, Separator (0061)

Ledgers: `spec/ported/toolbar.tsv` (159 reference tests), `link.tsv` (45), `separator.tsv` (26), none open. Tests: `tests/toolbar_cases.rs`, beside `toolbar.rs` and `toggle_link.rs`.

| ID | Case | Source | Test |
|---|---|---|---|
| BR1 | A switch, a menu, a select, a dialog's button and a link in a toolbar: arrows cross them, their own keys stay theirs | APG, Base UI | `base_ui_the_arrows_cross_every_kind_of_control`, `apg_the_menu_in_it_has_its_own_arrows_and_gives_the_focus_back`, `base_ui_the_select_in_it_opens_chooses_and_gives_the_focus_back`, `base_ui_the_arrows_of_a_dialog_it_opened_stay_in_there` |
| BR2 | All of it disabled, and said so; one of it goes | Base UI, Ariakit | `base_ui_all_of_it_can_be_disabled_and_comes_back`, `ariakit_the_focused_one_goes_and_the_arrows_still_work`, bench `what_is_disabled_from_outside_says_so_on_the_same_frame` |
| BR3 | A control goes while its menu or list is open, or a dialog opened from it: the next one has the focus, else the one before, also when that goes too; nowhere if none is left | ours, after Ariakit (BR2) and React Aria `react-aria-focus-scope-restore` | `a_control_that_goes_while_its_popup_is_open_leaves_the_focus_to_the_next_one`, `a_dialog_gives_the_focus_to_the_neighbour_of_the_button_that_is_gone`, `the_last_control_leaves_the_focus_to_the_one_before_and_the_only_one_to_nobody` |
| LKR1 | A link in the background: middle click, Ctrl with a click or Enter; not when disabled | Ariakit | `ariakit_a_middle_click_or_ctrl_asks_for_the_background`, `ariakit_ctrl_held_with_a_click_asks_for_the_background`, `ariakit_a_disabled_link_ignores_all_of_it`, `ariakit_a_middle_button_let_go_elsewhere_follows_nothing` |
| LKR2 | A link described, and to the current page | React Aria | `react_aria_a_link_says_where_it_goes_and_whether_you_are_there` |
| SEP1 | A separator with a name; decoration is silent | React Spectrum, Radix | `react_spectrum_a_separator_can_have_a_name_and_decoration_is_silent` |

Planted bugs: group `toolbar-cases` (14).

## Coverage plan step 2: Disclosure, Accordion (0062)

Ledger: `spec/ported/disclosure.tsv` (340 reference tests, none open). Tests: `tests/disclosure_cases.rs`, beside `disclosure.rs`.

| ID | Case | Source | Test |
|---|---|---|---|
| DA1 | What is typed in a panel is kept however it closes: mouse, one slow frame, screen reader; its header has the focus | ours | `base_ui_what_is_typed_in_a_panel_is_kept_however_it_closes` |
| DA2 | Closed by the app with the focus inside; a focus elsewhere stays | Ariakit | `ariakit_closed_by_the_app_the_focus_in_it_goes_to_the_header` |
| DA3 | A control in a header is its own | React Aria | `react_aria_a_control_in_a_header_is_its_own` |
| DA4 | Items come, go, change places, are disabled; one accordion inside another | Radix | `radix_items_may_come_go_change_places_and_be_disabled`, `radix_one_inside_another_is_on_its_own` |
| DA5 | The app refuses a change | Base UI | `base_ui_the_app_may_refuse` |
| DA6 | Two of the same name, described | Ariakit | `ariakit_two_of_the_same_name_are_kept_apart_and_described` |
| DA7 | Something appears above; 400 random steps | ours | `what_appears_above_takes_no_focus_from_it`, `a_storm_leaves_one_open_at_a_time_and_loses_no_focus` |

Planted bugs: group `disclosure-cases` (8).

## Coverage plan step 2: Meter, ProgressBar (0063)

Ledger: `spec/ported/meter.tsv` (116 reference tests, none open). Tests: `tests/meter.rs`, and `number.rs` in the core.

| ID | Case | Source | Test |
|---|---|---|---|
| MP1 | The text to show is the one that is read, also with a custom format, out of range, without a range | Base UI | `base_ui_the_text_to_show_is_the_one_that_is_read` |
| MP2 | Range, value and text change in the same frame | Base UI | `base_ui_range_and_text_follow_in_the_same_frame` |
| MP3 | A percentage as each locale writes it, and read back | Base UI, React Aria | core `percentages_are_written_as_the_locale_does_and_read_back`, number field `base_ui_a_percentage_is_written_and_typed_as_in_the_locale` |

Planted bugs: groups `percent` (5), `meter-cases` (3).

## Coverage plan step 2: ScrollArea (0064)

Ledger: `spec/ported/scroll-area.tsv` (304 reference tests, none open; 167 of them are about finding the browser's scrolling elements). Tests: `tests/scroll_cases.rs`, beside `scroll_area.rs` and `reveal.rs`.

| ID | Case | Source | Test |
|---|---|---|---|
| SCA1 | The direction changes; right-to-left content grows, shrinks, fits: it stays as far from its start | Base UI | `base_ui_the_direction_changes_and_the_start_stays_the_start`, `base_ui_right_to_left_content_grows_away_from_its_start` |
| SCA2 | Track and wheel at the bar below, both directions | Base UI | `base_ui_the_track_below_right_to_left`, `base_ui_the_wheel_over_the_bar_below_scrolls_sideways` |
| SCA3 | A thumb as long as its track | Base UI | `base_ui_a_thumb_as_long_as_its_track_jumps_nowhere` |
| SCA4 | The content changes while the thumb is held; a release that never came | Base UI | `base_ui_the_content_may_change_while_the_thumb_is_held`, `base_ui_a_release_that_never_came_ends_with_the_window`, slider `base_ui_a_release_that_never_came_ends_the_drag_with_the_window` |
| SCA5 | Zooming with the wheel; the pointer already there | Base UI | `base_ui_zooming_with_the_wheel_scrolls_nothing`, `base_ui_the_pointer_is_already_there_when_it_appears` |

Planted bugs: group `scroll-cases` (7).

## Coverage plan step 2: ListBox (0065)

Ledger: `spec/ported/listbox.tsv` (210 reference tests, none open). Tests: `tests/listbox_cases.rs`, beside `listbox.rs`.

| ID | Case | Source | Test |
|---|---|---|---|
| LC1 | An option is described | React Spectrum | `spectrum_an_option_is_described` |
| LC2 | Escape can be kept from clearing | React Aria | `react_aria_escape_can_be_kept_from_clearing` |
| LC3 | An option changes sections; something appears above | React Aria, ours | `react_aria_an_option_changes_sections_and_keeps_everything`, `what_appears_above_takes_no_focus_and_moves_nothing` |
| LC4 | The key that chose presses nothing else | React Aria | `react_aria_the_key_that_chose_presses_nothing_else` |
| LC5 | Shift with arrows there and back, with End alone | React Aria, APG | `react_aria_shift_with_an_arrow_there_and_back` |
| LC6 | What is typed elsewhere counts first; choosing and acting | ours, React Aria | `what_is_typed_elsewhere_counts_before_a_press_on_an_option`, `react_aria_with_actions_every_way_to_choose_and_to_act` |

Planted bugs: group `listbox-cases` (3).

## Coverage plan step 2: Tree (0066)

Ledger: `spec/ported/tree.tsv` (230 reference tests, none open). Tests: `tests/tree_cases.rs`, beside `tree.rs`.

| ID | Case | Source | Test |
|---|---|---|---|
| TRR1 | Tab goes through the current node's controls only, and back | React Aria | `react_aria_tab_goes_through_the_current_nodes_controls_only`, `react_aria_the_focus_comes_back_to_the_node_not_to_the_selected_one` |
| TRR2 | A press on a control, also a disabled one, isn't the node's | React Aria | `react_aria_a_press_on_a_control_neither_selects_nor_opens` |
| TRR3 | A field in a node: its keys, Enter, Escape | React Aria, ours | `react_aria_keys_in_a_field_in_a_node_are_the_fields`, `escape_in_a_field_in_a_node_closes_no_dialog` |
| TRR4 | The focused control goes | ours | `a_control_that_goes_gives_the_focus_to_the_tree` |
| TRR5 | Escape kept from clearing; an empty tree; a description | React Aria | `react_aria_escape_can_be_kept_from_clearing`, `react_aria_an_empty_tree_is_a_tab_stop_and_takes_nodes_that_arrive`, `react_aria_a_node_is_described_and_what_appears_above_takes_no_focus` |
| TRR6 | The current node is disabled; hovering and pressing | React Spectrum, React Aria | `react_aria_a_current_node_that_is_disabled_hands_over`, `hovering_and_pressing_say_what_the_node_does` |

Planted bugs: group `tree-cases` (7).

## Coverage plan step 2: TagGroup (0067)

Ledger: `spec/ported/taggroup.tsv` (75 reference tests, none open). Tests: `tests/tag_cases.rs`, beside `tag_group.rs`.

| ID | Case | Source | Test |
|---|---|---|---|
| TGR1 | New tags come in order; the current one stays | React Aria | `react_aria_new_tags_come_in_order_and_the_current_one_stays` |
| TGR2 | The group remembers its tag and is reached both ways | React Spectrum | `spectrum_the_group_remembers_its_tag_and_is_reached_both_ways` |
| TGR3 | Space removes nothing; the last tag gone | React Spectrum, React Aria | `spectrum_space_removes_nothing_and_selects`, `react_aria_the_last_tag_gone_the_one_before_it_is_current` |
| TGR4 | Escape kept from clearing, also in a grid | React Aria | `react_aria_escape_can_be_kept_from_clearing_in_tags_and_in_a_grid` |
| TGR5 | Descriptions; what is typed elsewhere; a banner | ours | `a_tag_and_a_row_are_described`, `what_is_typed_elsewhere_counts_before_a_press_on_a_tag_and_nothing_takes_the_focus` |
| TGR6 | A tag whose name, text size or other text (also when it stays as wide) gets lower is as high as one that was always so, on a page and in a dialog, and nothing is laid out again for ever | ours | `a_tag_is_as_high_as_one_that_was_always_so` |

Planted bugs: group `tag-cases` (7).

## Coverage plan step 2: Autocomplete (0068)

Ledger: `spec/ported/autocomplete.tsv` (177 reference tests, none open). Tests: `tests/autocomplete_cases.rs`, beside `autocomplete.rs`.

| ID | Case | Source | Test |
|---|---|---|---|
| ACR1 | Read-only, also turned on while a completion shows | Base UI | `base_ui_read_only_takes_nothing` |
| ACR2 | A highlight goes with its item; the pointer leaves | Base UI | `base_ui_a_highlight_goes_with_its_item`, `base_ui_the_highlight_stays_when_the_pointer_leaves` |
| ACR3 | Editing starts afresh; only disabled matches | React Aria | `react_aria_a_caret_key_leaves_the_list_and_editing_starts_it_afresh`, `react_aria_only_disabled_matches_highlight_nothing` |
| ACR4 | Typing scrolls the list to its top | Base UI | `base_ui_typing_scrolls_the_list_to_its_top` |
| ACR5 | The clear button; choosing and typing again; nothing typed | Base UI | `base_ui_the_clear_button_clears_the_text`, `base_ui_choosing_and_typing_again`, `base_ui_auto_highlight_with_nothing_typed` |

Planted bugs: group `autocomplete-cases` (2). The ids in this file are unique within a section only.

## Coverage plan step 3: overlays and room (0069)

Tests: `tests/overlay_layout.rs`. Dialogs, popovers, tooltips, hover cards and toasts float over the page, so the bench of 0040 didn't have them.

| ID | Case | Source | Test |
|---|---|---|---|
| OL1 | Four windows, nine places, four texts: in the window, not over the trigger | WCAG 1.4.10, Floating UI | `overlays_stay_in_the_window_with_every_text_at_every_corner`, `a_hover_card_at_the_edge_stays_in_the_window` |
| OL2 | Whatever is in a tall one can be reached and seen; it leaves its trigger free | WCAG 2.4.11, React Aria | `a_large_popover_scrolls_beside_its_trigger`, `what_is_in_a_tall_overlay_can_be_reached_and_seen` |
| OL3 | It grows and shrinks, the window changes, and back | plan P12, P15 | `an_overlay_that_grows_shrinks_or_whose_window_changes_stays_in_it` |
| OL4 | A stack of toasts, in the window and apart | plan | `toasts_stay_in_the_window_and_apart` |
| OL5 | Page Up and Down | WCAG 2.1.1 | `page_keys_scroll_a_tall_dialog_and_are_left_alone_in_a_short_one` |
| OL6 | A tooltip with no room on any side: over its button, whole, and the button still works | WCAG 1.4.10, 1.4.13 | `a_tooltip_over_its_button_lets_the_pointer_through`, `overlays_stay_in_the_window_with_every_text_at_every_corner` |
| OL7 | The scale changes while one is open, by another screen or a zoom, and back: in the window, the focus kept, as large as at first | WCAG 1.4.4, 1.4.10, plan P7 | `the_screen_scale_changes_while_one_is_open`, `a_dialog_with_a_line_across_keeps_its_width_when_the_window_changes` |
| OL8 | Its text gets longer or shorter while it is open: as large as one opened with it, measured once, no frame of another size seen, typing and presses count once | WCAG 1.4.10, plan P12 | `an_overlay_is_as_large_as_its_text_is_now`, `an_overlay_is_measured_once_for_a_change`, `typing_and_pressing_in_a_dialog_that_grows_counts_once`, `a_dialog_that_changed_while_closing_gets_the_focus_when_it_opens_again` |

Planted bugs: group `overlay-layout` (6).

## Coverage plan step 3: single components (0070)

Tests: `tests/own_cases.rs`.

| ID | Case | Test |
|---|---|---|
| OC1 | A panel that grows moves only what is below it | `a_panel_that_grows_moves_only_what_is_below_it` |
| OC2 | A tag wider than its group; the group resized | `a_tag_wider_than_the_group_keeps_its_button_in_it` |
| OC3 | Options of different heights | `rows_of_different_heights_stay_apart_and_answer_where_they_are` |
| OC4 | A deep tree with a long name in a narrow place, both directions | `a_deep_tree_in_a_narrow_place_keeps_its_rows_and_answers` |
| OC5 | A number longer than its field | `a_number_longer_than_its_field_moves_nothing` |
| OC6 | Chips that wrap take the list along | `the_list_follows_a_field_whose_chips_wrap` |
| OC7 | A submenu without room at either side | `a_submenu_without_room_at_either_side_stays_in_the_window` |

Planted bugs: group `own-cases` (3).

## Coverage plan P15: an anchor that scrolls away or goes (0083)

Tests: `tests/anchor_cases.rs`: popover, menu, submenu, Select, Combobox, tooltip and hover card in a scroll area smaller than the window. Closing with a hidden trigger is CL8 to CL10.

| ID | Case | Source | Test |
|---|---|---|---|
| AN1 | It follows its anchor while any of it shows, by scrolling and by rows that come above; the focus stays | Floating UI `autoUpdate` | `a_popup_follows_its_anchor_while_any_of_it_shows` |
| AN2 | The anchor leaves the area on any side: closed, the focus on the trigger, the page where it was scrolled; it stays closed when the anchor is back | React Aria `useCloseOnScroll`, Floating UI `hide` | `a_popup_closes_when_its_anchor_leaves_the_area_on_any_side` |
| AN3 | The anchor is gone: closed at once, nothing left behind, and closed when it comes back (a popover is as the app says) | Floating UI, React Aria | `a_popup_goes_with_an_anchor_that_is_no_longer_there` |
| AN4 | In a dialog only the popup goes; the focus stays in the dialog | WCAG 2.4.3 | `in_a_dialog_only_the_popup_goes_with_its_anchor` |
| AN5 | An item scrolled out of its menu closes its submenu only | ours | `a_submenu_closes_when_its_item_is_scrolled_out_of_the_menu` |
| AN6 | One that stays without its anchor (modal, vetoed, opened out of view) stays in the window | WCAG 2.4.11 | `one_that_stays_without_its_anchor_stays_in_the_window` |
| AN7 | One that fades out goes on beside its anchor | ours | `one_that_fades_out_leaves_with_its_anchor` |
| AN8 | The row of an open menu is removed, by its item, after a question or by the app: the grid or tree has the focus | React Aria `useSelectableCollection` | `react_aria_a_menu_whose_row_is_removed_gives_the_focus_to_the_grid_or_tree` |
| AN9 | The app stops showing a popover, also one with another in it: the focus is back without a key | React Aria FocusScope | `popovers_the_app_stops_showing_give_the_focus_back_at_once` |
| AN10 | An item with the focus, or whose popover, menu or dialog has it, goes: the next one has the focus, else the one before, nothing else opens, and nothing goes on repainting; for a toolbar, toggle group, radio group, checkbox group (these three also in a toolbar), tabs, accordion and menubar | Ariakit, React Aria `react-aria-focus-scope-restore` | `an_item_that_goes_leaves_the_focus_to_its_neighbour_also_from_its_popup` |
| AN11 | The selected tab goes while its popover, or a dialog opened from that, is open: its neighbour is selected too; not when the popup closed before | ours | `a_selected_tab_that_goes_while_its_popup_is_open_leaves_the_selection_to_its_neighbour_too` |
| AN12 | A tag goes while a menu opened in it is open: the group has the focus | React Aria `useSelectableCollection` | `a_menu_in_a_tag_that_goes_leaves_the_focus_to_the_group` |
| AN13 | Titles come and go before the title of an open menu: it stays open, under its title | ours | `titles_that_come_and_go_before_an_open_menu_leave_it_open` |
| AN14 | What goes in a listbox, Select, Combobox, Autocomplete or number field, all of it too, leaves the focus where it is, also with a popover open from the field | ours | `a_popup_of_a_list_or_field_gives_the_focus_back_whatever_goes_in_it` |

Planted bugs: group `anchor-cases` (21).

## Coverage plan P14: room for popups (0088, 0090)

Tests: `tests/placement.rs`: popover, menu, Select, tooltip and hover card on all 12 places, and submenu, menubar, vertical menubar, context menu, Combobox and Autocomplete on their own, opened with the keyboard. What is expected is worked out from the trigger. In PL1 to PL4 and PL6 it is also where it stays from the first frame it is seen, and then asks for no more frames. The algorithm alone is tested in the core.

| ID | Case | Source | Test |
|---|---|---|---|
| PL1 | With room it is on the side and edge the app chose, with its gap, left-to-right and right-to-left | Floating UI `computePosition` | `with_room_it_is_on_the_side_and_edge_the_app_chose` |
| PL2 | Without a choice each kind has the place and gap it is documented with | ours | `with_room_each_kind_has_the_place_it_is_documented_with` |
| PL3 | In a window of 320 by 256 points, the trigger at each edge and corner: it stays on the side asked for, or takes the next that has room, never over its trigger (a list, or the menu of a button or bar: from above or below only the opposite one); along it, it lines up or slides as far as it must | Floating UI `flip`, `shift`, WCAG 1.4.10 | `without_room_there_it_takes_the_next_side_that_has_it` |
| PL4 | The same from a trigger in a popover, which stays open | Floating UI | `a_popup_in_a_popover_finds_its_place_too` |
| PL5 | A context menu at the pointer, also at the window's edges | ours | `a_context_menu_opens_at_the_pointer_wherever_that_is` |
| PL6 | Too long, too wide, or in windows of 200 by 120 and 200 by 80 points: in the window, off its trigger if there is room enough, and the keys bring every row into view. A list, or the menu of a button or bar, is above or below, on the side asked for or the larger one, as high as there is room; without room for a row it goes over its trigger | Base UI `DROPDOWN_COLLISION_AVOIDANCE`, WCAG 1.4.10, 2.1.1, 2.4.11 | `with_no_room_on_any_side_all_of_it_can_still_be_reached` |
| PL7 | A menu or Select with a search field: the field counts, also after typing | ours | `a_popup_with_a_search_field_finds_its_place` |
| PL8 | At a scale of 1.25 and 1.5: on whole pixels, as near as they allow, every row in view | Floating UI `decimal-size`, `scale` | `at_another_scale_it_is_as_near_as_the_pixels_allow` |
| PL9 | Content with a width of its own, wider than the window: as wide as the window, off its trigger, and what is cut off comes into view with Tab, the arrow keys or the wheel; text still wraps; a bar that takes room isn't over the trigger; what fits isn't cut off at its edges | WCAG 1.4.10, 2.1.1 | `what_is_wider_than_the_window_can_be_reached`, `a_solid_bar_at_the_bottom_leaves_the_trigger_free`, `a_dialog_with_a_wide_picture_scrolls_sideways_by_key` |
| PL10 | An option wider than its ListBox or Select list, in 4 and in 10 000 rows, both directions: it starts where the others do, the wheel and Left and Right show the rest, all of it can be pressed, it opens at its start again; when it fits again nothing scrolls; only rows in view are laid out, and nothing is laid out for ever | WCAG 1.4.10, 2.1.1 | `an_option_wider_than_its_list_can_be_reached`, `a_wide_option_is_in_place_on_the_first_frame` |
| PL11 | A bar of its own under such a list hides no row, not the current one either, makes the list no higher than it may be, and stays when the wide row is out of view | ours | `a_solid_bar_under_a_wide_option_hides_no_row` |
| PL12 | In a toolbar Left and Right stay the toolbar's | APG | `left_and_right_stay_the_toolbars_beside_a_wide_option` |
| PL13 | A menu wider than the window opens where its items start, also right-to-left and after it was scrolled; the arrow keys leave it there | WCAG 1.4.10 | `a_menu_wider_than_the_window_opens_where_its_items_start` |

Planted bugs: group `placement` (34).

## SearchList (0096)

Tests: `tests/search_list.rs`, on the bench as "search list". Every reference test: `spec/ported/searchlist.tsv`.

| ID | Case | Source | Test |
|---|---|---|---|
| SLI1 | A `searchbox` that controls the list; the first option is current from the start, and only looks so with the focus | React Aria, cmdk | `react_aria_the_field_controls_the_list_and_names_the_current_option`, `cmdk_the_first_option_is_current_from_the_start`, `react_aria_no_option_looks_current_without_the_focus_and_it_is_back_with_it` |
| SLI2 | Typing filters, also a text that is there from the start; the first match is current, none if all are disabled or nothing is found | cmdk, React Aria | `cmdk_typing_filters_and_the_first_match_is_current`, `react_aria_a_text_there_from_the_start_filters`, `react_aria_only_disabled_matches_leave_none_current`, `cmdk_without_a_match_it_says_so_and_enter_is_the_apps` |
| SLI3 | The app's filter sees the whole item and is asked only when the text or the items changed | React Aria, own | `react_aria_the_filter_can_look_at_the_whole_item_and_is_asked_only_when_something_changed` |
| SLI4 | Sections go with their options; disabled options are skipped; a disabled Ui disables it | React Aria | `react_aria_sections_without_a_match_go`, `react_aria_disabled_options_are_skipped_and_the_ends_are_ends`, `a_disabled_ui_disables_it` |
| SLI5 | Arrows, Home, End and pages move in the list, never in the text; Left and Right are the text's, also right-to-left | React Aria | `react_aria_up_down_home_end_and_pages_move_in_the_list_not_in_the_text`, `right_to_left_left_and_right_are_still_the_texts` |
| SLI6 | Enter runs, Space is text; keys with modifiers are the text's or the app's | React Aria | `react_aria_enter_runs_the_action_and_a_space_is_text`, `keys_with_modifiers_are_the_texts_or_the_apps` |
| SLI7 | Escape clears first, then it is the app's or closes the dialog; held down it only clears | React Aria | `react_aria_escape_clears_the_text_first_and_then_is_the_apps`, `react_aria_the_second_escape_closes_the_dialog_it_is_in` |
| SLI8 | Several keys in one frame count in their order; an input method keeps its keys | own | `keys_that_come_faster_than_frames_all_count_and_in_order`, `an_input_method_keeps_its_keys` |
| SLI9 | Click, tap, a press beside the options, hover | React Aria, Ariakit | `react_aria_a_click_runs_the_action_with_the_focus_in_the_field_a_tap_without`, `a_press_beside_the_options_leaves_the_focus_in_the_field`, `ariakit_hovering_makes_an_option_current_and_it_stays_so` |
| SLI10 | How it was chosen is reported; the app keeps or clears the text | own | `how_an_option_was_chosen_is_reported`, `the_app_keeps_or_clears_the_text_after_a_choice` |
| SLI11 | A second action, by key and by mouse; an assistive technology | own | `a_second_action_with_ctrl_by_key_and_by_mouse`, `an_assistive_technology_can_do_all_of_it` |
| SLI12 | The app's own results as they are; the first stays current until the user moves, then the user's option, wherever it goes, in view unless it was scrolled away | cmdk, own | `cmdk_results_of_the_app_are_shown_as_they_are`, `the_best_match_stays_current_until_the_user_moves`, `cmdk_the_users_option_stays_current_wherever_it_goes`, `an_option_that_moves_in_the_results_stays_in_view_unless_it_was_scrolled_away` |
| SLI13 | Late results: the old ones stay, Enter waits for the answer | own | `while_loading_the_old_results_stay_and_enter_waits_for_the_answer` |
| SLI14 | The number of results is said once, after typing | WCAG 4.1.3 | `the_number_of_results_is_said_once_after_typing` |
| SLI15 | Empty and loading are said; what a screen reader hears | WCAG 4.1.3 | `an_empty_or_loading_list_says_so_to_who_comes`, `screen_reader_hears_a_search_list` |
| SLI16 | Nothing moves or flickers: size and place, the first frame of new results, the page around it; it comes to rest | Ariakit, own | `field_and_list_keep_their_place_whatever_is_found`, `ariakit_no_frame_shows_new_results_with_the_old_current_option`, `it_does_not_scroll_the_page_until_the_user_comes`, `nothing_repaints_for_ever` |
| SLI17 | 10,000 and 100,000 options: below 4 ms a frame, 16 ms while typing in 10,000 | own | `speed_ten_thousand_options_cost_no_more_than_those_in_view` |
| SLI18 | Any input: what is shown and current is right; valid on every frame | own | `a_storm_of_input_keeps_what_is_shown_and_current_right`, `a_search_list_is_valid_on_every_frame` |
| SLI19 | A collection's version stands for its items | own | `a_version_stands_for_the_items_it_was_built_with` |
| SLI20 | The gallery's command palette, its rows and its late results | own | `the_command_palette_runs_pins_and_closes` |

Planted bugs: group `search-list` (15).

## Wide options and headings (0097)

Tests: `tests/combobox_wide.rs`, and WO8 in `tests/placement.rs`. For options of a ListBox or Select see PL10 to PL12.

| ID | Case | Source | Test |
|---|---|---|---|
| WO1 | The popup is as wide as its widest option, never narrower than the field, on its edge, also right-to-left, with chips and inline | Base UI, Radix Select | `base_ui_the_popup_is_as_wide_as_its_widest_option_and_never_narrower_than_the_field` |
| WO2 | Fields at the window's edges, at a scale of 1, 1.25 and 1.5: in the window, on whole pixels | Base UI `--available-width` | `a_wide_popup_stays_in_the_window` |
| WO3 | A list whose options fit, and a look that says no width: every frame as before | own | `a_list_whose_options_fit_is_as_before`, `a_look_that_says_no_width_keeps_the_fields` |
| WO4 | The width is the same while typing, moving and scrolling; it grows with new results, from their first frame, and doesn't shrink before the list closes | own | `the_width_does_not_follow_what_is_in_view`, `it_grows_with_new_results_and_never_shrinks_while_open` |
| WO5 | Wider than the window: the wheel shows the rest, all of it can be pressed, bars that take room hide nothing, it opens at its start again, and typing goes back there | WCAG 1.4.10 | `an_option_wider_than_the_window_can_be_reached`, `typing_goes_back_to_where_the_text_starts` |
| WO6 | Of 10,000 options the longest names and descriptions are measured, and the rows in view; a wide one with a short name scrolls | own | `only_the_longest_names_and_the_rows_in_view_are_measured`, `an_option_that_is_wide_by_its_description_counts`, `a_wide_option_with_a_short_name_scrolls_and_the_popup_keeps_its_width` |
| WO7 | Headings: a Combobox grows with them; ListBox, Select and SearchList keep their width and scroll | WCAG 1.4.10 | `a_comboboxs_popup_is_as_wide_as_its_headings`, `a_heading_wider_than_its_list_can_be_scrolled_to` |
| WO8 | A bar beside the rows of a ListBox or Select hides no end of a wide one | own | `a_solid_bar_beside_a_wide_option_hides_no_end` |
| WO9 | The wireframe's real text; any input: in the window, never narrower while open, at rest | own | `the_wireframe_says_how_wide_it_paints`, `a_storm_of_input_keeps_the_width` |
| WO10 | Opening 10,000 options costs less than 8 ms more, a frame less than 2 ms more | own | `speed_the_width_of_ten_thousand_options_is_not_felt` |

Planted bugs: group `wide-options` (22).

## bisque-web (0105)

Files: `crates/bisque-web/src/tests.rs`; what a browser shows is checked by `crates/bisque-web-lab` in Chrome, in Firefox (0146) and, by hand, in Safari (0148).

| ID | Requirement | Source | Test |
|---|---|---|---|
| WE1 | What is only a button's text is no element of its own; a field, a focused label or one that something points at is | ARIA "children presentational" | `a_buttons_text_is_only_its_name`, `what_is_more_than_text_stays_in_a_button` |
| WE2 | Each item has the size of its set, that of the nearest container | ARIA `aria-setsize` | `an_items_set_size_is_on_the_item`, `a_nested_set_counts_from_the_nearest` |
| WE3 | A field with a list keeps the focus and points at the option; nothing points at what isn't there | ARIA `aria-activedescendant`, `aria-controls` | `the_field_points_at_the_option_and_keeps_the_focus`, `nothing_points_at_what_is_not_there` |
| WE4 | Selected, popup, busy, current, sort, language and direction are told | ARIA | `selected_is_told_as_the_crate_reads_it`, `every_other_attribute_is_noted` |
| WE5 | Messages are text outside of the elements; one with a button stays an element | ARIA live regions | `messages_are_said_outside_of_the_tree`, `a_message_with_a_button_stays_an_element` |
| WE6 | Elements lie where egui draws at any scale | WCAG 1.4.4 | `the_scale_is_in_the_bounds` |
| WE7 | A text field keeps what edits, the browser its shortcuts, egui gets the rest | own | `a_text_field_keeps_what_edits`, `the_browser_keeps_its_own_shortcuts` |
| WE8 | Any tree stays a valid tree, and every element its node | AccessKit | `random_trees_stay_valid`, `a_screen_readers_click_still_has_its_node` |
| WE10 | Tab leaves the app at its last control and Shift+Tab at its first; with several windows when it has been at every control. Never out of a dialog, nor where the text wants it (0141) | WCAG 2.1.2 | `tab_leaves_at_the_ends_only`, `tab_goes_everywhere_and_then_out`, `a_dialog_keeps_tab`, `a_text_of_several_lines_may_want_tab`, `an_app_can_keep_tab` |
| WE11 | Every control of every component, and what each opens, a menu in a menu too, is in the browser's tree as in egui's: role, name, description, states, values, place (0142) | ARIA | `web-lab DIR components` in Chrome; `levels_count_from_one`, `only_what_egui_focuses_is_a_stop`, `a_link_that_is_off_is_still_a_link`, `a_value_without_a_number_is_told_in_words` |
| WE12 | On a phone or tablet the first swipe scrolls, and presses nothing (0145) | own | `web-lab` in Chrome, "by finger" |
| WE13 | What gets the focus in view stays where it is, by mouse, finger and Tab; what a screen reader goes to, and Tab out of view, is scrolled to (0145) | own | `what_gets_the_focus_in_view_stays_where_it_is`; `web-lab` in Chrome |
| WE9 | 3,000 buttons | own | `speed_many_nodes` |

Planted bugs: group `web` (56).

## bisque-android (0143)

Files: `crates/bisque-android/src/tests.rs`; `crates/bisque-android-lab` uses the sample app in an emulator, by Android's own taps and keys, and
reads the tree that TalkBack gets.

| ID | Requirement | Source | Test |
|---|---|---|---|
| AD1 | What an on-screen keyboard makes of the text is in the field: letters, corrections, deleting, any character | Android `InputConnection` | `what_the_keyboard_writes_is_in_the_field`, `what_changed_is_found`, `places_are_counted_as_java_does`; `android-lab` |
| AD2 | The keyboard knows the field's text and cursor, also when the app changes them, and isn't interrupted while typing | Android `InputConnection` | `the_app_changes_the_text_and_the_keyboard_follows`, `typing_doesn_t_interrupt_the_keyboard`, `the_keyboard_moves_the_cursor`, `a_copy_that_got_lost_is_given_again` |
| AD3 | Enter and Backspace are the keys, also for what has no text of its own | own | `enter_is_the_key`, `one_without_a_text_gets_the_keys`; `android-lab` |
| AD4 | Back closes what is open; with nothing open it leaves the app | Android navigation | `back_closes_what_is_open_and_then_leaves`; `android-lab` |
| AD5 | TalkBack finds nothing behind a modal dialog | WCAG 1.3.2, ARIA `aria-modal` | `nothing_behind_a_modal_dialog_is_told`; `android-lab` |
| AD6 | Names, kinds, ticks and values are in Android's tree; what is touched is large enough; nothing is below the system's bars; the app stays as it is over the home screen and turned round | Android | `android-lab` |
| AD7 | The field that is written in is above the keyboard; whoever scrolls away from it may | WCAG 2.4.11 | `the_field_stays_in_sight_over_the_keyboard`; `android-lab` |
| AD8 | The keyboard stays from one field to the next, and from one part of a date to the next | Android | `android-lab` |
| AD9 | The app comes again when Android made its window anew: thrown away behind the home screen, or a setting changed | Android activity lifecycle | `android-lab` |
| AD10 | With TalkBack on, one tap only tells and two press | TalkBack gestures | `android-lab` |
| AD11 | A finger scrolls the page from the first swipe on, and presses nothing | Android | `the_first_swipe_after_the_start_scrolls`; `android-lab` |
| AD12 | The app starts, whatever changes while it does: light and dark, a setting | Android activity lifecycle | `android-lab` |

Planted bugs: group `android` (21).

## Text field (0113)

Tests: `tests/textfield.rs`, on the bench as "text field", "text lines" and "password". Ledger: `spec/ported/textfield.tsv` (214 reference tests, none open).

| ID | Case | Source | Test |
|---|---|---|---|
| TF1 | Role, placeholder, required, wrong, description, for each kind | React Aria | `react_aria_it_says_what_it_is` |
| TF2 | Typing, and only a real change is one; no more than its length | own | `typing_changes_the_text_and_says_so`, `no_more_than_its_length_is_typed` |
| TF3 | Tab selects a line; the pointer and a screen reader do not | browsers | `tab_selects_a_line_and_the_pointer_does_not` |
| TF4 | Enter submits a line once; not in a composition | browsers, own | `enter_submits_a_line_and_the_focus_stays`, `enter_in_a_composition_does_not_submit` |
| TF5 | Read-only and disabled | React Aria | `react_aria_read_only_and_disabled` |
| TF6 | Escape: empties a search, else it is for the dialog | React Aria | `react_aria_escape_empties_a_search`, `escape_is_for_what_is_around_it` |
| TF7 | The button that empties a search | React Aria | `react_aria_the_clear_button` |
| TF8 | The button that shows a password; pointer, keyboard, submitting | Base UI, Radix | `base_ui_the_button_shows_and_hides_the_password`, `base_ui_the_pointer_leaves_the_focus_and_the_caret_in_the_input`, `base_ui_the_keyboard_stays_on_the_button`, `base_ui_submitting_hides_it`, `base_ui_disabled_and_read_only_passwords`, `a_button_without_its_input_points_at_nothing` |
| TF9 | A hidden password is not copied and not read out | own | `a_hidden_password_is_not_given_away` |
| TF10 | A screen reader sets the text | AccessKit | `a_screen_reader_sets_the_text` |
| TF11 | Any input | own | `a_storm_of_input_keeps_its_promises` |
| TF12 | The gallery's page | own | `the_text_field_page_takes_text` |

Planted bugs: group `text-field` (21).

## Button group (0114)

Tests: `tests/button_group.rs`, on the bench as "button group". Ledger: `spec/ported/buttongroup.tsv` (16 reference tests, none open).

| ID | Case | Source | Test |
|---|---|---|---|
| BG1 | A named group; each button is a Tab stop | React Spectrum, React Aria | `react_spectrum_a_named_group_with_its_buttons` |
| BG2 | All disabled | React Spectrum | `react_spectrum_all_of_them_are_disabled` |
| BG3 | Below each other: asked for, or for want of room, and back; a row that stays one | React Spectrum, own | `react_spectrum_below_each_other_when_asked`, `react_spectrum_below_each_other_for_want_of_room`, `a_row_stays_one_when_asked` |
| BG4 | Never back and forth, at 160 widths; the focus stays | own | `it_never_goes_back_and_forth`, `the_focus_stays_when_they_go_below_each_other` |

Planted bugs: group `button-group` (7).

## Code field (0115)

Tests: `tests/code_field.rs`, on the bench as "code field". Ledger: `spec/ported/codefield.tsv` (228 reference tests, none open).

| ID | Case | Source | Test |
|---|---|---|---|
| CF1 | One input, a box for each character | Base UI, Radix | `base_ui_one_input_with_a_box_for_each_character` |
| CF2 | Typing fills and replaces; when it is complete | Base UI, Radix, Zag | `base_ui_typing_fills_the_boxes`, `base_ui_typing_replaces_what_is_there` |
| CF3 | Which characters it takes; other digits; spaces and dashes | Base UI, Zag | `base_ui_only_what_the_code_can_have` |
| CF4 | Pasting, copying, cutting | Radix, Base UI, Zag | `radix_a_code_is_pasted`, `the_whole_code_is_copied_and_cut` |
| CF5 | Arrows, Home, End; Backspace, Delete; all marked | Base UI, Zag | `base_ui_the_arrows_move_the_mark`, `keys_that_come_together`, `base_ui_backspace_and_delete`, `all_of_it_is_marked_and_replaced` |
| CF6 | One Tab stop; mouse and finger | Zag | `zag_one_tab_stop_and_the_pointer` |
| CF7 | Enter, Escape; an input method | Zag, Base UI | `enter_submits_and_escape_is_the_apps`, `base_ui_an_input_method` |
| CF8 | Disabled, read-only, masked | Base UI, Radix | `base_ui_disabled_and_read_only`, `radix_a_masked_code_is_not_given_away` |
| CF9 | The app or a screen reader changes it | Base UI | `base_ui_the_app_changes_the_code`, `a_screen_reader_sets_the_code` |
| CF10 | Any input, codes of 1 to 6 | own | `a_storm_of_input_keeps_its_promises` |

Planted bugs: group `code-field` (23).

## Colour (0116)

Tests: `tests/color.rs` and `bisque-core/src/color/tests.rs`, on the bench as "color area", "color slider", "color field", "color wheel" and "color swatch". Ledger: `spec/ported/color.tsv` (273 reference tests, none open).

| ID | Case | Source | Test |
|---|---|---|---|
| CP1 | Reading and writing, spaces, one number, there and back | React Aria, Zag | `react_aria_hex_colors`, `react_aria_colors_in_brackets`, `zag_the_ways_of_css`, `react_aria_one_number_changes`, `react_aria_conversions`, `react_aria_there_and_back_is_the_same_color` |
| CP2 | Names | React Aria | `react_aria_names`, `a_hue_has_a_name_on_grey_too` |
| CP3 | Together; the hue survives grey and black; showing changes nothing | React Aria, own | `react_aria_a_picker_of_all_of_them`, `the_hue_survives_grey_and_black`, `a_grey_keeps_the_hue_it_had`, `what_is_only_shown_changes_nothing` |
| CP4 | The area: what it says, keys, ends, one Tab stop | React Spectrum, React Aria | `react_aria_the_area_says_what_it_is`, `react_spectrum_the_keys_of_the_area`, `react_spectrum_the_area_stops_at_its_ends`, `react_aria_the_area_is_one_tab_stop` |
| CP5 | The area: mouse, finger, screen reader | React Spectrum, own | `react_spectrum_pressing_and_dragging_the_area`, `react_spectrum_the_thumb_is_held_where_it_was_grabbed`, `a_finger_moves_the_area`, `a_screen_reader_uses_both_sliders_of_the_area` |
| CP6 | Other channels; the ground | React Spectrum, own | `react_spectrum_other_channels`, `the_ground_shows_what_is_picked` |
| CP7 | Disabled, also during a drag | React Aria, own | `react_aria_disabled`, `a_drag_ends_when_the_area_is_disabled` |
| CP8 | A slider for each channel | React Spectrum | `react_spectrum_a_slider_for_each_channel`, `react_spectrum_the_ground_of_a_slider`, `a_slider_is_dragged` |
| CP9 | The field | React Aria, React Spectrum | `react_aria_the_field_takes_over_what_was_typed`, `react_spectrum_the_field_takes_hex_digits_only`, `the_field_with_and_without_alpha`, `react_stately_a_new_color_replaces_what_is_typed`, `react_aria_a_field_that_can_only_be_read` |
| CP10 | The swatch | React Aria | `react_aria_a_swatch_has_the_name_of_its_color` |
| CP12 | The wheel | React Aria | `react_aria_the_keys_of_the_wheel_go_round`, `react_aria_the_wheel_is_dragged`, `react_aria_a_disabled_wheel_and_a_screen_reader` |
| CP11 | Any text, any number, any input | own | `battle_any_text_is_read_or_refused_and_any_number_fits`, `a_storm_of_input_keeps_its_promises` |
| CP13 | A gradient with round corners; the parts of the gallery's picker end in one line | own | `a_gradient_can_have_round_corners`, `the_colour_page_picks_colours` |

Planted bugs: group `color` (35).

## The plain look (0119)

Tests: `tests/plain.rs`; the gallery's page "Plain look".

| ID | Case | Source | Test |
|---|---|---|---|
| PK1 | Text, edges and the ring stand out, dark and light | WCAG 1.4.3, 1.4.11 | `edges_and_text_stand_out_in_both_themes`, `what_is_chosen_can_be_read_whatever_the_theme`, `what_is_wrong_is_red_in_a_theme_with_one_colour_for_text` |
| PK2 | No state changes the size; everything is 24 points or more | WCAG 2.5.8, own | `no_state_changes_the_size`, `focus_and_use_move_nothing` |
| PK3 | By mouse and by keyboard | own | `all_can_be_used`, `the_keyboard_works_as_ever` |
| PK4 | A press beside the text of a field goes to the text | own | `a_press_on_the_box_of_a_field_goes_to_its_text` |
| PK5 | Names and descriptions are read once | WCAG 4.1.2 | `it_is_accessible_and_says_nothing_twice` |
| PK6 | A narrow place; right to left | WCAG 1.4.10, own | `it_stays_in_a_narrow_place_and_wraps`, `in_a_row_that_wraps_what_does_not_fit_goes_to_the_next_line`, `right_to_left_the_box_is_on_the_right` |
| PK14 | A number field is one box, as wide as it was told, with both buttons in it | own | `a_number_field_is_one_box_with_its_buttons_in_it` |
| PK13 | Rows end where the strip of the bar begins, in every list and with every bar that takes room, from the first frame on | own | `rows_end_where_the_strip_of_the_bar_begins` |
| PK12 | The app says when egui's scroll bars show: while there is something to scroll, or while pointed at | own | `the_app_says_when_scroll_bars_show` |
| PK11 | A scroll bar has its own place beside the content and is as wide when pointed at or held: egui's own and those of ScrollArea | own | `a_scroll_bar_is_beside_the_content_and_stays_as_wide` |
| PK10 | Letters are in the middle of their box, to the pixel: six scales, five sizes of text, three heights | own | `letters_are_in_the_middle_at_every_scale_and_size_of_text` |
| PK9 | What is disabled is faded once, also in a disabled group | own | `what_is_disabled_is_faded_once` |
| PK8 | Nothing moves, nothing has a shadow; the icons are where they should be | own | `nothing_moves_and_nothing_has_a_shadow`, `every_icon_stays_in_its_square` |
| PK7 | A part of it in the app's own look | own | `a_part_can_be_painted_by_the_app` |

Planted bugs: group `plain` (26).

### Menus, tabs, sliders and the rest (0128)

Tests: `tests/plain_parts.rs`; the gallery's page "Plain look, more".

| ID | Case | Source | Test |
|---|---|---|---|
| LKP1 | By mouse and by keyboard | own | `all_can_be_used` |
| LKP2 | Names are read once; everything is 24 points or more | WCAG 4.1.2, 2.5.8 | `it_is_accessible_and_says_nothing_twice` |
| LKP3 | No state changes the size | own | `no_state_changes_the_size` |
| LKP4 | Links and what is on can be read, dark and light | WCAG 1.4.3 | `links_and_what_is_on_can_be_read_in_both_themes` |
| LKP5 | The rows of a menu are as wide as the widest, from the first frame | own | `a_menu_is_as_wide_as_its_widest_row_from_the_first_frame`, `the_rows_of_a_menu_are_as_wide_as_one_that_comes_later`, `a_shortcut_has_room_beside_a_long_name` |
| LKP6 | A narrow place; right to left; tabs below each other | WCAG 1.4.10, own | `it_stays_in_a_narrow_place`, `right_to_left_all_is_the_other_way_round`, `vertical_tabs_are_below_each_other` |
| LKP7 | What is disabled is faded and does nothing | own | `what_is_disabled_is_faded_and_does_nothing`, `a_painter_fades_what_is_disabled_also_where_the_app_disabled_nothing` |
| LKP8 | Nothing moves, not even a progress bar that doesn't know how far it is; a bar is as full as its value | own | `nothing_moves_when_nothing_happens`, `a_bar_is_as_full_as_its_value` |

Planted bugs: group `plain-parts` (9).

### Lists, dialogs, tags and toasts (0129)

Tests: `tests/plain_lists.rs`; the gallery's pages "Plain look, lists" and "Plain look, dialogs".

| ID | Case | Source | Test |
|---|---|---|---|
| LKL1 | By mouse and by keyboard; a tag can be removed, a toast closed | own | `all_can_be_used`, `a_tag_can_be_removed`, `a_toast_shows_what_it_says_and_closes` |
| LKL2 | A dialog says its title and its text, begins on the choice that destroys nothing | APG | `a_dialog_says_its_title_and_its_text_and_closes_with_its_buttons` |
| LKL3 | Names are read once; everything is 24 points or more | WCAG 4.1.2, 2.5.8 | `it_is_accessible_and_says_nothing_twice` |
| LKL4 | A node of a tree is as far in as it is deep, right to left too | own | `a_node_is_as_far_in_as_it_is_deep` |
| LKL5 | A list is as wide as a field and scrolls after eight rows | own | `a_list_is_no_wider_than_its_field_and_scrolls` |
| LKL6 | The painter of a combobox in the app's own `show` | own | `a_combobox_can_be_painted_by_the_app_in_part` |

Planted bugs: group `plain-lists` (6).

### Dates, colours, codes, grids and bars (0130)

Tests: `tests/plain_rest.rs`; the gallery's pages "Plain look, dates" and "Plain look, the rest".

| ID | Case | Source | Test |
|---|---|---|---|
| LKD1 | A date is typed, and chosen from the calendar | own | `a_date_is_chosen_and_typed` |
| LKD2 | Names are read once; everything is 24 points or more | WCAG 4.1.2, 2.5.8 | `it_is_accessible_and_says_nothing_twice` |
| LKD3 | In 240 to 900 points, one month or three, both directions: nothing is out of the window | WCAG 1.4.10 | `it_stays_in_a_narrow_place_and_right_to_left`, `a_range_is_as_wide_as_one_date` |
| LKD4 | Months are beside each other where there is room, else below | own | `months_are_beside_each_other_where_there_is_room` |
| LKD5 | Menu bar, context menu and toolbar; a grid sorts and chooses | own | `menus_and_buttons_do_what_they_say`, `a_column_sorts_and_a_row_is_chosen` |
| LKD6 | A chosen day can be read, dark and light | WCAG 1.4.3 | `a_chosen_day_can_be_read` |

Planted bugs: group `plain-rest` (5).

### cargo gesso (0132)

Tests: `crates/cargo-gesso/tests/tool.rs`, `src/copy.rs`; `crates/gesso-ui/tests/copied.rs`.

| ID | Case | Source | Test |
|---|---|---|---|
| CGO1 | Every file of `gesso-ui` can be copied, names what it needs, and compiles in another crate | own | `every_file_of_gesso_can_be_copied_and_says_what_it_is`, `what_is_needed_comes_first_and_once`, `copied_files_work_in_an_app` |
| CGO2 | Setting an app up; what is there already is left alone | own | `init_sets_an_app_up`, `init_takes_another_folder_and_touches_nothing_that_is_there` |
| CGO3 | Adding with what is needed; `mod.rs` is only added to | own | `add_copies_what_is_needed_too`, `mod_rs_is_only_added_to` |
| CGO4 | A file that somebody changed is never lost; an older one that nobody changed is updated, also after git on Windows changed the ends of its lines | own | `a_changed_file_is_never_lost`, `an_older_file_that_nobody_changed_is_updated`, `a_file_that_cant_be_read_is_not_replaced`, `a_file_knows_whether_it_was_changed` |
| CGO5 | What differs, for random texts too | own | `a_diff_shows_what_differs_and_what_is_around_it`, `a_comparison_has_both_texts_and_finds_what_is_the_same` |
| CGO6 | Every mistake is explained, and then nothing is written | own | `it_says_what_is_wrong`, `cargo_can_start_it` |

Planted bugs: group `cargo-gesso` (6).

### Gesso (0131)

Tests: `crates/gesso-ui/tests/looks.rs`; the gallery's page "Gesso".

| ID | Case | Source | Test |
|---|---|---|---|
| GSO1 | By mouse and by keyboard | own | `all_can_be_used` |
| GSO2 | Names are read once; everything is 24 points or more | WCAG 4.1.2, 2.5.8 | `it_is_accessible_and_says_nothing_twice` |
| GSO3 | Every pair of colours, both themes, dark and light: text 4.5 to 1, edges and the ring 3 to 1 | WCAG 1.4.3, 1.4.11 | `what_is_written_and_what_has_an_edge_can_be_seen` |
| GSO4 | No state changes the size | own | `no_state_changes_the_size` |
| GSO5 | In 200 and 400 points, both directions | WCAG 1.4.10 | `it_stays_in_a_narrow_window_and_right_to_left` |
| GSO6 | Nothing moves, not even a button that works | own | `nothing_moves_when_nothing_happens` |
| GSO7 | In a row that wraps a button goes to the next line | own | `a_row_of_buttons_goes_on_in_the_next_line` |
| GSO8 | What is off is faded once, what works not at all | own | `what_is_off_is_faded_once` |
| GSO9 | Radios, switches, tabs and menus by mouse; names read once; 24 points or more (0134) | WCAG 4.1.2, 2.5.8 | `choices_tabs_and_menus_can_be_used`, `choices_tabs_and_menus_are_accessible` |
| GSO10 | Rows as wide as each other; in 170 and 400 points, both directions; no state changes the size | WCAG 1.4.10 | `choices_tabs_and_menus_have_room`, `no_state_of_a_choice_a_tab_or_an_item_changes_the_size` |
| GSO11 | Dialogs, toasts, accordion, slider, links by mouse and keyboard; names and values read once; 24 points or more (0136) | WCAG 4.1.2, 2.5.8 | `dialogs_toasts_and_what_opens_can_be_used`, `dialogs_toasts_and_what_opens_are_accessible` |
| GSO12 | In 200 and 400 points, both directions, nothing sticks out or is squeezed, also in a dialog | WCAG 1.4.10 | `dialogs_and_what_opens_have_room` |
| GSO13 | A bar is as long as what is done, from the side where reading begins | own | `a_bar_is_as_long_as_what_is_done` |
| GSO14 | Comboboxes, numbers, codes, toggles, tags, lists, trees, grids by mouse and keyboard; names read once; 24 points or more (0137) | WCAG 4.1.2, 2.5.8 | `lists_and_fields_can_be_used`, `lists_and_fields_are_accessible`, `what_opens_leaves_the_other_fields_as_they_are` |
| GSO15 | They fit in 170 and 400 points, both directions; no state changes the size | WCAG 1.4.10 | `lists_and_fields_have_room`, `no_state_of_a_toggle_or_a_tag_changes_the_size` |
| GSO16 | What opens is close below its name, and its parts have room between them (0136) | own | `what_opens_is_close_below_its_name` |
| GSO17 | Calendars, dates and colours by mouse and keyboard; names read once; 24 points or more; they fit in 220 and 400 points, both directions (0138) | WCAG 4.1.2, 2.5.8, 1.4.10 | `dates_and_colours_can_be_chosen`, `dates_and_colours_are_accessible`, `dates_and_colours_have_room` |
| GSO18 | A day that is chosen, in a range, today, under the pointer, disabled or with the focus looks different | WCAG 1.4.1 | `a_day_shows_what_it_is` |
| GSO20 | A button under the pointer, and one that is pressed, is seen on the page and on a card, dark and light (0139) | own | `a_button_under_the_pointer_is_seen_on_the_page_and_on_a_card` |
| GSO19 | An app made of all this: tasks are added, done, filtered, edited or left, deleted after a question and brought back; accessible in 240 and 460 points (0139) | own | `a_task_is_added_done_and_found_again`, `a_task_is_edited_or_left_as_it_was`, `what_is_deleted_comes_back`, `the_app_is_accessible_and_has_room` |

Planted bugs: groups `gesso` (24) and `gesso-app` (3).

## Drag and drop (0117)

Tests: `tests/drag.rs` and `bisque-core/src/drag.rs`, on the bench as "draggable", "drop target" and "sortable". Ledger: `spec/ported/drag.tsv` (157 reference tests, none open).

| ID | Case | Source | Test |
|---|---|---|---|
| DD1 | By mouse: picked up, over, dropped, the preview; a value of its type | React Aria | `react_aria_a_mouse_drags_and_drops` |
| DD2 | Called off: Escape, another window, on nothing; a click is not a drag | React Aria | `a_drag_by_mouse_is_called_off`, `a_click_is_not_a_drag` |
| DD3 | Places in each other, and things | React Aria | `react_aria_the_innermost_place_gets_it`, `react_aria_a_thing_in_a_thing`, `the_innermost_is_under_the_pointer` |
| DD4 | What a place doesn't take, disabled places and things | React Aria | `react_aria_what_a_place_does_not_take` |
| DD5 | Held over a place | React Aria | `react_aria_held_over_a_place` |
| DD6 | A slow app; keys typed ahead; keys held down | own | `a_drag_in_one_slow_frame`, `keys_typed_ahead_and_other_keys`, `a_held_key_does_not_drop_it` |
| DD7 | A finger waits, or scrolls | React Aria | `a_finger_waits_before_it_drags` |
| DD8 | By keyboard: round the places, dropped, called off, in a dialog | React Aria | `react_aria_the_keyboard_drags_and_drops`, `react_aria_a_drag_by_keyboard_is_called_off`, `it_goes_round_by_way_of_the_source`, `it_begins_around_the_source_or_near_it` |
| DD9 | Places and things that go meanwhile | React Aria | `react_aria_places_and_things_that_go`, `a_dialog_that_opens_ends_the_drag` |
| DD10 | A screen reader | React Aria | `react_aria_a_screen_reader_drags_and_drops` |
| DD11 | A list is sorted, by mouse and keyboard, and scrolls along | React Aria | `react_aria_rows_are_sorted_with_the_mouse`, `react_aria_rows_are_sorted_with_the_keyboard`, `react_aria_a_long_list_scrolls_along` |
| DD13 | The mouse is down on one while the keyboard picks up another | own | `two_are_never_dragged_at_once` |
| DD12 | Random input | own | `a_storm_of_drags_loses_nothing`, `a_storm_in_a_list_loses_no_row` |

Planted bugs: group `dnd` (37).

## Date range picker (0109)

Tests: `tests/date_range_picker.rs`, on the bench as "date range picker". Ledger: `spec/ported/daterangepicker.tsv` (80 reference tests, none open).

| ID | Case | Source | Test |
|---|---|---|---|
| DRP1 | Two named fields in a group, a button that says the range; `first` | React Aria | `react_aria_two_fields_in_a_group_and_a_button` |
| DRP2 | The arrows and Tab through both fields | React Aria | `react_aria_the_arrows_go_from_one_field_to_the_other` |
| DRP3 | The same in a language from right to left | React Aria | `react_aria_right_to_left` |
| DRP4 | Typed in one go, digit by digit and in one frame; saved when both are left | React Aria | `react_aria_a_range_is_typed_in_one_go` |
| DRP5 | Each day is edited; Backspace goes back into the first field | React Aria | `react_aria_each_day_is_edited` |
| DRP6 | Two days in the calendar are a range; it closes, or stays open | React Aria | `react_aria_a_range_is_chosen_with_two_days` |
| DRP7 | Escape gives up a range, then closes | own | `escape_gives_up_a_range_and_then_closes` |
| DRP8 | The last day before the first, limits, taken days; choosing puts it right | React Aria | `react_aria_what_is_wrong` |
| DRP9 | One day alone; a reset, also of half a day | own | `one_day_alone`, `a_reset_empties_what_is_half_typed` |
| DRP10 | The empty last day starts from the first | own | `the_last_day_starts_from_the_first` |
| DRP11 | A press between the fields | React Aria | `react_aria_a_press_between_the_fields` |
| DRP12 | Disabled and read-only | React Aria | `react_aria_disabled_and_read_only` |
| DRP13 | The app sets, clears and refuses the value; one that went begins anew | React Aria | `react_aria_the_app_sets_and_refuses` |
| DRP14 | A screen reader changes a day and opens the calendar | own | `a_screen_reader_chooses_a_range` |
| DRP15 | Nothing moves, and it rests | own | `nothing_moves_and_it_rests` |
| DRP16 | Any input | own | `a_storm_of_input_keeps_the_range_sound` |
| DRP17 | The gallery's | own | `the_range_picker_takes_two_days` |

Planted bugs: group `date-range` (45).

## Date picker (0108)

Tests: `tests/date_picker.rs`, on the bench as "date picker". The verdicts are in `spec/ported/datefield.tsv`.

| ID | Case | Source | Test |
|---|---|---|---|
| DP1 | The button opens it on the date, with the focus on the days; names, states, the date said on the button | React Aria, APG | `react_aria_the_button_opens_the_calendar` |
| DP2 | Alt+Down and Alt+Up from every part; the focus goes back there | React Aria | `react_aria_alt_down_opens_it_from_every_part` |
| DP3 | Choosing closes it, saves and is told once; the same day changes nothing; it can stay open | React Aria | `react_aria_choosing_a_day_closes_it` |
| DP4 | Where it starts: the date, the placeholder, today; again so after it was closed | React Aria | `react_aria_where_the_calendar_starts` |
| DP5 | Half a date is typed, then one is chosen, and typed on | own | `typing_and_choosing_go_together` |
| DP6 | Limits and taken dates are for both | React Aria | `react_aria_the_limits_are_for_both` |
| DP7 | Disabled and read-only, also while it is open | React Aria | `react_aria_disabled_and_read_only_do_not_open` |
| DP8 | A modal dialog: Tab goes round, a press beside it and Escape close it | APG | `apg_it_is_a_modal_dialog` |
| DP9 | The app refuses the date | own | `an_app_can_refuse_what_was_chosen` |
| DP10 | A screen reader opens it and chooses | own | `a_screen_reader_opens_it_and_chooses` |
| DP11 | In a dialog: one Escape each | own | `a_picker_in_a_dialog` |
| DP12 | Nothing moves, it rests, fifty stay fast | own | `nothing_moves_when_it_opens`, `speed_fifty_pickers` |
| DP13 | Any input | own | `a_storm_of_input_keeps_the_picker_sound` |
| DP14 | The gallery's pickers | own | `the_date_pickers_open_and_choose` |
| DP15 | Every component in a dialog belongs to the dialog in the accessibility tree | own | `all_of_a_component_in_a_dialog_belongs_to_the_dialog` |
| DP16 | Without its button it doesn't open | own | `without_its_button_it_does_not_open` |

Planted bugs: group `date-picker` (31).

## Date field (0107)

Tests: `tests/date_field.rs`, on the bench as "date field"; `datefield/tests.rs` and `datepattern/tests.rs` in `bisque-core`. The verdicts for 217 reference tests, those of the picker too, are in `spec/ported/datefield.tsv`.

| ID | Case | Source | Test |
|---|---|---|---|
| DF1 | Three spin buttons in a group: names, values, limits, what is said once | APG, React Aria | `apg_three_named_spin_buttons_in_a_group`, `react_aria_an_empty_field_says_so`, `what_a_screen_reader_says` |
| DF2 | The order, separators and zeros of 766 locales of CLDR, and of the app | CLDR, React Aria | `cldr_every_locale_has_its_pattern`, `tags_that_cldr_has_no_file_for`, `an_app_can_write_its_own`, `react_aria_the_order_is_that_of_the_language` |
| DF3 | Right-to-left as the date is written: Arabic, not Hebrew or Persian | CLDR | `cldr_only_arabic_dates_go_from_right_to_left`, `react_aria_right_to_left_by_the_pattern` |
| DF4 | Each part is a Tab stop; the arrows go between them | React Aria | `react_aria_each_part_is_a_tab_stop_and_arrows_go_between`, `the_parts_go_in_the_order_of_the_pattern` |
| DF5 | Up, Down, Page Up, Page Down, Home, End; an empty part starts at the placeholder | APG, React Aria | `apg_the_keys_of_a_spin_button`, `react_aria_keys_step_and_wrap`, `react_aria_an_empty_part_starts_at_the_placeholder` |
| DF6 | Digits go in and on, in any script; a separator goes on | React Aria | `react_aria_digits_go_in_and_on`, `react_aria_a_date_is_typed_from_the_first_part_to_the_last`, `a_separator_goes_on_only_after_a_digit`, `a_separator_goes_to_the_next_part`, `typing_starts_anew_on_another_part_and_after_a_step` |
| DF7 | A year half typed is the value, but nothing is judged by it yet | React Aria, own | `react_aria_a_year_half_typed_is_the_value_but_not_settled`, `retyping_a_part_keeps_the_settled_date_until_it_is_done` |
| DF8 | February 30 and a zero wait until the field is left | React Aria | `react_aria_february_30_waits_until_the_field_is_left`, `react_aria_february_30_ends_with_the_focus`, `react_aria_a_zero_is_shown_and_becomes_one` |
| DF9 | Backspace takes a digit away, then goes back | React Aria, Zag | `react_aria_backspace_takes_a_digit_then_goes_back`, `react_aria_backspace_takes_digits_and_goes_back`, `after_backspace_typing_goes_on_where_it_was` |
| DF10 | Too early, too late, unavailable, half filled, or as the app says | React Aria, own | `react_aria_dates_that_are_not_allowed`, `a_field_left_half_filled_is_invalid`, `a_part_left_empty_is_no_date`, `the_app_can_say_that_it_is_invalid` |
| DF11 | The app changes, refuses or resets the value | React Aria, own | `react_aria_the_app_changes_the_value`, `an_app_can_refuse_a_date`, `a_value_from_the_app_is_shown_and_its_own_isnt_taken_for_one` |
| DF12 | Read-only and disabled | React Aria | `react_aria_read_only_and_disabled`, `react_aria_read_only_changes_nothing_but_can_be_gone_through` |
| DF13 | Copy, cut and paste a whole date; what is no date is not guessed at | own | `a_whole_date_is_copied_cut_and_pasted`, `a_date_is_pasted_whole_and_digits_into_the_part`, `dates_are_read_in_iso_8601_and_in_the_locales_order`, `what_is_no_date_is_not_guessed_at` |
| DF14 | An input method, and its keys while it composes | own | `an_input_method_can_type_it` |
| DF15 | A press on a part, or beside it; a finger | React Aria | `react_aria_a_press_on_a_part_or_beside_it` |
| DF16 | An assistive technology changes any part, with or without the focus | own | `a_screen_reader_can_change_every_part`, `a_number_from_outside_is_made_to_fit` |
| DF17 | What the app is told to draw | React Aria | `react_aria_the_look_follows_the_state`, `the_pattern_knows_its_parts` |
| DF18 | In a dialog, and gone while it has the focus | React Aria, own | `two_fields_in_a_dialog`, `react_aria_a_field_can_go_while_it_has_the_focus` |
| DF19 | A whole date in one frame, a key that is held | own | `everything_in_one_frame_counts_in_order`, `a_held_arrow_goes_on_and_nothing_is_said_wrong` |
| DF20 | Any input leaves a field that makes sense; any text is read or refused; valid on every frame | own | `any_input_leaves_a_field_that_makes_sense`, `any_text_is_read_or_refused`, `what_is_written_is_read_again`, `a_storm_of_input_keeps_the_field_sound`, `a_date_field_is_valid_on_every_frame` |
| DF21 | Nothing moves, it rests, 200 fields stay fast | own | `nothing_moves_while_it_is_typed`, `it_rests_when_nothing_happens`, `speed_two_hundred_fields` |
| DF22 | The gallery's page | own | `the_date_field_page_takes_dates` |
| DF23 | A year has as much room beside its digits as a day | own (0127) | `a_year_has_as_much_room_beside_it_as_a_day` |

Planted bugs: group `date-field` (68).

## Calendar for a range (0106)

Tests: `tests/range_calendar.rs`, on the bench as "calendar range"; `calendar/range/tests.rs`, `date/tests.rs` and `locale/tests.rs` in `bisque-core`. The verdicts are in `spec/ported/calendar.tsv`.

| ID | Case | Source | Test |
|---|---|---|---|
| RCA1 | A range with the keys: begun, extended, finished; one that is there is begun anew | React Aria, Zag | `react_aria_keys_choose_a_range`, `zag_enter_on_a_range_begins_another`, `react_aria_keys_begin_extend_and_finish` |
| RCA2 | Escape gives up what was begun, with its repeats, also on a button of the calendar; else it is the app's | React Aria, own | `escape_gives_up_what_was_begun_and_nothing_else`, `escape_on_a_button_of_the_calendar_gives_up_too`, `escape_gives_up_once` |
| RCA3 | Two clicks in either order, a range of one day; a press in the middle or a click on an end begins anew | React Aria | `react_aria_two_clicks_choose_a_range`, `react_aria_a_press_in_the_middle_begins_anew`, `react_aria_a_click_on_an_end_begins_anew`, `it_can_go_backwards_and_be_one_day` |
| RCA4 | A drag: a new range, either end, let go elsewhere, in one frame, out of the window and back | React Aria, own | `react_aria_dragging_chooses_a_range`, `react_aria_the_ends_can_be_dragged`, `react_aria_a_drag_let_go_elsewhere_chooses`, `a_drag_in_one_frame_counts`, `a_mouse_that_leaves_and_a_window_that_does`, `react_aria_dragging`, `a_click_begins_and_a_drag_finishes`, `a_pointer_that_is_lost_chooses_nothing` |
| RCA5 | The day under the pointer is the one drawn there: scale, right-to-left, week numbers, months, first day of the week | own | `every_day_can_be_dragged_from`, `a_week_can_start_on_any_day` |
| RCA6 | What is around it doesn't move along | own | `a_window_around_it_stays_where_it_is` |
| RCA7 | Fingers: two taps; one that moves scrolls; one that is held chooses, in time | React Aria | `react_aria_two_taps_choose_a_range`, `a_finger_that_scrolls_changes_nothing`, `react_aria_a_finger_that_is_held_drags`, `a_finger_that_is_held_is_seen_in_time` |
| RCA8 | Going elsewhere chooses what is shown, or gives it up; its buttons and a popup over it aren't elsewhere | React Aria | `react_aria_going_elsewhere_chooses_what_is_shown`, `react_aria_a_click_elsewhere_chooses`, `react_aria_the_buttons_go_on_with_it`, `react_aria_a_popup_over_it_is_not_elsewhere`, `going_elsewhere_chooses_what_is_shown` |
| RCA9 | Days behind an unavailable one are disabled, unless the app allows it | React Aria | `react_aria_days_behind_an_unavailable_one_are_disabled`, `react_aria_a_range_across_unavailable_days`, `react_aria_nothing_unavailable_gets_in`, `react_aria_unless_the_app_allows_it`, `react_aria_it_begins_toward_a_free_day` |
| RCA10 | Which days can finish it is the app's rule | React Aria | `react_aria_the_least_number_of_nights`, `which_days_can_end_it_is_up_to_the_app` |
| RCA11 | Read-only and disabled, also in the middle; ends of a range that couldn't be chosen | React Aria | `read_only_and_disabled_choose_nothing`, `react_aria_an_end_of_an_invalid_range_begins_a_new_one` |
| RCA12 | The app's value changes in the middle, or it refuses the range | React Aria, own | `react_aria_the_app_changes_the_value_in_the_middle`, `an_app_can_refuse_a_range`, `the_app_changes_things_in_the_middle`, `what_was_chosen_is_not_gone_to` |
| RCA13 | The look of the days, also of the next month | React Aria | `react_aria_the_look_of_the_days`, `a_range_goes_on_into_the_next_month` |
| RCA14 | What is heard; an assistive technology chooses one | React Aria | `react_aria_what_a_screen_reader_says`, `react_aria_a_screen_reader_can_choose_a_range` |
| RCA15 | In a dialog: one Escape each, and closed in the middle nothing is chosen | own | `a_range_calendar_in_a_dialog` |
| RCA16 | Several keys in one frame, held keys | own | `many_keys_in_one_frame_count_in_order`, `a_held_key_begins_and_does_not_finish` |
| RCA17 | The months shown: at the start, and while the limits of now hold; the ends of time | React Aria, own | `react_aria_where_it_starts`, `the_months_stay_when_a_range_begins`, `turning_goes_on_as_far_as_the_range_can`, `the_ends_of_time` |
| RCA18 | Any input follows a plain model and gives only legal ranges; valid on every frame | own | `keys_and_clicks_match_the_model`, `a_storm_of_input_keeps_the_tree_valid_and_the_range_legal`, `whatever_is_done_the_range_is_legal`, `a_range_calendar_is_valid_on_every_frame` |
| RCA19 | Nothing moves, it rests, twelve months stay fast | own | `a_month_that_does_not_fit_goes_below`, `nothing_moves_while_a_range_is_chosen`, `it_rests_when_nothing_happens`, `speed_a_range_over_twelve_months_stays_fast` |

Planted bugs: group `calendar-range` (47).

## Components used together (0104)

Tests: `tests/combined.rs`; the app and what plays input to it are in `tests/storm_app`. `storms.yml` runs more storms, by hand.

| ID | Case | Source | Test |
|---|---|---|---|
| CO1 | What a toast closes gives the focus to what opened it, also if it closed earlier | own | `a_toast_that_closes_the_dialog_gives_the_focus_to_what_opened_it`, `a_toast_left_after_its_dialog_closed_gives_the_focus_to_what_opened_that` |
| CO2 | A toast reached with Tab gives the focus back | own | `a_toast_reached_with_tab_gives_the_focus_back` |
| CO3 | A drag held while a dialog opens ends: a Slider, egui's text field | ARIA `aria-modal` | `a_slider_that_is_held_stops_when_a_dialog_opens_over_it`, `a_press_held_in_eguis_text_field_ends_when_a_dialog_opens` |
| CO4 | A dialog opened by key from a popover gives the focus back into it | APG Dialog | `a_dialog_opened_by_key_from_a_popover_gives_the_focus_back_into_it` |
| CO5 | A node deleted by its own menu leaves the focus in the tree | own | `a_node_deleted_from_its_menu_leaves_the_focus_in_the_tree` |
| CO6 | A dialog opened by a menu that goes: a Select in it works, and Tab starts from the top after it | own | `a_command_from_a_menu_that_goes_opens_the_next_dialog` |
| CO7 | Window, scale, direction and place change: an open Select and menu stay open, on the page and in a dialog | own | `what_is_open_stays_open_when_the_window_the_scale_or_the_direction_changes` |
| CO8 | Menu, dialog, popover, alert: one Escape each, and the focus back each time | APG Dialog | `each_dialog_over_another_takes_one_escape_and_gives_the_focus_back` |
| CO9 | Two dialogs of the app: the last one has the focus, and they rest | own | `of_two_dialogs_the_app_opens_the_last_one_has_the_focus` |
| CO10 | A dialog that closed asks for no more frames | own | `a_dialog_that_closed_lets_the_app_rest` |
| CO11 | A dialog is above the popover whose press opened it | own | `a_dialog_is_above_the_popover_whose_press_opened_it` |
| CO12 | An open Combobox list closes when its field is disabled, left, or under a dialog | own | `an_open_list_closes_when_its_field_is_disabled_left_or_under_a_dialog` |
| CO13 | The right button on an option leaves the focus in the field | own | `the_right_button_on_an_option_leaves_the_focus_in_the_field` |
| CO14 | Expand gives the Combobox the focus, and with it the keys | APG Combobox | `a_list_a_screen_reader_opens_has_the_keys` |
| CO15 | A Select open when a dialog opens over it closes and chooses nothing | own | `a_list_under_a_dialog_leaves_the_keys_to_it` |
| CO16 | egui's own widgets under a dialog: no press, drag, focus or screen reader's request | ARIA `aria-modal`, HTML `inert` | `eguis_own_widgets_are_inert_under_a_modal_dialog_too` |
| CO17 | Of two tooltips under the pointer one stays | WCAG 1.4.13 | `of_two_tooltips_under_the_pointer_one_stays` |
| CO18 | A NumberField's buttons tell where they are, also at rest | WCAG 4.1.2 | `a_number_fields_buttons_are_where_they_moved_to` |
| CO19 | Random input to a whole app: the promises listed in the record, on every frame, at rest and at the end | own | `a_storm_of_input_on_a_whole_app_keeps_its_promises` |
| CO20 | A context menu opened with nothing focused, or by a right click: the focus goes to what it is of, if that takes any | own | `a_right_click_brings_the_focus_to_the_tree`, `a_menu_a_screen_reader_opened_gives_the_focus_to_the_tree`, `a_screen_reader_can_show_the_context_menu`, `the_menu_of_a_picture_leaves_the_focus_nowhere` |
| CO21 | A ScrollArea whose content got shorter keeps the focus until Tab, then is no Tab stop | own | `with_nothing_left_to_scroll_it_keeps_the_focus_until_tab` |
| CO22 | A text field disabled while the pointer holds it leaves the focus | own | `a_field_disabled_while_it_is_held_leaves_the_focus`, `dragging_over_the_text_selects_it` |
| CO23 | Tab that goes round in a dialog: the focus has a ring and is in view | WCAG 2.4.7, 2.4.11 | `tab_that_goes_round_brings_the_focus_into_view` |
| CO24 | A Select with a search field and hardly any room stays where it is | own | `a_search_with_hardly_any_room_stays_where_it_is` |
| CO32 | A field of egui's own that is held when a dialog opens: the dialog has the focus | WCAG 2.4.3 | `an_egui_field_that_is_held_leaves_the_focus_to_a_dialog` |
| CO31 | A press on a field just as a dialog opens: the dialog has the focus, also while the field is held | WCAG 2.4.3 | `a_press_while_a_dialog_opens_does_not_keep_the_focus` |
| CO30 | A question of a dialog that another one is over: on top, with the focus, and at rest | own | `a_question_of_a_dialog_under_another_is_on_top` |
| CO29 | A dialog over the toasts while the focus is in them, twice: after the last toast it goes where it was before them | WCAG 2.4.3 | `a_dialog_over_the_toasts_does_not_make_them_forget` |
| CO28 | A control in a cell that gets the focus back is scrolled to once | WCAG 2.4.11 | `a_control_in_a_cell_is_scrolled_to_once` |
| CO27 | Tab out of an open list to a control below the fold: that one is brought into view, not the button of the list | WCAG 2.4.11 | `tab_out_of_a_list_brings_the_next_control_into_view` |
| CO26 | Shift+Tab out of a menu whose button is the first control goes round to the last one | own | `shift_tab_out_of_the_first_menu_goes_round` |
| CO25 | Back from the toasts when the popover or list that had the focus is closed | own | `back_from_the_toasts_when_what_had_the_focus_is_closed` |

Planted bugs: groups `combined` (18), `focus-kept` (8), `storms` (5).

## The first key after the focus came (0103)

Every component of the bench that takes the focus, each of its Tab stops, between plain egui buttons. Each case must end as if the key had come five frames later: the focus and the whole tree.

| ID | Case | Source | Test |
|---|---|---|---|
| FK1 | Arrows and Escape right after a screen reader's Focus, Tab, Shift+Tab, a click, the app's `request_focus` while it draws and between frames, and in a component that appears with the focus; in the next frame, the one after, and the same | ours, egui (`Focus::begin_pass`) | `the_first_key_after_a_screen_reader_gave_the_focus`, `the_first_key_after_tab`, `the_first_key_after_shift_tab`, `the_first_key_after_a_click`, `the_first_key_after_the_app_asked`, `the_first_key_after_the_app_asked_between_frames`, `the_first_key_of_one_that_appears_with_the_focus` |
| FK2 | Right to left | ours | `the_first_key_right_to_left` |
| FK3 | With every frame laid out twice | egui (`request_discard`) | `the_first_key_when_every_frame_is_laid_out_twice` |
| FK4 | A key on any frame while a popup, a dialog or a popover opens or closes never ends on a widget around it | ours | `a_key_at_any_moment_while_a_popup_opens_or_closes`, `a_key_at_any_moment_while_a_dialog_opens_or_closes` |
| FK5 | A menu or Select that opens in its search field | ours | `the_first_key_in_a_search_field_that_just_opened` |
| FK6 | Plain egui widgets move the focus to the frame as without Bisque: 8 times 600 random frames, up to 3 events each | egui | `plain_widgets_move_the_focus_as_egui_does` |
| FK7 | Random input on a page of both: no arrow and no Escape takes the focus out of a component | ours | `no_arrow_ever_leaves_a_component` |
| FK8 | The app still sees the key, its shortcuts too | ours | `the_app_still_sees_the_first_key` |
| FK9 | No more frames than for a later key, and at rest after it | ours | `the_first_key_asks_for_no_more_frames` |
| FK10 | Without `install` | ours | `the_first_key_of_all_without_install` |
| FK11 | 2000 controls and an arrow in every frame | own | `speed_two_thousand_controls_with_a_key_in_every_frame` |
| FK12 | A new component with the focus and Escape in one frame; the app moves the focus on in that frame; two Tabs in one; Shift+Escape beside a Tab; a screen reader's Focus and Tab in one frame | egui (`Focus::begin_pass`) | `escape_in_the_first_frame_of_a_new_one`, `several_keys_in_one_frame_count_as_in_egui`, `a_screen_readers_focus_wins_over_a_tab` |

Planted bugs: group `first-key` (27).

## Resizing the columns of a Grid (0102)

Tests: `tests/grid_resize.rs`, and `grid/resize/tests.rs` in `bisque-core` (bc).

| ID | Case | Source | Test |
|---|---|---|---|
| COL1 | Columns before the edge keep their width, those after it that share go on sharing; limits; nonsense | React Aria | bc `react_aria_columns_before_it_keep_their_width_and_those_after_it_share_the_rest`, `widths_keep_to_the_limits_and_nonsense_is_ignored`, `steps_and_the_limits_by_keys` |
| COL2 | A drag: the edge stays under the pointer, also at 2x, by a finger, past the limits and back; the cursor | React Aria, React Spectrum | `react_aria_a_drag_moves_the_edge_with_the_pointer`, `react_spectrum_a_finger_drags_it`, `react_aria_it_keeps_to_the_limits_and_the_cursor_says_which_way`; bc `the_edge_stays_as_far_from_the_pointer_as_it_was_grabbed`, `a_dragged_edge_is_where_the_pointer_is` (random) |
| COL3 | A click on a handle: nothing, and the rest of the header sorts | React Aria | `a_click_on_a_handle_does_nothing_and_the_rest_of_the_header_sorts`; bc `a_click_on_a_handle_resizes_nothing_and_a_cancelled_drag_gives_everything_back` |
| COL4 | Right-to-left | own | `right_to_left_the_handle_is_on_the_left_and_dragging_left_widens`, `right_to_left_the_arrows_move_the_edge_where_they_point` |
| COL5 | Scrolled sideways, the wheel during a drag, narrowing at the end of the scrolling; cells and headers in line on every frame | own | `the_edge_stays_under_the_pointer_when_the_columns_scroll` |
| COL6 | The pointer leaves the window; the window loses the focus | own | `a_pointer_that_leaves_the_window_still_drags_and_a_lost_one_ends_it` |
| COL7 | Escape during a drag | APG | `escape_gives_up_a_drag_and_nothing_else` |
| COL8 | Columns come, go and change places, also during a drag and under the focus | React Aria | `react_aria_columns_come_and_go`, `a_column_that_goes_away_under_the_focus_is_not_replaced_by_the_next`; bc `a_dragged_column_is_followed_and_let_go_when_it_is_gone` |
| COL9 | Fitting: a double press, Space; the header, the rows in view and what the app knows | own | `a_double_press_fits_the_column_to_what_is_in_view`, `space_fits_and_escape_gives_that_back_too` |
| COL10 | Something over the header; rows under the end of a drag; an edit | own | `something_over_the_header_is_not_pressed_through`, `rows_are_neither_selected_nor_pointed_at_by_a_drag_that_ends_on_them`, `pressing_a_handle_ends_an_edit_and_keeps_what_was_typed` |
| COL11 | The arrows, limits, Enter, held keys | React Spectrum, APG splitter | `react_spectrum_the_arrows_resize_and_enter_keeps_it`, `enter_sorts_where_it_can_and_else_goes_to_the_handle` |
| COL12 | Escape gives the width back; Tab keeps it | React Spectrum, APG | `escape_gives_the_width_back_and_goes_back_to_the_header`, `react_spectrum_tab_keeps_the_width`; bc `keys_give_back_what_was_there_when_the_handle_was_entered` |
| COL13 | Several keys in one frame, one in each frame | own | `keys_of_one_frame_act_in_their_order` |
| COL14 | An edge out of view is brought into view and stays there | WCAG 2.4.11 | `an_edge_out_of_view_is_brought_into_view` |
| COL15 | A header with controls of its own | own | `a_header_with_controls_has_its_handle_after_them` |
| COL16 | What a screen reader hears: each step, nothing of a drag; how to resize | React Aria | `a_screen_reader_hears_each_step_and_nothing_of_a_drag`, `a_header_that_can_be_resized_says_how` |
| COL17 | The handle is a slider with name, value, limits and actions | React Aria, WCAG 4.1.2 | `a_screen_reader_resizes_without_the_keyboard` |
| COL18 | A grid without widths, or without columns that can be resized, is as it was | own | `a_grid_without_widths_is_as_it_was` |
| COL19 | Widths saved, put back, changed and cleared by the app; a disabled grid | React Aria | `saved_widths_are_put_back_by_the_columns_keys`, `a_disabled_grid_keeps_its_widths_and_has_no_working_handle`; bc `saved_widths_come_back_the_same` |
| COL20 | Targets of 24 for the handle and for sorting; a closed column can be opened again | WCAG 2.5.8 | `handles_and_what_is_left_of_the_headers_are_large_enough`; bc `handles_are_24_wide_reach_over_the_edge_and_stay_inside`, `some_handle_is_under_every_edge` (random) |
| COL21 | Any input: in line, within the limits, valid on every frame | own | `a_storm_of_everything_keeps_the_columns_in_line`, `a_grid_is_valid_on_every_frame` |
| COL22 | The grid and what is below it keep their size and place on every frame, also against a grid without handles | own | `nothing_around_the_grid_moves` |
| COL23 | A drag in 10,000 rows lays out only the rows in view | own | `speed_dragging_in_ten_thousand_rows_costs_no_more_than_the_rows_in_view` |
| COL24 | Header and rows are in line on every frame while the wheel scrolls sideways | own | `the_header_goes_with_the_rows_while_the_wheel_turns` |

Planted bugs: group `grid-resize` (37; two more went with what 0103 made unneeded).

## Calendar (0101)

Tests: `tests/calendar.rs`, on the bench as "calendar" and "calendar months"; `date/tests.rs`, `calendar/tests.rs` and `locale/tests.rs` in `bisque-core`. Every reference test: `spec/ported/calendar.tsv`.

| ID | Case | Source | Test |
|---|---|---|---|
| CAL1 | What a screen reader gets: a grid named by its month, full names of weekdays and days, selected, today | APG, React Aria | `apg_the_grid_its_headings_and_days_say_what_they_are` |
| CAL2 | Each day is read once: not its number again, nor the days of the months around | own | `a_day_is_read_once`, `a_day_shown_twice_has_two_nodes` |
| CAL3 | Read-only, disabled, minimum and maximum, unavailable days | React Aria | `react_aria_read_only_is_gone_through_and_nothing_is_chosen`, `react_aria_disabled_is_no_tab_stop_and_ignores_everything`, `react_aria_days_outside_the_minimum_and_maximum_are_disabled`, `react_aria_unavailable_days_are_reachable_but_not_chosen` |
| CAL4 | Words, first day of the week, week numbers | React Aria, CLDR, ISO 8601 | `the_words_come_from_the_locale`, `react_aria_the_first_day_of_the_week`, `week_numbers_are_those_of_iso_8601` |
| CAL5 | One Tab stop; every key | APG | `apg_the_days_are_one_tab_stop`, `apg_keys_of_the_date_grid` |
| CAL6 | Enter and Space choose; how is reported | React Aria | `react_aria_enter_and_space_choose`, `how_it_was_chosen_is_reported` |
| CAL7 | Right-to-left; keys that aren't the calendar's; several keys in one frame; held keys | React Aria, own | `react_aria_right_to_left_mirrors_the_arrows_and_the_columns`, `keys_the_calendar_does_not_use_reach_the_app`, `many_keys_in_one_frame_all_count_in_order`, `held_keys_move_on_but_choose_once` |
| CAL8 | Mouse and touch; how a day looks | React Aria, own | `react_aria_a_click_chooses_and_focuses_the_days`, `a_press_on_a_day_outside_the_month_goes_there`, `a_finger_that_scrolls_chooses_nothing`, `a_press_let_go_elsewhere_chooses_nothing`, `the_look_of_a_day_follows_its_state` |
| CAL9 | The buttons turn the page, say the month, keep the focus at the ends | React Aria | `react_aria_the_buttons_turn_the_month_and_say_it`, `two_clicks_on_next_in_one_frame_turn_two_months` |
| CAL10 | The app goes to a date, or changes the value | React Aria | `an_app_can_go_to_a_date`, `a_value_that_the_app_changes_is_shown` |
| CAL11 | Several months | React Aria | `react_aria_three_months` |
| CAL12 | The first and last date there is | own | `the_ends_of_the_calendar` |
| CAL13 | Nothing moves: months of 4, 5 and 6 weeks; sizes at a scale of 1 and 2 | own | `nothing_moves_when_the_month_changes`, `days_are_as_large_as_the_app_says_and_side_by_side` |
| CAL14 | The current day is scrolled into view | own | `the_current_day_is_scrolled_into_view` |
| CAL15 | An assistive technology's actions; what is heard | APG, own | `a_screen_reader_can_focus_choose_and_turn`, `apg_calendar_session` |
| CAL16 | Two with one name; one in a toolbar | own | `two_calendars_with_one_name_and_one_in_a_toolbar_stay_apart` |
| CAL17 | In a dialog: starts on the date, closes on a choice | APG | `apg_a_calendar_in_a_dialog` |
| CAL18 | Random calendars and keys follow a plain model; any input; valid on every frame | own | `keys_on_random_calendars_match_the_model`, `a_storm_of_input_keeps_the_tree_valid_and_the_choice_legal`, `a_calendar_is_valid_on_every_frame` |
| CAL19 | At rest; twelve months with an arrow held down: below 40 ms a frame in a debug build | own | `it_rests_when_nothing_happens`, `speed_twelve_months_stay_fast` |
| CAL20 | Date: every day of 9999 years against counting one by one; known days; months and leap years; the ends | React Aria, own | `battle_every_day_of_9999_years_follows_the_one_before`, `known_days`, `only_days_that_exist`, `react_aria_adds_and_subtracts`, `arithmetic_stops_at_the_ends`, `days_add_up`, `months_are_counted_one_by_one`, `numbers_in_and_out`, `iso_text`, `a_date_is_small` |
| CAL21 | Weeks of a month and of the year | React Aria, Zag | `react_aria_weeks`, `a_week_holds_its_day`, `zag_iso_weeks`, `battle_iso_weeks_count_up_and_start_again`, `rows_of_a_month`, `a_month_is_laid_out_by_weekday` |
| CAL22 | Machine: keys, the remembered day, limits, unavailable days | APG | `apg_keys`, `arrows_go_across_months`, `the_day_of_the_month_is_remembered`, `nothing_goes_past_the_minimum_and_maximum`, `the_ends_of_the_calendar_are_no_trouble`, `unavailable_days_can_be_gone_to_but_not_chosen`, `a_press_on_a_disabled_day_does_nothing` |
| CAL23 | Machine: which months are shown, turning pages | React Aria | `react_aria_the_first_months`, `react_aria_the_months_turn_by_as_many_as_are_shown`, `react_aria_turning_pages`, `react_aria_the_buttons_at_the_ends`, `a_page_past_the_maximum_stops_at_it` |
| CAL24 | Machine: value and limits that change; any input | own | `a_value_from_the_app_is_gone_to_and_the_same_one_is_not`, `what_was_chosen_is_not_gone_back_to`, `limits_that_change_move_the_current_day`, `the_current_day_is_always_allowed_and_shown` |
| CAL25 | Locale: first day of the week by region, language and `-u-fw-`; words, and those of a translation | CLDR, React Aria | `weeks_start_where_the_locale_says`, `a_tag_can_say_its_first_day_of_the_week`, `react_aria_calendar_words`, `translated_names_are_used_in_dates` |
| CAL27 | Lists of months and years to go to: the years around, the limits, disabled, two months, in a date picker | React Aria | `react_aria_month_and_year_pickers`, `the_pickers_keep_to_the_limits`, `with_two_months_the_one_that_was_picked_is_shown`, `react_aria_years_around_the_current_one`, `a_month_can_be_gone_to_if_a_day_of_it_can`, `the_current_year_can_be_chosen`, `a_year_can_be_picked_in_a_date_picker` |
| CAL28 | The lists of months and years show their names whole, and their row is on one line; no page cuts words short, at rest or with a list open | own | `the_months_and_years_to_choose_from_are_whole`, `no_words_are_cut_short`, `what_is_in_a_row_is_on_one_line` |
| CAL26 | The gallery's page | own | `the_calendar_page_chooses_dates` |

Planted bugs: group `calendar` (50).
