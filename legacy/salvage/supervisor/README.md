# Salvaged bounded test supervisor

Source material for the future dev-only crate `hbs_testkit`. Not compiled: this
folder is outside the Cargo workspace and outside the gate.

Copied byte-for-byte from `crates/hbs_hilbench_double/tests/` at commit
`c23938e` (tag `pre-pivot`), keeping the relative layout so the `#[path]`
attributes still line up:

| File | Role |
|---|---|
| `tests/support/bounded.rs` | Test-only supervisor: re-runs one test in a child process behind a stdin ownership barrier, bounds the whole case with a fixed deadline, reaps the owned process tree, keeps the stdout/stderr tails as diagnostics |
| `tests/support/job_object.rs` | Windows Job object boundary (kernel32 FFI): create, assign, terminate, wait until the Job is empty |
| `tests/support/directory.rs` | Exclusive per-test scratch directory under `target` (used by `bounded.rs`) |
| `tests/supervisor.rs` | Regression tests of the supervisor itself: stalled worker with a live descendant, reap-deadline diagnostics |

When it moves into `hbs_testkit`, expect to adapt: the case and reap limits,
the `T048`/`T102` markers and messages, the `target` path that `directory.rs`
derives from `CARGO_MANIFEST_DIR`, and the `futures::executor::block_on`
helper (needs `futures` with the `executor` feature as a dev dependency).
