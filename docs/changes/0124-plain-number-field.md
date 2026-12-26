# 0124: A number field in the plain look

- **Date:** 2026-12-27
- **Phase:** 2
- **Status:** done
- **Commits:** see `git log -- docs/changes/0124-*`

## What

- `plain::number_field` paints a number field as one box: the number, and at its end the buttons for less and more.
- `Icon::Plus`.
- The gallery's number fields have this look.

## Why

The owner asked why the buttons were so far from the number. The input between them had no edge, so its empty part looked like a gap.

## How

- **Both buttons at the end,** as in the examples of React Aria. The number starts where the text of a text field does, whatever its length, and nothing has to be in the middle.
- The buttons are 24 by 24, the least that is easy to press, and in the box: they have a ground only under the pointer.
- The box, its edge and its focus are those of the text field.

## Tested

PK14: width, place and size of the buttons, right to left, a narrow field. One planted bug in group `plain`.

## Learned

Nothing new.

## Follow-ups

None.

## References

- [React Aria: NumberField](https://react-aria.adobe.com/NumberField)
