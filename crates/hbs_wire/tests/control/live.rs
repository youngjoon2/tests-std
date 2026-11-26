//! FX-LIVE (FR-GAP-5, FR-UXB-1): the inspection of a debug halt on `run.debug_changed` and its
//! request on `run.debug_start`, against the hand bytes of `fixtures/s9/live/`. The members
//! before the package keep their bytes (`tests/control/debug.rs` on `debug-session.transcript`).
//! Fix round 1: the halt's inspection again at its token (`run.debug_inspection`,
//! `manual.transcript`), and the bound read as written.
#![cfg(test)]
use super::*;
use hbs_schema::{ClockName, Nanos, Origin, ScopeSeg, Source, TimeInterval};

const TRANSCRIPT: &str = include_str!("../../../../fixtures/s9/live/inspection.transcript");
const LINES: &str = include_str!("../../../../fixtures/s9/live/inspection.lines");
const MANUAL: &str = include_str!("../../../../fixtures/s9/live/manual.transcript");

/// The params of every line of `MANUAL` the engine sent with `method`, in order.
fn manual_sent(method: &str) -> Vec<&'static str> {
    MANUAL
        .lines()
        .filter(|line| line.starts_with("< ") && line.contains(&format!("\"method\":\"{method}\"")))
        .map(params)
        .collect()
}

/// `text` with the items of its list `key` (the bytes between `"key":[` and the `]` before
/// `next`) written `times` times, comma-separated.
fn repeated(text: &str, key: &str, next: &str, times: usize) -> String {
    let open = format!("\"{key}\":[");
    let close = format!("],\"{next}\"");
    let start = text.find(&open).map(|at| at + open.len()).unwrap();
    let end = start + text[start..].find(&close).unwrap();
    let items = &text[start..end];
    assert!(!items.is_empty(), "{key} has items to repeat");
    format!(
        "{}{}{}",
        &text[..start],
        vec![items; times].join(","),
        &text[end..]
    )
}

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

/// F3 of the review: the bound is read as it is written. Each list of an inspection with
/// [`INSPECTION_ENTRIES_MAX`] entries is read, and with one more refused, on `run.debug_changed`
/// and on `run.debug_inspection`. The slip: the read's bound removed (a list past it taken), or
/// one less than the write's (a full list refused).
#[test]
fn a_list_past_the_bound_is_refused_when_read() {
    let halt = manual_sent("run.debug_changed")[0];
    let watched = sent("run.debug_changed");
    for (text, key, next) in [
        (halt, "held", "held_omitted"),
        (halt, "targets", "targets_omitted"),
        (watched, "observers", "observers_omitted"),
    ] {
        let full = repeated(text, key, next, INSPECTION_ENTRIES_MAX);
        let read = DebugChanged::decode(&raw(&full)).unwrap_or_else(|e| panic!("{key}: {e:?}"));
        let inspection = read.value.inspection.unwrap();
        assert_eq!(
            [
                inspection.held.len(),
                inspection.targets.len(),
                inspection.observers.len()
            ]
            .into_iter()
            .max(),
            Some(INSPECTION_ENTRIES_MAX),
            "{key}"
        );
        let past = repeated(text, key, next, INSPECTION_ENTRIES_MAX + 1);
        assert!(
            DebugChanged::decode(&raw(&past)).is_err(),
            "{key} past the bound"
        );
    }
    let again = manual_sent("run.debug_inspection")[1];
    let full = repeated(again, "targets", "targets_omitted", INSPECTION_ENTRIES_MAX);
    assert!(DebugInspection::decode(&raw(&full)).is_ok());
    let past = repeated(
        again,
        "targets",
        "targets_omitted",
        INSPECTION_ENTRIES_MAX + 1,
    );
    assert!(DebugInspection::decode(&raw(&past)).is_err());
}

/// Fix round 1 (the review's F2): the hand bench halt of `manual.transcript` and its two
/// inspections again, each at the halt's token. They read to the values below and write back to
/// their bytes: after the manual stop the pair is gone and the target still unread; after the
/// manual read the target has its state, from the bench. The slips: the token or the run lost or
/// misread, the inspection read as the halt's first one, a member of the body dropped; a body
/// without its inspection taken.
#[test]
fn the_halts_inspection_again_reads_and_writes_the_hand_bytes() {
    let halts = manual_sent("run.debug_changed");
    let halt = DebugChanged::decode(&raw(halts[0])).unwrap().value;
    assert_eq!(
        (halt.state.clone(), halt.target.clone(), halt.token),
        (
            Known::Known(DebugState::AtFailure),
            Known::Known(Target::Bench),
            2
        )
    );
    let first = halt.inspection.clone().unwrap();
    assert_eq!(
        first
            .held
            .iter()
            .map(|h| (
                h.kind.clone(),
                h.role.as_str(),
                h.pair.as_deref(),
                h.release.as_deref(),
                h.step.as_ref().map(|s| s.line)
            ))
            .collect::<Vec<_>>(),
        [(
            Known::Known(HeldKind::Pair),
            "cooler",
            Some("running"),
            Some("stop"),
            Some(5)
        )]
    );
    check(halt.clone(), halts[0]);
    let unread = TargetEntry {
        role: "probe".into(),
        outcome: None,
        state: None,
    };
    assert_eq!(first.targets, std::slice::from_ref(&unread));
    let again = manual_sent("run.debug_inspection");
    assert_eq!(again.len(), 2);
    let stopped = DebugInspection::decode(&raw(again[0])).unwrap().value;
    assert_eq!(
        (stopped.run.as_str(), stopped.token),
        ("00000001", halt.token)
    );
    assert!(stopped.inspection.held.is_empty());
    assert_eq!(stopped.inspection.targets, [unread]);
    check(stopped, again[0]);
    let read = DebugInspection::decode(&raw(again[1])).unwrap().value;
    assert_eq!(read.token, halt.token);
    assert_eq!(
        read.inspection.targets,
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
                    earliest: Some(Nanos(2100)),
                    latest: Nanos(2200),
                }),
            }),
        }]
    );
    check(read, again[1]);
    assert!(DebugInspection::decode(&raw(r#"{"run":"00000001","token":2}"#)).is_err());
    assert!(
        DebugInspection::decode(&raw(&again[0].replace("\"token\":2", "\"token\":\"2\""))).is_err()
    );
}
