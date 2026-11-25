//! The stream rows of 3.4.4 (description document, sections 16.3, 16.4, 16.7, 16.8, 16.13 and
//! 16.15), as package S2-N14 row r2 runs them: subscriptions, barriers, watermarks and the lines
//! that observe an event reading, on the twin port of `ecu_a` with the stream messages each case
//! scripts (the port hands them over before its answer, V2). The cases are written from the
//! table's text; each test names the change of the engine it catches.

use std::collections::VecDeque;

use hbs_bench::fixtures::dut_ecu_a;
use hbs_catalog::fixtures::std_registry;
use hbs_catalog::{ReadingField, Registry};
use hbs_engine::{
    CallReply, EngineError, ExchangeOutcome, Input, ItemIn, Outstanding, StreamBatch, StreamItem,
    UnknownCause, UnsupportedCause, roles_to_open,
};
use hbs_record::{EventBody, LineThrough, StreamRef};
use hbs_schema::fixtures::name;
use hbs_schema::{
    ClockName, Layer, Nanos, Origin, Severity, TimeInterval, TimeSpan, Value, ValueType,
};

use super::{Case, MS, answer, assert_lines, between, describe, planned, runnable};
use crate::harness::{Asked, Feed, Hooked, detail, point};

/// What a cue of a stream script waits for.
pub enum On {
    /// The engine waits for this time, in ms.
    Wait(u64),
    /// A barrier on the stream `s<n>`.
    Mark(u32),
    /// A call of this member.
    Call(&'static str),
}

/// One cue: when the engine asks for it next, these messages come first, then this answer
/// (the port's own when `None`).
pub struct Cue {
    on: On,
    messages: Vec<Input>,
    answer: Option<Input>,
}

pub fn cue(on: On, messages: Vec<Input>, answer: Option<Input>) -> Cue {
    Cue {
        on,
        messages,
        answer,
    }
}

/// A port feed that plays the cues in order: a cue is played when what the engine asks is the
/// one it waits for.
pub fn script(cues: Vec<Cue>) -> impl FnMut(&Asked, Nanos) -> Feed {
    let mut cues: VecDeque<Cue> = cues.into();
    move |asked, _| {
        let hit = match (cues.front().map(|cue| &cue.on), asked) {
            (Some(On::Wait(at)), Asked::Wait(asked)) => asked.0 == at * MS,
            (Some(On::Mark(stream)), Asked::Mark(asked)) => asked.0 == *stream,
            (Some(On::Call(member)), Asked::Call(call)) => call.member.as_str() == *member,
            _ => false,
        };
        if !hit {
            return Feed::default();
        }
        let Some(cue) = cues.pop_front() else {
            return Feed::default();
        };
        Feed {
            messages: cue.messages,
            answer: cue.answer,
        }
    }
}

pub fn reached(ms: u64) -> Option<Input> {
    Some(Input::TimeReached {
        now: Nanos(ms * MS),
    })
}

/// An item of fields, its origin, reported over `[earliest, latest]` ms on `clock`.
pub fn item(
    values: Vec<(&str, Value)>,
    origin: Origin,
    earliest: Option<u64>,
    latest: u64,
    clock: ClockName,
) -> ItemIn {
    ItemIn::Understood(StreamItem {
        values: values
            .into_iter()
            .map(|(field, value)| (name(field), value))
            .collect(),
        origin,
        t: TimeInterval {
            earliest: earliest.map(|at| Nanos(at * MS)),
            latest: Nanos(latest * MS),
        },
        clock,
    })
}

/// A `uart.line` item of a twin: measured, at the instant `at` ms, on the virtual clock.
pub fn line(text: &str, at: u64) -> ItemIn {
    item(
        vec![("text", Value::Text(text.to_owned()))],
        Origin::Measured,
        Some(at),
        at,
        ClockName::Virtual,
    )
}

/// A watermark on the virtual clock, in ms.
pub fn through(ms: u64) -> Option<LineThrough> {
    Some(LineThrough::Understood {
        ns: Nanos(ms * MS),
        clock: ClockName::Virtual,
    })
}

/// A message of the stream `s<stream>`, numbered `seq`, handed over at `at` ms.
pub fn message(
    stream: u32,
    seq: u64,
    at: u64,
    items: Vec<ItemIn>,
    through: Option<LineThrough>,
) -> Input {
    Input::Stream {
        stream: StreamRef(stream),
        batch: StreamBatch {
            unknown_fields: Vec::new(),
            seq,
            items,
            through,
        },
        at: Nanos(at * MS),
    }
}

/// The lines of the test, from its `enter` to its `leave`.
fn test_lines(case: Case) -> Vec<String> {
    let lines = case.lines();
    between(&lines, "enter test", "leave test")
}

/// The one line that starts with `start`.
fn the_line(lines: &[String], start: &str) -> String {
    let found: Vec<&String> = lines
        .iter()
        .filter(|line| line.starts_with(start))
        .collect();
    match found.as_slice() {
        [one] => (*one).clone(),
        _ => panic!("not one line starts with {start:?}: {lines:#?}"),
    }
}

/// One window after a stimulus that confirms nothing, then a next node.
pub fn expect_within(length: &str, condition: &str) -> String {
    format!(
        "uses console uart\n\ntest Stream\n  uart.send_line text=\"go\"\n    within {length}\n      {condition}\n  uart.send_line text=\"next\"\n"
    )
}

/// `event_pass_early`: a matching item at `s + 300 ms` in a window of 3 s passes at the item,
/// and the next node starts at that instant (V3, E10). Catches: a window that runs to `je`,
/// evidence on the instant before the message (`at` of C12), an early time not taken (V5).
#[test]
fn event_pass_early() {
    let text = expect_within("3 s", "expect uart.line contains \"BOOT OK\"");
    let case = Case::ecu(&[&text]).feed(script(vec![cue(
        On::Wait(3000),
        vec![message(1, 1, 300, vec![line("BOOT OK", 300)], through(300))],
        reached(300),
    )]));
    assert_lines(
        &test_lines(case),
        &[
            "enter test file/test:1 Stream @0",
            "subscribe s1 uart.line done",
            "mark s1 file/test:1 done seq=0 @0",
            "action uart.send_line(text=\"go\") file/test:1 done @0",
            "event s1 seq=1 @300 [text=\"BOOT OK\"] through=300",
            "verdict expect file/test:1 pass [0,3000] \"BOOT OK\" samples=1 through=300",
            "action uart.send_line(text=\"next\") file/test:1 done @300",
            "leave test file/test:1 ran_to_end @300",
        ],
    );
}

/// `event_before_barrier`: the barrier flushes one matching item numbered 1 and answers
/// `mark_seq` 1; no later item comes and the watermark reaches `je`: the line fails, and the
/// item is recorded and is no evidence (B13, ACC-3.6). Catches: an item before the barrier
/// counted, a barrier that does not arm by its `mark_seq`.
#[test]
fn event_before_barrier() {
    let text = expect_within("1 s", "expect uart.line contains \"BOOT OK\"");
    let case = Case::ecu(&[&text]).feed(script(vec![cue(
        On::Mark(1),
        vec![message(1, 1, 0, vec![line("BOOT OK", 0)], through(0))],
        None,
    )]));
    assert_lines(
        &test_lines(case),
        &[
            "enter test file/test:1 Stream @0",
            "subscribe s1 uart.line done",
            "event s1 seq=1 @0 [text=\"BOOT OK\"] through=0",
            "mark s1 file/test:1 done seq=1 @0",
            "action uart.send_line(text=\"go\") file/test:1 done @0",
            "verdict expect file/test:1 fail [0,1000] samples=0 through=1000",
            "leave test file/test:1 stopped_on_fail @1000",
        ],
    );
}

/// An event line beside a polled one in a window of 1 s; the read of the polled line asked at
/// `late_from` ms is answered at 1050 ms, so the engine clock passes `je` without the simulator
/// answering a wait there (B16 (c)): the watermark at `je` is what came before.
fn late_case(condition: &str, late_from: u64) -> Case {
    let text = format!(
        "uses console uart\nuses supply main\n\ntest Stream\n  uart.send_line text=\"go\"\n    within 1 s\n      {condition}\n      always main.output == off\n"
    );
    Case::ecu(&[&text]).hook(move |call, now| {
        if call.member.as_str() == "output" && now == Nanos(late_from * MS) {
            Hooked::Late(1050 * MS)
        } else {
            Hooked::Twin
        }
    })
}

/// `absence_without_watermark`: `never`, no item, the engine clock reaches `je` and the
/// watermark is below it: inconclusive (observation gap), never a pass (ACC-3.6). Catches: an
/// absence that passes without a watermark at `je`, a watermark taken from the engine clock.
#[test]
fn absence_without_watermark() {
    let lines = late_case("never uart.line contains \"PANIC\"", 900).lines();
    assert_eq!(
        the_line(&lines, "verdict never"),
        "verdict never file/test:1 inconclusive:observation_gap [0,1000] samples=0 through=900"
    );
}

/// `absence_nothing_observed`: `never`, no item, and nothing since the barrier (no message, no
/// rise of the watermark above the barrier's own): inconclusive (no sample), and the verdict line
/// has no watermark (decision 47's C2: the barrier's own is not one the stream gave, never
/// `through=0`). A message after the barrier that carries nothing is something seen: an
/// observation gap, still without a watermark. Catches: the barrier's own watermark taken for
/// something observed, or written as the line's watermark; no sample told as a gap; a message
/// after the barrier not counted as seen.
#[test]
fn absence_nothing_observed() {
    let lines = late_case("never uart.line contains \"PANIC\"", 0).lines();
    assert_eq!(
        the_line(&lines, "verdict never"),
        "verdict never file/test:1 inconclusive:no_sample [0,1000] samples=0"
    );
    let empty = late_case("never uart.line contains \"PANIC\"", 0)
        .feed(script(vec![cue(
            On::Call("output"),
            vec![message(1, 1, 0, Vec::new(), None)],
            None,
        )]))
        .lines();
    assert_eq!(
        the_line(&empty, "verdict never"),
        "verdict never file/test:1 inconclusive:observation_gap [0,1000] samples=0"
    );
}

/// B13: an item of a message numbered at or below the barrier's `mark_seq` is before the
/// window, also when it comes after the barrier answered (the adapter numbered messages the
/// host had not handed over yet). Catches: a barrier that arms by the arrival of its answer
/// alone.
#[test]
fn an_item_numbered_before_the_barrier_is_no_evidence() {
    let text = expect_within("1 s", "expect uart.line contains \"BOOT OK\"");
    let case = Case::ecu(&[&text])
        .mark(|stream, _, now| Input::Marked {
            stream,
            outcome: ExchangeOutcome::Done,
            mark_seq: Some(2),
            at: point(now),
        })
        .feed(script(vec![cue(
            On::Call("send_line"),
            vec![
                message(1, 1, 0, vec![line("BOOT OK", 0)], through(0)),
                message(1, 2, 0, vec![line("BOOT OK", 0)], through(0)),
            ],
            None,
        )]));
    let lines = test_lines(case);
    assert_eq!(
        the_line(&lines, "verdict"),
        "verdict expect file/test:1 fail [0,1000] samples=0 through=1000"
    );
}

/// `fail_without_watermark`: `expect`, nothing matches, the watermark is below `je`:
/// inconclusive (observation gap), not a fail. Catches: an `expect` that fails without the
/// coverage of its window.
#[test]
fn fail_without_watermark() {
    let lines = late_case("expect uart.line contains \"BOOT OK\"", 900).lines();
    assert_eq!(
        the_line(&lines, "verdict expect"),
        "verdict expect file/test:1 inconclusive:observation_gap [0,1000] samples=0 through=900"
    );
}

/// `foreign_clock_watermark` and C10: a watermark above `je` on the clock `adapter`, and one
/// the host did not hand on as a watermark (`through_raw`), are recorded as they came and not
/// used: inconclusive (observation gap). Catches: a watermark of another clock or a raw one
/// counted (the line would pass), a watermark not recorded.
#[test]
fn foreign_clock_watermark() {
    let foreign = Some(LineThrough::Understood {
        ns: Nanos(2000 * MS),
        clock: ClockName::Adapter,
    });
    let raw = Some(LineThrough::Raw {
        ns: Nanos(2000 * MS),
        clock: "monotonic".to_owned(),
    });
    let lines = late_case("never uart.line contains \"PANIC\"", 900)
        .feed(script(vec![cue(
            On::Wait(500),
            vec![
                message(1, 1, 500, Vec::new(), foreign),
                message(1, 2, 500, Vec::new(), raw),
            ],
            None,
        )]))
        .lines();
    assert!(
        lines.contains(&"event s1 seq=1 @500 [] through=2000@adapter".to_owned()),
        "{lines:#?}"
    );
    assert!(
        lines.contains(&"event s1 seq=2 @500 [] through_raw=2000@monotonic".to_owned()),
        "{lines:#?}"
    );
    assert_eq!(
        the_line(&lines, "verdict never"),
        "verdict never file/test:1 inconclusive:observation_gap [0,1000] samples=0 through=900"
    );
}

/// `seq_gap` and C13: messages 1 and then 3 inside the window, the watermark at `je`: the
/// `never` is inconclusive (observation gap), and its `through` is at `je` (the gap, not the
/// watermark, broke the coverage). Catches: a gap of `seq` not seen, a pass over a gap.
#[test]
fn seq_gap() {
    let text = expect_within("1 s", "never uart.line contains \"PANIC\"");
    let case = Case::ecu(&[&text]).feed(script(vec![
        cue(
            On::Wait(1000),
            vec![message(1, 1, 200, vec![line("status", 200)], through(200))],
            reached(200),
        ),
        cue(
            On::Wait(1000),
            vec![message(1, 3, 400, vec![line("ok", 400)], through(400))],
            reached(400),
        ),
    ]));
    let lines = test_lines(case);
    assert_eq!(
        the_line(&lines, "verdict never"),
        "verdict never file/test:1 inconclusive:observation_gap [0,1000] samples=2 through=1000"
    );
}

/// `edge_item`: a matching item handed over after `je` whose reported earlier bound is inside:
/// inconclusive (edge straddle), its evidence across the end. Catches: an item judged by its
/// reported bound alone, an item after `je` ignored.
#[test]
fn edge_item() {
    let text = expect_within("1 s", "expect uart.line contains \"BOOT OK\"");
    let across = item(
        vec![("text", Value::Text("BOOT OK".to_owned()))],
        Origin::Measured,
        Some(900),
        1200,
        ClockName::Virtual,
    );
    let case = Case::ecu(&[&text]).feed(script(vec![cue(
        On::Wait(1000),
        vec![message(1, 1, 1200, vec![across], through(1200))],
        reached(1200),
    )]));
    let lines = case.run().lines;
    let Some(verdict) = lines.iter().find_map(|line| match line {
        EventBody::Verdict(verdict) => Some(verdict.clone()),
        _ => None,
    }) else {
        panic!("no verdict: {lines:#?}");
    };
    assert_eq!(
        describe(&EventBody::Verdict(verdict.clone())),
        "verdict expect file/test:1 inconclusive:edge_straddle [0,1000] samples=0 through=1200"
    );
    assert_eq!(
        verdict.evidence,
        Some(TimeInterval {
            earliest: Some(Nanos(900 * MS)),
            latest: Nanos(1200 * MS)
        })
    );
}

/// `unknown_earlier_bound`: an item on the clock `adapter` right after the action: its
/// evidence starts at the barrier's end, which is before `s`: inconclusive (edge straddle). No
/// watermark came above the barrier's own, so the line shows none (C2). Catches: a reported time
/// of another clock used as evidence (the item would pass).
#[test]
fn unknown_earlier_bound() {
    let text = expect_within("1 s", "expect uart.line contains \"BOOT OK\"");
    let adapter = item(
        vec![("text", Value::Text("BOOT OK".to_owned()))],
        Origin::Measured,
        Some(30),
        30,
        ClockName::Adapter,
    );
    let go = Value::Text("go".to_owned());
    let case = Case::ecu(&[&text])
        .hook(move |call, _| {
            if call.args.iter().any(|(_, value)| *value == go) {
                Hooked::Instead(Input::Reply {
                    serial: call.serial,
                    reply: CallReply::Done { values: Vec::new() },
                    at: TimeSpan {
                        start: Nanos(10 * MS),
                        end: Nanos(20 * MS),
                    },
                })
            } else {
                Hooked::Twin
            }
        })
        .feed(script(vec![cue(
            On::Wait(1020),
            vec![message(1, 1, 30, vec![adapter], None)],
            reached(30),
        )]));
    let lines = test_lines(case);
    assert_eq!(
        the_line(&lines, "verdict expect"),
        "verdict expect file/test:1 inconclusive:edge_straddle [10,1020] samples=0"
    );
}

/// `raw_item`: an item the host did not understand is recorded as it came and breaks the
/// coverage (E5): the `never` is inconclusive with the watermark at `je`. Catches: an item not
/// understood skipped, a raw item counted as a sample.
#[test]
fn raw_item() {
    let text = expect_within("1 s", "never uart.line contains \"PANIC\"");
    let case = Case::ecu(&[&text]).feed(script(vec![cue(
        On::Wait(1000),
        vec![message(
            1,
            1,
            200,
            vec![ItemIn::Raw("42".to_owned())],
            through(200),
        )],
        reached(200),
    )]));
    let lines = test_lines(case);
    assert!(
        lines.contains(&"event s1 seq=1 @200 [raw] through=200".to_owned()),
        "{lines:#?}"
    );
    assert_eq!(
        the_line(&lines, "verdict never"),
        "verdict never file/test:1 inconclusive:observation_gap [0,1000] samples=0 through=1000"
    );
}

/// `weak_item`: a matching item of origin `commanded_unconfirmed` does not end the `expect`
/// (FR judgment D-3 on event lines, FX-ENG4): with no match of a strong origin to the end of the
/// window, the line is inconclusive (weak ground, E8) with that origin, at `je`. A weak item
/// that does not match decides nothing, so the `never` beside it passes with the note of a
/// stimulus that confirms nothing (E7). At `je` the two lines are judged in line order. Catches:
/// a weak item taken as evidence, a weak item that ends the `expect` where it came (the old E8),
/// a weak item that does not match deciding the line.
#[test]
fn weak_item() {
    let text = "uses console uart\n\ntest Stream\n  uart.send_line text=\"go\"\n    within 1 s\n      never uart.line contains \"PANIC\"\n      expect uart.line contains \"QUIET\"\n";
    let quiet = item(
        vec![("text", Value::Text("QUIET".to_owned()))],
        Origin::CommandedUnconfirmed,
        Some(200),
        200,
        ClockName::Virtual,
    );
    let case = Case::ecu(&[text]).feed(script(vec![cue(
        On::Wait(1000),
        vec![message(1, 1, 200, vec![quiet], through(200))],
        reached(200),
    )]));
    let run = case.run();
    let lines: Vec<String> = run.lines.iter().map(describe).collect();
    assert_lines(
        &between(&lines, "event", "leave test"),
        &[
            "event s1 seq=1 @200 [text=\"QUIET\"/commanded_unconfirmed] through=200",
            "verdict never file/test:1 pass [0,1000] samples=1 through=1000 note",
            "verdict expect file/test:1 inconclusive:weak_origin [0,1000] samples=1 through=1000",
            "leave test file/test:1 ran_to_end @1000",
        ],
    );
    let weak = run.lines.iter().find_map(|line| match line {
        EventBody::Verdict(verdict) if verdict.origin.is_some() => verdict.origin,
        _ => None,
    });
    assert_eq!(weak, Some(Origin::CommandedUnconfirmed));
}

/// FX-ENG4 (FR judgment D-3 widened to event lines): items neither true nor false do not end an
/// event `expect`; a match of a strong origin after them passes it, where it comes. Here the
/// first item matches with a weak origin, the second is a word the field declares "not known"
/// (L5: `uart.line` declares none, so the case takes the weak origin twice), and the third is a
/// match of a measured origin. Catches: the old E8, which ended the line inconclusive (weak
/// evidence) at the first item, and an engine that keeps the weak origin on the pass.
#[test]
fn a_strong_match_after_weak_items_passes_the_expect() {
    let text = "uses console uart\n\ntest Stream\n  uart.send_line text=\"go\"\n    within 1 s\n      expect uart.line contains \"QUIET\"\n";
    let line = |at: u64, origin| {
        item(
            vec![("text", Value::Text("QUIET".to_owned()))],
            origin,
            Some(at),
            at,
            ClockName::Virtual,
        )
    };
    let case = Case::ecu(&[text]).feed(script(vec![cue(
        On::Wait(1000),
        vec![
            message(
                1,
                1,
                200,
                vec![line(200, Origin::CommandedUnconfirmed)],
                through(200),
            ),
            message(1, 2, 300, vec![line(300, Origin::Unknown)], through(300)),
            message(1, 3, 400, vec![line(400, Origin::Measured)], through(400)),
        ],
        reached(400),
    )]));
    let run = case.run();
    let lines: Vec<String> = run.lines.iter().map(describe).collect();
    let verdicts: Vec<&String> = lines
        .iter()
        .filter(|line| line.starts_with("verdict"))
        .collect();
    assert_eq!(
        verdicts,
        ["verdict expect file/test:1 pass [0,1000] \"QUIET\" samples=3 through=400"],
        "{lines:#?}"
    );
    let passed = run.lines.iter().find_map(|line| match line {
        EventBody::Verdict(verdict) => Some((verdict.origin, verdict.evidence)),
        _ => None,
    });
    assert_eq!(
        passed,
        Some((
            Some(Origin::Measured),
            Some(TimeInterval {
                earliest: Some(Nanos(400 * MS)),
                latest: Nanos(400 * MS),
            })
        ))
    );
}

const TWO_ACTIONS: &str = "uses console uart\n\ntest Stream\n  uart.send_line text=\"a\"\n    within 1 s\n      expect uart.line contains \"A\"\n  uart.send_line text=\"b\"\n    within 1 s\n      expect uart.line contains \"B\"\n";

/// `mark_failed`: a barrier that does not end `done` leaves its observers unarmed: each is
/// inconclusive (observation gap) when its window opens, with the stream's watermark, and the
/// action is still sent (E2, `hbs_record.md` 16.5 reading 4); an item that comes is no evidence.
/// Catches: an action skipped for a failed barrier, an unarmed observer judged by items, the
/// watermark lost.
#[test]
fn mark_failed() {
    let mut marks = 0;
    let case = Case::ecu(&[TWO_ACTIONS])
        .mark(move |stream, last, now| {
            marks += 1;
            if marks == 1 {
                Input::Marked {
                    stream,
                    outcome: ExchangeOutcome::Done,
                    mark_seq: Some(last),
                    at: point(now),
                }
            } else {
                Input::Marked {
                    stream,
                    outcome: ExchangeOutcome::AdapterRejected {
                        detail: detail("rejected", Some("mark refused")),
                    },
                    mark_seq: None,
                    at: point(now),
                }
            }
        })
        .feed(script(vec![
            cue(
                On::Wait(1000),
                vec![message(1, 1, 100, vec![line("A", 100)], through(100))],
                reached(100),
            ),
            cue(
                On::Call("send_line"),
                vec![message(1, 2, 100, vec![line("B", 100)], through(100))],
                None,
            ),
        ]));
    assert_lines(
        &test_lines(case),
        &[
            "enter test file/test:1 Stream @0",
            "subscribe s1 uart.line done",
            "mark s1 file/test:1 done seq=0 @0",
            "action uart.send_line(text=\"a\") file/test:1 done @0",
            "event s1 seq=1 @100 [text=\"A\"] through=100",
            "verdict expect file/test:1 pass [0,1000] \"A\" samples=1 through=100",
            "mark s1 file/test:1 adapter_rejected @100",
            "event s1 seq=2 @100 [text=\"B\"] through=100",
            "action uart.send_line(text=\"b\") file/test:1 done @100",
            "verdict expect file/test:1 inconclusive:observation_gap [100,1100] samples=0 through=100",
            "leave test file/test:1 ran_to_end @100",
        ],
    );
}

/// `subscribe_failed`: a subscription that does not end `done` has no barrier and no stream:
/// its observers are inconclusive (observation gap) without a watermark, and the action is
/// still sent (E2). Catches: a barrier on a stream that is not there, an action skipped.
#[test]
fn subscribe_failed() {
    let text = expect_within("500 ms", "never uart.line contains \"PANIC\"");
    let case = Case::ecu(&[&text]).subscribe(|stream, now| Input::Subscribed {
        stream,
        outcome: ExchangeOutcome::AdapterRejected {
            detail: detail("rejected", Some("subscription refused")),
        },
        at: point(now),
    });
    assert_lines(
        &test_lines(case),
        &[
            "enter test file/test:1 Stream @0",
            "subscribe s1 uart.line adapter_rejected",
            "action uart.send_line(text=\"go\") file/test:1 done @0",
            "verdict never file/test:1 inconclusive:observation_gap [0,500] samples=0",
            "action uart.send_line(text=\"next\") file/test:1 done @0",
            "leave test file/test:1 ran_to_end @0",
        ],
    );
}

/// `delayed_window` for an event line: the judging interval is `[d + D, d + T]`; an item
/// before `d + D` is no sample and no evidence. Catches: a delayed window that counts from
/// `s`, an item before its start counted.
#[test]
fn delayed_event_window() {
    let text = expect_within("200 ms .. 1 s", "expect uart.line contains \"BOOT OK\"");
    let case = Case::ecu(&[&text]).feed(script(vec![cue(
        On::Wait(1000),
        vec![
            message(1, 1, 100, vec![line("BOOT OK", 100)], through(100)),
            message(1, 2, 300, vec![line("BOOT OK", 300)], through(300)),
        ],
        reached(300),
    )]));
    let lines = test_lines(case);
    assert_eq!(
        the_line(&lines, "verdict"),
        "verdict expect file/test:1 pass [200,1000] \"BOOT OK\" samples=1 through=300"
    );
}

/// `full_window` for an event line: decided at its item, the window stays open to `je`, and
/// the next node starts there (E10). Catches: a `full` window that ends at its decision.
#[test]
fn full_event_window() {
    let text = expect_within("1 s full", "expect uart.line contains \"BOOT OK\"");
    let case = Case::ecu(&[&text]).feed(script(vec![cue(
        On::Wait(1000),
        vec![message(1, 1, 300, vec![line("BOOT OK", 300)], through(300))],
        reached(300),
    )]));
    let lines = test_lines(case);
    assert_lines(
        &between(&lines, "verdict", "leave test"),
        &[
            "verdict expect file/test:1 pass [0,1000] \"BOOT OK\" samples=1 through=300",
            "action uart.send_line(text=\"next\") file/test:1 done @1000",
            "leave test file/test:1 ran_to_end @1000",
        ],
    );
}

/// `two_windows` with event lines: every stream the windows need is subscribed in line order,
/// then one barrier per stream in line order, all before the action (E1, W1); each line ends on
/// its own and the next node waits for both windows. Catches: a barrier per line, a barrier
/// before all subscriptions, a next node after the first window.
#[test]
fn two_event_windows() {
    let text = "uses console uart\nuses can bus\n\ntest Stream\n  uart.send_line text=\"go\"\n    within 500 ms\n      expect uart.line contains \"A\"\n      never uart.line contains \"PANIC\"\n    within 1 s\n      never bus.frame id=0x7FF\n  uart.send_line text=\"next\"\n";
    let frame = item(
        vec![
            ("id", Value::Int(0x123)),
            ("data", Value::Bytes(vec![1, 2])),
            ("dlc", Value::Int(2)),
        ],
        Origin::Measured,
        Some(300),
        300,
        ClockName::Virtual,
    );
    let case = Case::ecu(&[text]).feed(script(vec![
        cue(
            On::Wait(500),
            vec![message(1, 1, 200, vec![line("A", 200)], through(200))],
            reached(200),
        ),
        cue(
            On::Wait(500),
            vec![message(2, 1, 300, vec![frame], through(300))],
            reached(300),
        ),
    ]));
    assert_lines(
        &test_lines(case),
        &[
            "enter test file/test:1 Stream @0",
            "subscribe s1 uart.line done",
            "subscribe s2 bus.frame done",
            "mark s1 file/test:1 done seq=0 @0",
            "mark s2 file/test:1 done seq=0 @0",
            "action uart.send_line(text=\"go\") file/test:1 done @0",
            "event s1 seq=1 @200 [text=\"A\"] through=200",
            "verdict expect file/test:1 pass [0,500] \"A\" samples=1 through=200",
            "event s2 seq=1 @300 [id=291,data=hex\"0102\",dlc=2] through=300",
            "verdict never file/test:1 pass [0,500] samples=1 through=500 note",
            "verdict never file/test:1 pass [0,1000] samples=0 through=1000 note",
            "action uart.send_line(text=\"next\") file/test:1 done @1000",
            "leave test file/test:1 ran_to_end @1000",
        ],
    );
}

/// `block_window` with an event line: it is armed when the run reaches the `within` line and
/// counts from the instant after its barrier's answer (E1). Catches: a block window armed at
/// the start of the test, or counted from before its barrier.
#[test]
fn block_event_window() {
    let text = "uses console uart\n\ntest Stream\n  wait 100 ms\n  within 1 s\n    expect uart.line contains \"BOOT OK\"\n";
    let case = Case::ecu(&[text]).feed(script(vec![cue(
        On::Wait(1100),
        vec![message(1, 1, 300, vec![line("BOOT OK", 300)], through(300))],
        reached(300),
    )]));
    assert_lines(
        &test_lines(case),
        &[
            "enter test file/test:1 Stream @0",
            "wait file/test:1 [0,100] late=0",
            "subscribe s1 uart.line done",
            "mark s1 file/test:1 done seq=0 @100",
            "event s1 seq=1 @300 [text=\"BOOT OK\"] through=300",
            "verdict expect file/test:1 pass [100,1100] \"BOOT OK\" samples=1 through=300",
            "leave test file/test:1 ran_to_end @300",
        ],
    );
}

/// `call_window` with an event line: armed after the call ends, its window counts from the
/// instant after the barrier; an item that raced the call's last answer, or the window's own
/// barrier, came before that barrier and is no evidence. Catches: a call window armed before
/// the call, an item of the call counted, an item numbered at the barrier's mark counted (B13).
#[test]
fn call_event_window() {
    let text = "uses console uart\n\ngroup poke\n  param port console\n  port.send_line text=\"go\"\n\ntest Stream\n  call poke port=uart\n    within 1 s\n      expect uart.line contains \"BOOT OK\"\n";
    let case = Case::ecu(&[text]).feed(script(vec![cue(
        On::Wait(1000),
        vec![message(1, 1, 400, vec![line("BOOT OK", 400)], through(400))],
        reached(400),
    )]));
    let lines = test_lines(case);
    assert_lines(
        &between(&lines, "leave call", "leave test"),
        &[
            "leave call file/test:1/call:8 ran_to_end @0",
            "subscribe s1 uart.line done",
            "mark s1 file/test:1 done seq=0 @0",
            "event s1 seq=1 @400 [text=\"BOOT OK\"] through=400",
            "verdict expect file/test:1 pass [0,1000] \"BOOT OK\" samples=1 through=400",
            "leave test file/test:1 ran_to_end @400",
        ],
    );
    // The stream is subscribed before the call (by a watch). A matching item races the call's
    // last answer, and one races the barrier of the call's window, both at the instant the call
    // ends and its window opens: each came before that barrier (the second is numbered at its
    // mark, B13), so the line passes at 400 ms, not at 0.
    let watched = "uses console uart\n\ngroup poke\n  param port console\n  port.send_line text=\"go\"\n\ntest Stream\n  watch never uart.line contains \"PANIC\"\n  call poke port=uart\n    within 1 s\n      expect uart.line contains \"BOOT OK\"\n";
    let raced = Case::ecu(&[watched]).feed(script(vec![
        cue(
            On::Call("send_line"),
            vec![message(1, 1, 0, vec![line("BOOT OK", 0)], through(0))],
            None,
        ),
        cue(
            On::Mark(1),
            vec![message(1, 2, 0, vec![line("BOOT OK", 0)], through(0))],
            None,
        ),
        cue(
            On::Wait(1000),
            vec![message(1, 3, 400, vec![line("BOOT OK", 400)], through(400))],
            reached(400),
        ),
    ]));
    let lines = test_lines(raced);
    assert_lines(
        &between(&lines, "event s1 seq=1", "verdict expect"),
        &[
            "event s1 seq=1 @0 [text=\"BOOT OK\"] through=0",
            "action uart.send_line(text=\"go\") file/test:1/call:9 done @0",
            "leave call file/test:1/call:9 ran_to_end @0",
            "event s1 seq=2 @0 [text=\"BOOT OK\"] through=0",
            "mark s1 file/test:1 done seq=2 @0",
            "event s1 seq=3 @400 [text=\"BOOT OK\"] through=400",
            "verdict expect file/test:1 pass [0,1000] \"BOOT OK\" samples=1 through=400",
        ],
    );
}

const WATCHED: &str = "uses console uart\n\ntest Watch\n  on fail continue\n  watch never uart.line contains \"PANIC\"\n\n  step One\n    uart.send_line text=\"go\"\n    wait 1 s\n    expect uart.state == open\n\n  teardown\n    uart.send_line text=\"bye\"\n";

/// `watch_*`: an event watch is armed after the setup with its barrier (T1); an item that
/// violates it during a `wait` fails it with the window [arming, the violation], stops the body
/// at that instant also under `on fail continue` (no `wait` line: it did not reach its end),
/// leaves the rest not evaluated (the earlier failure), and the teardown runs (T2). Catches: a
/// watch that is not armed, a violation that waits for the end of the wait, `continue` going
/// on after a violation.
#[test]
fn an_event_watch_violated_in_a_wait_stops_the_body() {
    let case = Case::ecu(&[WATCHED]).feed(script(vec![cue(
        On::Wait(1000),
        vec![message(1, 1, 300, vec![line("PANIC", 300)], through(300))],
        reached(300),
    )]));
    assert_lines(
        &test_lines(case),
        &[
            "enter test file/test:1 Watch @0",
            "subscribe s1 uart.line done",
            "mark s1 file/test:1 done seq=0 @0",
            "enter step file/test:1/step:1 One @0",
            "action uart.send_line(text=\"go\") file/test:1/step:1 done @0",
            "event s1 seq=1 @300 [text=\"PANIC\"] through=300",
            "verdict watch_never file/test:1 fail [0,300] \"PANIC\" samples=1 through=300",
            "verdict expect file/test:1/step:1 not_evaluated:earlier_failure samples=0",
            "leave step file/test:1/step:1 stopped_on_watch @300",
            "action uart.send_line(text=\"bye\") file/test:1/teardown done @300",
            "leave test file/test:1 stopped_on_watch @300",
        ],
    );
}

/// `watch_*`: an item that violates a watch while an action of the body is on its way stops
/// the body when the action is answered (the run moves on with the answer, section 16.3): the
/// action's line is written, nothing after it runs. Catches: a stop that drops the answer of
/// the exchange outstanding, a body that goes on after the violation.
#[test]
fn an_event_watch_violated_while_an_action_is_answered() {
    let case = Case::ecu(&[WATCHED]).feed(script(vec![cue(
        On::Call("send_line"),
        vec![message(1, 1, 0, vec![line("PANIC", 0)], through(0))],
        None,
    )]));
    assert_lines(
        &test_lines(case),
        &[
            "enter test file/test:1 Watch @0",
            "subscribe s1 uart.line done",
            "mark s1 file/test:1 done seq=0 @0",
            "enter step file/test:1/step:1 One @0",
            "event s1 seq=1 @0 [text=\"PANIC\"] through=0",
            "verdict watch_never file/test:1 fail [0,0] \"PANIC\" samples=1",
            "action uart.send_line(text=\"go\") file/test:1/step:1 done @0",
            "verdict expect file/test:1/step:1 not_evaluated:earlier_failure samples=0",
            "leave step file/test:1/step:1 stopped_on_watch @0",
            "action uart.send_line(text=\"bye\") file/test:1/teardown done @0",
            "leave test file/test:1 stopped_on_watch @0",
        ],
    );
}

/// A test under `on fail continue` (or `stop`) with an event watch and, under the action of
/// step One (or of the body), a window `never` on the same stream; step Two after it.
fn watch_and_window(on_fail: &str, in_step: bool) -> String {
    let body = if in_step {
        "  step One\n    uart.send_line text=\"go\"\n      within 1 s\n        never uart.line contains \"PANIC\"\n  step Two\n    expect uart.state == open\n"
    } else {
        "  uart.send_line text=\"go\"\n    within 1 s\n      never uart.line contains \"PANIC\"\n  step Two\n    expect uart.state == open\n"
    };
    format!(
        "uses console uart\n\ntest Watch\n{on_fail}  watch never uart.line contains \"PANIC\"\n\n{body}\n  teardown\n    uart.send_line text=\"bye\"\n"
    )
}

/// T2 with F2 of decision 47: one item violates the watch and fails a window `never` at the same
/// instant. The violation stops the body at that instant also under `on fail continue`, whether
/// the window line stands in a step or not: the flow is `stopped_on_watch`, step Two is not
/// evaluated (the earlier failure), the teardown runs; under `on fail stop` the same (the watch
/// came first, in line order). Catches: the window line's fail under `continue` (a stop of its
/// step only, or of nothing outside a step) taking the place of the violation's stop; the
/// window's fail taken for the first stop under `stop`.
#[test]
fn a_watch_violated_with_a_window_fail_of_its_instant_stops_the_body() {
    let feed = || {
        script(vec![cue(
            On::Wait(1000),
            vec![message(1, 1, 300, vec![line("PANIC", 300)], through(300))],
            reached(300),
        )])
    };
    let stopped = |step: &str| {
        vec![
            "event s1 seq=1 @300 [text=\"PANIC\"] through=300".to_owned(),
            "verdict watch_never file/test:1 fail [0,300] \"PANIC\" samples=1 through=300"
                .to_owned(),
            format!(
                "verdict never file/test:1{step} fail [0,1000] \"PANIC\" samples=1 through=300"
            ),
        ]
    };
    for on_fail in ["  on fail continue\n", "", "  on fail stop\n"] {
        let lines = test_lines(Case::ecu(&[&watch_and_window(on_fail, true)]).feed(feed()));
        let mut expected = stopped("/step:1");
        expected.extend([
            "leave step file/test:1/step:1 stopped_on_watch @300".to_owned(),
            "verdict expect file/test:1/step:2 not_evaluated:earlier_failure samples=0".to_owned(),
            "action uart.send_line(text=\"bye\") file/test:1/teardown done @300".to_owned(),
            "leave test file/test:1 stopped_on_watch @300".to_owned(),
        ]);
        let expected: Vec<&str> = expected.iter().map(String::as_str).collect();
        assert_lines(&between(&lines, "event", "leave test"), &expected);
        let lines = test_lines(Case::ecu(&[&watch_and_window(on_fail, false)]).feed(feed()));
        let mut expected = stopped("");
        expected.extend([
            "verdict expect file/test:1/step:1 not_evaluated:earlier_failure samples=0".to_owned(),
            "action uart.send_line(text=\"bye\") file/test:1/teardown done @300".to_owned(),
            "leave test file/test:1 stopped_on_watch @300".to_owned(),
        ]);
        let expected: Vec<&str> = expected.iter().map(String::as_str).collect();
        assert_lines(&between(&lines, "event", "leave test"), &expected);
    }
}

/// F2 of decision 47 the other way round (section 5.5 "이유는 먼저 온 실패를 따른다"): under `on
/// fail stop` a polled `always` of a window fails at 0 ms and waits for the reads of its instant;
/// during the next read of that instant an item violates the watch. The violation stops the body
/// at once, and the fail, which came first, gives the flow (`stopped_on_fail`); under `on fail
/// continue` the fail stops only its step, so the violation gives it (`stopped_on_watch`).
/// Catches: a stop at once that drops the fail waiting before it.
#[test]
fn a_watch_violated_after_a_window_fail_of_its_instant_keeps_the_fail_first() {
    let text = |head: &str| {
        format!(
            "uses console uart\nuses supply main\nuses relay ign\n\ntest Fold\n{head}  watch never uart.line contains \"PANIC\"\n  setup\n    main.set voltage=12V limit=2A\n    main.on\n  ign.close\n    within 300 ms\n      always main.output == off\n      always main.voltage > 1 V\n  teardown\n    ign.open\n    main.off\n"
        )
    };
    for (head, flow) in [
        ("", "stopped_on_fail"),
        ("  on fail continue\n", "stopped_on_watch"),
    ] {
        let case = Case::ecu(&[&text(head)]).feed(script(vec![cue(
            On::Call("voltage"),
            vec![message(1, 1, 0, vec![line("PANIC", 0)], through(0))],
            None,
        )]));
        let expected = [
            "action ign.close file/test:1 done @0".to_owned(),
            "read main.output window @0 output=on done".to_owned(),
            "verdict always file/test:1 fail [0,300] on samples=1".to_owned(),
            "event s1 seq=1 @0 [text=\"PANIC\"] through=0".to_owned(),
            "verdict watch_never file/test:1 fail [0,0] \"PANIC\" samples=1".to_owned(),
            "read main.voltage window @0 voltage=12 V done".to_owned(),
            "verdict always file/test:1 not_evaluated:earlier_failure samples=0".to_owned(),
            "action ign.open file/test:1/teardown done @0".to_owned(),
            "action main.off file/test:1/teardown done @0".to_owned(),
            format!("leave test file/test:1 {flow} @0"),
        ];
        let expected: Vec<&str> = expected.iter().map(String::as_str).collect();
        assert_lines(
            &between(&test_lines(case), "action ign.close", "leave test"),
            &expected,
        );
    }
}

/// T2 with F2 (다) of decision 47: an item violates the watch while the action is on its way,
/// and the action then ends `failed`. One stop gives the flow, the reason of the lines not
/// evaluated and every `leave`: the violation, which came first. Catches: the action's error
/// stopping the body with the violation's stop left behind (the step would leave
/// `stopped_on_error` and the test `stopped_on_watch`), a second stop run on the emptied body.
#[test]
fn a_watch_violated_before_an_action_fails_is_the_one_stop() {
    let go = Value::Text("go".to_owned());
    let case = Case::ecu(&[WATCHED])
        .hook(move |call, now| {
            if call.args.iter().any(|(_, value)| *value == go) {
                Hooked::Instead(Input::Reply {
                    serial: call.serial,
                    reply: CallReply::Failed {
                        detail: detail("failed", Some("the line is busy")),
                    },
                    at: point(now),
                })
            } else {
                Hooked::Twin
            }
        })
        .feed(script(vec![cue(
            On::Call("send_line"),
            vec![message(1, 1, 0, vec![line("PANIC", 0)], through(0))],
            None,
        )]));
    assert_lines(
        &between(&test_lines(case), "event", "leave test"),
        &[
            "event s1 seq=1 @0 [text=\"PANIC\"] through=0",
            "verdict watch_never file/test:1 fail [0,0] \"PANIC\" samples=1",
            "action uart.send_line(text=\"go\") file/test:1/step:1 failed @0",
            "verdict expect file/test:1/step:1 not_evaluated:earlier_failure samples=0",
            "leave step file/test:1/step:1 stopped_on_watch @0",
            "action uart.send_line(text=\"bye\") file/test:1/teardown done @0",
            "leave test file/test:1 stopped_on_watch @0",
        ],
    );
}

/// T2 with F8 of decision 47: two event watches on two streams; while the barrier of the second
/// is outstanding, an item of the first's stream (numbered after its barrier) violates the first.
/// The watch is decided as the watches are armed, and the violation stops the body before its
/// first node: nothing of the body runs, its lines are not evaluated (the earlier failure), the
/// first node's included, the flow is `stopped_on_watch`, the teardown runs. Catches: a
/// violation decided at the arming that stops nothing (the body would run to its end), the
/// lines of a node not begun left out of a stop.
#[test]
fn an_event_watch_violated_while_the_watches_are_armed_stops_the_body() {
    let text = "uses console uart\nuses can bus\n\ntest Watch\n  watch never uart.line contains \"PANIC\"\n  watch never bus.frame id=0x7FF\n  expect uart.state == open\n  uart.send_line text=\"go\"\n\n  teardown\n    uart.send_line text=\"bye\"\n";
    let case = Case::ecu(&[text]).feed(script(vec![cue(
        On::Mark(2),
        vec![message(1, 1, 0, vec![line("PANIC", 0)], through(0))],
        None,
    )]));
    let lines = test_lines(case);
    assert_lines(
        &between(&lines, "mark s1", "leave test"),
        &[
            "mark s1 file/test:1 done seq=0 @0",
            "event s1 seq=1 @0 [text=\"PANIC\"] through=0",
            "mark s2 file/test:1 done seq=0 @0",
            "verdict watch_never file/test:1 fail [0,0] \"PANIC\" samples=1",
            "verdict expect file/test:1 not_evaluated:earlier_failure samples=0",
            "mark s2 file/test:1 done seq=0 @0",
            "verdict watch_never file/test:1 pass [0,0] samples=0",
            "action uart.send_line(text=\"bye\") file/test:1/teardown done @0",
            "leave test file/test:1 stopped_on_watch @0",
        ],
    );
    assert!(
        lines.iter().all(|line| !line.contains("text=\"go\"")),
        "{lines:#?}"
    );
}

/// C6 of decision 47: where an item lies comes before its filter. Items before the judging
/// interval of a delayed window (before `d + D`) and after it (handed over past `je`) that lack
/// the filter's field are recorded and judge nothing; the line is judged by the items inside.
/// Catches: the filter held first (a missing field would make the line an error).
#[test]
fn an_item_outside_the_window_is_not_held_against_the_filter() {
    let text = "uses can bus\nuses console uart\n\ntest Stream\n  uart.send_line text=\"go\"\n    within 200 ms .. 1 s\n      expect bus.frame id=0x123\n";
    let bare = |at: u64| {
        item(
            vec![("data", Value::Bytes(vec![9]))],
            Origin::Measured,
            Some(at),
            at,
            ClockName::Virtual,
        )
    };
    let frame = item(
        vec![
            ("id", Value::Int(0x123)),
            ("data", Value::Bytes(vec![1, 2])),
            ("dlc", Value::Int(2)),
        ],
        Origin::Measured,
        Some(300),
        300,
        ClockName::Virtual,
    );
    let case = Case::ecu(&[text]).feed(script(vec![cue(
        On::Wait(1000),
        vec![
            message(1, 1, 100, vec![bare(100)], through(100)),
            message(1, 2, 300, vec![frame], through(300)),
        ],
        reached(300),
    )]));
    assert_eq!(
        the_line(&test_lines(case), "verdict"),
        "verdict expect file/test:1 pass [200,1000] hex\"0102\" samples=1 through=300"
    );
    // The read of the polled line asked at 900 ms is answered past `je`, and the message that
    // came with it holds an item of 1050 ms: outside the window, it judges nothing; the
    // watermark it carries covers `je`.
    let never = "uses can bus\nuses console uart\nuses supply main\n\ntest Stream\n  uart.send_line text=\"go\"\n    within 1 s\n      never bus.frame id=0x7FF\n      always main.output == off\n";
    let after = Case::ecu(&[never]).feed(move |asked, now| match asked {
        Asked::Call(call) if call.member.as_str() == "output" && now == Nanos(900 * MS) => Feed {
            messages: vec![message(1, 1, 1050, vec![bare(1050)], through(1050))],
            answer: None,
        },
        _ => Feed::default(),
    });
    assert_eq!(
        the_line(&test_lines(after), "verdict never"),
        "verdict never file/test:1 pass [0,1000] samples=0 through=1050 note"
    );
}

/// `watch_*`: a watch not violated is disarmed before the teardown with one closing barrier,
/// and passes when the coverage up to that instant is complete (T3); with a gap of `seq` it is
/// inconclusive. Catches: a watch never judged, a watch judged without its closing barrier, a
/// pass over a gap.
#[test]
fn an_event_watch_is_judged_when_it_is_disarmed() {
    let clean = test_lines(Case::ecu(&[WATCHED]));
    assert_lines(
        &between(&clean, "wait", "leave test"),
        &[
            "wait file/test:1/step:1 [0,1000] late=0",
            "read uart.state line @1000 state=open done",
            "verdict expect file/test:1/step:1 pass open samples=1",
            "leave step file/test:1/step:1 ran_to_end @1000",
            "mark s1 file/test:1 done seq=0 @1000",
            "verdict watch_never file/test:1 pass [0,1000] samples=0 through=1000",
            "action uart.send_line(text=\"bye\") file/test:1/teardown done @1000",
            "leave test file/test:1 ran_to_end @1000",
        ],
    );
    let gap = test_lines(Case::ecu(&[WATCHED]).feed(script(vec![cue(
        On::Wait(1000),
        vec![message(1, 2, 400, vec![line("ok", 400)], through(400))],
        reached(400),
    )])));
    assert_eq!(
        the_line(&gap, "verdict watch_never"),
        "verdict watch_never file/test:1 inconclusive:observation_gap [0,1000] samples=1 through=1000"
    );
}

/// `let_*` for an event reading: a `let` in a window takes the first item inside that passes
/// the filter (X2): a `let` line, no verdict line; without a value at `je` it fails with
/// complete coverage, and is inconclusive without it. Catches: a `let` that writes a verdict
/// when it got its value, a `let` without value that passes.
#[test]
fn a_let_of_an_event_takes_the_first_item_inside() {
    let text = "uses console uart\n\ntest Stream\n  uart.send_line text=\"go\"\n    within 1 s\n      let banner = uart.line\n  expect uart.state == open\n";
    let valued = test_lines(Case::ecu(&[text]).feed(script(vec![cue(
        On::Wait(1000),
        vec![message(1, 1, 300, vec![line("BOOT OK", 300)], through(300))],
        reached(300),
    )])));
    assert_lines(
        &between(&valued, "event", "leave test"),
        &[
            "event s1 seq=1 @300 [text=\"BOOT OK\"] through=300",
            "let banner file/test:1 uart.line=\"BOOT OK\" measured",
            "read uart.state line @300 state=open done",
            "verdict expect file/test:1 pass open samples=1",
            "leave test file/test:1 ran_to_end @300",
        ],
    );
    let missing = test_lines(Case::ecu(&[text]));
    assert_eq!(
        the_line(&missing, "verdict let"),
        "verdict let file/test:1 fail [0,1000] samples=0 through=1000"
    );
    let gap = test_lines(Case::ecu(&[text]).feed(script(vec![cue(
        On::Wait(1000),
        vec![message(
            1,
            1,
            300,
            vec![ItemIn::Raw("42".to_owned())],
            through(300),
        )],
        reached(300),
    )])));
    assert_eq!(
        the_line(&gap, "verdict let"),
        "verdict let file/test:1 inconclusive:observation_gap [0,1000] samples=0 through=1000"
    );
}

/// A filter argument narrows the items to those whose field equals it (E4): an item of another
/// `id` is no sample; the chosen field (`data`, the default field) is the value. Catches: a
/// filter not applied, the value of another field.
#[test]
fn a_filter_argument_narrows_the_items() {
    let text = "uses can bus\nuses console uart\n\ntest Stream\n  uart.send_line text=\"go\"\n    within 1 s\n      expect bus.frame id=0x123\n";
    let frame = |id: i128, at: u64| {
        item(
            vec![
                ("id", Value::Int(id)),
                ("data", Value::Bytes(vec![1, 2])),
                ("dlc", Value::Int(2)),
            ],
            Origin::Measured,
            Some(at),
            at,
            ClockName::Virtual,
        )
    };
    let case = Case::ecu(&[text]).feed(script(vec![cue(
        On::Wait(1000),
        vec![message(
            1,
            1,
            200,
            vec![frame(0x100, 200), frame(0x123, 200)],
            through(200),
        )],
        reached(200),
    )]));
    let lines = test_lines(case);
    assert_eq!(
        the_line(&lines, "verdict"),
        "verdict expect file/test:1 pass [0,1000] hex\"0102\" samples=1 through=200"
    );
}

/// `stream_outside_window`: a message while nothing is armed is recorded and is no evidence
/// (T4). Catches: a message judged by a window that is over.
#[test]
fn a_message_outside_every_window_is_recorded_only() {
    let text = "uses console uart\n\ntest Stream\n  uart.send_line text=\"go\"\n    within 100 ms\n      never uart.line contains \"PANIC\"\n  wait 1 s\n";
    let case = Case::ecu(&[text]).feed(script(vec![cue(
        On::Wait(1100),
        vec![message(1, 1, 500, vec![line("PANIC", 500)], through(500))],
        None,
    )]));
    assert_lines(
        &between(&test_lines(case), "verdict", "leave test"),
        &[
            "verdict never file/test:1 pass [0,100] samples=0 through=100 note",
            "event s1 seq=1 @500 [text=\"PANIC\"] through=500",
            "wait file/test:1 [100,1100] late=0",
            "leave test file/test:1 ran_to_end @1100",
        ],
    );
}

/// `port_lost_in_stream`: the port lost while a barrier is outstanding: the barrier's line
/// (`unknown`, the reply lost), the fault, the observer the barrier was arming
/// `not_evaluated(port_lost)` (FX-PORT, `hbs_engine.md` 17.12.4), the scopes left with
/// `port_lost`, unknown end states (section 5.8). An observer armed in an open window is
/// judged by nothing either: its line is `not_evaluated(port_lost)` too, never a verdict.
/// Catches: a barrier not recorded when the port is lost, a verdict invented for an armed
/// observer, and the line the loss cut left out (as it was before FX-PORT).
#[test]
fn the_port_lost_while_a_barrier_is_outstanding() {
    let text = expect_within("1 s", "expect uart.line contains \"BOOT OK\"");
    let lost = Case::ecu(&[&text]).mark(|_, _, now| Input::PortLost {
        detail: detail("stdout_closed", None),
        now,
        outstanding: Outstanding::Written(UnknownCause::ReplyLost),
    });
    let lines = lost.lines();
    assert_lines(
        &between(&lines, "subscribe", "end uart"),
        &[
            "subscribe s1 uart.line done",
            "mark s1 file/test:1 unknown @0",
            "fault port_lost",
            "verdict expect file/test:1 not_evaluated:port_lost samples=0",
            "leave test file/test:1 port_lost @0",
            "end uart twin unknown",
        ],
    );
    let open = Case::ecu(&[&text]).feed(script(vec![cue(
        On::Wait(1000),
        Vec::new(),
        Some(Input::PortLost {
            detail: detail("stdout_closed", None),
            now: Nanos(400 * MS),
            outstanding: Outstanding::None,
        }),
    )]));
    let lines = open.lines();
    let verdicts: Vec<&String> = lines
        .iter()
        .filter(|line| line.starts_with("verdict"))
        .collect();
    assert_eq!(
        verdicts,
        ["verdict expect file/test:1 not_evaluated:port_lost samples=0"],
        "{lines:#?}"
    );
}

/// H4: a started capture takes the `event` line of every message of its stream while it is
/// started, and its `stop` counts them; the messages of another stream of the run (`s1`, the
/// watch's `uart.line`) are not its. Catches: a capture of another stream, a count that stays
/// at zero, a capture after the stop.
#[test]
fn a_capture_takes_the_lines_of_its_stream() {
    let text = "uses console uart\n\ntest Capture\n  watch never uart.line contains \"PANIC\"\n  start uart.capture as log\n  wait 1 s\n  stop log\n  attach log\n  wait 1 s\n";
    let case = Case::ecu(&[text]).feed(script(vec![
        cue(
            On::Wait(1000),
            vec![
                message(1, 1, 100, vec![line("watched", 100)], through(100)),
                message(2, 1, 200, vec![line("one", 200)], through(200)),
                message(1, 2, 250, vec![line("watched", 250)], through(250)),
                message(2, 2, 300, vec![line("two", 300)], through(300)),
            ],
            None,
        ),
        cue(
            On::Wait(2000),
            vec![message(
                2,
                3,
                1500,
                vec![line("three", 1500)],
                through(1500),
            )],
            None,
        ),
    ]));
    let run = case.run();
    let lines: Vec<String> = run.lines.iter().map(describe).collect();
    assert!(
        lines.contains(&"subscribe s2 uart.capture done".to_owned()),
        "{lines:#?}"
    );
    assert!(
        lines.contains(&"resource stop log done file/test:1 items=2".to_owned()),
        "{lines:#?}"
    );
    let captured: Vec<String> = run
        .captures
        .iter()
        .map(|(handle, body)| format!("{} {}", handle.as_str(), describe(body)))
        .collect();
    assert_eq!(
        captured,
        vec![
            "log event s2 seq=1 @200 [text=\"one\"] through=200".to_owned(),
            "log event s2 seq=2 @300 [text=\"two\"] through=300".to_owned(),
        ]
    );
}

/// The inputs out of place on a stream (V5, sections 4.4 and 16.3), put before each answer of
/// a run: a time reached before the time asked for with no stream message since, a message
/// handed over before the engine clock, a barrier answer for another stream, one `done`
/// without its mark number. Each is unexpected and changes nothing: the run is the run without
/// them. Catches: an early time taken without a message, the clock moved back, a barrier
/// answer taken for the wrong stream or without its number.
#[test]
fn stream_inputs_out_of_place_are_unexpected_and_change_nothing() {
    let text = expect_within("1 s", "never uart.line contains \"PANIC\"");
    let feed = || {
        script(vec![cue(
            On::Wait(1000),
            vec![message(1, 1, 400, vec![line("ok", 400)], through(400))],
            reached(400),
        )])
    };
    let plain = Case::ecu(&[&text]).feed(feed()).run();
    let mut waits = 0;
    let probed = Case::ecu(&[&text])
        .feed(feed())
        .run_probed(move |asked, now| {
            let mut wrong = Vec::new();
            if let Some(before) = now.0.checked_sub(1) {
                wrong.push(Input::Stream {
                    stream: StreamRef(1),
                    batch: StreamBatch {
                        unknown_fields: Vec::new(),
                        seq: 1,
                        items: Vec::new(),
                        through: None,
                    },
                    at: Nanos(before),
                });
            }
            match asked {
                // The first wait had a message: an earlier time is taken then (V5).
                Asked::Wait(at) => {
                    waits += 1;
                    if waits > 1 {
                        wrong.push(Input::TimeReached {
                            now: Nanos(at.0 - 1),
                        });
                    }
                }
                Asked::Mark(stream) => {
                    wrong.push(Input::Marked {
                        stream: StreamRef(stream.0 + 1),
                        outcome: ExchangeOutcome::Done,
                        mark_seq: Some(0),
                        at: point(now),
                    });
                    wrong.push(Input::Marked {
                        stream: *stream,
                        outcome: ExchangeOutcome::Done,
                        mark_seq: None,
                        at: point(now),
                    });
                }
                _ => {}
            }
            wrong
        });
    assert_eq!(probed.lines, plain.lines);
}

/// A message of a stream whose subscription did not end `done` is unexpected: there is no
/// stream to take it (section 16.3). Catches: a message of a refused subscription taken.
#[test]
fn a_message_of_a_refused_subscription_is_unexpected() {
    let text = expect_within("1 s", "never uart.line contains \"PANIC\"");
    let refused = |stream, now| Input::Subscribed {
        stream,
        outcome: ExchangeOutcome::NotSent {
            detail: detail("stream_budget", None),
        },
        at: point(now),
    };
    let plain = Case::ecu(&[&text]).subscribe(refused).run();
    let probed = Case::ecu(&[&text])
        .subscribe(refused)
        .run_probed(|asked, now| match asked {
            Asked::Finished(_) => Vec::new(),
            _ => vec![message(1, 1, now.0 / MS, Vec::new(), None)],
        });
    assert_eq!(probed.lines, plain.lines);
}

/// The answer of this engine to a plan that observes the derived reading `reading` of `role`
/// whose declaration its extractor cannot read (decision 47's C8, FX-ENG3).
fn not_run(role: &str, reading: &str) -> Result<(), EngineError> {
    Err(EngineError::Unsupported {
        role: name(role),
        member: name(reading),
        cause: UnsupportedCause::DerivedReading,
    })
}

/// The std registry with a console whose derived reading `number` declares a field and no
/// extractor inputs: a hand-made type, not one `decode_type` gives. The extractor cannot read
/// it (`hbs_catalog::extract::number_source`).
pub fn console_with_a_number_field() -> Registry {
    let product = std_registry();
    let mut types = product.types().to_vec();
    let Some(number) = types
        .iter_mut()
        .filter(|kind| kind.id.name.as_str() == "console")
        .flat_map(|kind| kind.readings.iter_mut())
        .find(|reading| reading.derived.is_some())
    else {
        panic!("the std console has no derived reading");
    };
    number.params.clear();
    number.fields = vec![ReadingField {
        name: number.name.clone(),
        value_type: ValueType::Text,
        unit: None,
        limit: None,
        not_known: Vec::new(),
    }];
    match Registry::new(types, product.units().clone()) {
        Ok(registry) => registry,
        Err(error) => panic!("the std types with a changed console: {error:?}"),
    }
}

/// A derived reading (`console.number`) fits wherever a line observes it (a window's `expect`
/// and `never`, a `let` in a window, a `watch never`): its extractor's inputs are not filters,
/// and the engine reads it (FX-ENG3, FR-ALL-07; the cases of `fx_eng3` judge it). `Engine::new`
/// and `roles_to_open` take the plan. `always` on an event reading is a form the design does
/// not let a plan hold (E9): the planner refuses it on the line, one `always-on-event` on the
/// source token (package S2-N9c, S2-C decisions 49 item 1), so no runnable plan holds it and it
/// never reaches `Engine::new`. Catches: a derived reading refused as this engine's limit (the
/// answer before FX-ENG3), the extractor's inputs held as filters (a mismatch of the
/// declarations), `always` on an event let through to the engine (whose E9 guard answers
/// `ContextMismatch`, shown as an internal defect).
#[test]
fn a_derived_reading_fits_and_always_on_an_event_is_refused_by_the_planner() {
    let registry = std_registry();
    let watched = "uses console uart

test Stream
  watch never uart.number pattern=\"V={}\" unit=V > 20 V
  uart.send_line text=\"go\"
"
    .to_owned();
    for text in [
        expect_within("1 s", "expect uart.number pattern=\"V={}\" unit=V > 1 V"),
        expect_within("1 s", "never uart.number pattern=\"V={}\" unit=V > 20 V"),
        expect_within("1 s", "let level = uart.number pattern=\"V={}\" unit=V"),
        watched,
    ] {
        let plan = runnable(&[&text], &registry, &dut_ecu_a());
        assert!(
            roles_to_open(&plan, &registry, &dut_ecu_a()).is_ok(),
            "{text}"
        );
        assert_eq!(answer(plan, std_registry(), dut_ecu_a()), Ok(()), "{text}");
    }
    let always = expect_within("1 s", "always uart.line contains \"OK\"");
    let Some(line) = always.find("always uart.line") else {
        panic!("the case holds its line: {always}");
    };
    let source = line + "always ".len();
    let plan = planned(&[&always], &registry, &dut_ecu_a());
    let found: Vec<(Severity, Layer, &str, usize, usize)> = plan
        .diagnostics()
        .iter()
        .map(|diagnostic| {
            (
                diagnostic.severity,
                diagnostic.layer,
                diagnostic.kind.0,
                diagnostic.range.start,
                diagnostic.range.end,
            )
        })
        .collect();
    assert_eq!(
        found,
        [(
            Severity::Error,
            Layer::Binding,
            "always-on-event",
            source,
            source + "uart.line".len()
        )]
    );
    assert!(plan.foreign_diagnostics().is_empty());
    assert!(plan.into_runnable().is_err());
}

/// A derived reading whose declaration the extractor cannot read is not run: the type the
/// engine is given declares it with a field and without extractor inputs (a hand-made type, not
/// one `decode_type` gives), so `Engine::new` answers `Unsupported` with `DerivedReading` and
/// `roles_to_open` the same (decision 47's C8, FX-ENG3). Catches: a fit that lets such a
/// reading through as an event reading because its declaration happens to name a field, so
/// that the run would judge items no extractor computed.
#[test]
fn a_derived_reading_with_a_field_is_not_run_either() {
    let registry = console_with_a_number_field();
    let text = expect_within("1 s", "expect uart.number contains \"V\"");
    let plan = runnable(&[&text], &registry, &dut_ecu_a());
    assert_eq!(
        roles_to_open(&plan, &registry, &dut_ecu_a()).map(|_| ()),
        not_run("uart", "number")
    );
    assert_eq!(
        answer(plan, registry, dut_ecu_a()),
        not_run("uart", "number")
    );
}

/// The limit of this engine comes after the fit (section 3): a plan that observes a derived
/// reading the extractor cannot read and does not fit the declarations at another role is
/// answered with that mismatch, so the words say what is wrong first. Catches: the derived
/// reading looked at before the fit, so that a plan built against other declarations is
/// answered as this engine's limit.
#[test]
fn a_derived_reading_is_answered_after_the_fit() {
    let registry = console_with_a_number_field();
    let text = "uses supply main
uses console uart

test Stream
  main.on
  uart.send_line text=\"go\"
    within 1 s
      expect uart.number contains \"V\"
";
    let plan = runnable(&[text], &registry, &dut_ecu_a());
    let mut without_main = dut_ecu_a();
    without_main
        .roles
        .retain(|role| role.name.as_str() != "main");
    assert_eq!(
        answer(plan.clone(), registry.clone(), without_main),
        Err(EngineError::ContextMismatch { role: name("main") })
    );
    assert_eq!(
        answer(plan, registry, dut_ecu_a()),
        not_run("uart", "number")
    );
}

/// The std console with a parameter `level` (an integer, with the default `1` when `defaulted`)
/// on its stream `capture`: no std stream declares one (`hbs_catalog.md` 17.2).
fn capture_with_level(defaulted: bool) -> Registry {
    super::guard::std_with(|types| {
        let capture = types
            .iter_mut()
            .filter(|declared| declared.id.name.as_str() == "console")
            .flat_map(|declared| declared.streams.iter_mut())
            .find(|stream| stream.name.as_str() == "capture");
        let Some(capture) = capture else {
            panic!("the std console has no capture");
        };
        let mut level = hbs_catalog::fixtures::param(name("level"), ValueType::Int, !defaulted);
        level.default = defaulted.then_some(Value::Int(1));
        capture.params.push(level);
    })
}

/// A `start` that gives its stream arguments is not run (bundle B's named limit 7, S2-C
/// decisions 57 item 3, the row S3-CS CS-a): `Effect::Subscribe` carries none, so `Engine::new`
/// and `roles_to_open` refuse the plan before anything is opened, with the role, the stream and
/// `StartArguments`; a default the planner put in the line's arguments is an argument too. A
/// `start` without arguments runs as it did. Catches: the arguments dropped without a word (the
/// run would not be the line's), a default taken for no argument, a `start` without arguments
/// refused.
#[test]
fn a_start_with_arguments_is_not_run_and_one_without_runs() {
    let refused = Err(EngineError::Unsupported {
        role: name("uart"),
        member: name("capture"),
        cause: UnsupportedCause::StartArguments,
    });
    let with = |line: &str| {
        format!("uses console uart\n\ntest Capture\n  {line}\n  wait 1 s\n  stop log\n")
    };
    for (registry, line) in [
        (
            capture_with_level(false),
            "start uart.capture level=2 as log",
        ),
        (
            capture_with_level(true),
            "start uart.capture level=2 as log",
        ),
        (capture_with_level(true), "start uart.capture as log"),
    ] {
        let text = with(line);
        let plan = runnable(&[&text], &registry, &dut_ecu_a());
        assert_eq!(
            roles_to_open(&plan, &registry, &dut_ecu_a()).map(|_| ()),
            refused,
            "{line}"
        );
        assert_eq!(answer(plan, registry, dut_ecu_a()), refused, "{line}");
    }
    let text = with("start uart.capture as log");
    let plan = runnable(&[&text], &std_registry(), &dut_ecu_a());
    assert_eq!(answer(plan, std_registry(), dut_ecu_a()), Ok(()));
}

#[test]
fn one_received_item_passes_two_hbt_observers_but_only_one_consuming_csv_expectation() {
    let hbt = "uses console uart\ntest 1\n  step 1\n    within 1 s full\n      expect uart.line == \"ok\"\n      expect uart.line\n";
    let case = Case::ecu(&[hbt]).feed(script(vec![cue(
        On::Wait(1000),
        vec![message(1, 1, 1000, vec![line("ok", 1000)], through(1000))],
        reached(1000),
    )]));
    let lines = test_lines(case);
    assert_eq!(
        lines
            .iter()
            .filter(|l| l.starts_with("verdict expect") && l.contains(" pass "))
            .count(),
        2,
        "{lines:?}"
    );
}
