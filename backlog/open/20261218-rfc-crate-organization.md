
### The binary

- Built-in layouts only. The binary carries `MAIN`, `SUB`, `MIN` and
  nothing of the builder; a user who wants another board writes a crate of
  their own that depends on `tuke` and names a `LayoutSet` of their
  building.
- A `tuke` command (`tuke --layout` or a subcommand; the exact interface
  is open) selects which built-in layout a session starts with. It offers
  the boards the binary already has and is the working example of how a
  custom binary would use the library.
- No layout file, no separator format, no parser. The `tuke` command
  reads and writes the same `LayoutSet` the library exposes, which is
  always code.
- The binary stays a thin I/O edge around `State`; nothing in it is
  customisable beyond the command line above.

### What this settles and what it leaves

The split is about where the line between library and binary is drawn,
not about a particular API. The names of the builder methods, whether the
switch-target check is a constructor or a separate validation pass, and
the shape of the `tuke` command are left to the work that implements this
RFC, once the shape has been agreed.

## Alternatives

**Bring back a layout file format.** A format is another thing to keep in
sync with the code, and the JSON Lines version was dropped for exactly
that reason. A custom layout written in Rust can call the same builder the
built-in boards call, so it is checked by the type system and needs no
parser. A file format would only help users who do not want to write
Rust; nobody has asked for that, and the binary is not meant to be
customised.

**Put the builder behind a feature of the binary, not the library.** Then
a custom layout would still need a fork of the binary, and "embed tuke in
another TUI" would have no entry point at all. A feature that changes a
binary does not make the binary reusable.

**Make every layout a separate crate that publishes into a registry.**
This is the long way round: it turns custom layouts into a distribution
problem before there is a way to make even one. The library is the
reusable part; how users share their layouts is not this RFC's question.

## Open questions

- Is the `tuke` command a subcommand (`tuke layout ...`) or a flag
  (`tuke --layout MAIN`)? The command's job -- selecting which built-in
  board a session starts with -- is settled; the interface is not.
- Does "embed tuke" mean the caller supplies its own `Event` loop, or that
  the library offers a driver for the common case? Today the binary's
  `app.rs` owns that loop and is not in the library. This RFC leaves the
  driver in the binary; whether a library-side driver is wanted is a
  separate question.
- Should the built-in boards (`MAIN`, `SUB`, `MIN`) stay in the library
  proper, or move into a module that a user can omit? They are the ones
  the binary shows and the ones that make the default set; keeping them in
  the library is the simpler split, and whether omitting them is worth it
  is the question.
- Does the switch-target check also apply to the built-in set, or only to
  custom sets? The built-in board's targets are guaranteed by
  construction, so a check there would never fire.
