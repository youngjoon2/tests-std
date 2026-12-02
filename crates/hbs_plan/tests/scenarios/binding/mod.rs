//! The binding of contract 25 (implementation package S2-N9a): `build` and `build_run` on the
//! stage-2 scenarios against their plan fixtures and plan texts, the expansion of groups and
//! its map, values, the class rules of design 6.6, `duts` and `needs`, runs of several files,
//! the import closure, completion against `fixtures::completion_cases()`, the flag of an
//! unconfirmed stimulus, and properties of `build` on generated files of the full grammar. And
//! the static checks of S2-N9b beyond the check cases (`checks`).
//!
//! A module of `scenarios`, so that the crate keeps its one integration test target and the
//! module lines of `tests/hbs_plan.rs` stay as the contract rows left them.

mod calc;
mod calc_g;
mod checks;
mod classes;
mod closure;
mod completion;
mod duts;
mod expansion;
mod fx_ask1;
mod fx_ask2;
mod fx_clean;
mod fx_eng2;
mod fx_eng3;
mod fx_gen;
mod fx_gen2;
mod fx_gen_w2;
mod fx_meas;
mod fx_plan;
mod properties;
mod runs;
mod scenarios;
mod stimulus;
mod support;
mod values;
