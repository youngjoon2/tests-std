# legacy

Pre-pivot code and documents, kept only as salvage source material for the
redesign.

- This folder is outside the Cargo workspace (`exclude = ["legacy"]` in the
  root `Cargo.toml`) and outside the gate. Nothing here is built, tested or
  checked, and nothing outside this folder may refer into it.
- Take what the migration plan names (by copying or `git mv`), then rewrite it
  to the new rules. Do not build on it in place.
- `crates/` holds the old crates, `docs/` the old documents, `salvage/` files
  copied out of deleted crates (see the README in each subfolder).
- The whole folder is deleted in the last migration stage.
- The repository state before the move is tag `pre-pivot`.
