//! Package FX-UI1 (judgment 96, wave 1): the failure modes of the authoring screens that the
//! full review FR found, each reproduced through the assembly, windowless.
//!
//! - `keys`: the safety key passes the composing protection (FR-UXA-1).
//! - `close`: an edit made while the UI state is written keeps the window (FR-ALL-03); a new
//!   document never saved is no path of the session (FR-UXA-37).
//! - `folders`: another folder clears the DUT, bench and target choices (FR-UXA-3).
//! - `selection`: the visible document is the shared selection's (FR-UXA-4); the steps view
//!   keeps its line after an edit (FR-UXA-5, D-13).
//! - `armed`: DUT profiles and bench files are read-only while the bench is armed, in every
//!   view and for the save key (FR-UXA-2).
//! - `layout`: a refused layout leaves the welcome panel usable (FR-UXA-15, D-15).
//! - `author`: the structure editor's Tab order, its earlier choices, the field an error
//!   returns to, its language and the focus after it closes (FR-UXA-6, 7, 8, 10).
//! - `files`: a CSV tab reads its file again when it comes back (FR-UXA-13); a TOML syntax
//!   error shows its place (FR-UXA-12); the example is not made under a bench connection that
//!   began while the folder was chosen (FR-UXA-38).
//!
//! The waits are `settle` and `draw` (`run_until_parked`); no sleep, no OS input.

mod armed;
mod author;
mod close;
mod files;
mod folders;
mod keys;
mod layout;
mod selection;

use std::sync::Arc;

use hbs_station::{
    BenchObservation, BenchPhase, Known,
    fixtures::{BenchBarrier, attach_bench, publish},
};

use crate::support::AppHarness;

/// A bench observation of session `session` in `phase`, as the engine reports one.
fn observation(session: u64, revision: u64, phase: BenchPhase) -> BenchObservation {
    BenchObservation {
        session,
        revision: Some(revision),
        idle_time: None,
        closed: false,
        state: Known::Known(phase),
        fingerprint: Some("a".repeat(64)),
        devices: vec![],
        channels: vec![],
        permit: None,
        evidence: vec![],
        detail: None,
    }
}

/// Makes the station hold an open bench connection `7` whose current observation is `phase`,
/// and lets the assembly see it. Returns the peer, which answers no request.
fn connect_bench(h: &mut AppHarness, revision: u64, phase: BenchPhase) -> BenchBarrier {
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    let peer = BenchBarrier::default();
    station.update(&mut h.cx, |s, cx| {
        attach_bench(s, 7, peer.clone(), cx);
        let mut snapshot = (*s.snapshot()).clone();
        snapshot.bench.connection = Some(7);
        snapshot.bench.observation = Some(Arc::new(observation(7, revision, phase)));
        publish(s, snapshot, cx);
    });
    h.settle();
    peer
}

/// Publishes a new observation of the open connection `7` in `phase`.
fn bench_phase(h: &mut AppHarness, revision: u64, phase: BenchPhase) {
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    station.update(&mut h.cx, |s, cx| {
        let mut snapshot = (*s.snapshot()).clone();
        snapshot.bench.observation = Some(Arc::new(observation(7, revision, phase)));
        publish(s, snapshot, cx);
    });
    h.settle();
}

/// Whether `text` holds a Hangul syllable.
fn has_hangul(text: &str) -> bool {
    text.chars().any(|c| ('\u{AC00}'..='\u{D7A3}').contains(&c))
}
