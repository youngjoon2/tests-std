//! FX-LIVE (FR-GAP-5, FR-UXB-1): the inspection of a debug halt on `run.debug_changed` and its
//! request on `run.debug_start`, against the hand bytes of `fixtures/s9/live/`. The members
//! before the package keep their bytes (`tests/control/debug.rs` on `debug-session.transcript`).
#![cfg(test)]
use super::*;
use hbs_schema::{ClockName, Nanos, Origin, ScopeSeg, Source, TimeInterval};

const TRANSCRIPT: &str = include_str!("../../../../fixtures/s9/live/inspection.transcript");
const LINES: &str = include_str!("../../../../fixtures/s9/live/inspection.lines");

fn params(line: &str) -> &str {
    line.split_once("\"params\":")
        .and_then(|(_, params)| params.strip_suffix('}'))
        .unwrap_or_else(|| panic!("no params object: {line}"))
}

fn sent(method: &str) -> &'static str {
    TRANSCRIPT
        .lines()
        .find(|line| line.contains(&format!("\"method\":\"{method}\"")))
        .map(params)
        .unwrap_or_else(|| panic!("the transcript has no {method}"))
}

fn hand_lines() -> Vec<&'static str> {
    LINES
        .lines()
        .filter(|line| !line.starts_with('#'))
        .collect()
}

fn step(line: u32, path: &[ScopeSeg]) -> hbs_schema::StepRef {
    hbs_schema::StepRef {
        input: hbs_schema::Digest::new(&format!("sha256:{}", "a".repeat(64))).unwrap(),
        line,
        path: path.to_vec(),
    }
}

/// The transcript's halt and its request, and the hand lines: each reads to the values below and
/// writes back to its bytes. The slips: a member of the inspection lost or reordered, a holding's
/// kind or line misread, a target's outcome or state dropped, an observer's interval or mode
/// lost, the bound's counts read as zero, the start's `inspect` dropped.
#[test]
fn the_inspection_reads_and_writes_the_hand_bytes() {
    let start = DebugStart::decode(&raw(sent("run.debug_start")))
        .unwrap()
        .value;
    assert_eq!(start.inspect, Some(true));
    assert!(start.pause_on_failure);
    check(start, sent("run.debug_start"));
    let halt = DebugChanged::decode(&raw(sent("run.debug_changed")))
        .unwrap()
        .value;
    assert_eq!(halt.state, Known::Known(DebugState::AtFailure));
    let inspection = halt.inspection.clone().unwrap();
    let test = [ScopeSeg::File, ScopeSeg::Test(1)];
    assert_eq!(
        inspection.held,
        [
            HeldEntry {
                kind: Known::Known(HeldKind::Pair),
                role: "main".into(),
                pair: Some("output".into()),
                stream: None,
                handle: None,
                release: Some("off".into()),
                by: Known::Known(HeldBy::Test),
                step: Some(step(
                    8,
                    &[ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Setup]
                )),
            },
            HeldEntry {
                kind: Known::Known(HeldKind::Handle),
                role: "uart".into(),
                pair: None,
                stream: Some("capture".into()),
                handle: Some("log".into()),
                release: None,
                by: Known::Known(HeldBy::Test),
                step: Some(step(9, &test)),
            },
        ]
    );
    assert!(inspection.targets.is_empty());
    assert_eq!(
        inspection.observers,
        [ObserverEntry {
            mode: Known::Known(ObserverMode::WatchNever),
            role: "uart".into(),
            reading: "line".into(),
            step: step(5, &test),
            from: Some(Nanos(0)),
        }]
    );
    assert_eq!(
        (
            inspection.held_omitted,
            inspection.targets_omitted,
            inspection.observers_omitted
        ),
        (0, 0, 0)
    );
    check(halt, sent("run.debug_changed"));

    let lines = hand_lines();
    assert_eq!(lines.len(), 2);
    let bench = DebugChanged::decode(&raw(lines[0])).unwrap().value;
    let i = bench.inspection.clone().unwrap();
    assert_eq!(i.held[0].kind, Known::Known(HeldKind::Release));
    assert_eq!(i.held[0].release.as_deref(), Some("power_off"));
    assert_eq!(
        (i.held[1].by.clone(), i.held[1].step.clone()),
        (Known::Known(HeldBy::Manual), None)
    );
    assert_eq!((i.held_omitted, i.observers_omitted), (3, 2));
    assert_eq!(
        i.targets,
        [TargetEntry {
            role: "probe".into(),
            outcome: Some(Known::Known(ManualCompletion::Done)),
            state: Some(MonitorReading {
                role: "probe".into(),
                reading: "state".into(),
                field: "state".into(),
                value: Some(EvidenceValue::Text("halted".into())),
                origin: Known::Known(Origin::Measured),
                source: Known::Known(Source::Bench),
                clock: Known::Known(ClockName::Engine),
                interval: Some(TimeInterval {
                    earliest: Some(Nanos(1500)),
                    latest: Nanos(1600),
                }),
            }),
        }]
    );
    assert_eq!(i.observers[0].mode, Known::Known(ObserverMode::Expect));
    assert_eq!(i.observers[0].from, None);
    check(bench, lines[0]);
    let simulated = DebugChanged::decode(&raw(lines[1])).unwrap().value;
    let targets = simulated.inspection.clone().unwrap().targets;
    assert_eq!(
        targets,
        [
            TargetEntry {
                role: "probe".into(),
                outcome: None,
                state: None,
            },
            TargetEntry {
                role: "jtag".into(),
                outcome: Some(Known::Known(ManualCompletion::Failed)),
                state: None,
            },
        ]
    );
    check(simulated, lines[1]);
}

/// A start without the request keeps the bytes of before, and an observation without an
/// inspection writes none (the frozen bundle D lines of `debug-session.transcript` stay as they
/// are: `tests/control/debug.rs`). The slip: `"inspect":false` or `"inspection":null` written
/// for an absent member.
#[test]
fn without_the_request_no_member_is_written() {
    let mut start = DebugStart::decode(&raw(sent("run.debug_start")))
        .unwrap()
        .value;
    start.inspect = None;
    let bytes = start.encode().unwrap();
    assert!(!bytes.get().contains("\"inspect\""), "{}", bytes.get());
    let mut halt = DebugChanged::decode(&raw(sent("run.debug_changed")))
        .unwrap()
        .value;
    halt.inspection = None;
    let bytes = halt.encode().unwrap();
    assert!(!bytes.get().contains("\"inspection\""), "{}", bytes.get());
    assert!(
        bytes.get().ends_with("\"clock\":\"virtual\"}"),
        "{}",
        bytes.get()
    );
}

/// The shapes the contract refuses, read and written: an inspection outside a halt (a running
/// run's values could be stale), a holding whose members are not its kind's, a manual holding
/// with a line or a test's without one, a target state without a done read, an observer's
/// interval without the observation's clock, and a list past the bound. The slip: any of them
/// taken.
#[test]
fn the_inspection_refuses_what_it_cannot_mean() {
    let halt = sent("run.debug_changed");
    let [bench, simulated] = hand_lines()[..] else {
        panic!("two hand lines");
    };
    for invalid in [
        halt.replace("\"at-failure\"", "\"running\""),
        halt.replace("\"at-failure\"", "\"stop-requested\""),
        halt.replace("\"at-failure\"", "\"future-halt\""),
        halt.replace("\"pair\":\"output\",", ""),
        halt.replace("\"stream\":\"capture\",", "\"pair\":\"capture\","),
        halt.replace("\"by\":\"test\",\"step\"", "\"by\":\"manual\",\"step\""),
        bench.replace("\"by\":\"manual\"", "\"by\":\"file\""),
        bench.replace("\"outcome\":\"done\"", "\"outcome\":\"unknown\""),
        halt.replace(",\"at_ns\":500000000,\"clock\":\"virtual\"", ""),
    ] {
        assert!(
            DebugChanged::decode(&raw(&invalid)).is_err(),
            "taken: {invalid}"
        );
    }
    // An unread target and an unanswered one need no clock.
    assert!(
        DebugChanged::decode(&raw(
            &simulated.replace(",\"at_ns\":0,\"clock\":\"virtual\"", "")
        ))
        .is_ok()
    );
    let mut many = DebugChanged::decode(&raw(halt)).unwrap().value;
    let inspection = many.inspection.as_mut().unwrap();
    inspection.observers = vec![inspection.observers[0].clone(); INSPECTION_ENTRIES_MAX + 1];
    assert!(many.encode().is_err());
    let mut running = DebugChanged::decode(&raw(halt)).unwrap().value;
    running.state = Known::Known(DebugState::Running);
    assert!(running.encode().is_err());
}
