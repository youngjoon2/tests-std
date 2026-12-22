//! Integration tests of `hbs_cli` (contract 21, command-line part, and the `fmt` section of
//! contract 50): the command line, the executable, the loading of a run's inputs, the
//! scenarios of plan 1.3 run with the real simulator and with the replay peer, the results of
//! runs without a simulator, the install layout, the host limits, the exit code of an error,
//! the confinement of the link, `hbs fmt`, `hbs check` and `hbs plan` with the acceptance of
//! annex A 5, the header `hbs run` writes for every reference run of stage 2 (without a
//! simulator), the digest file of the stage-2 reference runs (`fixtures/s2/digests/runs.txt`,
//! package S2-C3 row j3) against the files each run reads, and the stage-2 reference runs through
//! `hbs.exe` with the host that takes streams (contract 29f).
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target. The one exception is
//! `ahead`: there is no folder `tests/ahead/`. It is `pack_commands/ahead.rs`, and its modules
//! are files of other folders: `ahead::calc` is `calc/product.rs`, `ahead::conformance` is
//! `bench_run/interactive/conformance.rs`, `ahead::fx_conf` is `fx_conf/mod.rs`, and
//! `ahead::external`, `ahead::rsp` and `ahead::shipped` are in `pack_commands/`.

#![expect(
    clippy::unwrap_used,
    reason = "test setup and assertions fail loudly on purpose, also in helpers outside #[test] functions"
)]

// The cases that run alone. No module may come before it by name: libtest starts the tests in the
// order of their names, and the alone cases wait for every case already running.
#[path = "pack_commands/ahead.rs"]
mod ahead;

mod aic_cli;
mod app_data;
mod args;
mod bb3_fn;
mod bb_fn;
mod fx_cli2;

mod bench_run;
mod binary;
mod calc;
mod check;
mod conformance_data;
mod control;
mod demo_v2;
mod exit;

mod fx_ask1;
mod fx_ask2;

mod fx_meas;

mod fx_gen;
mod fx_prof;

mod fx_eng3;
mod fx_simcmd;
mod fx_std7;
mod fx_twin;

mod fx_simmon;
mod fx_start;

mod fx_live;

mod convert;
mod export;
mod fmt;
mod fx_cli;
mod fx_cli5;

mod fx_bench;

mod fx_end;
mod fx_eng4;
mod fx_pause;
mod fx_stop;
mod gate;
mod headers;
mod install;
mod lang_ko;
mod language_sources;
mod lb_n;
mod limits;
mod link;
mod load;
mod machine_host;
mod p3_agg;
mod p3_ses;
mod pack_commands;
mod python_tests;
mod results;
mod run_digests;
mod scenarios;
mod slot_run;
mod stage_options;
mod streams;
mod suites;
mod support;
mod surface;
