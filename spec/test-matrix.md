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
| H19 | Update cost < 2 µs (measured ~70 ns) | own | bh `hover_updates_are_cheap` |
| A1 | Polite and assertive regions; cleared after 7 s | RA LiveAnnouncer | an `announces_into…`, `react_aria_clears…` |
| A2 | The same message twice is spoken twice (the name changes) | AccessKit | an `the_same_message_twice…` |
| A3 | Only the latest batch is shown: nothing read twice; same-frame messages together | AccessKit | an `a_later_message_replaces…`, `messages_in_one_frame…` |
| A4 | Floods bounded (last 3), 200k announcements < 500 ms | own | an `a_flood…`, bh `announcing_is_cheap…` |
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
| O8 | Alert dialog: no Escape, no outside close, focus pulled back in | APG alertdialog | `apg_alert_dialog_ignores…` |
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
| O24 | 50 nested popovers < 8 ms per frame (measured 1.1 ms); 50 Escapes close one each | own | `a_frame_with_fifty_nested_popovers_stays_fast` |
| A6 | Live regions exist (empty) before the first announcement | RA LiveAnnouncer | `react_aria_live_regions_exist…` |
| A7 | Through egui: a repeat changes the name; text clears after 7 s | AccessKit | `announcements_go_out_are_repeated…` |
| T1 | AT actions per node: counts, `SetValue` data, NaN ignored | AccessKit | `at_actions_are_read_per_node…` |
| HV1 | Hover opens after its delay with no input; egui is asked to wake at the deadline | FUI useHover | `hover_opens_after_its_delay…` |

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
| L12 | Direction + plural lookup < 2 µs, no allocation (measured ~150 ns) | own | bl `locale_lookups_are_cheap` |

## Lint (`bisque_test::assert_accessible`, run after every frame in the battle tests)

Interactive nodes have names (scrollbars excepted: ARIA doesn't require one), `controls` and
`active_descendant` point at existing nodes. Planned: minimum target size (WCAG 2.5.8).
