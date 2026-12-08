//! Contract change P3-C2 (ADR 0061 decisions 2, 6 and 8; `hbs_engine.md`, "P3-C2"): the name the
//! engine gives a session, the record's words for a session's state against the registry's, the
//! hand cases of the aggregate rule checked against the rule they were written from (fixtures
//! rule 8), and the judging lines of an aggregate reading (package P3-AGG): `bus.rate` of the hand
//! type `rig.bus@1`, answered by the test.

use hbs_catalog::session::SessionState;
use hbs_engine::resources::{Cover, SessionSerial, aggregate_cover};
use hbs_engine::{CallReply, Input};
use hbs_record::version7::{Basis, SessionWord};
use hbs_record::{EventBody, LineValue, VerdictEvent};
use hbs_schema::fixtures::{name, type_name};
use hbs_schema::{
    ClockName, InconclusiveReason, Nanos, NotEvaluatedReason, Origin, Value, Verdict,
};

use crate::harness::{Hooked, Twin, drive, engine, observed, point};
use crate::stage_two::{runnable, started_for};

mod sessions;

const CASES: &str = include_str!("../../../../fixtures/s15/aggregate/basis.cases");

/// The session id of bundle E is `r` and the serial without a leading zero. Catches another
/// prefix or a padded number, which the hand transcripts and records would not match.
#[test]
fn a_session_s_name_is_its_serial() {
    assert_eq!(SessionSerial(1).as_text(), "r1");
    assert_eq!(SessionSerial(12).as_text(), "r12");
}

/// The record's words for a session's state are the registry's, in one order. Catches a word that
/// the record spells otherwise than the type's state field (the record is read without a
/// registry, so the two tables live apart).
#[test]
fn the_record_s_session_words_are_the_registry_s() {
    let record: Vec<&str> = SessionWord::ALL.iter().map(SessionWord::as_str).collect();
    let registry: Vec<&str> = SessionState::ALL
        .iter()
        .map(|state| state.as_str())
        .collect();
    assert_eq!(record, registry);
}

fn number(text: &str) -> u64 {
    text.parse()
        .unwrap_or_else(|error| panic!("{text}: {error}"))
}

/// Every hand case keeps the rule `hbs_engine.md` ("P3-C2") writes: no basis, or a span that runs
/// backwards, is a reply the host does not understand; a lost sample or a span shorter than the
/// window is `samples_lost`; else the value is judged. All three answers have a case. Catches a
/// hand case written against another rule.
#[test]
fn the_hand_cases_keep_the_rule() {
    let mut lines = CASES.lines();
    assert_eq!(lines.next(), Some("hbs-basis 1"));
    let mut seen: Vec<&str> = Vec::new();
    for line in lines.filter(|line| !line.starts_with('#')) {
        let cells: Vec<&str> = line.split('|').collect();
        let [kind, name, window, basis, cover] = cells.as_slice() else {
            panic!("not five cells: {line}");
        };
        assert_eq!(*kind, "case");
        let window = number(window);
        let expected = if *basis == "none" {
            "not_understood"
        } else {
            let parts: Vec<u64> = basis.split(',').map(number).collect();
            let [_, lost, from, to] = parts.as_slice() else {
                panic!("{name}: {basis}");
            };
            if from > to {
                "not_understood"
            } else if *lost > 0 || to - from < window {
                "samples_lost"
            } else {
                "judge"
            }
        };
        assert_eq!(*cover, expected, "{name}");
        seen.push(cover);
    }
    for cover in ["judge", "samples_lost", "not_understood"] {
        assert!(seen.contains(&cover), "no case of {cover}");
    }
}

// ----- the judging lines -----

const MS: u64 = 1_000_000;

/// An answer of `bus.rate`: the count, and the basis it stands on.
#[derive(Clone, Copy)]
struct Rate(i128, Option<Basis>);

fn span(from: u64, to: u64) -> Basis {
    Basis {
        samples: 2,
        lost: 0,
        from: Nanos(from * MS),
        to: Nanos(to * MS),
        clock: ClockName::Virtual,
    }
}

/// A count that covers the 25 ms the lines of these tests ask for, and lost nothing.
fn covered(count: i128) -> Rate {
    Rate(count, Some(span(0, 25)))
}

/// A count over the same window that lost an item.
fn lost(count: i128) -> Rate {
    Rate(
        count,
        Some(Basis {
            lost: 1,
            ..span(0, 25)
        }),
    )
}

/// The record of the run of a test whose body is `body`, the k-th read of `bus.rate` answered by
/// the k-th of `rates`, and every read after the last one by the last one.
fn ran(body: &str, rates: &[Rate]) -> Vec<EventBody> {
    let registry = hbs_catalog::fixtures::registry_rig_bus();
    let dut = hbs_bench::fixtures::dut_profile(
        name("rig"),
        Vec::new(),
        vec![hbs_bench::fixtures::role(
            name("bus"),
            type_name("rig.bus"),
            vec![name("stats")],
        )],
    );
    let text = format!("uses rig.bus bus\n\ntest T\n{body}");
    let plan = runnable(&[&text], &registry, &dut);
    let mut engine = engine(plan.clone(), &registry, &dut);
    let port = Twin::new(&registry, &dut, None);
    let started = started_for(&port, &plan, &registry, &dut, &mut |_| {});
    let rates = rates.to_vec();
    let mut asked = 0;
    let mut port = port.on_call(move |call, now| {
        if call.member.as_str() != "rate" {
            return Hooked::Twin;
        }
        let Some(Rate(count, basis)) = rates.get(asked).or(rates.last()).copied() else {
            panic!("no answer was written for rate");
        };
        asked += 1;
        let values = vec![observed("count", Value::Int(count), Origin::Measured, now)];
        let reply = match basis {
            Some(basis) => CallReply::Aggregate { values, basis },
            None => CallReply::Done { values },
        };
        Hooked::Instead(Input::Reply {
            serial: call.serial,
            reply,
            at: point(now),
        })
    });
    drive(&mut engine, started, &mut port).lines
}

/// The last verdict line of the run.
fn judged(body: &str, rates: &[Rate]) -> VerdictEvent {
    let lines = ran(body, rates);
    let verdict = lines.iter().rev().find_map(|line| match line {
        EventBody::Verdict(verdict) => Some(verdict.clone()),
        _ => None,
    });
    verdict.unwrap_or_else(|| panic!("no verdict line: {body}\n{lines:#?}"))
}

const SAMPLES_LOST: Verdict = Verdict::Inconclusive(InconclusiveReason::SamplesLost);

/// Every hand case with a basis the host hands over, through the rule and through an `expect`
/// whose value is the one it expects: judged, or inconclusive (samples lost) with the value it
/// did not judge. The `read` line and the verdict line hold the basis. Catches a span held
/// against another length than the line's `over` argument, a lost item or a short span judged,
/// and a basis left out of the record.
#[test]
fn every_hand_case_is_judged_by_its_basis() {
    let mut held = 0;
    for line in CASES.lines().filter(|line| line.starts_with("case|")) {
        let cells: Vec<&str> = line.split('|').collect();
        let [_, case, window, basis, cover] = cells.as_slice() else {
            panic!("not five cells: {line}");
        };
        if *cover == "not_understood" {
            continue;
        }
        let parts: Vec<u64> = basis.split(',').map(number).collect();
        let [samples, lost, from, to] = parts.as_slice() else {
            panic!("{case}: {basis}");
        };
        let basis = Basis {
            samples: *samples,
            lost: *lost,
            from: Nanos(*from),
            to: Nanos(*to),
            clock: ClockName::Virtual,
        };
        let window = number(window);
        let (expected, verdict) = match *cover {
            "judge" => (Cover::Judge, Verdict::Pass),
            _ => (Cover::SamplesLost, SAMPLES_LOST),
        };
        assert_eq!(aggregate_cover(&basis, window), expected, "{case}");
        let body = format!(
            "  expect bus.rate.count id=1 window={}ms == 2\n",
            window / MS
        );
        let lines = ran(&body, &[Rate(2, Some(basis))]);
        let read = lines.iter().find_map(|line| match line {
            EventBody::Read(read) if read.reading.as_str() == "rate" => Some(read.basis),
            _ => None,
        });
        assert_eq!(read, Some(Some(basis)), "{case}");
        let line = judged(&body, &[Rate(2, Some(basis))]);
        assert_eq!(line.verdict, verdict, "{case}");
        assert_eq!(line.basis, Some(basis), "{case}");
        assert_eq!(line.value, Some(LineValue::Known(Value::Int(2))), "{case}");
        assert_eq!(line.origin, Some(Origin::Measured), "{case}");
        held += 1;
    }
    assert_eq!(held, 7);
}

/// A sample that lost items is neither true nor false in every judging line, as a weak one
/// (5.3.1): it ends no `expect` and no `wait until` and leaves the line inconclusive when nothing
/// after it was true; `always`, `never` and a `watch` can no longer pass. Each case's value alone
/// would pass or fail its line. Catches a form that judges it, and one that ends by it.
#[test]
fn a_sample_that_lost_items_is_neither_true_nor_false_in_any_line() {
    let window =
        |line: &str| format!("  bus.send id=1 data=hex\"01\"\n    within 300 ms\n      {line}\n");
    let rate = "bus.rate.count id=1 window=25ms";
    let cases = [
        // A later sample that is true passes; the line shows that sample's basis.
        (
            window(&format!("expect {rate} == 2")),
            vec![lost(2), covered(2)],
            Verdict::Pass,
            covered(2).1,
        ),
        // Nothing true after it.
        (
            window(&format!("expect {rate} == 2")),
            vec![covered(1), lost(2), covered(1)],
            SAMPLES_LOST,
            lost(2).1,
        ),
        // The run of `for D` breaks at it.
        (
            window(&format!("expect {rate} == 2 for 200 ms")),
            vec![covered(2), lost(2), covered(1)],
            SAMPLES_LOST,
            lost(2).1,
        ),
        (
            window(&format!("always {rate} == 2")),
            vec![covered(2), lost(1)],
            SAMPLES_LOST,
            lost(2).1,
        ),
        (
            window(&format!("never {rate} == 3")),
            vec![covered(2), lost(3)],
            SAMPLES_LOST,
            lost(2).1,
        ),
        // All of them covered: the basis is the last sample's inside the window.
        (
            window(&format!("always {rate} == 2")),
            vec![covered(2)],
            Verdict::Pass,
            covered(2).1,
        ),
        // The timeout of a `wait until` is a fail whatever its samples (D-2).
        (
            format!("  wait until {rate} == 2 timeout 300 ms\n"),
            vec![lost(2)],
            Verdict::Fail,
            lost(2).1,
        ),
        (
            format!("  wait until {rate} == 2 timeout 300 ms\n  expect {rate} == 2\n"),
            vec![lost(2), covered(2)],
            Verdict::Pass,
            covered(2).1,
        ),
        (
            format!("  watch always {rate} == 2\n  wait 300 ms\n"),
            vec![covered(2), lost(2)],
            SAMPLES_LOST,
            lost(2).1,
        ),
        (
            format!("  step S\n    slot 100 ms\n      expect {rate} == 2 at end\n"),
            vec![lost(2)],
            SAMPLES_LOST,
            lost(2).1,
        ),
        // A host that gave no basis: nothing says what the value stands on.
        (
            format!("  expect {rate} == 2\n"),
            vec![Rate(2, None)],
            SAMPLES_LOST,
            None,
        ),
    ];
    for (body, rates, verdict, basis) in cases {
        let line = judged(&body, &rates);
        assert_eq!((line.verdict, line.basis), (verdict, basis), "{body}");
    }
}

/// A name that took such a value keeps that: the lines that read the name, a copy of it, a loop
/// over it or an operand of it are inconclusive (samples lost), and with a covered value they are
/// judged. Catches a name that launders the value of a sample that lost items.
#[test]
fn a_name_of_a_sample_that_lost_items_judges_nothing() {
    let rate = "bus.rate.count id=1 window=25ms";
    let named = format!("  let x = {rate}\n");
    let cases = [
        format!("{named}  expect $x == 2\n"),
        format!("{named}  let y = $x\n  expect $y == 2\n"),
        format!("{named}  for each v in $x\n    expect $v == 2\n"),
        format!("  within 300 ms\n    let x = {rate}\n  expect $x == 2\n"),
        format!("{named}  expect {rate} == $x\n"),
    ];
    for body in cases {
        let bad = judged(&body, &[lost(2), covered(2)]);
        assert_eq!(bad.verdict, SAMPLES_LOST, "{body}");
        let good = judged(&body, &[covered(2)]);
        assert_eq!(good.verdict, Verdict::Pass, "{body}");
    }
}

/// A field an aggregate's answer leaves out (these answers hold `count` alone) has no value in any
/// line that reads it: inconclusive (no sample; samples lost when the basis says so), without a
/// value or an origin, and `count` of the same answer is judged. Catches a missing field that
/// errs the line, one filled in from an earlier sample, and one that decides a line.
#[test]
fn a_field_an_aggregate_leaves_out_is_no_value_in_any_line() {
    let field = "bus.rate.max_dlc id=1 window=25ms";
    let window =
        |line: &str| format!("  bus.send id=1 data=hex\"01\"\n    within 300 ms\n      {line}\n");
    let no_sample = Verdict::Inconclusive(InconclusiveReason::NoSample);
    for (body, rates, verdict) in [
        (format!("  expect {field} == 2\n"), covered(2), no_sample),
        (format!("  expect {field} == 2\n"), lost(2), SAMPLES_LOST),
        (
            window(&format!("expect {field} == 2")),
            covered(2),
            no_sample,
        ),
        (
            window(&format!("always {field} == 2")),
            covered(2),
            no_sample,
        ),
        (
            window(&format!("never {field} == 2")),
            covered(2),
            no_sample,
        ),
        (window(&format!("let x = {field}")), covered(2), no_sample),
        (format!("  let x = {field}\n"), covered(2), no_sample),
        // The timeout of a `wait until` is a fail whatever its samples (D-2).
        (
            format!("  wait until {field} == 2 timeout 300 ms\n"),
            covered(2),
            Verdict::Fail,
        ),
    ] {
        let line = judged(&body, &[rates]);
        assert_eq!((line.verdict, line.basis), (verdict, rates.1), "{body}");
        assert_eq!((line.value, line.origin), (None, None), "{body}");
        let count = "  expect bus.rate.count id=1 window=25ms == 2\n";
        if verdict == no_sample {
            let after = judged(&format!("{body}{count}"), &[rates]);
            assert_eq!(after.verdict, Verdict::Pass, "{body}");
        }
    }
    // The name such a `let` did not fill is read as any the line failed to fill (X3).
    let named = judged(
        &format!("  let x = {field}\n  expect $x == 2\n"),
        &[covered(2)],
    );
    assert_eq!(
        named.verdict,
        Verdict::NotEvaluated(NotEvaluatedReason::EarlierFailure)
    );
}
