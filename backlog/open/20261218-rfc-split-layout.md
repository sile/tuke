# RFC: Split the shipped boards into separately buildable layouts

## Summary

A board becomes something a caller can build on its own and add to: the
builder that places keys is public, a `Layout` can be finished and dropped
into a `LayoutSet` as a `NamedLayout`, and later another board's keys can be
laid out on top of it. The shipped boards stay one-handed: `MAIN`, `SUB`, and
`MIN` are unchanged and are what tuke starts with. A two-handed board -- a
board with its own `S-` and `C-` keys, for the thumb that is already free on
the right side -- is built as an addition to `MAIN` rather than as a
rebuilt keyboard: the new board names only the keys it adds or moves, and the
engine resolves the set into the board `State` draws. So the tables stay as
they are and the keyboard gains boards, not a format. The details of how a
board is declared and where its keys land are left to the work that
implements this, once the shape is agreed.

## Motivation

Today the whole keyboard is one board seen through three layouts. `MAIN`
holds the letters, `SUB` everything else, `MIN` a switch back, and the
switches are to names inside the same set. There is no board that holds both
hands: the left hand's `S-` and `C-` sit inside the letter layout, and on a
two-handed board both thumbs would need their own, with the rows spread over
the full width of a wide terminal instead of kept left of the midpoint.

The layout model has no place to put that board. `Layout` is a flat list of
keys at absolute coordinates, `LayoutBuilder` is private, and
`LayoutSet::from_named` takes finished layouts only. Adding a board means
editing `src/layout.rs` -- forking the crate or writing another crate that
re-lists `MAIN`'s keys -- because nothing lets a caller take the shipped board
and add a key to it. A user who wants two thumbs has to rebuild the whole
keyboard, and every rebuild copies coordinates that belong to the shipped
board.

## Design

### What a board is

The layout model does not change: the engine still holds a set of named
layouts (`MAIN`, `SUB`, `MIN`, and any additions) and resolves one out to the
flat `Layout` of keys that `render` draws and `State` hit-tests. What is added
is how a caller describes a board:

- `LayoutBuilder` becomes public API. Its `key`, `sized_key`, `padding`,
  `blank`, `newline`, `keyboard_pos`, `default_size`, `default_padding`, and
  `finish` are what a caller writes a board with; the shipped boards are
  built through the same calls.
- A `Layout` can be passed to `LayoutSet` as a `NamedLayout`, under its own
  name, with `switch_to` pointing at it by that name. No parser: the set is
  still code, and a set that names a `switch_to` target that does not exist
  is reported when the set is resolved.

### Boards add, they do not replace

A second board is an extension of a shipped one, not a separate coordinate
table. A caller writes only the keys it adds, and the engine resolves the
board by starting from the shipped board it extends and applying those keys:

- `LayoutBuilder::from(base)` starts from an already-built `Layout` and
  continues its cursor from there, so a caller can add keys after the shipped
  ones rather than retyping them. The base is cloned, so the shipped board is
  not changed by the build.
- A key that sits where the base already has one (the same code, at the same
  region or at the same position) replaces or moves it; a key at a free
  position is added. The exact rule is open.

The shipped tables (`MAIN`, `SUB`, `MIN`) are built once by `LayoutSet::default`
and never re-listed. The two-handed board is the example: `MAIN` plus the
right-hand `S-`/`C-`, plus the rows widened to the right edge, expressed as
the keys that differ from `MAIN`.

### What the binary offers

`tuke` still starts a session on the set it has built. The boards it offers
are the shipped set plus any board added to it; the command that picks the
starting board is the one discussed in
`20261218-rfc-crate-organization`'s open questions, and its interface is not
settled here.

### What this settles and what it leaves

It settles that a board is something a caller builds and adds, that the
shipped one-handed boards are the base a new board extends, and that the
boundary between layout and engine is "a `LayoutSet` resolves to the keys to
draw". It leaves the names and signatures to the implementing work: how a
caller states that a key replaces a base key, whether a board declares a
rectangular region rather than listing every key, and whether the shipped set
names the base or the caller does.

## Alternatives

**Keep the shipped tables and add a second, complete two-handed table.** The
second board would repeat every letter, every modifier, and every switch of
`MAIN` at new coordinates, and the two copies would drift the first time a
key moves. The shipped one-handed board is the thing to build on; a board
that is a full table is the thing that goes stale.

**Make the two-handed board the shipped default.** The keyboard is
one-handed today, and a user who wants the other shape can add it; making the
addition is the new capability, and which shape a session starts with is
already a command-line question.

**A layout file format for boards.** The JSON Lines format was dropped
(`../closed/20261217-rfc-builtin-layouts.md`) and nothing since has asked for
it back. Adding boards in Rust uses the same builder the shipped ones use and
needs no parser.

**Parallel layouts chosen by terminal size.** A size-chosen board is the
roadmap's question and is not answered here: this RFC is about a board being
something a caller can build and add, whatever chooses between boards.

## Open questions

- How does a new board say a key replaces one of the base's, rather than
  being added next to it? Matching by `KeyCode` is the obvious rule, with the
  key at the same region being the one replaced; what happens when the base
  has two keys with that code is open.
- Does a board declare a rectangle ("this region is this row of keys") and let
  the engine place it, or does it place each key as the builder does today?
  A two-handed board on a wide terminal is the case that would tell: if it can
  be written as a rectangle with the rows right-aligned, the rectangle rule
  wins.
- Does a `switch_to` key that names a board added later resolve, or does the
  set only resolve names it already has? The switch key in `MAIN` that showed
  `SUB` would have to reach the added board to make the addition usable.
- What does the binary show when two boards are in the set? A board that is
  never switched to is still a name in the set; whether the binary lists it
  or not is open.

## Outcome

