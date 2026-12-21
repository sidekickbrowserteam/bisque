# 0010: Locale basics: RTL arrows, direction, plurals, overridable strings

- **Date:** 2026-12-21
- **Phase:** 1, step 6
- **Status:** done
- **Commits:** see `git log -- docs/changes/0010-*`

## What

**Core: `bisque_core::locale`**
- `Direction::of(tag)` works out the writing direction from a BCP 47 tag. Case doesn't matter, `_` works like `-`, and extensions and private-use parts are ignored. Anything unknown is LTR.
- `arrow_step(arrow, axis, direction)` turns an arrow key into a logical step, `Forward` or `Backward`.
  - Along a row (`Axis::X`), Right and Left swap in RTL.
  - Along a column, nothing swaps, and keys that don't belong to the axis return `None`.
- `inline_end` and `inline_start` are the arrows that go "in" and "out", for opening a submenu or expanding a tree item. In LTR they are Right and Left; in RTL, Left and Right.
- `plural(tag, n)` gives the CLDR cardinal plural category for whole numbers.
  - Covered: English and the default rule, French, Portuguese (BR and PT), Spanish, Italian, Catalan, Romanian, Russian, Ukrainian, Belarusian, Polish, Czech, Slovak, Croatian, Serbian, Bosnian, Lithuanian, Latvian, Slovenian, Arabic, Hebrew, Irish and Welsh.
  - Also the `one: i = 0,1` group (Hindi, Bengali, Persian and others) and the languages with no plural forms (Japanese, Chinese, Korean, Thai and others).
- `Strings` is a trait with English defaults: `language`, `no_results`, `options_available(n)` and `show_suggestions`. An app overrides only what it needs to change. `English` is the built-in implementation.
- `Message` is something a component says, before it is put into words. The core Combobox now emits `Effect::Announce(Message::OptionCount(n))`; previously it emitted an English string.

**egui: `bisque_ui::locale`**
- `Locale::new(tag)`, with `.strings(impl Strings)` and `.direction(..)`. Reading it: `dir()`, `is_rtl()`, `text()` and `arrow_step(egui::Key, Axis)`. It is cheap to clone.
- `set_locale(ctx, Locale)` sets it and `locale(ctx)` reads it. The default is `en-US` with English strings.
- Combobox uses the locale for:
  - the announcements
  - the name of its "Show suggestions" button
  - the empty-state text: `ComboboxLook::empty` now receives `text`, a small breaking change
  - the popup placement, so that "start" means the right edge in RTL
- `Overlay::anchor` placements mirror in RTL.
- The live regions carry the strings' language and the locale's text direction, so a screen reader speaks announcements with the right voice.
- The `A11y` builder gains `.language()` and `.text_direction()`.

## Why
- Every Phase 2 widget with horizontal keys (Tabs, Toolbar, RadioGroup, Slider, Menubar, submenus) needs arrow keys that flip in RTL. They will all go through one function, so they can't disagree.
- Components speak and show words, and apps ship in other languages. The words must be replaceable without forking a component.
- Counts need real plural rules. "2 options" is wrong in Russian, Polish and Arabic if you only check `n == 1`.

## How
**Direction**
- React Aria's main path is `Intl.Locale(tag).maximize()` and its script; it falls back to a language list. We do the same without ICU:
  - An explicit script decides.
  - Otherwise a short list of language + region pairs whose likely script is Arabic (`pa-PK`, `uz-AF`, `az-IR`, `ha-SD`, `ha-CM`, `tg-PK`, `ky-CN`, `kk-CN`, `ms-CC`), and the one LTR exception `sd-IN`.
  - Otherwise the language list.
- **Deviation:** `ku` is LTR. CLDR says `ku` is written in Latin script, and browsers agree; React Aria's fallback list says RTL. Sorani Kurdish (`ckb`) is RTL.
- Added to the lists: `ks`, `syr`, `lrc`, `prs`, `azb`, `sdh`, `bal`, `bgn` and `luz`; the legacy tags `iw` and `ji`; and the scripts `Avst`, `Armi` and `Phnx`.

**Parsing and plurals**
- Subtags are lowercased into an 8-byte buffer, so nothing is allocated. That took a direction-plus-plural lookup from 511 ns to about 150 ns.
- The plural rules are the CLDR 44 integer rules (`v = 0`). Decimals are not covered: counts in components are whole numbers.

**Messages and strings**
- `Message` keeps the core free of words. The UI layer puts them into words with the current `Strings` when it announces.
- `Strings` is a trait rather than a struct of strings, because counts need code (plural rules) and an override should be able to change just one method.

**Where the locale lives:** in `ctx.data`, so the whole app shares one. A locale per subtree is not done yet; see Follow-ups.

## Tested
- **Core unit tests:** 11 in `locale/tests.rs`.
  - React Aria's `isRTL` languages; explicit scripts; CLDR likely scripts by language and region; extensions and private use ignored.
  - The APG RTL arrow table.
  - CLDR samples for every plural rule.
  - English messages, and an override that changes only one method.
- **Core property tests:** 9 in `tests/battle_locale.rs`, 4000 cases each.
  - Any string: no panic, and case and separators don't change the result.
  - Unicode extensions never change the direction.
  - Any language with an RTL script is RTL, and with an LTR script is LTR.
  - English is `one` only for 1.
  - The CLDR rules repeat every hundred for 11 languages.
  - Every language stays inside its own category set.
  - RTL is an exact mirror of LTR along rows, and the same along columns.
  - Speed: about 150 ns per lookup pair, budget 2 µs.
- **egui battle tests:** 11 in `bisque-ui/tests/battle_locale.rs`.
  - The default is English and LTR.
  - German strings reach the announcements, the button name and the painted empty state.
  - Live regions carry the language and direction.
  - Arabic plural forms reach the announcement.
  - Floating UI "start" aligns to the left edge in LTR and the right edge in RTL.
  - Arrows flip along a row in RTL, but Up and Down don't.
  - An explicit direction overrides the tag.
  - Switching the locale takes effect immediately.
  - Switching locales every frame while typing for 120 frames: the language is always the current one, and announcements are never mixed or stale.
  - Results that arrive asynchronously are announced in the locale.
- **Planted bugs:** 14 planted, all caught.
  - overlay ignores RTL
  - hard-coded trigger name
  - empty state not translated
  - arrows never flip
  - `ku` treated as RTL
  - no language + region exceptions
  - wrong Russian `few` range
  - regions without a language
  - zero said as a count
  - extensions read as subtags
  - case-sensitive parsing
  - English hard-coded at either announce site (two plants)
- The first round missed the first announce site. Only an item-list change while the list is open reaches it, which led to the async-results test.
- **Totals:** the whole suite is 386 tests, and clippy is clean.

## Learned
- Romanian `few` includes 101 (`n % 100 = 1..19` with n ≠ 1). The CLDR sample test caught an off-by-one in my rule.
- egui has no bidi text layout. Our direction affects decisions (keys, placement, AT text direction), not how egui draws text, so mirrored layout is up to the app or Gesso.
- The Combobox announces from two places, and only one of them is reached by typing.

## Follow-ups
- A locale per subtree (a dialog in another language): needs egui-side scoping. Phase 2, if a real case appears.
- Decimal plurals (`v != 0`) and ordinals: not needed by any component yet.
- RTL text in the Combobox input: egui handles the caret, and Home/End are already logical. Revisit with egui bidi support.
- Phase 2 widgets must use `Locale::arrow_step` and `inline_end`. Add a lint or test per widget.

## References
- `bisque-refs/react-spectrum/packages/react-aria/src/i18n/utils.ts` (`isRTL`, `RTL_SCRIPTS`, `RTL_LANGS`)
- `bisque-refs/zag/packages/utilities/i18n-utils/src/is-rtl.ts`
- react-aria `ListKeyboardDelegate` (`getNextColumn(key, rtl)`)
- APG, "Developing a keyboard interface" (RTL)
- CLDR 44 plural rules and likely subtags (unicode.org/cldr/charts/44/supplemental)
- AccessKit `Node::set_language` and `set_text_direction`
