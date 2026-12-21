# Plan: Move to termnix 0.5 and watch the child's exit through `exit_source`

## Goal

`Cargo.toml` and `Cargo.lock` name `termnix` 0.5, and `src/app.rs`'s poll loop
registers `Session::exit_source()` alongside `Session::fd()`, waking on the
child's exit rather than only when the PTY becomes readable or the child is
polled; `cargo test` and `cargo clippy --all-targets` pass on the new version.

## Steps

- [ ] Raise `termnix` in `Cargo.toml` to `0.5` and update `Cargo.lock`, then
      build and fix what the version difference breaks so that
      `cargo test` passes and `cargo clippy --all-targets` is clean.
- [ ] Add the `exit_source()` fd to `src/app.rs`'s poll set as its own
      `pollfd` entry, and let the loop's timeout account for the two cases the
      termnix docs describe: a bounded timeout while the child is not reaped
      and there is no exit fd (the platform has no pidfd, or the session is
      closing), and the existing `ESCAPE_TIMEOUT` while a lone `ESC` is held.
      The loop still runs `try_wait()` on the next turn after the exit fd
      wakes it, so `exit` is set only by `pump_session` as it is now.
- [ ] Add a test or a manual check for the exit wake-up: a child that exits
      while the PTY is still readable should not leave the loop waiting on a
      timeout, and the last output is still painted before the loop ends.

## Notes

- `termnix` 0.5.4 is the version that has `exit_source()`; its docs say the
  fd is a `pidfd` on Linux 5.3 and later, that it is absent on macOS, on older
  kernels, and while the session is `Closing`, and that the caller must not
  close it or keep it in the poll set once `exit_source()` returns `None`.
- `termnix` 0.5.4 declares `rust-version = "1.98"`; the toolchain here and in
  CI needs to meet it before the bump can build.
- `src/app.rs` today has three `pollfd`s (resize signal, host input, PTY) and
  a single timeout that is `ESCAPE_TIMEOUT` or `-1`. The exit fd is the fourth,
  and the bounded-timeout case is what the app now has no timeout for while
  waiting.
- If the version bump turns out to change more of `termnix`'s API than the
  poll loop, the step to split out first is the plain bump with the fix-ups,
  so `exit_source` lands on a tree that already builds on 0.5.

## Outcome

