//! Integration tests of `hbs_testkit` (contract 47): the public surface of the supervisor,
//! `run_bounded`, `scratch_dir`, and the replay peer `hbs-peer.exe` as a real process.
//!
//! The failure paths of the supervisor itself (stall, reap limit, failing worker, zero tests)
//! need its internal case runner and are unit tests in `src/supervisor.rs`.

#![expect(
    clippy::unwrap_used,
    reason = "test setup and assertions fail loudly on purpose, also in helpers outside #[test] functions"
)]

mod cases;
