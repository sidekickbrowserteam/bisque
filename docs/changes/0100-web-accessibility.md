# 0100: What a screen reader gets of Bisque in a browser

- **Date:** 2026-12-24
- **Phase:** 3 (research)
- **Status:** done
- **Commits:** see `git log -- docs/changes/0100-*`

## What

- `research/06-web.md`: how egui and nine others stand on the web, the questions that decide it, an experiment, a recommendation, and a plan. PLAN.md lists the report, and D7 now says what it recommends: adopt `egui-web-accesskit` with a crate of our own around it.
- README.md no longer sounds as if the web worked with a screen reader.
- `crates/bisque-web-lab`: the experiment. A web page with Button, Checkbox, Select, SearchList and Dialog, and a program that uses it in Chrome with real keys and reads the browser's accessibility tree. Not a member of the workspace, with a lock file of its own.
- `.github/workflows/web.yml`: `bisque-core` and `bisque-ui` must compile for WebAssembly, on pull requests that touch them. The experiment runs there only by hand.
- Nothing in Bisque's own crates changed.

## Why

- Issue 14 and D7: eframe drops AccessKit's output on the web, so a screen reader finds an empty canvas.

## How

- `egui-web-accesskit` 0.38.1 makes the hidden ARIA DOM. `src/companion.rs` puts two egui plugins around it: egui calls plugins in the order they were added, so one can change the tree before the crate gets it, and the other finish the DOM after. The crate itself is as published.
- Every check runs with the crate alone and with the companion, and the program says what it expects of each. It fails too when something works that didn't, so that the research can't get old unnoticed.
- Alternatives: `wasm-bindgen-test` runs inside the page and can't press real keys or see the browser's tree. Playwright and axe, which PLAN.md names, need Node; the repository is Rust only. A DOM of our own for the experiment would have answered less: the question was whether the crate can be used.

## Tested

- Run 51620615511: both crates compile for `wasm32-unknown-unknown` unchanged; of 20 checks the crate alone passes 5, with the companion 20. The column "alone" shows that the checks can fail. Costs are in the report.
- Not run: any screen reader, Firefox, Safari, touch, the other components. No planted bugs, no rows in `spec/`: it is an experiment, and no promise of the library.

## Learned

- AccessKit's consumer answers "who has the focus" with the active descendant. On a platform with focus events that is right, in a DOM it takes the focus out of the text field.
- egui has the display's scale on the root node alone. Who compares nodes one by one misses that all have moved.
- GitHub starts a workflow by hand on a branch once it has run there, though it isn't on `main` yet.

## Follow-ups

- The owner decides whether the general fixes are offered to `egui-web-accesskit`. Nothing was reported to it.
- The steps of section 8. The first is `bisque-web`.
- With Tab always egui's, a keyboard can't leave the app for the rest of the page. eframe does that today.

## References

- `research/06-web.md` with its sources; R4 §7; issue 14.
