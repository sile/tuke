# RFC: Rework the README so it explains tuke from the top

## Summary

The README is rewritten so that a reader meets tuke before the layout API:
title, one paragraph saying what tuke is and what it does, a screenshot,
how to run it, features, mouse, limitations, and only then the notes for
whoever writes a layout. The Layouts and Roadmap sections stop being the
bulk of the file: Layouts keeps the layout names and the meaning of
`Switch`, `Shortcut`, and `keyboard_pos` in prose, without the Rust code
blocks, and Roadmap is cut to what is about tuke and not the layout
format. The details are open; this RFC settles the shape and the order.

## Motivation

The README opens with `Layouts`: a section on `LayoutSet::default()` and
the absolute coordinates of the built-in keys, then `KeyAction::Switch`,
`keyboard_pos`, and `KeyAction::Shortcut` as Rust snippets. Nothing on the
first screen says what tuke is, how to run it, what the keys do, or where
the mouse goes. A reader who has never seen the program reads the names of
internal types first.

That happened in the commit that moved layouts into the binary (`c0a8c25`):
the JSON Lines layout format, which the README described at length, went
away, and the roadmap was rewritten to match. The top of the file went
with it. The screenshot and the run instructions, which were at the top
before, are not in the file at all now, though `tuke.jpg` is still in the
repository beside the README.

The roadmap has also become the wrong shape for a README. It argues about

- a layout format the user cannot write, since layouts are compiled into
  the binary;
- a `declares the smallest terminal` question that is still undecided;
- a `keyboard_pos` / absolute-column note that is about how `tuke` is
  built rather than what it does.

A reader who opens the README to learn the program gets a design journal.
The undecided question and the notes about how layouts are constructed
belong in the repository's own record and in the source, not in the
front page a stranger reads first.

## Design

### The top of the file

- Title `tuke` with one paragraph: a mouse-driven software keyboard that
  drives a child process in a PTY, showing the child above the keys.
- The screenshot (`tuke.jpg`) under the title.
- `How to Run`: `cargo run`, `cargo install` (or `cargo install tuke`,
  since the crate is published), and `tuke --command 'vim'` as the example
  of running something other than `$SHELL -l`.
- `Features`: the child in a PTY with no tmux needed, clicks on keys
  become key presses, shortcut keys that type a configured string, host
  keys and pastes forwarded to the child, mouse forwarded except where the
  keyboard claims it.

The wording of each item is open, not the items themselves.

### Order below the top

The order:

1. `Features`
2. `Mouse` -- the area rule table, the wheel exception, drags belong to
   where they started. Kept as it is in today's README, because it is
   the one part of the current file that says something a user needs and
   cannot guess.
3. `Limitations` -- one session only, the keyboard occupies the bottom
   rows, the layout is chosen once at startup, scrollback is dropped.
   Re-add what the top of the old README had and the current one lost.
4. `Layouts` -- what is shipped: `MAIN`, `SUB`, `MIN` with their sizes;
   a key can switch layouts; a shortcut key types a string but no Enter,
   so the user reads the line back; `keyboard_pos` and where the keyboard
   floats. The Rust snippets go away and these are described in prose.
5. `Roadmap` -- only the part of the current roadmap that is about the
   program's behaviour, not the layout format. The layout format's open
   question moves to the backlog; if it is already there, this points at
   nothing.

### Not in the README

- Rust code blocks (`KeyAction::Switch { .. }`, `b.keyboard_pos(..)`,
  `KeyAction::Shortcut { .. }`). They are API reference for whoever
  changes the code, and there is no reader of the README for whom a
  `String` field's type is news.
- The notes about how the built-in layouts are constructed (key widths,
  paddings, the 48-column budget, where `S-` sits relative to `m`). Those
  are comments on the code that builds the layouts.
- The conclusion `the horizontal centring exists because layouts carry
  absolute columns` -- same reason.

## Alternatives

**Keep the current content and only reorder it.** The file's order is
only half of what is wrong: the code snippets and the layout-construction
notes are material for someone building the board, not someone running
it. Reordering leaves a README that still reads as the internal record,
just beginning better.

**Split the README in two: a user README and a DEVELOPING.md.** More
truthful, but nothing else in the repository asks for a second document,
the layout notes belong on `src/layout.rs` where they describe the code,
and a `DEVELOPING.md` would have almost nothing left to say once the
snippets and key-budget notes are gone.

**Rewrite the README around the screenshot and nothing else.** A picture
is not documentation: the mouse table and the limitations are the parts a
new user needs and cannot get from the image. The screenshot belongs at
the top, not instead of the text.

## Open questions

- Does anything link to the README's section anchors from outside the
  repository (crates.io, a release note, another repository)? Renaming
  `Layouts` and `Mouse` would break those links.
- Is `cargo install tuke` how a released tuke is installed, or does the
  README keep `cargo install --path .` until crates.io has 0.1? Today the
  crate is published from 0.0.2 on, so the published form is likely right.
- Does the Roadmap survive at all in the README, or is the only remaining
  roadmap item (layout selection by terminal size) kept as one sentence
  in `Limitations`? This RFC keeps the section; whether that is right is
  the question.
