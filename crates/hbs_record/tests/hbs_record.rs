//! Integration tests of contract 19 (pure part): the closed spelling tables, the exit code,
//! the fold (every scenario record, every cut of one, each error of the description
//! document's section 6.1, the verdict rules of section 6.3 on hand-built records, and
//! property tests over any lines and over well-formed records), the byte properties of the
//! reference records, of `variants.lines`, of the digest file and of the hashed texts, and the
//! agreement of the hand-written forms of each scenario with each other: the typed events
//! against the test files (steps), against the digests other units own, and against the
//! result fixtures; the builders of the stage-2 contracts; the fold of the lines of contract
//! 29c (record part B, S2-N11); and the values of a line and the header members contract 29c
//! added in package S2-C3; the stage-2 reference record of `demo_fan_limit` and the record
//! variants of part B (S2-C3 row j1); the other seven stage-2 reference records, the attachment
//! of `s3_cycle`, their result fixtures and their fold (row j1, second run; S2-N11); the
//! record forms of row j0 (identity, regions, groups, refused reads, the refusals of
//! preflight, a safe plan that sends nothing); the lines of a person's stop of record version
//! 2 and their fold (FX-STOP); the `not_run` line of every other end of a run and the `let`
//! lines of a code command's output and of a copied name (FX-ENG4); the line of version 3 that says
//! the run's end without a line of its own and its fold (FX-END); the judging lines an end cut
//! and the line of a later end (FX-ENG5); the judging lines a lost port cut, from record version 3
//! (FX-PORT); the line report of the judging and measurement lines (FX-MEAS); the session,
//! artifact and secret lines of record version 7 and their fold (P3-N3R).
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

#[cfg(not(feature = "fixtures"))]
compile_error!(
    "the hbs_record tests read the reference records through hbs_record::fixtures: run cargo with --all-features"
);

#[cfg(feature = "fixtures")]
mod builders;
#[cfg(feature = "fixtures")]
mod computed;
#[cfg(feature = "fixtures")]
mod cut_lines;
#[cfg(feature = "fixtures")]
mod ends;
#[cfg(feature = "fixtures")]
mod exit;
mod export;
#[cfg(feature = "fixtures")]
mod files;
#[cfg(feature = "fixtures")]
mod fold;
#[cfg(feature = "fixtures")]
mod group_evidence;
#[cfg(feature = "fixtures")]
mod incremental;
#[cfg(feature = "fixtures")]
mod line_values;
#[cfg(feature = "fixtures")]
mod lines;
#[cfg(feature = "fixtures")]
mod part_b;
#[cfg(feature = "fixtures")]
mod properties;
#[cfg(feature = "fixtures")]
mod record_answers;
#[cfg(feature = "fixtures")]
mod results;
#[cfg(feature = "fixtures")]
mod run_end;
#[cfg(feature = "fixtures")]
mod sessions;
#[cfg(feature = "fixtures")]
mod slots;
#[cfg(feature = "fixtures")]
mod spelling;
#[cfg(feature = "fixtures")]
mod stage_three;
#[cfg(feature = "fixtures")]
mod stage_three_fixtures;
#[cfg(feature = "fixtures")]
mod stage_two_records;
#[cfg(feature = "fixtures")]
mod stage_two_runs;
#[cfg(feature = "fixtures")]
mod steps;
#[cfg(feature = "fixtures")]
mod stop;
#[cfg(feature = "fixtures")]
mod suites;
#[cfg(feature = "fixtures")]
mod support;
#[cfg(feature = "fixtures")]
mod verdicts;
