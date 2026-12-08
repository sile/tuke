# RFC: Give MAIN a Shift key right of `m`, and work the board with Shift held

## Summary

Press-and-hold modifiers: a press on `S-` becomes a latch, every press after
it is sent with Shift held, and pressing `S-` again lets go. The latch also
changes what the keyboard draws — the shifted symbol on every key and the
shifted letter (`a` → `A`) — so the board itself says what the next press
types. `MAIN` gains a `S-` key in the column right of `m`, sized as `n` is
wide and `m` is tall — the default 3 by 3 — and a column clear of `m`; the
right-hand letter row grows by those four columns, and the gap between `l`
and `m` widens by two in the same edit. Ctrl is not part of this change: it
keeps its key, its width, and its row as they are.

## Motivation

`MAIN` has no Shift key. To type a capital today the user has to switch to
`SUB`, find a shifted symbol there, and switch back, or hold a host Shift
that a one-handed soft keyboard cannot ask for; the layout's own top row
carries the shifted symbols (`"` `.` `/` `?` ...) but the letter rows carry
`q`, `w`, `a`, `s`, not `Q`, `W`, `A`, `S`. The one thing a keyboard is most
often asked to do — shout a word, begin a sentence — is the thing this board
cannot do.

Ctrl is in the board already, but it is the wrong model to copy: it sits
left of `z` on the lower row, nowhere near the right-hand letters, and a
Shift that borrowed its shape would inherit its width for a label one
character wide. The key asked for is in the column right of `m` instead,
where the same hand that rests on the letters reaches it without leaving
the home position.

## Design

### The `S-` key in `MAIN`

`MAIN`'s lower row keeps `C-` as it is — 9 columns wide, `padding: 1` —
and nothing else on that row moves. The new `S-` goes on the right-hand
letter row, in the column right of that row's last key, `m`. `S-` is **3
columns wide and 3 rows tall** — the size `n` has across and `m` has down,
which is the default a key gets anyway — with `padding: 1`. So it is the
same size as the letters it sits beside, one column clear of `m`.

The columns from `l` to the end of `S-` are budgeted as follows, reading
`MAIN`'s right-hand letter row from its left. Each letter is 3 columns
wide:

```
             l (3)   pad 4    m (3)   pad 1   S- (3)
             cols 0..=2 │ gap 3..=6 │ 7..=9 │ 10 │ 11..=13
```

`l` and `m` are pushed two columns apart, from 1 to 4, so that a key placed
between them is flush against its neighbours: `padding: 4` on `l` leaves
three columns of blank inside the row, and a default-sized key (3 columns)
sits in them. A key of `padding: 0` between them would touch both. This is
the zero-gap trick the layout already uses; the gap is written as `padding`
on the letter before it rather than as a `blank` entry, because a `blank`
would shift every key after it on that row, and the row has no keys after
`S-` to shift.

The gap is wider than the 1 column `padding: 0` would give, in the terms
that matter to the hand: a thumb moving from `l` to `m` now crosses three
columns of nothing instead of one, and cannot roll from one onto the other.
That is what was asked for — the two letters are no longer adjacent.

The column budget: `S-` adds 3 columns plus 1 of padding = **4 columns** to
the right-hand letter row, and the widened `l`→`m` gap adds two more (from 1
to 3 columns of blank between them), so `MAIN`'s right-hand letter row is
**6 columns wider** than today. `SUB` and `MIN` are the same width as
before; `MAIN` is the board that grows. `C-` is untouched. Every row below
the letters keeps its own width and is drawn under the wider board without
further edits; the switch and shortcut row is `blank`-counted and does not
reach the new right edge.

The stretch between `l` and `m` is the one place the key goes: putting
anything else there — a blank equal to a key — would leave the row a key
wider for nothing.

### What a latched Shift draws

The latch already changes what a press sends; it must also change what the
keyboard says. A `Send` key knows two codes — `code` and `shift_code` — so
while Shift is latched:

- a key whose `code` is a letter draws the letter's shifted form (`a` → `A`)
  in the same cell, one column wide;
- a symbol draws its shifted form (`1` → `!`) when the label still fits the
  key's width, and the unshifted label when it does not;
- a shortcut or a switch key keeps its label: it has no shifted form, and
  changing its width would move the keys around it.

Ctrl is not part of this change and keeps behaving as it does today: a
press on `C-` sends the bare modifier code and nothing is latched. The
latch is Shift's alone; the state field is a set of held modifiers so a
later design can add Ctrl without redoing the shape, but this RFC sets
only `Shift` in it.

### The latch in `src/state.rs`

`on_key_press` already branches on the key's action. A `Send` whose code is
`Shift` currently sends nothing (a bare modifier is inert on the child's
side). It becomes a toggle of a held-modifier set in the state:

- pressing `S-` while Shift is not held sets the Shift bit, and draws the
  board shifted; pressing `S-` again clears it;
- every subsequent `Send` press sends with the held modifiers prefixed,
  exactly as a host press with them held would be encoded, and the latch
  stays set;
- a `switch_to` press switches layouts and leaves the latch set, so `S-`
  then `SUB` gives the symbols board with Shift still held;
- a press that is not a modifier and not a switch — a plain key — sends
  with the latch and leaves it set, so one press of `S-` types a word.

The held modifiers live on the `State` next to the current layout, so they
survive a switch and are dropped only by the toggle.

## Alternatives

**A Shift key that is pressed together with another key — a tap that arms
one press.** This is what a keyboard with a tap-then-tap interaction does,
and it is the smaller change: `S-` is not a toggle, and every key press
consumes it. It was rejected because it cannot express a Shift that stays
down: every capital becomes two presses, and the board goes back to normal
after the first, which is not what a hand expects when typing `HELLO`.

**Putting `S-` beside `C-` on the lower row.** The two modifier keys would
be adjacent, and the press-flip between them would be one thumb motion. It
was rejected because the key was asked for in the column right of `m` —
the top of the hand, not the bottom — and because `C-` and `S-` side by
side makes it possible to hit the wrong one with the thumb that rests
there.

**Making `S-` as wide as `C-`.** Nine columns for a one-character label
would be a hole with a letter in it. The key is the size of the letters it
sits among — `n` across, `m` down — and that is already reached from `m`
without extra width; a wider key would also push `MAIN` further out for
nothing the hand uses.

**One Shift key that cycles off / shifted / all-caps.** `Shift` twice for
caps lock, as a host keyboard does. Rejected for now: no layout or user has
asked for a caps latch, and a design with more than two states is its own
question.

## Open questions

- Should `S-` then `SUB` draw `SUB`'s keys shifted? The proposed answer is
  that a symbol draws its shifted form only where one exists and otherwise
  keeps its label, so `SUB` looks mostly as it does today; a state test
  written with the latch held decides it.
- How should a latch interact with a `shortcut` key (the `tell`/`approve`
  labels)? The shortcut types a string through the host, where Shift is a
  real modifier; the simplest reading is that it types the same string and
  the latch is ignored, because the text is not a key. Settle when the
  shortcut path is touched in `state.rs`.
- Nothing today holds Ctrl, and this RFC does not add it. If a later design
  does, the set on `State` already has room; whether the two stack is that
  design's question.

## Outcome

Landed in `c426087` ("Put a Shift key right of m and let one modifier latch
at a time").

The key is where the design put it -- the column right of `m` on `MAIN`'s
right-hand letter row, the default size, in `MAIN` only -- but the design's
column budget was wrong about two things, and neither was followed.

A key's default size is **6 columns by 3 rows**, not 3 by 3: the design
measured in the units `n` occupies and then read them off as columns. So `S-`
is 6 wide, the size of the letters beside it, which is what the design
wanted, through a smaller number than it wrote. `padding: 4` on `m` puts
`S-` four columns past `m`'s right edge -- further than the design's one, and
far enough that a thumb reaching from `m` crosses blank it cannot roll across.

**The widened `l`→`m` gap was dropped.** The design pushed `l` and `m` apart
by putting `padding: 4` on `l`, which moves every key after it: `m` would have
gone from column 30 to 34. Moving `m` was not asked for and cost more than
the gap was worth -- `m` is a letter the hand finds by position, and the gap
between two letters is not what the Shift key needed room from. Left alone,
`m` stays at column 30 and the board at 46 columns, the same width it was.
The space went between `m` and `S-` instead, where it keeps a thumb off the
shift key.

Of the open questions, the two that the implementation settles:

- **`S-` then `SUB`.** A latch stays set across a switch, so `SUB` is drawn
  shifted; a symbol with no shifted form keeps its label. No test was added
  for the switched board specifically.
- **A latch and a shortcut key.** The latch is dropped, not applied: a
  shortcut hands its full text to the edge before the modifier state is
  consulted, and clears the press states on the way. That is the design's
  "simplest reading", so the text types what it always typed.

One thing went further than the design. The design kept the latch to Shift
alone and left room for Ctrl later. The implementation made the latches
replace each other instead: arming one modifier clears any other that was
armed, because a soft keyboard cannot hold `C-S-a` and a `C-` tapped and then
an `S-` would otherwise send both. Ctrl still has no latch of its own, so
the behaviour it had is unchanged; what is new is that a later design adding
Ctrl's latch does not inherit a stacking bug.
