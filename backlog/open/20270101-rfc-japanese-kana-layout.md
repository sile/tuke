# RFC: A Japanese kana layout, built on the split boards

## Summary

tuke gains a Japanese kana board: a layout whose keys send hiragana to the
child, so a Japanese user can type in the terminal with the soft keyboard
instead of leaving it for a host IME. The board is split the way the shipped
board is: a base layout for the kana in everyday use, a second layout for the
rest, and the existing `SUB`/`MIN` shape for the switches. It is built on the
split boards ([20261218-rfc-split-layout](20261218-rfc-split-layout.md))
rather than as a second keyboard of its own: the kana board adds keys to the
shipped set, and the engine is unchanged. Exactly which kana are on which
layout, where they sit, and how a kana key is drawn are left to the work that
implements this, once the shape is agreed.

## Motivation

Every key the shipped board sends is a Latin character or a symbol, so the
soft keyboard can only type what an ASCII keyboard can. A Japanese user with
no hardware keyboard -- the situation the board exists for -- has no way to
enter Japanese from tuke: the hiragana a Japanese sentence is mostly made of
is not on the board, and a host IME is the wrong shape for a thumb. The
keyboard calls itself a keyboard, and for one of the languages it is meant to
be used in it can only send the Latin letters that precede an IME's output.

The shipped board also has no room for one: `MAIN`'s 48 columns are the
letters and the modifiers, and `SUB` is the digits and the symbols. Hiragana
are more keys than either board holds, and a kana keyboard is not the Latin
board with the letters moved -- the kana are their own set, laid out in their
own rows.

## Design

### A kana board in the same set

The shipped set gains a kana board next to `MAIN`, `SUB`, and `MIN`: named
layouts whose keys send `KeyCode::Char` with a hiragana character, built
through the same builder the shipped boards are. There is no new key action
and no new code: a kana is a character the child's PTY receives exactly as a
Latin letter is, so the keyboard's press, the layout's switch keys, and the
child's input are all the code they already are. What is new is the set of
keys the board carries, not the machinery that carries them.

### Split, as the shipped board is

The kana board is split across layouts that switch between each other, as
`MAIN`, `SUB`, and `MIN` already are: a base layout for the kana a Japanese
sentence is mostly made of, and one or more layouts reached by a switch key
for the rest. The switch keys are `KeyAction::Switch` keys of the same shape
the shipped switches have. The two boards are separate layouts in the set, so
a switch from one to the other is the same press as `SUB` is today.

### How the user reaches it

A session starts on the shipped board, and the kana board is reached by a
switch key or by the command that selects the starting board. Which of the
two the user is expected to press, and whether the kana board is the set's
first layout when its set is built, are left to the work.

### What this settles and what it leaves

It settles that a kana board is a layout in the existing set, that it is split
across layouts the way the shipped one is, and that a kana key is an ordinary
character key. It leaves the layout's content: how many kana are on the base
layout and which, how the rest are split into layouts and what switches
between them, where the keys sit and how wide they are, and whether a kana
key is drawn as its hiragana, as its romaji, or as something shorter.

## Alternatives

**A kana board as a separate crate, not in the shipped set.** This is the
smallest change to tuke, and it is the shape the split-board RFC makes
possible. It is not preferred because a Japanese user would still be the one
who has to write it, and the board is part of "the keyboard types Japanese"
rather than a customisation of it -- the shipped set is where the boards a
user expects to find are.

**A host IME, with the board sending romaji.** The board types the Latin
letters and the IME above the child turns them into hiragana. This is how a
Japanese terminal user types today, and it needs nothing from tuke. It is not
preferred because the IME belongs to the host and the user is on a thumb
keyboard: the candidate window, the conversion keys, and the state the IME
keeps are all between the thumb and the text, and none of them are the
keyboard's.

**A kana board built as a full table, replacing the shipped keys.** A kana
board is not the Latin board; giving it every letter of `MAIN` as well would
be two keyboards in one set that the user swipes between, and every kana
would sit beside a Latin letter it has nothing to do with. The shipped board
stays what it is, and the kana board is a layout that is switched to.

## Open questions

- How many layouts does a kana board need, and what does each one hold? A
  base layout and a `SUB`-like one is the smallest shape; there may be more
  kana than two layouts can carry.
- Which kana are on the base layout? Japanese text frequency is the obvious
  rule, and the layout's own history has a conventional one; the count that
  fits the board decides.
- What does a kana key draw? Its hiragana fits a 6-column key; whether a
  romaji label or a shorter form is shown instead, and whether the key is
  wider or narrower than a letter, is open.
- Does the kana board keep a Shift, and what does it switch a kana to? A
  dakuon or a small kana is what a Japanese keyboard's shift does; whether
  the board carries one is left to the work.
- Are the kana sent as `Char` one at a time, or does any part of the board
  need to send a composed sequence? A hiragana is one character, so this is
  expected to be one `Char` per key; the question is whether a dakuon key
  makes that untrue.

## Outcome

