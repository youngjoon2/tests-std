//! Integration tests of `hbs-sim.exe` (contract 44, host part, `docs/interfaces/hbs_sim.md`
//! sections 17 to 27).
//!
//! - `premises`: the facts the host part rests on, checked between hand-made forms before the
//!   host has a body: the registry digest the simulator cites and the requests its error
//!   replies answer, against the six transcripts the real simulator answers. No member of a
//!   body is read by name here; the field names live only in `hbs_wire`.
//! - `skeleton`: the skeleton binary refuses to start before it serves. The implementation
//!   package replaces it with the transcript tests of section 26.

#![expect(
    clippy::unwrap_used,
    reason = "test setup and assertions fail loudly on purpose, also in helpers outside #[test] functions"
)]

mod premises;
mod skeleton;
mod support;
