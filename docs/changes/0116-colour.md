# 0116: Picking a colour

- **Date:** 2026-12-26
- **Phase:** 3
- **Status:** done
- **Commits:** see `git log -- docs/changes/0116-*`

## What

- `Color` in the core: red, green and blue, or hue with saturation and lightness or brightness. It reads and writes `#hex`, `rgb()`, `hsl()` and `hsb()`, and has a name: "dark vibrant blue".
- `ColorArea`: two numbers at once. `ColorSlider`: one. `ColorWheel`: the hue, on a ring. `ColorField`: `#hex`. `ColorSwatch`: a colour to look at, with its name.
- `color_gradient` paints the ground of an area or a slider; `color_name` and `channel_text` give the words.
- `Slider::page`: how far Page Up goes.

```rust
ColorArea::new("Colour", &mut color).show(ui, size, |ui, st| {
    ui.painter().add(color_gradient(st.rect, 16, 16, |at| st.color_at(at)));
    // the thumb, at st.thumb
});
ColorSlider::new(Channel::Hue, &mut color).show(ui, size, |ui, st| { /* … */ });
ColorField::new("Hex", &mut color).show(ui, |ui, p| { p.input(ui, 90.0); });
```

## Why

- The last piece of the plan for fields (issue 13). React Aria and Zag have it.

## How

- **No component around them.** The parts share a `&mut Color`. Take those you want, in a popover or not.
- **The colour keeps the numbers it was given.** Grey made of red, green and blue has no hue, and a hue slider beside it would jump to 0. So does black for the saturation. Here a colour stays in the space it is in; one that is typed takes over the hue it has none of (`Color::after`).
- **The area is two sliders** for a screen reader, in one group, and one Tab stop: the one that had the focus last. The value says the other number too, until a key was pressed.
- **The wheel** goes round with the keys, and is the same in every language: 0° on the right, on clockwise. Its hole has room for an area (`ColorWheelState::hole`).
- **Names** are those of React Aria, from the lightness, strength and hue as the eye sees them (OKLCH). `Strings` can translate them.
- **The ground** is a net of coloured triangles, 16 by 16: 289 colours are worked out, no picture is kept.
- **Swatches to choose from** are the options of a `ToggleGroup` or `ListBox`, with `color_name` as their label.

## Tested

- `tests/color.rs` and the core's own: CP1 to CP12, with random input. On the bench five times. 33 planted bugs in `color`.
- `spec/ported/color.tsv`: 273 tests of React Aria, React Spectrum, React Stately and Zag, none open.

## Learned

- The gate stopped at the first crate with a mistake and hid the others: clippy now goes on (`--keep-going`), and the planted bugs show why one doesn't compile.

## Follow-ups

- Picking a colour from the screen needs the system; not planned.
- Not heard yet with a real screen reader.

## References

- React Aria `useColorArea`, `useColorSlider`, `useColorWheel`, `useColorField`, `useColorSwatch`; React Stately `Color`; Zag `color-picker`; CSS Color 4 (OKLCH).
