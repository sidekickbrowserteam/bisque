# 0113: Text, password and search fields

- **Date:** 2026-12-26
- **Phase:** 3
- **Status:** done
- **Commits:** see `git log -- docs/changes/0113-*`

## What

- `TextField`: one line, several (`lines`), a search (`search`) or a password (`password`). `Strings::show_password`.

```rust
let out = TextField::new("Password", &mut secret).password(&mut shown).show(ui, |ui, field| {
    field.input(ui, 200.0);
    field.reveal(ui, |ui, _| ui.label("👁"));
});
if out.submitted { /* sign in */ }
```

## Why

- Bisque had fields for numbers, dates and choices, and none for plain text or a password. Apps would have used egui's own, which says nothing of its name, help and errors.

## How

- **egui's `TextEdit` edits the text.** Its keys, selection, undo and input methods stay as they are.
- **One type, not four.** The kinds differ in a role, a button and a key or two.
- **Tab selects a line**, as in browsers; egui puts the caret where it was.
- **Escape** only empties a search that has text. egui drops the focus on it; here it stays, and the key is for the dialog around.
- **The pointer on the button of a password** leaves the focus and the caret in the text (Base UI, Radix). egui takes the focus from a text when a click elsewhere ends, so the field asks for it until the pointer is up.
- **`changed`** compares the text: egui also says so for Backspace in an empty field.
- **Submitting hides the password** (Base UI, Radix).

## Tested

- `tests/textfield.rs`: TF1 to TF12, with random input. On the bench three times. 21 planted bugs in `text-field`.
- `spec/ported/textfield.tsv`: 214 tests of Base UI, Radix, React Aria and React Spectrum, none open.

## Follow-ups

- Not heard yet with a real screen reader. Password managers and the keyboard hints of a phone: egui has no way to say them.

## References

- Base UI `PasswordField`; Radix `PasswordToggleField`; React Aria `useTextField`, `useSearchField`; React Spectrum `TextArea`.
