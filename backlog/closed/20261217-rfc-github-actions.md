# RFC: Add GitHub Actions for CI and release

## Summary

The repository is mirrored to GitHub, and every change to it gets a CI workflow
that checks, tests, lints, formats, and documents the crate, and a release
workflow that a `v*` tag drives: validate the tag against `Cargo.toml`, run the
suite again, publish to crates.io, and only then create the GitHub Release. The
workflows follow the ones `tumu` and `tuinix` already carry, adapted to what
tuke is: a binary and a library with integration tests that need no PTY.

## Motivation

Nothing runs anything today. A change can break compilation, a test, the
format, clippy, or the docs and the only thing that notices is whoever
remembers to run the suite. A tag pushed for a release can advertise one
version while `Cargo.toml` still says another, and a commit that never passed
the suite can still be published and get a Release next to it.

The sibling repositories settled what that check looks like. `tumu` has
`.github/workflows/ci.yml` and `release.yml`, and `tuinix` has the same pair
newer; both guard a release tag against the manifest version and re-run the
suite in the release workflow so a tag cannot publish a commit that failed on
push. `tumu` also carries an MSRV job, but `tumu` is a library crate, and a
library is held to a toolchain because other people compile it on theirs;
`tuke` is primarily a binary, installed from crates.io or run from the
source, and nobody builds it against a toolchain of their choosing. tuke has
no `.github`, so none of that applies to it.

## Design

### `ci.yml`

Three jobs, run on `push` and on pull requests:

- `check` -- `rustup update stable`, `rustup default stable`, `cargo check
  --all-targets`.
- `test` -- `cargo test --all-targets` and `cargo test --doc`.
- `lints` -- `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D
  warnings`, and `cargo doc --no-deps` with `RUSTDOCFLAGS=-D warnings`.

There is no `msrv` job. `tumu` has one because `tumu` is a library; `tuke`
ships a binary and has no `rust-version` in `Cargo.toml`, so there is nothing
to read and nobody outside the crate to hold to it. If tuke ever decides to
hold itself to a toolchain, that becomes a new item.

The `test` job is the part tuke does not share with `tumu`. tumu's comment on
that job says the e2e tests spawn a real PTY and drive the binary. tuke's
tests do not: `tests/` is five integration tests over the library's Sans I/O
surface and the binary has no spawn-the-binary test (the only PTY in the crate
is `termnix::Session` inside `app.rs`, compiled into the binary, not the
library). So the job runs `cargo test --all-targets` and `cargo test --doc`
with no comment explaining the terminal, and no `--doc` step is skipped.

### `release.yml`

Triggered by `on: push: tags: ['v*']`, with three jobs chained by `needs`:

1. `validate` -- run the same fmt, clippy, clippy-doc, `cargo test
   --all-targets`, `cargo test --doc`, and `cargo doc --no-deps` steps as
   CI. The tag guard reads the version with `cargo metadata --format-version=1
   --no-deps | jq -r '.packages[] | select(.name == "tuke") | .version'` and
   exits non-zero when `GITHUB_REF_NAME` without its leading `v` differs.
   Then `cargo publish --dry-run` as a packaging smoke test.
2. `publish` -- `crates-io-auth-action` with `id-token: write`, then
   `cargo publish` with `CARGO_REGISTRY_TOKEN` set from that action. It
   depends on `validate`.
3. `github-release` -- `gh release create ${{ github.ref_name }} --title
   "${{ github.ref_name }}" --generate-notes`. It depends on `publish`, so a
   failed publish never leaves a Release naming a version that is not on
   crates.io.

### Pinning and permissions

Actions are pinned by commit SHA with the tag in a comment, the form `tumu`
uses: `actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1`,
`rust-lang/crates-io-auth-action@c6f97d42243bad5fab37ca0427f495c86d5b1a18 #
v1.0.5`. `validate` is read-only; `publish` asks for `id-token: write` only;
`github-release` asks for `contents: write` only.

## Alternatives

**Copy `tuinix`'s workflows verbatim, including its MSRV job.** tuinix's job
is `rustup toolchain install 1.97` hard-coded, while its README and Cargo.toml
already say 1.97 in more than one place. Beyond the hard-coded literal, tuke
is a binary crate and has no `rust-version` key, so there is nothing for the
job to read and no toolchain to hold it to. An MSRV job here would be a job
whose only input is a number nobody else in the crate needs.

**Add an MSRV job that reads `Cargo.toml`.** `tumu` reads `rust-version` with
`cargo metadata`, so the job stays in step with the manifest. That keeps the
job honest, but it does not give tuke a reason to have an MSRV; tumu has one
because a library is compiled by its consumers. For a binary, a toolchain
floor is a decision that can be taken when there is a consumer to protect.

**Run the release workflow on `cargo publish` directly from the local
machine.** Then CI and the release can disagree for the same reason the tag
guard exists: the commit that is published is one nobody checked. `validate`
re-runs the suite in the same workflow that publishes, so the tag's commit is
what passed, not what passed some earlier push.

## Open questions

- `tumu` runs CI on `push` only, `tuinix` on `push` only; this design adds
  `pull_request`. Is a fork PR a thing this repository will see, and does the
  maintainer want the extra runs if it is not? Remove the trigger if not.
- Does anything else consume tuke's `.github` paths, such as a badge in the
  README pointing at `actions/workflows/ci.yml`? If so, the README needs the
  badge with the workflow names settled above.

## Outcome

Accepted and implemented. `.github/workflows/ci.yml` carries the `check`,
`test`, and `lints` jobs and is triggered by `push` and `pull_request`;
`.github/workflows/release.yml` carries the `validate`, `publish`, and
`github-release` jobs chained by `needs` and triggered by a `v*` tag. No
`msrv` job: tuke ships a binary and has no `rust-version` in `Cargo.toml`, so
there is nothing to read and nobody outside the crate to hold to it. The
workflows do not mention `backlog/`.
