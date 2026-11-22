//! Integration tests of `hbs-sim.exe` (contract 44, host part, `docs/interfaces/hbs_sim.md`
//! sections 17 to 27). Every test that starts the host runs as a worker of
//! `hbs_testkit::supervise` and is driven by events (a reply, the end of stdin, the exit), not
//! by time.
//!
//! - `premises`: the facts the host part rests on, checked between the re-issued sessions
//!   `a_<id>` and the fixtures without the host: the requests its error replies answer and
//!   their kinds, and that every reading answer carries what the stage-2 `supply@1` declares
//!   (read with the `hbs_wire` codec).
//! - `transcripts`: the re-issued stage-1 sessions the simulator answers (`a_pass`,
//!   `a_fail_current`, `a_fail_teardown`, `a_foreign_setpoint`, `a_no_verdict`, `a_sim_faults`),
//!   request by request, byte for byte.
//! - `bundle_b`: the stage-2 sessions of contract 29 the simulator answers (`sim_streams`, the
//!   scenario sessions on `ecu_a`, `demo_fan` on `rig_a`), line by line, and that they are the
//!   same whenever credit comes (annex C 3.5.2); the first lines of `s3_cycle` written at once,
//!   read on stdout as written.
//! - `streams`: the serving of bundle B (`hbs_sim.md` 20.1, 21.2, 22 and 23): the wait for
//!   credit and the end of stdin during it, the held requests and their bound, the refusals of
//!   `device.subscribe` (a derived event reading among them), `device.mark` and
//!   `device.credit`, a split instant, the step bound of `sim.advance`, and the twin's rating
//!   refusal.
//! - `twins`: the twins of contract 24 as the host serves them: the open answer of each twin,
//!   the one channel `twin` of a type without channels, a reading's arguments, the events of the
//!   choice at time 0, the world's events taken at every change instant whoever listens, a call
//!   or an instant over the world's event bound, and the entries of `device.safe` that answer
//!   for themselves.
//! - `start`: the usage errors of sections 18 and 18.1, the failures of sections 19 and 19.1
//!   (code 2), the profile chain and the units input.
//! - `session`: the answers and refusals of sections 21 and 22.
//! - `ends`: the end of stdin, `shutdown`, lines that are not requests, a broken input
//!   (sections 20, 23 and 24).
//! - `stage_two_premises`: the type-set digest the stage-2 reference transcripts (package S2-C3
//!   row j2) cite, against the type files their runs give the simulator.
//! - `reissues`: the type-set digest the re-issued stage-1 sessions (`a_<id>`, package S2-C3
//!   row j3) cite, against the stage-2 `supply.type.toml` their runs give the simulator.
//! - `faults`: contracts 24 and 44 widened in this stage (sections 28 and 29): the test-only
//!   fault simulator placed as `hbs-sim.exe` ends with the stage stub, without its plan or with
//!   a refused argument vector it ends for that reason, the product host reads no fault plan,
//!   the end of stdin and a broken transport end alike for the safe plan, open devices with
//!   nothing to command at the end of stdin (both with the pinned answer until package S3-F1),
//!   and the names of the files beside the fault simulator.

#![expect(
    clippy::unwrap_used,
    reason = "test setup and assertions fail loudly on purpose, also in helpers outside #[test] functions"
)]

mod bundle_b;
mod ends;
mod faults;
mod premises;
mod reissues;
mod session;
mod stage_two_premises;
mod start;
mod streams;
mod support;
mod transcripts;
mod twins;
