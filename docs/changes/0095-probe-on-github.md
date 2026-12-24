# 0095: The platform probe on GitHub

- **Date:** 2026-12-24
- **Phase:** 2
- **Status:** in progress: it hasn't run on GitHub yet
- **Commits:** see `git log -- docs/changes/0095-*`

## What

- `.github/workflows/probe.yml` runs `bisque-probe` on `windows-latest`: on `main`, on pull requests that change the probe or the workflow, and by hand. It isn't a required check. The report is in the log, in an artifact and, in short, in the run's summary.
- The probe has a feature, `software-renderer`: DirectX 12 on the processor. It is off by default.
- A check has three verdicts: PASS, FAIL and NOT CHECKED. The last says that the machine didn't let the probe look, most often because another window was in front.
- `--take-focus` brings the window to the front. Without it the probe never does that.
- It ends by itself after 4 minutes. Exit codes: 0 every check passed, 1 a component is wrong, 2 no window, 3 closed or broken before the end, 4 something couldn't be checked, 5 out of time.
- After a failed check the probe closes what that left open.
- It waits longer: 5 s for the app to follow (was 3), 60 s for the window (was 10), as software draws slowly.
- The checks P1 to P34 also run without a window, in `cargo t`.

## Why

- Issue 3: by hand on a laptop the probe takes the focus from whoever works there, so it ran seldom: the last run in these records is that of 0037. P33 failed in it because a full-screen window had the focus, and the report blamed the grid.

## How

- Those machines have no graphics card, and the OpenGL of Windows is 1.1, too old for egui. WARP, the software DirectX 12, is part of Windows, and wgpu tests itself on it. Mesa would have been a binary from someone else.
- The feature adds `eframe/wgpu_no_default_features` and, on Windows, `wgpu` with `dx12` only, and `log` to print what they say. `Cargo.lock` has 29 more packages; no version changed. A default build compiles none of them, but `cargo fetch` downloads them, about 3 MB.
- "In front" means that Windows says so and that the app was told. While it isn't, a check notes what it can't see and goes on: the rest of it still counts, and a component that is wrong there still fails.
- The app counts how often its window lost the focus. If it did during a check that failed, the check is open: menus close then, as they should.
- The report starts with what draws the window, the session, the screen and, if it isn't the probe, the program in front (never its window's title).

## Tested

- `crates/bisque-probe`: 6 tests, PRB1 to PRB6; 6 planted bugs, group `probe`, each put in by hand and caught.
- P1 to P34 hold for the components as they are now, in the AccessKit tree. No check had to change for a component. P32 to P34 were missing in the matrix.
- Both variants compile on Windows.
- Not tested: the window itself, in either variant, since this change; the workflow; whether the window gets the focus on GitHub's machines; how UI Automation there maps the tree.

## Learned

- The first run on GitHub passed 35 of 35. The machine draws with "Microsoft Basic Render Driver", has an interactive desktop of 1024 by 768, and the window was in front at once.
- UI Automation focuses an element before it uses a pattern on it (`IUIAutomation2::AutoSetFocus`, on by default). So a dialog opened that way gives the focus back to its trigger. With AccessKit's action alone it goes back to where it was, and the test without a window has to focus first, too.

## Follow-ups

- To decide: whether it still has to run by hand at the end of every step (CLAUDE.md).
- AT-SPI on Linux and NSAccessibility on macOS.

## References

- 0013, 0029 (the probe), 0033 (OpenGL driver crashes), 0037 (P33); `egui-wgpu` `setup.rs`; `accesskit_windows` `node.rs`; Microsoft Learn, `IUIAutomation2::get_AutoSetFocus`.
