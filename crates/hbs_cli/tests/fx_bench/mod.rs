//! Package FX-BENCH (FR judgment 96 on the FX-ENG2 request 4, D-2 (c)): the bench host answers
//! its wait at a stream message. The case runs the `hbs.exe` library host with the real
//! `hbs-driver-std.exe` against a loopback replay peer (AGENTS 3: no real equipment or port).
//! It names the old behaviour it catches. The lead of the polled samples is held by the
//! replaying rehearsal host of `hbs_engine` (`tests/stage_three/fx_bench.rs`), where the lateness
//! of the host is set exactly.

use std::fs;

use hbs_record::{EventBody, ExitCode};
use hbs_schema::{InconclusiveReason, Verdict};

use crate::bench_run::Case;
use crate::support;

const EVENT_WINDOW: &str = "uses demo.fan cooler

test Alarm
  cooler.start
    within 10 min
      expect cooler.alarm.code == 7
  cooler.stop
";

/// D-2 (c): the alarm the peer sends after `START` decides the only line of a ten-minute window.
/// The bench host hands the message to the engine and answers its wait at once, so the window
/// ends at the message and `cooler.stop` is sent long before the end of the window. The old host
/// waited for the wait's instant, ten minutes on: the run was still waiting when the supervised
/// case limit (120 s) ended it, and never reached `cooler.stop`.
///
/// The verdict the alarm gives is `판정 불가(가장자리에 걸침)`: on a bench an item's evidence
/// starts at the end of its barrier, before the action was sent (`hbs_engine.md` 16.4, E3 and the
/// named exception), so it lies across `js`. That is the engine's rule, not this package's; the
/// test holds that the alarm decided the line and ended the window.
#[test]
fn an_event_that_decides_the_window_ends_it_on_a_bench() {
    if support::supervised("fx_bench::an_event_that_decides_the_window_ends_it_on_a_bench") {
        return;
    }
    let case = Case::new(&support::case_folder());
    case.driver();
    case.permit();
    // `ALARM ON\n` and `START\n` (15 bytes), then `STOP\n`, the end's `STOP\n` and `STATE?\n`.
    let peer = case.peer(
        "event.bytes",
        &[(15, b"ALARM 7 overspeed\n"), (17, b"STOPPED\n")],
    );
    let req = case.request(peer.port(), EVENT_WINDOW, "run");
    let (out, err) = case.run(&req, ExitCode::Failed);
    peer.finish();
    let bytes = fs::read_to_string(case.folder.join("event.bytes")).unwrap();
    assert_eq!(
        bytes.lines().skip(1).collect::<Vec<_>>(),
        [
            "ID?",
            "ALARM ON",
            "START",
            "STOP",
            "STOP",
            "STATE?",
            "ALARM OFF"
        ],
        "stdout={out} stderr={err}"
    );
    let run = hbs_run_store::read_run(&support::run_folder(&req.run.out)).unwrap();
    let window = run
        .events
        .iter()
        .find_map(|event| match &event.body {
            EventBody::Verdict(verdict) => Some(verdict.clone()),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        window.verdict,
        Verdict::Inconclusive(InconclusiveReason::EdgeStraddle),
        "{window:?}"
    );
    let end = window.window.unwrap().end;
    let stop = run
        .events
        .iter()
        .find_map(|event| match &event.body {
            EventBody::Action(action) if action.verb.as_str() == "stop" => action.t,
            _ => None,
        })
        .unwrap();
    // The window is ten minutes long; the stop came right after the alarm.
    assert!(
        stop.start.0 + 9 * 60 * 1_000_000_000 < end.0,
        "stop {stop:?}, window end {end:?}"
    );
}
