//! The stage-2 reference sessions the real simulator answers (`hbs_sim.md` 26.1, `hbs_wire.md`
//! 20.10): `sim_streams`, the example project's scenario sessions on `ecu_a`, and the demo
//! project's `demo_fan` on `rig_a` (a pack type, its pack unit given as the units input of
//! section 18.1), replayed line by line as annex C 3.5.2 says (the method of S1-14): each `> `
//! line is sent, as a request
//! or as a notification (`device.credit`), and the `< ` lines under it are awaited in their
//! order and compared byte for byte after the mask; a `rejected` error is compared by its kind
//! and a `detail` that is not empty (`hbs_wire.md` 20.6). After an answer nothing else may wait,
//! so a message the session does not have, a `log`, or a message before its time fails. A
//! request whose answer waits for credit (`sim_streams` `rpc:17`, V4) is answered under the
//! credit line that frees it.
//!
//! The slips these catch: any byte of a message or an answer (the open answer's groups,
//! channels and ratings, the channel `twin` of a type without channels in every place it
//! stands, a value in a pack unit, an item's time, clock, origin and data, `seq`, the watermark, the
//! early stop of `sim.advance`, `mark_seq`), a message sent outside credit or out of its order,
//! an event of a stream nobody subscribed that stops an advance or reaches a later
//! subscription, a credit for an unknown subscription that changes something or leaves no
//! stderr line, an answer before the messages its request produced, a `log`, and a session that
//! does not end with code 0 after `shutdown`.
//!
//! Determinism (`hbs_sim.md` 25 guarantee 9, V6): the same session run twice, and run once
//! more with all its credit granted ahead (each subscription gets plenty of credit right after
//! its answer and the session's credit lines are left out), writes the same lines in the same
//! order. When credit comes changes only when a line is written, not which lines or in what
//! order.

use crate::support::sessions::{Credits, Ended, adapter_lines, blocks, inputs_of, replay, session};
use crate::support::{case_folder, supervised};

/// Replays `name` on the inputs of its run in a new folder of the case.
fn replayed(name: &str, folder: &str, credits: Credits) -> Ended {
    let cwd = case_folder().join(folder);
    std::fs::create_dir(&cwd).unwrap();
    replay(name, session(name), &inputs_of(name), &cwd, credits)
}

/// The session ends with code 0 after `shutdown`, with `stderr_lines` lines on stderr, and the
/// simulator wrote as many lines as the session's `< ` lines.
fn assert_clean_end(name: &str, ended: &Ended, stderr_lines: usize) {
    assert_eq!(ended.code, Some(0), "{name}: {}", ended.stderr);
    assert_eq!(
        ended.stderr.lines().count(),
        stderr_lines,
        "{name}: {}",
        ended.stderr
    );
    assert_eq!(
        ended.received.len(),
        adapter_lines(&blocks(name, session(name))).len(),
        "{name}"
    );
}

fn as_written(name: &str, stderr_lines: usize) {
    let ended = replayed(name, "run", Credits::AsWritten);
    assert_clean_end(name, &ended, stderr_lines);
}

/// The simulator's own session: one stderr line, for the credit of the unknown `u9`.
#[test]
fn sim_streams() {
    if supervised("bundle_b::sim_streams") {
        return;
    }
    as_written("sim_streams", 1);
}

#[test]
fn s1_boot() {
    if supervised("bundle_b::s1_boot") {
        return;
    }
    as_written("s1_boot", 0);
}

#[test]
fn s2_flash() {
    if supervised("bundle_b::s2_flash") {
        return;
    }
    as_written("s2_flash", 0);
}

#[test]
fn s3_cycle() {
    if supervised("bundle_b::s3_cycle") {
        return;
    }
    as_written("s3_cycle", 0);
}

#[test]
fn suite() {
    if supervised("bundle_b::suite") {
        return;
    }
    as_written("suite", 0);
}

#[test]
fn pair() {
    if supervised("bundle_b::pair") {
        return;
    }
    as_written("pair", 0);
}

/// The demo project's session: the pack type `demo.fan` decodes only with the pack unit `rpm`
/// of the units input (`hbs_sim.md` 19.1 step 3), its endpoint carries its rating in `rpm` and
/// its channel `twin`, and its arguments and values are in `rpm`.
#[test]
fn demo_fan() {
    if supervised("bundle_b::demo_fan") {
        return;
    }
    as_written("demo_fan", 0);
}

/// Every session with a subscription, twice as written and once with its credit granted
/// ahead: the three runs write the same lines in the same order, also the `detail` of a
/// refusal, which is not compared with the reference. The slips: an output that depends on
/// when credit comes (a message held back or reordered, an early stop moved), on the run (an
/// address, a map order), or on credit beyond what a message needs.
#[test]
fn a_session_writes_the_same_lines_twice_and_whenever_its_credit_comes() {
    if supervised("bundle_b::a_session_writes_the_same_lines_twice_and_whenever_its_credit_comes") {
        return;
    }
    for name in ["sim_streams", "s1_boot", "s3_cycle", "suite", "demo_fan"] {
        let first = replayed(name, &format!("{name}_first"), Credits::AsWritten);
        let second = replayed(name, &format!("{name}_second"), Credits::AsWritten);
        let ahead = replayed(name, &format!("{name}_ahead"), Credits::Ahead(1_000));
        assert_eq!(first.received, second.received, "{name}: run twice");
        assert_eq!(first.received, ahead.received, "{name}: credit ahead");
        for ended in [&first, &second, &ahead] {
            assert_eq!(ended.code, Some(0), "{name}: {}", ended.stderr);
        }
    }
}
