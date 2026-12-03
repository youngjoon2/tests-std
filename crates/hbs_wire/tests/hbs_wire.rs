//! Integration tests of contract 18 (`hbs_wire.md` 13): the frozen surface (a pin), the byte
//! properties of the reference transcripts and of `variants.lines` and the member tables they
//! are written in, the agreement of each transcript with the reference record of the same
//! scenario (`hbs_record::fixtures`), and the codec held against all of them: every body and
//! every record line decoded and written back to the same bytes, the reading rules of section
//! 5 case by case, the value rules of section 4 branch by branch, the masks, generated values
//! written and read back. Then what contracts 29b and 29c added and S2-N12 wrote (`hbs_wire.md`
//! 22): the bodies of bundle B, the member `as` in the three places that hold values, the
//! `data` and `ratings` conversions, a record's unit table and the values kept as written, the
//! record lines and members of part B with the header members of package S2-C3, the record
//! forms and the simulator's units input of package S2-C3 row j0; the stage-2 reference
//! transcripts of bundle B and their message variants (package S2-C3 row j2) and the stage-2
//! reference records with their typed forms (row j1), each read and written back by the codec;
//! the nine stage-1 scenarios re-issued under the stage-2 loader and pack (`a_<id>`, row j3)
//! against the stage-1 references, and the digest file `fixtures/s2/digests/runs.txt` against
//! every record and session that cites it. Last, the host's reading of a `device.event` with
//! each item's text as received (package S2-RF-N). And the record lines of version 2: a
//! person's stop and the tests it left unrun (FX-STOP), the tests any other end left unrun, and the
//! `let` of a code command's output and of a copied name (FX-ENG4). And the line of version 3 that
//! says the run's end without a line of its own, with the hand record of a "make safe" (FX-END);
//! the member of version 3 that says what an input's path is (FX-CLI5); the judging lines an end
//! cut and the line of a later end, with their hand records (FX-ENG5); the judging lines a lost port
//! cut, with the hand records of version 3 of `sim_lost`, `a_sim_lost` and `stream_faults`
//! (FX-PORT). And the person lines of version 4, with the hand record of a run without an
//! operator (FX-ASK1). And the codecs of the AI operation channel against its hand references
//! (contract 59, package AIC-W): the ticket, the pipe lines both ways, the MCP tool list, calls
//! and results, the facts of the performed operations, and the line bound. And who started a run
//! (contract 59, 8, package AIC-R): the start's `requested_by` and the header's `started_by`,
//! with the hand references `agent-start.transcript` and `agent-started.run.jsonl`. And the
//! words of the codec's fault in both languages beside its English `Display` (package FU-LANG).
//! And package LB-N's share of record version 5 and of the engine control (contract change P2-C,
//! ADR 0057): the header of a bench run with both bench layers and each value's layer, the bench
//! input's local layer, its evidence and its refusal. And package ENG-LATE's share of record
//! version 5: the `connection` lines of the ladder's late results. And contract change P3-C2's hand
//! bytes (bundle E, record version 7, the redaction cases) against the rules they were written from.
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

mod arming_checks;
mod bench_layer_header;
mod bodies;
mod bundle_b;
mod bundle_c;
mod bundle_e;
mod codec_c;
mod computed_lines;
mod control;
mod cut_lines;
mod end_lines;
mod fault_words;
mod generated;
mod knowledge;
mod late_lines;
mod line_values;
mod lines;
mod masks;
mod operate;
mod path_kinds;
mod person_lines;
mod pin;
mod port_lines;
mod reading;
mod received_events;
mod record7;
mod record_answers;
mod records;
mod reissues;
mod run_end_lines;
mod secret_cases;
mod shapes;
mod slot_lines;
mod stage_three_lines;
mod stage_three_record;
mod stage_three_transcripts;
mod stage_two_lines;
mod stage_two_transcripts;
mod started_by;
mod stop_lines;
mod suite_lines;
mod support;
mod transcripts;
mod values;
mod variants;
mod widened;

mod command;
