//! Integration tests of contract 43: the spelling table of the binding kinds, `build` on the
//! scenario test files against their plan fixtures, the cases of every kind of finding of
//! section 6 with the nodes that stay, the boundary handover of the later forms (plan W-4),
//! properties of `build` on generated files, the gate
//! `into_runnable`, and the plan fixtures of the scenarios against the hand-built scripts of
//! their test files, the type `supply@1` and the DUT profiles (every node at its line, with
//! its step, source, arguments, observation and the diagnostics of the plan); and the safe
//! declarations of contract 24 this binder does not implement yet.
//!
//! And of contract 25's skeleton: the plan texts against `render` (`plan_texts`), the stage-2
//! plan fixtures against their inputs (`stage2_fixtures`), the stage stubs, the real bodies of
//! the skeleton and the kinds (`skeleton`), and the hand table of completion against the
//! declarations it was written from (`completion_table`). And of contract 25's checks as
//! data: the check cases, the error corpus with `boot.messages`, the check profiles and the
//! stage-2 twins of the stage-1 plans (`checks`). And of package S2-C3 row j0: the tests a
//! runnable plan carries to the engine and the spellings of the kinds of preflight
//! (`selection`). And of S2-N9b: `preflight` with every kind of refusal (`preflight`). And of
//! package S2-AN: the "프로필" column of the checks and the vendor action put off to stage 3
//! (`profile_column`). And of the contract 25 widening of stage 3: the stage stubs of the form,
//! the projection, the reached pack groups and the settings and target checks, and the hand
//! values of the widening against their files, declarations and plans (`stage3`).
//!
//! The record fixtures of contract 19 are checked against the same scripts by the
//! `hbs_record` tests, so a plan and a record that disagree on a step fail one of the two.
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

#[cfg(not(feature = "fixtures"))]
compile_error!(
    "the hbs_plan tests read the scenario files through the fixture modules: run cargo with --all-features"
);

#[cfg(feature = "fixtures")]
mod cases;
#[cfg(feature = "fixtures")]
mod checks;
#[cfg(feature = "fixtures")]
mod completion_table;
#[cfg(feature = "fixtures")]
mod csv_draft;
#[cfg(feature = "fixtures")]
mod csv_external;
#[cfg(feature = "fixtures")]
mod csv_slot;
#[cfg(feature = "fixtures")]
mod declare;
#[cfg(feature = "fixtures")]
mod descriptor_contract;
#[cfg(feature = "fixtures")]
mod handover;
#[cfg(feature = "fixtures")]
mod impact;
#[cfg(feature = "fixtures")]
mod keyword_form;
#[cfg(feature = "fixtures")]
mod kind;
#[cfg(feature = "fixtures")]
mod nodes;
#[cfg(feature = "fixtures")]
mod plan_texts;
#[cfg(feature = "fixtures")]
mod preflight;
#[cfg(feature = "fixtures")]
mod profile_column;
#[cfg(feature = "fixtures")]
mod properties;
#[cfg(feature = "fixtures")]
mod runnable;
#[cfg(feature = "fixtures")]
mod safe_forms;
#[cfg(feature = "fixtures")]
mod scenario_csv;
#[cfg(feature = "fixtures")]
mod scenarios;
#[cfg(feature = "fixtures")]
mod selection;
#[cfg(feature = "fixtures")]
mod session_plan;
#[cfg(feature = "fixtures")]
mod skeleton;
#[cfg(feature = "fixtures")]
mod slot_plan;
#[cfg(feature = "fixtures")]
mod stage2_fixtures;
#[cfg(feature = "fixtures")]
mod stage3;
#[cfg(feature = "fixtures")]
mod suites;
#[cfg(feature = "fixtures")]
mod support;
