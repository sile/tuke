# RFC: Let the keyboard be moved while a process is running

## Summary

The keyboard can be moved during a session, not only chosen when a layout is
built. The engine gains a way to move the keyboard (a `KeyboardPos` change on
the running `State`, carried to the screen without touching the PTY), the
binary gains UI for it, and the way the UI is shaped is the open question:
a settings screen the user opens, or a key that nudges the keyboard. A drag
handle, which moves the keyboard with the pointer, is listed and argued
against: on Termux there is no hand-touch drag, so a handle is not a UI the
user can operate there. This RFC settles that the move is possible
mid-session and that the position survives layout switches and
resizes; the UI to drive it is listed as alternatives and an open question.

## Motivation

Where the keyboard floats is a property of the layout: `KeyboardPos { col: 6,
rows: 10 }` is written in `src/layout.rs`, and `State` copies it from the
current layout whenever a layout is shown. There is no way to move it from
the binary once the session has started.

A layout is drawn against a fixed corner by the same code. A layout is built
for a particular terminal: the shipped board sits 6 columns in and 10 rows up,
which is right on the screen it was written for and left of the thumb somewhere
else. Changing the position today means rebuilding the layout and restarting
the session, which drops the child process and its scrollback. A user who
moves a terminal, or runs tuke on a screen whose shape they do not know until
it is in front of them, has no way to say "a bit to the right" without leaving
and starting again.

## Design

### The engine

`State` already holds `keyboard_pos: KeyboardPos`, resolved to the screen anchor
by `KeyboardPos::to_screen` on every geometry computation. Moving the keyboard
is a change to that one field: an `Event` (for example `Event::MoveKeyboard {
position: KeyboardPos }` or a delta) that `State::update` turns into the new
position and a `Redraw` action. Nothing is sent to the child: the keyboard
floats over the grid and the PTY is not resized, so the move does not touch
the session.

The new position is resolved against the terminal size like any other, so a
move past an edge is clamped the way `to_screen` already clamps `rows`, and a
later resize keeps the keyboard at the offset it was moved to (the same rule
the layout's `keyboard_pos` follows today).

### What the position belongs to

A layout's `keyboard_pos` is what it starts at, and a move overrides it for the
session. Switching to another layout and back does not undo the move: the
position is a property of the session the user moved, not of the board it
happened on. Whether switching layouts should keep the moved position or
return to the new layout's own `keyboard_pos` is open.

### The binary and the UI

The binary is where the UI lives. Two shapes are on the table and neither is
chosen here:

- **A settings screen.** A key or command opens a screen where the position is
  set, and closing it returns to the child. More to build, and a screen of its
  own for one number pair.
- **A move key.** A soft key (or arrow keys) that nudges the position by a
  few cells per press. It is the smallest UI, but it needs keys the board does
  not have, and a key inside the keyboard that moves the keyboard is easy to
  hit by accident.

A drag handle is not among them; it is argued against under Alternatives.

The decision on the shape is the open question; the engine change above is the
same for both.

### What this settles and what it leaves

The RFC settles that moving is a session-time change to the keyboard's
position, that the PTY and the child are not touched, and that the position is
kept across layout switches and resizes. It leaves the event's spelling, the
clamping rules at the edges, whether the moved position is per session or per
layout, and the UI shape.

## Alternatives

**Put the position on the layout and restart.** Today's behaviour: move the
`keyboard_pos` in the layout, rebuild, start a new session. The child process
and its scrollback go with the session, and the layout is shared by every
session, so moving one moves all of them.

**Let the user edit `keyboard_pos` in the layout file again.** The file format
was dropped (`../closed/20261217-rfc-builtin-layouts.md`); a file edit still
needs a restart, so it does not answer moving during a running session, and
bringing the format back is a separate question.

**Make the position a feature of every layout (a per-layout offset).** A
layout could carry a list of offsets the user picks between, but that is a
list chosen before the session and not a move during it; it is the layout
build-time version of the same thing.

**A drag handle.** A grip drawn in the keyboard's own corner rows, or a drag
from the keyboard's background, that follows the pointer until released. It
is the natural shape of a desktop mouse, and it is not usable where tuke is
mostly used: Termux has no hand-touch drag, so a handle there cannot be
operated at all. It also needs a place on the board that is not a key and a
way to tell the drag from one the child should see. It is rejected for the
first reason; if a pointer shape is added later, it is a later item.

**A settings screen only.** It does everything a move key does, and more,
for a UI cost that is the largest of the remaining shapes. If only one shape
is built, this is the one to think twice about.

## Open questions

- Which UI: a settings screen or a move key (or a combination)? What would
  settle it is how many presses a move takes on the keyboard the board already
  has, against the cost of building a screen for one number pair.
- Is the moved position kept per session, or does each layout have its own
  moved position so switching layouts returns to the offset the user set for
  that board?
- What does "move" mean at the edges: does `to_screen`'s clamping apply to a
  move, so the keyboard cannot be moved past the terminal's edges, or can it
  float partly off-screen?
- Does the engine's event take an absolute `KeyboardPos` or a delta, and does
  the UI compute one from pointer positions or from key presses?

## Outcome

