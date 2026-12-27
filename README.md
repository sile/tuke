tuke
====

[![Crates.io](https://img.shields.io/crates/v/tuke.svg)](https://crates.io/crates/tuke)
[![Documentation](https://docs.rs/tuke/badge.svg)](https://docs.rs/tuke)
[![Actions Status](https://github.com/sile/tuke/workflows/CI/badge.svg)](https://github.com/sile/tuke/actions)
![License](https://img.shields.io/crates/l/tuke)

A TUI software keyboard that drives a child process in a PTY.

tuke runs a program in the whole terminal and floats a mouse-driven keyboard
over it. Clicking a key sends that key to the program, so a shell, an editor,
or anything else that reads a terminal can be driven without a hardware
keyboard.

Installation
------------

```console
$ cargo install tuke
$ tuke --help
```

Or run it from the source tree:

```console
$ cargo run
```

Basic usage
-----------

```console
$ tuke
```

That runs `$SHELL -l`. Pass `--command` to run something else:

```console
$ tuke --command 'vim'
```

The session ends when the child exits; tuke reserves no key of its own, so
there is no quit key to learn.

Features
--------

- One child process in a PTY, driven directly (no tmux required)
- A software keyboard that turns mouse clicks into key presses
- The child's own mouse reporting works as it would without tuke: only clicks
  on the keyboard are the keyboard's, and the wheel always goes to the child
- Keys that switch between layouts, and shortcut keys that type a configured
  string
- Host keys and pastes are forwarded to the child untouched
- No scrollback: only the live screen is kept, so a chatty child cannot grow
  tuke's memory

Layouts
-------

A board is a set of keys placed at absolute coordinates. One board is shipped,
split over three layouts that switch between each other:

| Layout | Size | Notes |
| --- | --- | --- |
| `MAIN` | 48 cols | The everyday one-handed board, shown at startup |
| `SUB` | 48 cols | The keys `MAIN` gives up to stay compact (digits, Esc, symbols) |
| `MIN` | 7 cols | A one-key board that puts `MAIN` back |

`S-` and `C-` latch: a tap arms a modifier for the next key, a second tap
holds it until tapped again. While `S-` is armed the board draws the shifted
letters, so the key says what the next press will type.

A shortcut key types a whole string instead of sending one code, and carries
no Enter: the user reads the line back and decides what happens next.

The keyboard floats over the terminal, pinned a number of columns in from the
left edge and rows up from the bottom, so one hand can reach it.
