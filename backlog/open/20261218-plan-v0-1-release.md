# Plan: The v0.1 release

## Goal

v0.1 is published as a GitHub Release and on crates.io from a `v0.1.0` tag,
after the steps below are done in order. The steps are placeholders: the
items they wait on are named once they exist, and until then a step says
what it needs, not how to get it.

## Steps

- [ ] Decide the shape of v0.1 for every open question the 0.0.x line has
      left, one item per question, before anything is cut from a tag.
- [ ] Finish the features v0.1 is announcing: the README's roadmap
      carries them, and a step here names each one once it is agreed that
      v0.1 is where it lands.
- [ ] Close the feedback and bug items that are in scope for v0.1, or
      record why they wait past it.
- [ ] Change the version to `0.1.0` in `Cargo.toml`, run `cargo publish
      --dry-run --allow-dirty` so `Cargo.lock` carries the new version, and
      commit both together.
- [ ] Tag `v0.1.0` on that commit, push the tag, and watch `release.yml`
      pass all three jobs and the GitHub Release appear with the version it
      names.
- [ ] Close this plan with an Outcome naming the commit and the release.

## Notes

- Nothing else runs a tag for the release: `release.yml` validates the tag
  against `Cargo.toml` and runs the suite again, so a tag whose commit never
  passed on push still cannot publish.
- The `Cargo.lock` rewrite is the step that bit v0.0.2: a version bump that
  does not commit `Cargo.lock` leaves the tree dirty and fails
  `validate`'s `cargo publish --dry-run`.
- If the plan grows too large, the step to cut is not the version bump; it
  is whichever feature step v0.1 can announce without.
