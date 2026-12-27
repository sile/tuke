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

One board is shipped, split over three layouts that switch between each other
with the `SUB` and `MIN` keys. `MAIN` is shown at startup:

```
┌───────┐ ┌────┐┌────┐┌────┐┌────┐┌────┐┌────┐
│  Tab  │ │ "  ││ .  ││ /  ││ ?  ││ -  ││ ,  │
└───────┘ └────┘└────┘└────┘└────┘└────┘└────┘
┌────┐┌────┐┌────┐┌────┐┌────┐┌────┐    ┌────┐
│ i  ││ o  ││ p  ││ k  ││ l  ││ m  │    │ S- │
└────┘└────┘└────┘└────┘└────┘└────┘    └────┘
┌────┐┌────┐┌────┐┌────┐┌────┐┌────┐┌────┐
│ q  ││ w  ││ e  ││ r  ││ t  ││ y  ││ u  │
└────┘└────┘└────┘└────┘└────┘└────┘└────┘
┌────┐┌────┐┌────┐┌────┐┌────┐┌────┐┌────┐
│ a  ││ s  ││ d  ││ f  ││ g  ││ h  ││ j  │
└────┘└────┘└────┘└────┘└────┘└────┘└────┘
┌───────┐ ┌────┐┌────┐┌────┐┌────┐┌────┐┌────┐
│  C-   │ │ z  ││ x  ││ c  ││ v  ││ b  ││ n  │
└───────┘ └────┘└────┘└────┘└────┘└────┘└────┘
    ┌───────┐ ┌─────────────────┐ ┌───────┐
    │BSpace │ │                 │ │ Enter │
    └───────┘ └─────────────────┘ └───────┘
┌─────┐ ┌─────┐            ┌───────┐ ┌───────┐
│ SUB │ │ MIN │            │ tell  │ │approve│
└─────┘ └─────┘            └───────┘ └───────┘
```

`SUB` holds the keys `MAIN` gives up to stay compact: digits, Esc, and the
symbols.

```
┌───────┐ ┌────┐┌────┐┌────┐┌────┐┌────┐
│  Esc  │ │ 1  ││ 2  ││ 3  ││ 4  ││ 5  │
└───────┘ └────┘└────┘└────┘└────┘└────┘
          ┌────┐┌────┐┌────┐┌────┐┌────┐
          │ 6  ││ 7  ││ 8  ││ 9  ││ 0  │
          └────┘└────┘└────┘└────┘└────┘
┌────┐┌────┐┌────┐┌────┐┌────┐┌────┐┌────┐┌────┐┌────┐
│ (  ││ )  ││ _  ││ ~  ││ [  ││ ]  ││ {  ││ }  ││ @  │
└────┘└────┘└────┘└────┘└────┘└────┘└────┘└────┘└────┘
┌────┐┌────┐┌────┐┌────┐┌────┐┌────┐┌────┐┌────┐┌────┐
│ <  ││ >  ││ +  ││ =  ││ :  ││ ;  ││ *  ││ &  ││ ^  │
└────┘└────┘└────┘└────┘└────┘└────┘└────┘└────┘└────┘
┌────┐┌────┐┌────┐┌────┐┌────┐┌────┐┌────┐┌────┐
│ #  ││ !  ││ |  ││ %  ││ $  ││ `  ││ '  ││ \  │
└────┘└────┘└────┘└────┘└────┘└────┘└────┘└────┘
┌─────┐ ┌─────┐
│MAIN │ │ MIN │
└─────┘ └─────┘
```

`MIN` is one key that puts `MAIN` back:

```
┌─────┐
│MAIN │
└─────┘
```

`S-` and `C-` latch: a tap arms a modifier for the next key, a second tap
holds it until tapped again. While `S-` is armed the board draws the shifted
letters, so the key says what the next press will type.

The `tell` and `approve` keys are shortcuts: a press types their whole string
instead of sending one key, and carries no Enter, so the user reads the line
back and decides what happens next.

The keyboard floats over the terminal, pinned a number of columns in from the
left edge and rows up from the bottom, so one hand can reach it.
