# RFC: Ship the layouts built into the binary, and drop the JSON Lines format

## Summary

The JSON Lines layout format goes away: `src/jsonl.rs`, the `layouts/`
directory, `Layout::load_from_file`, `LayoutSet::load_from_file`,
`LayoutSet::from_jsonl`, the `Error::Json` variant, the `--layout-file` /
`-l` / `TUKE_LAYOUT_FILE` option, and the `nojson` dependency. What a layout is
is decided in code instead: `src/layout.rs` builds the shipped set (`MAIN`,
`SUB`, `MIN`) with a small builder in Rust, and `LayoutSet::default()` returns
it. Nothing a layout could say is lost -- every key the default file places is
placed by the code, at the same coordinates with the same sizes, padding, and
labels.

## Motivation

The format is more surface than it earns. The layout file is not reachable: the
documentation that described how to write one has been removed and the only
file is the one shipped, so the parser, its error type, and `nojson` serve a
file that no user can author and no code can point at.

What the format cost is spread over every file it touched. `src/jsonl.rs`
walks lines and tags each with its line number; `src/layout.rs` grows a
`LayoutSetBuilder` that collects `switch_to` targets until the file ends and a
`LayoutBuilder` that carries a cursor, a default size, a default padding, and
a `keyboard_pos` from entry to entry; `src/error.rs` grows `Error::Json` and a
custom line-and-caret formatter; `tests/jsonl.rs` and roughly two hundred
lines of `tests/layout.rs` exist only to feed text through the parser, and
`examples/inspect_layout.rs` exists only to read a file back.

That the parser has to be a parser is the part to notice. Reading JSON into
the layout model forces the model to be described twice once: once as
methods that build it and once as the strings those methods accept, with a
hand-written `TryFrom` on each side of every enum. The shipped layout already
demonstrates the cost of the second description: several of the parser's rules
-- a width under 3, a `shift` on a shortcut, an unknown `switch_to`, a key code
outside tuke's fixed spellings -- can only be reached with a file, so the only
way to test them is to write one and read it back.

## Design

### What is removed

- `src/jsonl.rs` (the whole module) and `mod jsonl;` in `src/lib.rs`.
- `layouts/default.jsonl` and the `/layouts/**/*.jsonl` entry in `Cargo.toml`'s
  `include` list.
- `nojson` from `Cargo.toml`, and with it `Error::Json`, `Error::json`, the
  `format_json_error` / `format_line_around_position` helpers, and the `Json`
  arms of `Display` and `source` in `src/error.rs`.
- `LayoutSet::load_from_file`, `LayoutSet::from_jsonl`, `Layout::load_from_file`,
  and `impl TryFrom<nojson::RawJsonValue> for KeyCode` in `src/layout.rs`.
- The `--layout-file` option in `src/main.rs`, and `LayoutSet::load_from_file`'s
  only caller there; `main.rs` builds the default set.
- `tests/jsonl.rs`, `examples/inspect_layout.rs`, and the tests in
  `tests/layout.rs` that only exercise the parser (they go with the parser, not
  with the model: the tests that check what the shipped boards contain stay and
  are rewritten to read them from `LayoutSet::default()`).

### How a layout is built in code

`src/layout.rs` gains a private builder, the same one the parser drove but
with ordinary Rust methods instead of JSON entries:

```rust
pub(crate) struct LayoutBuilder {
    keys: Vec<Key>,
    next_newline_rows: usize,
    default_size: tuinix::Size,
    default_padding: usize,
    position: tuinix::Position,
    base_col: usize,
    keyboard_pos: KeyboardPos,
}

impl LayoutBuilder {
    fn key(&mut self, action: KeyAction) -> &mut Self;   // at the cursor, default size/padding
    fn sized_key(&mut self, action: KeyAction, size: tuinix::Size) -> &mut Self;
    fn blank(&mut self, cols: usize) -> &mut Self;
    fn newline(&mut self) -> &mut Self;
    fn padding(&mut self, cols: usize) -> &mut Self;     // the last key's padding
    fn keyboard_pos(&mut self, pos: KeyboardPos) -> &mut Self;
    fn default_size(&mut self, size: tuinix::Size) -> &mut Self;
    fn default_padding(&mut self, cols: usize) -> &mut Self;
    fn finish(self) -> Layout;
}
```

The cursor advances exactly as it does today: a key's region is the current
position and the size, the cursor moves to the key's top-right corner plus its
padding, and the next `newline` drops a row by the tallest key placed on it.
The arithmetic in `finish` and in `State`'s geometry is untouched, so the
coordinates the builder produces are the coordinates the file produced.

`KeyAction` and `KeyCode` stay as they are. The builder is what makes a key:
`KeyCode::Char('a')`, `KeyCode::Shift`, `KeyAction::Switch { to: "SUB" }`,
`KeyAction::Shortcut { label: "tell", text: "attini tell " }`. A send key's
`shift_code` is `code.default_shift_code()`, the same default the file's
missing `shift` member fell back to.

### The shipped set

`LayoutSet::default()` builds it, and `Layout::default()` is its first layout:

```rust
impl Default for LayoutSet {
    fn default() -> Self {
        Self::from_named(vec![
            NamedLayout { name: "MAIN".to_string(), layout: main_layout() },
            NamedLayout { name: "SUB".to_string(), layout: sub_layout() },
            NamedLayout { name: "MIN".to_string(), layout: min_layout() },
        ])
    }
}
```

`main_layout`, `sub_layout`, and `min_layout` are private functions in
`src/layout.rs`, each a sequence of builder calls in the order the default file
placed the entries. `keyboard_pos` is `{ col: 6, rows: 10 }` for all three,
as in the file; `default_size` is `{ width: 6, height: 3 }` where the file set
it, and `default_padding` is `0` for `MAIN` and `SUB`; `MIN` places one 7x3
key at the origin with no default padding to speak of.

No `switch_to` target can be wrong any more: the three names are literals in
one file, and `LayoutSet::from_named` no longer has a validation step to skip.

### The model after the change

`LayoutSet::from_named` remains public (it is what `State` tests and `render`
tests already use to build small sets). `Layout` and `LayoutSet` are built
without a parser, and `LayoutSet::default()` is the only place the shipped
boards are named. `tests/state.rs`, `tests/render.rs`, and `tests/mini_left.rs`
keep using `from_named` and `LayoutSet::default()`; the last one stops reading
`default.jsonl` from the filesystem and uses `LayoutSet::default()` directly.

## Alternatives

**Keep the file and the parser, and only remove `--layout-file`.** This leaves
`include_str!` pointing at a file the user cannot change, which is the current
situation with less reachability. It keeps `nojson` and the error formatter
for the same reason it has them now -- to report a parse error in a file nobody
authors -- and leaves the layout described twice: once as builder methods and
once as the JSON strings those methods accept. The parser would have no reason
to reject anything, since every rejection is a bug in a file that ships with
the binary; a parser with nothing to reject is a second description kept for
no reader.

**A TOML or RON layout file.** The same shape of cost as JSON Lines with a
different parser: a dependency, an error type, and a second spelling of every
enum member. The file is still one nobody can point at from the documentation,
so the format is not worth a parser of any kind until the documentation says a
user writes one.

**A `const` layout table.** `Layout` holds a `Vec<Key>` (and `LayoutSet` a
`Vec<NamedLayout>`), so a `const` table would mean changing both to slices and
`&'static str` names, and a key's region is computed from the cursor, which is
not something a `const` initializer computes without a `const fn` builder. The
builder is the same computation the parser already did, in the order the file
already wrote it, and it produces a `Layout` the rest of the crate is already
shaped for.

## Open questions

- Does anything outside the crate read `Layout::keys` or `LayoutSet::layouts`
in a way that assumes a file was read? `examples/inspect_layout.rs` did, and it
  goes with the parser; the library's own tests read them from
  `LayoutSet::default()`. Nothing in the repository relies on a path.
- Should `--layout-file` and the `Error::Json` variant be left in place as
  dead API, or removed? The design removes them; removing a public `Result`
  variant is a breaking change for a library consumer who matched on it.
  `tuke` is a binary crate at version `0.0.1` with no such consumer.

## Outcome

Accepted and implemented in the commit that closes this RFC. `src/jsonl.rs`,
`layouts/`, `tests/jsonl.rs`, and `examples/inspect_layout.rs` are gone, and
with them `Error::Json`, `--layout-file` / `-l` / `TUKE_LAYOUT_FILE`, the
`nojson` dependency, and the `/layouts/**/*.jsonl` entry in `Cargo.toml`'s
`include` list. `src/layout.rs` now holds a private `LayoutBuilder` whose
`key` / `sized_key` / `padding` / `blank` / `newline` / `keyboard_pos` calls
place `MAIN`, `SUB`, and `MIN` at the coordinates the default file placed
them at, and `LayoutSet::default()` returns those three. The parser-only
tests went with the parser; the ones that pin what the shipped boards carry
read them from `LayoutSet::default()`, and `tests/mini_left.rs` no longer
reads a path from the filesystem. `cargo test` and `cargo clippy
--all-targets` pass.

One detail of the builder differs from the RFC's sketch: `padding(cols)`
reaches back to the key just placed and widens the gap after it, rather than
being a setting the next key takes. The file's `padding` moved the cursor
past the key that wrote it, so a key's padding is the gap *it* leaves for its
successor; a key that names none keeps the layout's default.
