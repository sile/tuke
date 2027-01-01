# RFC: An IME that converts hiragana to kanji

## Summary

tuke gains an IME: a conversion step for the kana board that turns the
hiragana the user has typed into kanji, so a Japanese sentence can be written
with the soft keyboard alone. The kana board adds the hiragana; this adds the
conversion that sits on top of them, and it is built on that board
([20270101-rfc-japanese-kana-layout](20270101-rfc-japanese-kana-layout.md))
rather than being a board of its own. How the hiragana is shown while it is
being composed, what keys drive the conversion, how candidates are offered,
and where the conversion happens are left to the work that implements this,
once the shape is agreed.

## Motivation

A kana board can send hiragana, but Japanese is not written in hiragana:
an IME converts the typed hiragana into kanji (or the kana the sentence
needs) before it goes to the child. Without that step, a user with the kana
board can write a Japanese sentence only in its kana-only form, which is
not how the text is written and is often ambiguous. The alternative left in
the kana board's own alternatives -- a host IME reading romaji -- was not
preferred because the candidate window and the conversion keys were then the
host's, in front of the child. Once the board sends hiragana, the conversion
the host was doing has to exist somewhere, and it belongs to the user's
thumb and to this keyboard.

The conversion is a stateful step, not another layout: the typed hiragana
has to be remembered while it is being converted, and the candidate list
has to be shown and chosen from. That is more than a key that sends a
character, so it is not something the kana board can carry by itself.

## Design

### A conversion step over the kana board

The keyboard keeps a composition: the hiragana the user has typed since the
last conversion, held back from the child until the user settles on a
candidate. The keys of the kana board still send their characters; while a
composition is open, they add to it instead of going straight to the PTY.
What is sent to the child is the chosen candidate.

### Candidate selection

A list of candidates is produced for the composition and shown on the
keyboard, so the user can see it and choose among it with keys that are part
of this keyboard rather than of the host. The candidate list is the
conversion's own state; selecting a candidate commits it to the child and
clears the composition, and cancelling returns the composition to the keys
that are already drawn.

### Where it lives

The conversion is the keyboard's, not the child's: the state is kept by the
keyboard process and the result is sent as ordinary input to the PTY, the
same way a key sends its character. The child sees only the settled text and
cannot tell it was converted.

### What this settles and what it leaves

It settles that there is one conversion step over the kana board, that the
composition is held back from the child, and that the candidates are shown
and chosen from on the keyboard. It leaves the mechanism: where the
dictionary and the candidate ranking come from, what the conversion keys are
and which keys are free for it, how the composition and the candidate list
are drawn, and whether the candidate list is a strip on the keyboard, a
replacement for its rows, or something else.

## Alternatives

**Leave the conversion to the host's IME, with the board sending hiragana.**
The host IME already knows how to convert hiragana, and tuke would send it
the kana board's characters instead of romaji. It is not preferred because
the host IME assumes a keyboard's own composition and candidates are on its
term; a remote or terminal host's IME may not see the keys at all, and the
thumbs are here, in this keyboard, while the candidate window would be the
host's. The conversion has to be where the typing is.

**A romaji board with the host IME, as a Japanese terminal user has today.**
This is the one the kana board's alternatives already argue against; it is
worth naming here because it is the shape a reader will think of when they
hear "IME": send the Latin letters, let the host convert. It is not
preferred for the same reason -- the candidate window and the conversion
keys are the host's, not the user's thumb's -- and the kana board exists so
that the text starts from hiragana.

**An IME as a separate process the child runs.** The conversion happens in
the child, after the kana board has sent hiragana. This is how a desktop
session has it, and it keeps tuke out of the dictionary. It is not preferred
because the child does not have the keyboard's screen: the candidates and
the composition would have to be shown by the child, and a program that
does not have an IME aware of the keyboard cannot do it. The conversion has
to be drawn where the keyboard is.

## Open questions

- Where do the dictionary and the candidate ranking come from? A bundled
dictionary, a system one, or a small one built into the keyboard; what can
be carried in a single binary decides it.
- Which keys drive the conversion, and which keys on the kana board are free
for them? The conversion needs at least a confirm, a candidate-next, and a
cancel; whether the board has keys for them or needs a dedicated row is
left to the work.
- How are the composition and the candidate list drawn? A strip above the
keys, a replacement of the keyboard's rows, or a pop-up over them; the
layout of the shipped board is the space that decides it.
- Does the conversion commit on a word at a time, a clause at a time, or the
whole composed run? A Japanese IME works clause by clause; whether this one
is simpler is open.
- Does the kana board's own composition (how many layouts, what a key sends)
change under the conversion? The kana board's open questions still apply to
it; this one is about whether the conversion needs a different key set.

## Outcome

