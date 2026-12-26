# 0115: A field for one-time codes

- **Date:** 2026-12-26
- **Phase:** 3
- **Status:** done
- **Commits:** see `git log -- docs/changes/0115-*`

## What

- `CodeField`: a code of a fixed length with a box for each character. `bisque_core::number::digit` is public.

```rust
let out = CodeField::new("Code", &mut code, 6).show(ui, |ui, field| {
    for i in 0..field.length() {
        field.slot(ui, i, |ui, slot| { /* paint slot.character, and slot.active */ });
    }
});
if out.completed { /* check it */ }
```

## Why

- Signing in with a code is common, and Base UI, Radix and Zag have a field for it.

## How

- **One input, not one for each box.** The others have an input for every character: a screen reader reads six fields, and the focus must be moved with each key. Here the boxes are painted and one input lies over them, not to be seen. It has the whole code as its value and brings the keyboard of a phone.
- **A box is marked**, as if each were a field: typing replaces it and goes on, Backspace goes back. These are the keys of the others.
- **From left to right in every language.** Digits are written that way in Arabic and Hebrew too. The others turn the boxes and the arrows round.
- **Digits of other scripts** become 0 to 9. Spaces and dashes are left out without a word; anything else sets `refused`.
- **A whole code that is pasted** replaces what is there, wherever the mark is.
- **An input method's text** goes in once, when it is done.

## Tested

- `tests/code_field.rs`: CF1 to CF10, with random input. On the bench as "code field". 23 planted bugs in `code-field`.
- `spec/ported/codefield.tsv`: 228 tests of Base UI, Radix and Zag, none open.

## Follow-ups

- Not heard yet with a real screen reader, and not tried with a phone's keyboard.

## References

- Base UI `OTPField`; Radix `OneTimePasswordField`; Zag `pin-input`.
