Layouts
-------

The layouts are built into the binary: `LayoutSet::default()` in
[`src/layout.rs`](src/layout.rs) constructs the shipped set by placing keys at
absolute coordinates inside the keyboard region, each key where the cursor
sits and the cursor moved past it. One board is shipped, split over three
layouts it can switch between:

| Layout | Size | Notes |
| --- | --- | --- |
| `MAIN` | 48 cols | The everyday one-handed board, shown at startup |
| `SUB` | 48 cols | The keys `MAIN` gives up to stay compact (digits, Esc, symbols) |
| `MIN` | 7 cols | A one-key board that puts `MAIN` back |

A key can do more than send: it can switch layouts. A key whose action is
`KeyAction::Switch { to }` shows the layout named `to` in the same set.

```rust
KeyAction::Switch {
    to: "MIN".to_string(),
}
```

The keyboard floats over the whole terminal, and where it sits comes from the
layout: a `keyboard_pos` pins the keyboard's bottom-left corner a number of
columns from the terminal's left edge and rows up from its bottom edge. A
layout that names no position gets the terminal's bottom-left corner.

```rust
b.keyboard_pos(KeyboardPos { col: 6, rows: 10 });
```

A key can also type a whole string, so a long command line is one press rather
than a dozen. The action carries the string in `text` and the name to draw on
the key in `label` (the text is usually too long to draw, so the label is
required and the two are not derived from each other). The text is typed the
way pressing its keys would type it and carries no Enter, so the user reads
the line back and decides what happens next - a key that ran a command outright
could not be taken back when a thumb lands on it by accident.

```rust
KeyAction::Shortcut {
    label: "tell".to_string(),
    text: "attini tell ".to_string(),
}
```

Roadmap
-------

What is planned next, in the order it is meant to happen.

### 1. Layout selection

Today the layout is chosen at startup and the terminal size only decides where
the keyboard is drawn, not which one. The next step is to let the terminal size
pick it, so a narrow screen gets a compact board and a wide one gets a fuller
keyboard.

Agreed design:

- **Automatic switch (C).** A layout declares the smallest terminal it can be
  useful in, and tuke picks the largest layout that still fits. No key press is
  needed; resizing the terminal re-picks.
- **Manual switch (B).** Done: a `KeyAction::Switch` key shows another layout
  in the same set, so the choice is possible at any size.
- **Minimize (A).** A dedicated soft key hides the keyboard and hands the whole
  terminal to the child, toggling back on a second press.

Still open before the automatic switch: **how a layout declares the smallest
terminal it fits in.** A switch key needs nothing more than its target name,
which is settled; picking a layout by size needs each one to carry a size to
compare against.

A second board to pick between is also missing: the shipped set is the
one-handed layout, and a fuller three-region keyboard will have to come back
before the size can choose anything.

### 2. Positional keyboard

A layout is currently a set of absolute coordinates, so an 80-column layout and
a 144-column layout cannot share one board and the keyboard can only be centred,
not aligned to where the hands are. A future format would place keys
positionally (rows of key widths) and let tuke compute the coordinates.

### 3. Notes

- The horizontal centring in [`src/geometry.rs`](src/geometry.rs) exists
  because layouts carry absolute columns; a positional format would make it
  unnecessary.
- The default layout's keys are six columns wide, and the board is 48 columns
  across. `Esc`/`Tab` (9), `Ctrl` (9), `BSpace`/`Enter` (9) and the switches (7)
  are wider so their labels fit and so the keys that are used most often are
  easier to hit. `S-` is the size of the letters beside it, set back from `m`
  so it stands clear of the letter beside it.
- A tap on `S-` arms Shift for the next key, and a second tap holds it for
  every key until tapped again. While it is armed the board draws the shifted
  letters (`a` shows `A`), so the key says what the next press types. The two
  latches replace each other: arming Shift lets go of `Ctrl`, since a soft
  keyboard cannot hold both at once.
