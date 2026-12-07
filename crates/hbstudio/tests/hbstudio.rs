//! Integration tests of `hbstudio` (contract 49; S2-CG plan 1.2, 7.4;
//! `docs/interfaces/hbstudio.md` 49.16).
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`:
//! a second `.rs` file directly under `tests\` would be a second target.
//!
//! - `support`: the windowless harness over the public API (scratch app folders and the
//!   project of contract 27, the assembly in a test app, a driver for any of its windows, an
//!   event recorder, readers for the specification documents), with its own tests.
//! - `fixture`: the copy tests and the evidence tests of plan G-3 for the fixtures of
//!   `hbstudio::fixtures`, and the properties of the explorer rows fixture.
//! - `surface`: one test per thing contract row c1 delivers working (the inputs, the notice
//!   log, the status lines, the words of failures, the facts two crates share) and the probe
//!   of plan 9 check 3.
//! - `start`, `finder`: the case list of `hbstudio.md` 49.16, written by package S2-G7.
//! - `scenario`: package S2-G10 writes the joined run of part 2 here.
//! - `lang`: the screen text of package S7-LANG2's table in both languages, through the
//!   assembly.
//!
//! A wave package writes only its own modules (plan 10.2).

// Assertions and harness setup may panic in test code (LN-3).
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[cfg(not(feature = "fixtures"))]
compile_error!("the hbstudio tests use hbstudio::fixtures: run cargo with --all-features");

// Package AIC-A (fix round 1): a new file an AI operation proposes, through the review.
mod aic_a;
// Package AIC-F: the facts of the AI operations are the screen's (contract 59).
mod aic_f;
// Package AIC-P: the AI operations go the person's way (contract 59).
mod aic_p;
// Package AIC-STALE: a new file's row goes stale with what its analysis reads.
mod aic_stale;
mod bb_fg;
// Package CSVD-G: the CSV draft import in the app (ADR 0056).
mod csvd_g;
// Package FU-GB: the assembly's commands bound to the shell's keys.
mod fu_gb;
// Package FU-RUN2: the run panel is given the monitor's registry.
mod fu_run2;
mod fx_ai;
mod fx_ai2;
mod fx_ask2;

mod finder;
mod fixture;
mod flow;
mod fx_res;
mod fx_ui2;
mod fx_ui2b;
mod fx_ui2c;
mod fx_ui2d;
mod fx_ui2e;
mod fx_ui3;
mod lang;

mod fx_prj;

mod fx_mon;
mod run;
mod scenario;

mod fx_wiz;
mod stage3;
mod stage4;
mod start;
mod support;
mod surface;

mod fx_newprj;

mod fx_auth;
mod fx_brk;
mod fx_lane;
mod fx_meas;
mod fx_simmon;

mod fx_replay;
// Package UXR-WORK: the workbench (ADR 0071 decision 5).
mod fx_ui1;
mod fx_ui1b;
mod uxr_work;
// Package KEY-G1: the keys of contract change KEY-C.
mod key_g1;
// Package KEY-G2: the key editor of the settings window.
mod key_g2;
// Package KEY-G3: the editor's, the find bar's and the menu's keys from the effective table.
mod key_g3;

mod fx_safe;
mod fx_start;
// Package SUITE-G: a run suite chosen in the run settings runs as `hbs run --suite` does.
mod stage6;
mod suite_g;

mod fx_live;
mod test_formats;

// Package UI-CORNER: the main window paints square boxes but the dirty mark (ADR 0046); package
// TGL-SOFT: the settings window's toggle switch is slightly rounded (ADR 0050).
mod ui_corner;
mod uix;
// Package WIN-CORNER: every window opens through the one place that squares its outer corners
// (ADR 0049).
mod win_corner;

// Package UXR-RUN: the run entries, the results after a run, the toolbar facts (ADR 0071).
mod uxr_run;
mod uxr_test;
// Package UXR-NAV: the navigation of `ux.md` 4.9 (ADR 0071 decision 3).
mod uxr_nav;
// Package UXR-FIN2: the run head drawn during the shell's update, the tab switcher, the rest of
// wave 2.
mod uxr_fin2;
// Package UXR-W3K: the open record walk (ADR 0072 group K) and the explorer's and the run
// markers' judgment as a value.
mod uxr_w3k;
// Package UXR-T1: the rows of a halt's cause and names.
mod uxr_t1;
// Package UXR-T2: the bench page's [Add device…], the permit list's reasons, the review's focus.
mod uxr_t2;
// Package UXR-W3N: the review's and the conversation's flow of wave 3 (ADR 0072, group N).
mod uxr_w3n;
// Package UXR-W3H: the bench setup wizard through the assembly (ADR 0072 decision 1).
mod uxr_w3h;
// Package UXR-W3I: this PC's unattended permits and a person's revoke (ADR 0072 decision 1).
mod uxr_w3i;
// Package UXR-W3O: the pack manager's allow flow, changed files and conformance test (ADR 0072
// decision 4).
mod uxr_w3o;
