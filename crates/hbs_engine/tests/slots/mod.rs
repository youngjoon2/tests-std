//! Package SLOT-N2 (ADR 0067, `hbs_engine.md` "SLOT-C"): the slot time, the ordered
//! expectations and the end reads of the engine, on an injected clock. Each case of the hand
//! file `fixtures/s13/slot/engine/cases.timeline` runs its test file of that folder on a port
//! that answers from the case's host facts (a late wake, a late reply, a read's time, the events
//! and the levels of the case); the lines the case lists (the steps' `enter` and `leave`, the
//! actions, the verdicts and the `slot` lines) must be the ones the engine writes, in record
//! order. The record the run wrote folds as a record of version 6 with the same verdicts.
//!
//! Nothing here is the code under test: the port reads the case and answers, and the expected
//! lines are the hand file's.

use std::collections::BTreeMap;

use hbs_bench::DutProfile;
use hbs_bench::fixtures::{dut_profile, role};
use hbs_catalog::fixtures::std_registry;
use hbs_engine::{
    CallKind, CallParts, CallReply, ExchangeOutcome, Input, ItemIn, Observed, SafeChannelResult,
    StreamBatch, StreamItem,
};
use hbs_record::version6::SlotEvent;
use hbs_record::{EventBody, ExitCode, LineThrough, LineValue, SafePlanLine, ScopeKind, StreamRef};
use hbs_schema::fixtures::name;
use hbs_schema::{ClockName, Nanos, Origin, StepRef, TimeInterval, TimeSpan, TypeName, Value};

use crate::harness::{Asked, Feed, Port, drive, engine, point, started};
use crate::lines::{folded, runnable_of};

const CASES: &str = include_str!("../../../../fixtures/s13/slot/engine/cases.timeline");

/// The test files of the cases, by name.
const FILES: [(&str, &str); 8] = [
    (
        "grid.hbt",
        include_str!("../../../../fixtures/s13/slot/engine/grid.hbt"),
    ),
    (
        "overrun.hbt",
        include_str!("../../../../fixtures/s13/slot/engine/overrun.hbt"),
    ),
    (
        "ordered.hbt",
        include_str!("../../../../fixtures/s13/slot/engine/ordered.hbt"),
    ),
    (
        "straddle.hbt",
        include_str!("../../../../fixtures/s13/slot/engine/straddle.hbt"),
    ),
    (
        "endread.hbt",
        include_str!("../../../../fixtures/s13/slot/engine/endread.hbt"),
    ),
    (
        "failflow_stop.hbt",
        include_str!("../../../../fixtures/s13/slot/engine/failflow_stop.hbt"),
    ),
    (
        "failflow_continue.hbt",
        include_str!("../../../../fixtures/s13/slot/engine/failflow_continue.hbt"),
    ),
    (
        "topfail.hbt",
        include_str!("../../../../fixtures/s13/slot/engine/topfail.hbt"),
    ),
];

/// The profile of `fixtures/s13/slot/project/duts/gw.dut.toml`, written here: the roles
/// `BUS_A`, `BUS_B` and `BUS_C` of the std type `can`.
fn gw() -> DutProfile {
    let can = || TypeName::new("can").unwrap_or_else(|| panic!("`can` is a type name"));
    dut_profile(
        name("gw"),
        Vec::new(),
        vec![
            role(name("BUS_A"), can(), Vec::new()),
            role(name("BUS_B"), can(), Vec::new()),
            role(name("BUS_C"), can(), Vec::new()),
        ],
    )
}

/// An event item of a case: its evidence interval, its role and reading, its `id` and `data`.
#[derive(Clone, Debug)]
struct Event {
    from: u64,
    to: u64,
    role: String,
    reading: String,
    id: i128,
    data: Vec<u8>,
}

/// A level of a case: from `at` on, the reading holds the word.
#[derive(Clone, Debug)]
struct Level {
    at: u64,
    role: String,
    reading: String,
    word: String,
}

/// One case of the hand file.
#[derive(Clone, Debug, Default)]
struct Case {
    name: String,
    file: String,
    wake: u64,
    replies: BTreeMap<u32, u64>,
    read: u64,
    events: Vec<Event>,
    levels: Vec<Level>,
    expected: Vec<String>,
    absent: Vec<u32>,
    /// Every read fails (the device answers that it failed); none when false.
    fail_read: bool,
    /// A subscription's answer comes this long after its request; at once when 0.
    subscribe: u64,
    /// The first message at or after this instant skips one number of its stream (a gap).
    gap_after: Option<u64>,
}

fn number(text: &str) -> u64 {
    text.trim_start_matches('+')
        .parse()
        .unwrap_or_else(|_| panic!("a number: {text}"))
}

fn hex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&text[at..at + 2], 16).unwrap_or_else(|_| panic!("{text}")))
        .collect()
}

/// The cases of `cases.timeline`, in file order.
fn cases() -> Vec<Case> {
    let mut lines = CASES.lines();
    assert_eq!(lines.next(), Some("hbs-slot-timeline 1"));
    let mut cases = Vec::new();
    let mut case: Option<Case> = None;
    for line in lines {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let words: Vec<&str> = line.split(' ').collect();
        match (words[0], case.as_mut()) {
            ("case", None) => {
                case = Some(Case {
                    name: words[1].to_owned(),
                    file: words[2].to_owned(),
                    ..Case::default()
                });
            }
            ("end", Some(_)) => cases.extend(case.take()),
            ("wake", Some(case)) => case.wake = number(words[1]),
            ("read", Some(case)) => case.read = number(words[1]),
            ("reply", Some(case)) => {
                case.replies
                    .insert(number(words[1]) as u32, number(words[2]));
            }
            ("event", Some(case)) => {
                let (from, to) = words[1]
                    .split_once("..")
                    .unwrap_or_else(|| panic!("{line}"));
                let (role, reading) = words[2].split_once('.').unwrap_or_else(|| panic!("{line}"));
                let id = words[3].trim_start_matches("id=0x");
                case.events.push(Event {
                    from: number(from),
                    to: number(to),
                    role: role.to_owned(),
                    reading: reading.to_owned(),
                    id: i128::from_str_radix(id, 16).unwrap_or_else(|_| panic!("{line}")),
                    data: hex(words[4].trim_start_matches("data=")),
                });
            }
            ("level", Some(case)) => {
                let (role, reading) = words[2].split_once('.').unwrap_or_else(|| panic!("{line}"));
                case.levels.push(Level {
                    at: number(words[1]),
                    role: role.to_owned(),
                    reading: reading.to_owned(),
                    word: words[4].to_owned(),
                });
            }
            ("absent", Some(case)) => case.absent.push(number(words[2]) as u32),
            (_, Some(case)) => case.expected.push(line.to_owned()),
            _ => panic!("a line outside a case: {line}"),
        }
    }
    assert!(case.is_none(), "a case without its end");
    cases
}

/// The port of a case: it answers from the case's facts. Every stream's watermark keeps up with
/// the clock: before each answer that moves the clock, every subscribed stream gets the events
/// of the case due by then and a message that carries the instant as its watermark.
struct Timeline {
    case: Case,
    /// Each subscription the engine asked for, by its role and reading: the stream and whether
    /// its answer came.
    streams: Vec<(String, String, StreamRef, bool)>,
    /// The next `seq` of each stream.
    seq: BTreeMap<u32, u64>,
    /// The events handed over.
    sent: Vec<bool>,
    /// The safe plan stored for each role, and the roles made safe: their `state` is `off`.
    plans: Vec<(String, Vec<SafePlanLine>)>,
    safed: Vec<String>,
    /// The gap of the case was made.
    gapped: bool,
}

impl Timeline {
    fn new(case: Case) -> Timeline {
        let sent = vec![false; case.events.len()];
        Timeline {
            case,
            streams: Vec::new(),
            seq: BTreeMap::new(),
            sent,
            plans: Vec::new(),
            safed: Vec::new(),
            gapped: false,
        }
    }

    /// The level of a reading at `at`: the case's, `off` once the role was made safe, else the
    /// twin's first state `on`.
    fn level(&self, role: &str, reading: &str, at: u64) -> String {
        if self.safed.iter().any(|safed| safed == role) {
            return "off".to_owned();
        }
        self.case
            .levels
            .iter()
            .rev()
            .find(|level| level.role == role && level.reading == reading && level.at <= at)
            .map_or_else(|| "on".to_owned(), |level| level.word.clone())
    }

    /// When the answer to `call`, asked at `now`, comes.
    fn answered_at(&self, call: &CallParts, now: Nanos) -> u64 {
        match call.kind {
            CallKind::Reading => now.0 + self.case.read,
            CallKind::Verb => {
                let line = call.step.as_ref().map_or(0, |step| step.line);
                now.0 + self.case.replies.get(&line).copied().unwrap_or(0)
            }
        }
    }

    fn message(&mut self, stream: StreamRef, items: Vec<ItemIn>, at: u64) -> Input {
        let seq = self.seq.entry(stream.0).or_insert(0);
        *seq += 1;
        if !self.gapped && self.case.gap_after.is_some_and(|after| at >= after) {
            self.gapped = true;
            *seq += 1;
        }
        Input::Stream {
            stream,
            batch: StreamBatch {
                unknown_fields: Vec::new(),
                seq: *seq,
                items,
                through: Some(LineThrough::Understood {
                    ns: Nanos(at),
                    clock: ClockName::Virtual,
                }),
            },
            at: Nanos(at),
        }
    }

    /// The messages due by `until`: the events of the subscribed streams in time order, then
    /// the watermark of every subscribed stream at `until`.
    fn due(&mut self, until: u64) -> Vec<Input> {
        let mut out = Vec::new();
        let mut order: Vec<usize> = (0..self.case.events.len()).collect();
        order.sort_by_key(|at| self.case.events[*at].to);
        for at in order {
            let event = self.case.events[at].clone();
            if self.sent[at] || event.to > until {
                continue;
            }
            let Some((_, _, stream, _)) = self.streams.iter().find(|(role, reading, _, live)| {
                *live && *role == event.role && *reading == event.reading
            }) else {
                continue;
            };
            let stream = *stream;
            self.sent[at] = true;
            let item = ItemIn::Understood(StreamItem {
                values: vec![
                    (name("id"), Value::Int(event.id)),
                    (name("data"), Value::Bytes(event.data.clone())),
                ],
                origin: Origin::Measured,
                t: TimeInterval {
                    earliest: Some(Nanos(event.from)),
                    latest: Nanos(event.to),
                },
                clock: ClockName::Virtual,
            });
            out.push(self.message(stream, vec![item], event.to));
        }
        let live: Vec<StreamRef> = self
            .streams
            .iter()
            .filter(|(.., live)| *live)
            .map(|(_, _, stream, _)| *stream)
            .collect();
        for stream in live {
            out.push(self.message(stream, Vec::new(), until));
        }
        out
    }
}

impl Port for Timeline {
    fn call(&mut self, call: &CallParts, now: Nanos) -> Input {
        let end = self.answered_at(call, now);
        if self.case.fail_read && call.kind == CallKind::Reading {
            return Input::Reply {
                serial: call.serial,
                reply: CallReply::Failed {
                    detail: hbs_schema::Detail {
                        kind: "example_fault".to_owned(),
                        text: None,
                    },
                },
                at: TimeSpan {
                    start: now,
                    end: Nanos(end),
                },
            };
        }
        let values = match call.kind {
            CallKind::Reading => vec![Observed {
                name: call.member.clone(),
                value: Value::Word(name(&self.level(
                    call.role.as_str(),
                    call.member.as_str(),
                    now.0,
                ))),
                origin: Origin::SetpointReadback,
                t: TimeInterval {
                    earliest: Some(now),
                    latest: now,
                },
                clock: ClockName::Virtual,
            }],
            CallKind::Verb => {
                if call.member.as_str() == "bus_off" {
                    self.safed.push(call.role.as_str().to_owned());
                }
                Vec::new()
            }
        };
        Input::Reply {
            serial: call.serial,
            reply: CallReply::Done { values },
            at: TimeSpan {
                start: now,
                end: Nanos(end),
            },
        }
    }

    fn store(
        &mut self,
        role: &hbs_schema::Name,
        revision: u64,
        entries: &[SafePlanLine],
        _: Nanos,
    ) -> Input {
        self.plans
            .push((role.as_str().to_owned(), entries.to_vec()));
        Input::SafePlanResult {
            role: role.clone(),
            revision,
            outcome: ExchangeOutcome::Done,
        }
    }

    fn safe(&mut self, role: &hbs_schema::Name, now: Nanos) -> Input {
        self.safed.push(role.as_str().to_owned());
        let channels = self
            .plans
            .iter()
            .filter(|(stored, _)| stored == role.as_str())
            .flat_map(|(_, entries)| entries.iter())
            .map(|entry| SafeChannelResult {
                channel: entry.channel.clone(),
                commanded: Some(true),
            })
            .collect();
        Input::SafeResult {
            sessions: Vec::new(),
            role: role.clone(),
            outcome: ExchangeOutcome::Done,
            channels,
            at: point(now),
        }
    }

    fn wait(&mut self, at: Nanos, _: Nanos) -> Input {
        Input::TimeReached { now: at }
    }

    fn feed(&mut self, asked: &Asked, now: Nanos) -> Feed {
        // A subscription answered before is live now.
        for stream in &mut self.streams {
            stream.3 = true;
        }
        let until = match asked {
            Asked::Subscribe(stream, role, reading) => {
                self.streams.push((
                    role.as_str().to_owned(),
                    reading.as_str().to_owned(),
                    *stream,
                    false,
                ));
                if self.case.subscribe == 0 {
                    return Feed::default();
                }
                // The answer comes later: the other streams keep up until then.
                let until = now.0 + self.case.subscribe;
                return Feed {
                    messages: self.due(until),
                    answer: Some(Input::Subscribed {
                        stream: *stream,
                        outcome: ExchangeOutcome::Done,
                        at: TimeSpan {
                            start: now,
                            end: Nanos(until),
                        },
                    }),
                };
            }
            // Every wait reaches the engine `wake` after its due instant.
            Asked::Wait(at) => at.0 + self.case.wake,
            Asked::Call(call) => self.answered_at(call, now),
            _ => return Feed::default(),
        };
        if until <= now.0 {
            return Feed::default();
        }
        // The answer is made at the instant asked, before the messages move the clock.
        let answer = match asked {
            Asked::Call(call) => self.call(call, now),
            _ => self.wait(Nanos(until), now),
        };
        Feed {
            messages: self.due(until),
            answer: Some(answer),
        }
    }
}

/// The roles a test file uses, in order.
fn roles(text: &str) -> Vec<&str> {
    text.lines()
        .filter_map(|line| line.strip_prefix("uses can "))
        .collect()
}

fn value_text(value: &LineValue) -> String {
    match value {
        LineValue::Known(Value::Bytes(bytes)) => {
            bytes.iter().map(|byte| format!("{byte:02x}")).collect()
        }
        LineValue::Known(Value::Word(word)) => word.as_str().to_owned(),
        other => format!("{other:?}"),
    }
}

/// The lines of a run the hand file lists, as it writes them.
fn listed(lines: &[EventBody]) -> Vec<String> {
    let line = |step: &StepRef| step.line;
    lines
        .iter()
        .filter_map(|body| match body {
            EventBody::Enter(enter) if enter.scope == ScopeKind::Step => {
                Some(format!("enter {} at={}", line(&enter.step), enter.at.0))
            }
            EventBody::Leave(leave) if leave.scope == ScopeKind::Step => Some(format!(
                "leave {} flow={} at={}",
                line(&leave.step),
                leave.flow.as_str(),
                leave.at.0
            )),
            EventBody::Action(action) => {
                let t = action
                    .t
                    .unwrap_or_else(|| panic!("an action without its time"));
                Some(format!(
                    "action {} t={}..{}",
                    line(&action.step),
                    t.start.0,
                    t.end.0
                ))
            }
            EventBody::Verdict(verdict) => {
                let mut text = format!(
                    "verdict {} {}",
                    line(&verdict.step),
                    verdict.verdict.kind().as_str()
                );
                if let Some(reason) = verdict.verdict.reason() {
                    text.push_str(&format!("/{reason}"));
                }
                if let Some(ordinal) = verdict.ordinal {
                    text.push_str(&format!(" ordinal={ordinal}"));
                }
                if let Some(value) = &verdict.value {
                    text.push_str(&format!(" value={}", value_text(value)));
                }
                if let Some(late) = verdict.read_late {
                    text.push_str(&format!(" read_late={late}"));
                }
                if !verdict.notes.is_empty() {
                    let notes: Vec<&str> = verdict.notes.iter().map(|note| note.as_str()).collect();
                    text.push_str(&format!(" notes={}", notes.join(",")));
                }
                Some(text)
            }
            EventBody::Slot(slot) => Some(slot_text(slot)),
            _ => None,
        })
        .collect()
}

fn slot_text(slot: &SlotEvent) -> String {
    let mut text = format!(
        "slot {} anchor={} nominal={}..{} lines_done={}",
        slot.step.line,
        slot.anchor.as_str(),
        slot.nominal.start.0,
        slot.nominal.end.0,
        slot.lines_done.0
    );
    if let Some(held) = slot.held_to {
        text.push_str(&format!(" held_to={}", held.0));
    }
    if let Some(overrun) = &slot.overrun {
        text.push_str(&format!(
            " overrun={}/{}",
            overrun.by,
            overrun.cause.as_str()
        ));
        if let Some(step) = &overrun.step {
            text.push_str(&format!("/{}", step.line));
        }
    }
    text
}

/// The lines of one run of `case`.
fn run(case: &Case) -> Vec<EventBody> {
    let text = FILES
        .iter()
        .find(|(file, _)| *file == case.file)
        .map(|(_, text)| *text)
        .unwrap_or_else(|| panic!("no file {}", case.file));
    run_text(text, case)
}

/// The lines of one run of `text` with the host facts of `case`.
fn run_text(text: &str, case: &Case) -> Vec<EventBody> {
    let registry = std_registry();
    let dut = gw();
    let plan = runnable_of(text, &registry, &dut);
    let mut engine = engine(plan, &registry, &dut);
    let mut port = Timeline::new(case.clone());
    drive(&mut engine, started(&roles(text)), &mut port).lines
}

/// Acceptance 1: every case of `engine/cases.timeline` gives the lines it lists, in record
/// order, and none it says is absent; the record folds as a record of version 6, each verdict
/// line a line of its test with its notes, each overran slot the test's warning. Catches a grid
/// slot that starts where the walk reached it (the late wakes add up), an overrun that stops
/// the lines or turns their verdicts, a slot's verdict written before its end or without its
/// note, an ordered line judged on the first matching event, more events failing the
/// expectation, a straddling event placed, an end read that passes on a level true before E, a
/// next slot after an end read on the grid, a failure in the slot's lines that cuts the step,
/// and a failure above them that holds the slot.
#[test]
fn every_case_of_the_hand_timeline() {
    let cases = cases();
    assert_eq!(cases.len(), 12, "the twelve cases of the hand file");
    let mut wrong = Vec::new();
    for case in &cases {
        let lines = run(case);
        let expected = case.expected.clone();
        let found = listed(&lines);
        if found != expected {
            wrong.push(format!(
                "case {}:\n  found    {found:?}\n  expected {expected:?}",
                case.name
            ));
            continue;
        }
        for line in &case.absent {
            assert!(
                !lines.iter().any(
                    |body| matches!(body, EventBody::Enter(enter) if enter.step.line == *line)
                ),
                "case {}: the step at line {line} was entered",
                case.name
            );
        }
        let result = folded(&lines);
        let [test] = result.tests.as_slice() else {
            panic!("case {}: one test", case.name);
        };
        let verdicts: Vec<(u32, hbs_schema::Verdict, Vec<hbs_record::VerdictNote>)> = lines
            .iter()
            .filter_map(|body| match body {
                EventBody::Verdict(verdict) => {
                    Some((verdict.step.line, verdict.verdict, verdict.notes.clone()))
                }
                _ => None,
            })
            .collect();
        let folded_lines: Vec<(u32, hbs_schema::Verdict, Vec<hbs_record::VerdictNote>)> = test
            .lines
            .iter()
            .map(|line| (line.step.line, line.verdict, line.notes.clone()))
            .collect();
        assert_eq!(folded_lines, verdicts, "case {}", case.name);
        let overruns = lines
            .iter()
            .filter(|body| matches!(body, EventBody::Slot(slot) if slot.overrun.is_some()))
            .count();
        assert_eq!(test.slot_overruns.len(), overruns, "case {}", case.name);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Acceptance 4 (judgment J164), a variant of the case `overrun`: with an event on `BUS_C` too,
/// every line of the overran slot passes, each with its note; the step is left `ran_to_end`,
/// and the next slot starts where the walk reached it (`after_overrun`) with its whole W. The run folds to a pass with exit code 0 and the slot as
/// the test's warning. Catches an overrun that turns a verdict or the exit code, and a slot
/// after an overrun on the grid.
#[test]
fn an_overrun_alone_leaves_a_pass_and_exit_code_zero() {
    let mut case = cases()
        .into_iter()
        .find(|case| case.file == "overrun.hbt")
        .unwrap_or_else(|| panic!("the case of overrun.hbt"));
    case.events.push(Event {
        from: 3_000_000,
        to: 3_000_000,
        role: "BUS_C".to_owned(),
        reading: "frame".to_owned(),
        id: 0x100,
        data: vec![1],
    });
    let lines = run(&case);
    let expected: Vec<String> = case
        .expected
        .iter()
        .map(|line| {
            // Every slot line passes: the step runs to its end (ADR 0067 decision 7).
            match line.as_str() {
                "verdict 9 fail notes=slot_overrun" => {
                    "verdict 9 pass value=01 notes=slot_overrun".to_owned()
                }
                "leave 6 flow=stopped_on_fail at=12000000" => {
                    "leave 6 flow=ran_to_end at=12000000".to_owned()
                }
                _ => line.clone(),
            }
        })
        .collect();
    assert_eq!(listed(&lines), expected);
    let result = folded(&lines);
    let [test] = result.tests.as_slice() else {
        panic!("one test");
    };
    assert_eq!(test.verdict, hbs_schema::Verdict::Pass);
    assert_eq!(test.slot_overruns.len(), 1);
    assert!(
        test.lines
            .iter()
            .all(|line| line.notes == [hbs_record::VerdictNote::SlotOverrun])
    );
    assert_eq!(hbs_record::exit_code(&result), ExitCode::Clean);
}
/// A variant of the case `end_read` (ADR 0067 decision 6, A4): with the level `on` to the end,
/// the end read passes; the step is left `ran_to_end` after the read, and the next slot starts
/// at the reply of that read (`after_end_read`), as the hand file lists. Catches a slot after an
/// end read on the grid (it would start before the read was answered) and an end read that is
/// not late by its request.
#[test]
fn a_slot_after_an_end_read_starts_at_the_reply() {
    let mut case = cases()
        .into_iter()
        .find(|case| case.name == "end_read")
        .unwrap_or_else(|| panic!("the case end_read"));
    case.levels.retain(|level| level.word == "on");
    let lines = run(&case);
    let expected: Vec<String> = case
        .expected
        .iter()
        .map(|line| {
            // The end read passes: the step runs to its end (ADR 0067 decision 7).
            match line.as_str() {
                "verdict 7 fail value=off read_late=0" => {
                    "verdict 7 pass value=on read_late=0".to_owned()
                }
                "leave 5 flow=stopped_on_fail at=10500000" => {
                    "leave 5 flow=ran_to_end at=10500000".to_owned()
                }
                _ => line.clone(),
            }
        })
        .collect();
    assert_eq!(listed(&lines), expected);
    let result = folded(&lines);
    assert_eq!(hbs_record::exit_code(&result), ExitCode::Clean);
}
/// An event of the case's form on `BUS_B.frame` at `at`.
fn frame(at: u64, id: i128, data: u8) -> Event {
    Event {
        from: at,
        to: at,
        role: "BUS_B".to_owned(),
        reading: "frame".to_owned(),
        id,
        data: vec![data],
    }
}

/// The grid prepares the next slot before the hold (`hbs_engine.md` "SLOT-C", 걷기 2): its
/// subscription and barrier stand in the first step's scope, after its lines, and its lines
/// judge over `[S, E]` with S the first slot's nominal end, before the walk reaches the step.
/// A frame of the key before S counts nothing (the `never` of `0x1FF` at 9 ms passes); one
/// after S and before the late wake reached the step counts (the `expect` passes on the frame at
/// 10.0005 ms). The record folds as version 6. Catches a next slot armed where the walk reaches
/// it (the frame after S would be lost and the `never` would be judged on nothing), a frame
/// before S counted, and a barrier of the grid the fold refuses.
#[test]
fn the_grid_prepares_the_next_slot_before_the_hold() {
    let text = "uses can BUS_A\nuses can BUS_B\ntest Grid events\n  step 1\n    slot 10 ms\n    BUS_A.send id=0x100 data=hex\"01\"\n  step 2\n    slot 10 ms\n      expect BUS_B.frame id=0x100\n      never BUS_B.frame id=0x1FF\n    BUS_A.send id=0x101 data=hex\"01\"\n";
    let case = Case {
        wake: 1_000,
        events: vec![
            frame(5_000_000, 0x100, 1),
            frame(9_000_000, 0x1FF, 1),
            frame(10_000_500, 0x100, 2),
        ],
        ..Case::default()
    };
    let lines = run_text(text, &case);
    assert_eq!(
        listed(&lines),
        [
            "enter 4 at=0",
            "action 6 t=0..0",
            "slot 5 anchor=start nominal=0..10000000 lines_done=0 held_to=10001000",
            "leave 4 flow=ran_to_end at=10001000",
            "enter 7 at=10001000",
            "action 11 t=10001000..10001000",
            "verdict 9 pass value=02",
            "verdict 10 pass",
            "slot 8 anchor=grid nominal=10000000..20000000 lines_done=10001000 held_to=20001000",
            "leave 7 flow=ran_to_end at=20001000",
        ]
    );
    // The barrier of the next slot stands in the first step's scope, before its `slot` line.
    let mark = lines
        .iter()
        .position(|line| matches!(line, EventBody::Mark(mark) if mark.step.line == 9))
        .unwrap_or_else(|| panic!("no barrier of the next slot"));
    let first_slot = lines
        .iter()
        .position(|line| matches!(line, EventBody::Slot(slot) if slot.step.line == 5))
        .unwrap_or_else(|| panic!("no first slot line"));
    assert!(mark < first_slot);
    let result = folded(&lines);
    assert_eq!(result.tests[0].verdict, hbs_schema::Verdict::Pass);
}

/// An ordered expectation of a `within` (ADR 0067 decision 5): the k-th line on the k-th frame
/// of its key, each line with its place, decided once every place is taken. Catches an ordered
/// expectation of a window left unjudged (the stage refusal of judgment J177) and a window line
/// that waits for the window's end when its places are taken.
#[test]
fn an_ordered_expectation_of_a_window_is_judged_in_place() {
    let text = "uses can BUS_A\nuses can BUS_B\ntest Window ordered\n  BUS_A.send id=0x200 data=hex\"01\"\n    within 50 ms\n      expect BUS_B.frame id=0x200 == hex\"01\"\n        then BUS_B.frame id=0x200 == hex\"02\"\n";
    let case = Case {
        events: vec![frame(1_000_000, 0x200, 1), frame(2_000_000, 0x200, 2)],
        ..Case::default()
    };
    let lines = run_text(text, &case);
    assert_eq!(
        listed(&lines),
        [
            "action 4 t=0..0",
            "verdict 6 pass ordinal=1 value=01",
            "verdict 7 pass ordinal=2 value=02",
        ]
    );
    let result = folded(&lines);
    assert_eq!(result.tests[0].verdict, hbs_schema::Verdict::Pass);
}

/// Acceptance 5 (design 8, `hbs_engine.md` "SLOT-C"): a pause while a slot is open leaves its
/// lines not decided inconclusive (`paused_in_window`), written at the slot's end, and the slot
/// after it starts where the walk reaches it (`after_pause`), not on the grid. On the simulator's
/// virtual clock the pause takes no time: the slot keeps its time. Catches a paused slot whose
/// lines pass on what came after the pause, a pause verdict written before the slot's end, and a
/// slot after a pause on the grid.
#[test]
fn a_pause_in_a_slot_leaves_its_lines_paused_and_the_next_slot_after_the_pause() {
    use hbs_engine::{DebugAction, Effect};
    let text = "uses can BUS_A\nuses can BUS_B\ntest Pause\n  step 1\n    slot 10 ms\n      never BUS_B.frame id=0x100\n    BUS_A.send id=0x100 data=hex\"01\"\n    wait 2 ms\n  step 2\n    slot 10 ms\n    BUS_A.send id=0x101 data=hex\"01\"\n";
    let registry = std_registry();
    let dut = gw();
    let plan = runnable_of(text, &registry, &dut);
    let mut engine = engine(plan, &registry, &dut);
    let at_wait = StepRef {
        input: crate::lines::file(),
        line: 8,
        path: vec![
            hbs_schema::ScopeSeg::File,
            hbs_schema::ScopeSeg::Test(1),
            hbs_schema::ScopeSeg::Step(1),
        ],
    };
    engine
        .configure_debug(vec![at_wait], false)
        .unwrap_or_else(|error| panic!("{error:?}"));
    let mut port = Timeline::new(Case::default());
    let mut input = started(&roles(text));
    let mut now = Nanos(0);
    let mut lines = Vec::new();
    let mut paused = 0;
    for _ in 0..500 {
        now = crate::harness::time_of(&input, now);
        let effects = engine
            .handle(input)
            .unwrap_or_else(|error| panic!("{error:?}"));
        let mut answer = None;
        for effect in effects {
            answer = match effect {
                Effect::Record(body) => {
                    lines.push(body);
                    continue;
                }
                Effect::Call { call, .. } => Some(port.call(&call.into_parts(), now)),
                Effect::StoreSafePlan {
                    role,
                    revision,
                    entries,
                } => Some(port.store(&role, revision, &entries, now)),
                Effect::Safe { role } => Some(port.safe(&role, now)),
                Effect::WaitUntil { at } => Some(port.wait(at, now)),
                Effect::Subscribe { stream, .. } => Some(port.subscribe(stream, now)),
                Effect::Mark { stream } => Some(port.mark(stream, 0, now)),
                Effect::Finished(_) => None,
                other => panic!("an effect the test does not answer: {other:?}"),
            };
        }
        if engine.is_finished() {
            break;
        }
        input = match answer {
            Some(answer) => answer,
            None => {
                let position = engine
                    .debug_position()
                    .unwrap_or_else(|| panic!("the run rests without a halt"));
                paused += 1;
                Input::Debug {
                    now,
                    token: position.token,
                    action: Box::new(DebugAction::Continue),
                }
            }
        };
    }
    assert!(engine.is_finished(), "the run did not end");
    assert_eq!(paused, 1, "one halt at the breakpoint");
    assert_eq!(
        listed(&lines),
        [
            "enter 4 at=0",
            "action 7 t=0..0",
            "verdict 6 inconclusive/paused_in_window",
            "slot 5 anchor=start nominal=0..10000000 lines_done=2000000 held_to=10000000",
            "leave 4 flow=ran_to_end at=10000000",
            "enter 9 at=10000000",
            "action 11 t=10000000..10000000",
            "slot 10 anchor=after_pause nominal=10000000..20000000 lines_done=10000000 held_to=20000000",
            "leave 9 flow=ran_to_end at=20000000",
        ]
    );
}

mod round3;
