# Gesso: how the styled layer is built

Written 2026-12-26, before the first line of it. The model is shadcn/ui: components you copy into your app and own, not a dependency with settings.

## What a user gets

```text
cargo install cargo-gesso
cargo gesso init            # writes gesso.toml and src/ui/theme.rs
cargo gesso add select      # writes src/ui/select.rs, and what it needs
```

```rust
ui::theme::install(&ctx, ui::theme::Theme::default());
if ui::Button::new("Delete").variant(Variant::Destructive).show(ui).clicked() { … }
```

The files are the app's from then on. Behaviour and accessibility stay in `bisque-ui`, a normal dependency that gets fixes; only the look is copied.

## Three levels, one behaviour

| Level | Who paints | For |
|---|---|---|
| `show` | the app | an own design |
| `ui`, module `plain` (0119) | the library, from egui's theme | tools, prototypes, one part of an own design |
| Gesso | files in the app | a finished design that can be changed line by line |

Gesso files call `show`, as any app does. Whatever they can't do is missing for every app, so it is added to `bisque-ui`, not worked around.

## Decisions

1. **The files are compiled where they live.** A crate `gesso-ui` in this repo has them as ordinary modules, with tests, a gallery page and the lint. The tool contains the same files (`include_str!`). What is copied is what was tested, and it works without a network.
2. **The theme is copied too.** Tokens as in shadcn, so that palettes made for it can be used: `background`, `foreground`, `card`, `popover`, `primary`, `secondary`, `muted`, `accent`, `destructive` (each with the colour of text on it), `border`, `input`, `ring`, `radius`; and besides them sizes, distances and type. One set for light, one for dark.
3. **The theme also sets egui's `Visuals`,** so plain components and egui's own widgets beside Gesso fit in.
4. **Variants are enums,** not strings: `Variant::{Primary, Secondary, Outline, Ghost, Destructive}`, `Size::{Small, Medium, Large}`.
5. **No size depends on the state,** checked for every component and state, as in 0119.
6. **Contrast is a test,** for each pair of tokens in both sets. Many published palettes fail 3 to 1 for the edge of a field.
7. **Updates are shown, never forced.** The first line of a copied file names the version and a hash of what was copied. `cargo gesso diff` shows what changed here since; `add` writes over a file only if the hash says that nobody changed it, or with `--overwrite`.
8. **No motion and no shadows,** as the owner wants the look: a state shows at once, and what floats has an edge.

## Order

1. `gesso-ui` with the theme and Button, Checkbox, TextField, Select; a page in the gallery beside the plain look.
2. `cargo-gesso`: `init`, `add`, `list`, `diff`.
3. The other components in the order of the gallery.
4. An example app that uses them together.

## Open

- **The design itself.** It starts neutral (grey, near-black for what is ticked, blue for the ring, radius 6), with `Theme::blue()` beside it. An app or site whose look the owner likes would change the tokens, not the plan.
- **Icons:** the few that components need are painted as lines. A set of icons is another library's work.
- **Names on crates.io** (`cargo-gesso`, `gesso-ui`) are not checked; that is due before publishing.
