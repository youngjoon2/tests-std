//! Package UXR-W3J (contract change UXR-C4, `hbs_wire.md` "UXR-C4"): the names of a halt's place
//! (`bindings`) and what stopped a halt at a failure (`stopped_by`), asked for with the debug
//! start's `values`, against the hand bytes of `fixtures/s16/control/values.transcript` and
//! `values.lines`. The bodies before the package keep their bytes (`live.rs`, `debug.rs`).
#![cfg(test)]
use super::*;
use hbs_record::version5::ComputedInput;
use hbs_schema::{ClockName, Name, Nanos, Origin, ScopeSeg, StepRef, TimeInterval, VerdictKind};

const TRANSCRIPT: &str = include_str!("../../../../fixtures/s16/control/values.transcript");
const LINES: &str = include_str!("../../../../fixtures/s16/control/values.lines");
const LIVE: &str = include_str!("../../../../fixtures/s9/live/inspection.transcript");

fn params(line: &str) -> &str {
    line.split_once("\"params\":")
        .and_then(|(_, params)| params.strip_suffix('}'))
        .unwrap_or_else(|| panic!("no params object: {line}"))
}

/// The params of every line of `text` that carries `method`, in order.
fn sent<'a>(text: &'a str, method: &str) -> Vec<&'a str> {
    text.lines()
        .filter(|line| line.contains(&format!("\"method\":\"{method}\"")))
        .map(params)
        .collect()
}

/// The bodies of `values.lines` after a comment that begins with `which` ("taken" or
/// "refused"), in order.
fn hand(which: &str) -> Vec<&'static str> {
    let mut out = Vec::new();
    let mut lines = LINES.lines();
    assert_eq!(lines.next(), Some("hbs-lines 1 control"));
    let mut kind = "";
    for line in lines {
        if let Some(comment) = line.strip_prefix("# ") {
            if comment.starts_with("taken") || comment.starts_with("refused") {
                kind = if comment.starts_with("taken") {
                    "taken"
                } else {
                    "refused"
                };
            }
            continue;
        }
        if kind == which {
            out.push(line);
        }
    }
    out
}

fn step(line: u32, test: u32) -> StepRef {
    StepRef {
        input: hbs_schema::Digest::new(&format!("sha256:{}", "a".repeat(64))).unwrap(),
        line,
        path: vec![ScopeSeg::File, ScopeSeg::Test(test)],
    }
}

fn quantity(value: &str, unit: &str) -> hbs_wire::device::ArgValue {
    hbs_wire::device::ArgValue {
        value: crate::support::json_string(value),
        unit: Some(unit.into()),
        kind: None,
    }
}

fn int(value: &str) -> hbs_wire::device::ArgValue {
    hbs_wire::device::ArgValue {
        value: crate::support::json_string(value),
        unit: None,
        kind: Some(Known::Known(hbs_wire::device::ValueKind::Int)),
    }
}

fn valued(
    kind: BindingKind,
    name: &str,
    line: u32,
    value: hbs_wire::device::ArgValue,
    origin: Option<Origin>,
) -> BindingEntry {
    BindingEntry {
        kind: Known::Known(kind),
        name: name.into(),
        step: step(line, 1),
        state: Known::Known(BindingState::Value),
        value: Some(value),
        origin: origin.map(Known::Known),
        computed_from: None,
        not_known: false,
        why: None,
    }
}

fn bare(name: &str, line: u32, state: BindingState, why: Option<MissingWhy>) -> BindingEntry {
    BindingEntry {
        kind: Known::Known(BindingKind::Let),
        name: name.into(),
        step: step(line, 2),
        state: Known::Known(state),
        value: None,
        origin: None,
        computed_from: None,
        not_known: false,
        why: why.map(Known::Known),
    }
}

/// The transcript's start and its two halts read to the values written here by hand and write
/// back to their bytes: the start asks for the values with the inspection; at the breakpoint a
/// `let` holds a quantity with its origin, the loop variable an integer without one, and a `let`
/// not reached yet is `empty`; at the failure that `let` holds its value and `stopped_by` names
/// the failure, its line and the one verdict line with its value, origin, evidence and clock.
/// The slips: `values` dropped or read as `inspect`, a binding's member lost or reordered, a loop
/// variable given an origin, an empty name given a value, the stopping verdict's value, origin,
/// evidence or clock lost, the cause misread.
#[test]
fn the_names_and_the_stopping_verdict_read_and_write_the_hand_bytes() {
    let start_text = sent(TRANSCRIPT, "run.debug_start")[0];
    let start = DebugStart::decode(&raw(start_text)).unwrap().value;
    assert_eq!((start.inspect, start.values), (Some(true), Some(true)));
    check(start, start_text);
    let halts = sent(TRANSCRIPT, "run.debug_changed");
    assert_eq!(halts.len(), 3);
    let at_break = DebugChanged::decode(&raw(halts[0])).unwrap().value;
    let supply = valued(
        BindingKind::Let,
        "supply",
        6,
        quantity("3.30", "V"),
        Some(Origin::Measured),
    );
    let channel = valued(BindingKind::Loop, "channel", 7, int("2"), None);
    let mut current = bare("current", 10, BindingState::Empty, None);
    current.step = step(10, 1);
    let inspection = at_break.inspection.clone().unwrap();
    assert_eq!(
        inspection.bindings,
        Some((vec![supply.clone(), channel.clone(), current.clone()], 0))
    );
    assert_eq!(inspection.stopped_by, None);
    check(at_break, halts[0]);
    let running = DebugChanged::decode(&raw(halts[1])).unwrap().value;
    assert_eq!(running.inspection, None);
    check(running, halts[1]);
    let at_failure = DebugChanged::decode(&raw(halts[2])).unwrap().value;
    assert_eq!(at_failure.state, Known::Known(DebugState::AtFailure));
    let inspection = at_failure.inspection.clone().unwrap();
    let filled = valued(
        BindingKind::Let,
        "current",
        10,
        quantity("0.120", "A"),
        Some(Origin::Measured),
    );
    assert_eq!(
        inspection.bindings,
        Some((vec![supply, channel, filled], 0))
    );
    assert_eq!(
        inspection.stopped_by,
        Some(StoppedBy {
            cause: Known::Known(StopCause::Failure),
            step: Some(step(11, 1)),
            verdicts: vec![StoppedVerdict {
                step: step(11, 1),
                mode: Known::Known(ObserverMode::Expect),
                verdict: Known::Known(VerdictKind::Fail),
                reason: None,
                value: Some(quantity("0.120", "A")),
                origin: Some(Known::Known(Origin::Measured)),
                evidence: Some(TimeInterval {
                    earliest: Some(Nanos(400_000_000)),
                    latest: Nanos(400_000_000),
                }),
                clock: Some(Known::Known(ClockName::Virtual)),
            }],
            verdicts_omitted: 0,
        })
    );
    check(at_failure, halts[2]);
}

/// The hand lines the codec takes read to the values written here and write back to their
/// bytes: the two reasons a name holds no value, a sensitive reading's name without a value, a
/// "not known" word, a computed value with its inputs (one "not known"), the count past the
/// bound; an error's stop with its line and no verdict line; a failure's halt with no cause.
/// The slips: `why` read as the other reason, a sensitive name read with a value, `not_known`
/// or the inputs lost, the count read as zero, an error's stop read as a failure's or given a
/// verdict, a cause invented where the engine gave none.
#[test]
fn the_hand_lines_the_codec_takes_read_and_write_back() {
    let taken = hand("taken");
    assert_eq!(taken.len(), 3);
    let held = DebugChanged::decode(&raw(taken[0])).unwrap().value;
    let (names, omitted) = held.inspection.clone().unwrap().bindings.unwrap();
    assert_eq!(omitted, 7);
    let text = |value: &str| hbs_wire::device::ArgValue {
        value: crate::support::json_string(value),
        unit: None,
        kind: Some(Known::Known(hbs_wire::device::ValueKind::Text)),
    };
    let word = hbs_wire::device::ArgValue {
        value: crate::support::json_string("unknown"),
        unit: None,
        kind: None,
    };
    let name = |text: &str| Name::new(text).unwrap();
    assert_eq!(
        names,
        [
            bare("limit", 14, BindingState::Missing, Some(MissingWhy::Failed)),
            bare(
                "reply",
                15,
                BindingState::Missing,
                Some(MissingWhy::Errored)
            ),
            bare("seed", 16, BindingState::Sensitive, None),
            BindingEntry {
                value: Some(word),
                origin: Some(Known::Known(Origin::SetpointReadback)),
                not_known: true,
                ..bare("mode", 17, BindingState::Value, None)
            },
            BindingEntry {
                value: Some(text("0.5")),
                origin: Some(Known::Known(Origin::Computed)),
                computed_from: Some(vec![
                    ComputedInput {
                        arg: name("a"),
                        origin: Origin::Measured,
                        not_known: false,
                    },
                    ComputedInput {
                        arg: name("b"),
                        origin: Origin::SetpointReadback,
                        not_known: true,
                    },
                ]),
                ..bare("ratio", 18, BindingState::Value, None)
            },
        ]
    );
    check(held, taken[0]);
    let errored = DebugChanged::decode(&raw(taken[1])).unwrap().value;
    assert_eq!(
        errored.inspection.clone().unwrap().stopped_by,
        Some(StoppedBy {
            cause: Known::Known(StopCause::Error),
            step: Some(step(19, 2)),
            verdicts: Vec::new(),
            verdicts_omitted: 0,
        })
    );
    check(errored, taken[1]);
    let untold = DebugChanged::decode(&raw(taken[2])).unwrap().value;
    let inspection = untold.inspection.clone().unwrap();
    assert_eq!(
        (inspection.bindings, inspection.stopped_by),
        (Some((Vec::new(), 0)), None)
    );
    check(untold, taken[2]);
}

/// The hand lines the codec refuses: `values` without `inspect`, a count of names without the
/// names, a loop variable with an origin, a name not reached yet with a value, and what stopped
/// a halt at a breakpoint. The slip: any of them taken.
#[test]
fn the_hand_lines_the_codec_refuses_are_refused() {
    let refused = hand("refused");
    assert_eq!(refused.len(), 5);
    assert!(matches!(
        DebugStart::decode(&raw(refused[0])),
        Err(hbs_wire::WireError::WrongType { field: "values" })
    ));
    for line in &refused[1..] {
        assert!(DebugChanged::decode(&raw(line)).is_err(), "taken: {line}");
    }
}

/// What the writer refuses, as the reader does: `values` without `inspect` (and with
/// `"inspect":false`), what stopped a halt at a breakpoint, a name past the bound, a missing name
/// without its reason, and `"not_known":false` read (no spelling of it). The slip: a writer that
/// sends a body its reader refuses.
#[test]
fn the_writer_refuses_what_the_reader_refuses() {
    let start_text = sent(TRANSCRIPT, "run.debug_start")[0];
    let start = DebugStart::decode(&raw(start_text)).unwrap().value;
    for inspect in [None, Some(false)] {
        let alone = DebugStart {
            inspect,
            ..start.clone()
        };
        assert!(alone.encode().is_err(), "{inspect:?}");
    }
    let halts = sent(TRANSCRIPT, "run.debug_changed");
    let mut at_break = DebugChanged::decode(&raw(halts[0])).unwrap().value;
    let failure = DebugChanged::decode(&raw(halts[2])).unwrap().value;
    at_break.inspection.as_mut().unwrap().stopped_by =
        failure.inspection.clone().unwrap().stopped_by;
    assert!(at_break.encode().is_err());
    let mut many = failure.clone();
    let (names, _) = many.inspection.as_mut().unwrap().bindings.as_mut().unwrap();
    *names = vec![names[0].clone(); INSPECTION_ENTRIES_MAX + 1];
    assert!(many.encode().is_err());
    let mut reasonless = failure.clone();
    let (names, _) = reasonless
        .inspection
        .as_mut()
        .unwrap()
        .bindings
        .as_mut()
        .unwrap();
    names[2] = bare("current", 10, BindingState::Missing, None);
    assert!(reasonless.encode().is_err());
    let falsely = halts[2].replacen(
        "\"origin\":\"measured\"}",
        "\"origin\":\"measured\",\"not_known\":false}",
        1,
    );
    assert_ne!(falsely, halts[2]);
    assert!(DebugChanged::decode(&raw(&falsely)).is_err());
}

/// A start that does not ask for the values keeps the bytes of before, and so do its
/// observations: every body of `fixtures/s9/live/inspection.transcript` reads with no `values`,
/// no names and no stopping verdict, and writes back to its bytes. The slip: `"values":false`,
/// `"bindings":[]` or `"stopped_by":null` written for an absent member.
#[test]
fn without_the_request_the_bytes_are_those_of_before() {
    let start_text = sent(LIVE, "run.debug_start")[0];
    let start = DebugStart::decode(&raw(start_text)).unwrap().value;
    assert_eq!(start.values, None);
    check(start, start_text);
    let halt_text = sent(LIVE, "run.debug_changed")[0];
    let halt = DebugChanged::decode(&raw(halt_text)).unwrap().value;
    let inspection = halt.inspection.clone().unwrap();
    assert_eq!((inspection.bindings, inspection.stopped_by), (None, None));
    check(halt, halt_text);
    let mut asked = DebugStart::decode(&raw(sent(TRANSCRIPT, "run.debug_start")[0]))
        .unwrap()
        .value;
    asked.values = None;
    let bytes = asked.encode().unwrap();
    assert!(!bytes.get().contains("\"values\""), "{}", bytes.get());
    assert!(
        bytes.get().ends_with("\"inspect\":true}"),
        "{}",
        bytes.get()
    );
}
