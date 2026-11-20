//! Integration tests of `hbs-sim.exe` (contract 44, host part, `docs/interfaces/hbs_sim.md`
//! sections 17 to 27). Every test that starts the host runs as a worker of
//! `hbs_testkit::supervise` and is driven by events (a reply, the end of stdin, the exit), not
//! by time.
//!
//! - `premises`: the facts the host part rests on, checked between the reference transcripts
//!   and the fixtures without the host: the registry digest the simulator cites, the requests
//!   its error replies answer and their kinds, and that every reading answer carries what
//!   `supply_v1()` declares (read with the `hbs_wire` codec).
//! - `transcripts`: the six sessions the simulator answers, request by request, byte for byte.
//! - `start`: the usage errors of section 18 and the failures of section 19 (code 2).
//! - `session`: the answers and refusals of sections 21 and 22.
//! - `ends`: the end of stdin, `shutdown`, lines that are not requests, a broken input
//!   (sections 20, 23 and 24).
//! - `stage_two_premises`: the type-set digest the stage-2 reference transcripts (package S2-C3
//!   row j2) cite, against the type files their runs give the simulator.
//! - `reissues`: the type-set digest the re-issued stage-1 sessions (`a_<id>`, package S2-C3
//!   row j3) cite, against the stage-2 `supply.type.toml` their runs give the simulator.

#![expect(
    clippy::unwrap_used,
    reason = "test setup and assertions fail loudly on purpose, also in helpers outside #[test] functions"
)]

mod ends;
mod premises;
mod reissues;
mod session;
mod stage_two_premises;
mod start;
mod support;
mod transcripts;
