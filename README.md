# Bisque

Headless, accessibility-first UI components for [egui](https://github.com/emilk/egui), built on [AccessKit](https://github.com/AccessKit/accesskit).
They work like React Aria and Base UI, in Rust, for desktop, Android and web. On the web screen readers get nothing of an egui app by itself; the crate `bisque-web` gives them its elements, checked in Chrome, Firefox and Safari and not yet with a screen reader (docs/changes/0105). On Android `bisque-android` adds the on-screen keyboard, the Back button and what TalkBack needs (docs/changes/0144).

*Bisque* is pottery that has been fired but not glazed: solid and complete, waiting for its look.
The styled layer that goes on top is called **Gesso**.

**Status:** early work, not on crates.io; the API still changes between versions. The unstyled components and Gesso are built. Not yet tried with a real screen reader. Plan: PLAN.md; research: research/; keyboard: spec/keyboard.md; tests: spec/test-matrix.md; every change: docs/changes/.

## Use it

Every version is a tag here. Name one, and your app keeps it until you choose another:

```toml
[dependencies]
egui = "0.38"
bisque-ui = { git = "https://github.com/sidekickbrowserteam/bisque", tag = "v0.3.0" }
```

In a browser add `bisque-web` the same way, on Android `bisque-android`; their first lines of documentation say what to call.

What each version brings is in [CHANGELOG.md](CHANGELOG.md); the [releases](https://github.com/sidekickbrowserteam/bisque/releases) have
the gallery to try. A bug that stops you is fixed for the version you have too (CONTRIBUTING.md, "Releases").

For Gesso, the finished look that is copied into your app:

```text
cargo install --git https://github.com/sidekickbrowserteam/bisque --tag v0.3.0 cargo-gesso
cargo gesso init
```

## Components

- **Buttons:** Button, ToggleButton, ToggleGroup, ButtonGroup, Link, Toolbar
- **Choices:** Checkbox, CheckboxGroup, Switch, RadioGroup
- **Fields:** TextField (several lines, search, password), CodeField, NumberField, Slider, DateField
- **Dates:** Calendar, DatePicker, DateRangePicker
- **Colours:** ColorArea, ColorSlider, ColorWheel, ColorField, ColorSwatch
- **Lists:** ListBox, Select, Combobox, Autocomplete, SearchList, TagGroup, Tree, Grid; long ones draw only the rows in view
- **Menus:** MenuButton, ContextMenu, Menubar, submenus
- **On top:** Dialog, alert dialog, popover, Tooltip, HoverCard, Toasts
- **Layout:** Tabs, Disclosure, Accordion, ScrollArea, Separator
- **Progress:** Meter, ProgressBar
- **Dragging:** Draggable, DropTarget, Sortable

You paint them: every component hands you its state and you draw what you like. If you don't want to, `ui` draws it in your app's own egui theme:

```rust
Button::new("Save").ui(ui);                                   // the plain look
Button::new("Save").show(ui, |ui, state| my_button(ui, state)); // yours
```

Buttons, checkboxes, radios, switches, fields, Select, menus, tabs, sliders, meters, disclosures, links, tooltips, comboboxes, lists, trees, tags, dialogs, toasts, calendars, date fields, colours, grids and menu bars have the plain look so far; the pages "Plain look" of the gallery show it.

## Working on it

Run cargo inside the MSVC environment (`vc.cmd`):

| Command | What it does |
|---|---|
| `vc cargo t` | All tests (`fast` profile) |
| `vc cargo xtask check` | The local gate: fmt, clippy, tests, docs, docs consistency. Run before every commit |
| `vc cargo xtask check --full` | The gate plus every planted bug in `xtask/mutants.txt` (about an hour) |
| `vc cargo xtask mutants --list` | The planted bugs and whether each still finds its code |
| `vc cargo run -p bisque-probe --profile fast` | The platform probe (UI Automation on Windows, AT-SPI on Linux): opens a window, checks it like a screen reader, writes `target/probe-report.txt` |
| `gallery` | The gallery: every component and its variants side by side, to try by mouse, keyboard and screen reader. Downloads the newest one built from `main`; `gallery --build` builds yours |
| `vc cargo run -p bisque-ui --example spike --profile fast` | The Phase 0 demo |
