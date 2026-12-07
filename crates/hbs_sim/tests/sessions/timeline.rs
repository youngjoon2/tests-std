//! The hand timeline `fixtures/s15/session/twin/session.timeline`: a world of `rig.bus@1` gives,
//! call by call, the answers and the events its lines write.

use hbs_catalog::fixtures::rig_bus_v1;
use hbs_catalog::session::SessionState;
use hbs_catalog::{DeviceType, Param};
use hbs_schema::fixtures::name;
use hbs_schema::{Name, Nanos, Origin, Quantity, UnitTable, Value, ValueType};
use hbs_sim::session::{
    SessionError, SessionHandle, TwinAggregateReply, TwinBasis, TwinSessionReply,
};
use hbs_sim::{TwinEvent, TwinReply, TwinValue, World};

use super::{assert_pair, world_of};
use crate::support_s2::advance;

const TIMELINE: &str = include_str!("../../../../fixtures/s15/session/twin/session.timeline");

/// One case of the timeline: its name and its lines in order, as cells.
fn cases() -> Vec<(&'static str, Vec<Vec<&'static str>>)> {
    let mut lines = TIMELINE.lines();
    assert_eq!(lines.next(), Some("hbs-session-twin 1"));
    let mut cases: Vec<(&str, Vec<Vec<&str>>)> = Vec::new();
    for line in lines.filter(|line| !line.starts_with('#')) {
        let cells: Vec<&str> = line.split('|').collect();
        match (cells[0], cases.last_mut()) {
            ("case", _) => cases.push((cells[1], Vec::new())),
            (_, Some((_, rows))) => rows.push(cells),
            (_, None) => panic!("a line before the first case: {line}"),
        }
    }
    cases
}

fn number(text: &str) -> u64 {
    text.parse()
        .unwrap_or_else(|error| panic!("{text}: {error}"))
}

/// A cell's value, read by its declared type.
fn typed(text: &str, value_type: &ValueType) -> Value {
    match value_type {
        ValueType::Int => Value::Int(i128::from(number(text))),
        ValueType::Bytes => {
            let digits = text
                .strip_prefix("hex\"")
                .and_then(|rest| rest.strip_suffix('"'))
                .unwrap_or_else(|| panic!("bytes: {text}"));
            Value::Bytes(
                (0..digits.len())
                    .step_by(2)
                    .map(|at| {
                        u8::from_str_radix(&digits[at..at + 2], 16)
                            .unwrap_or_else(|_| panic!("not hex digits: {text}"))
                    })
                    .collect(),
            )
        }
        ValueType::Quantity(_) => Value::Quantity(
            Quantity::parse(text, &UnitTable::product())
                .unwrap_or_else(|_| panic!("not a quantity: {text}")),
        ),
        other => panic!("the timeline writes no {other:?}"),
    }
}

/// `name=value` cells, each value read by the type `type_of` gives its name.
fn pairs(cells: &[&str], type_of: impl Fn(&str) -> ValueType) -> Vec<(Name, Value)> {
    cells
        .iter()
        .map(|cell| {
            let (key, value) = cell
                .split_once('=')
                .unwrap_or_else(|| panic!("no `=`: {cell}"));
            (name(key), typed(value, &type_of(key)))
        })
        .collect()
}

fn type_in(params: &[Param], key: &str) -> ValueType {
    params
        .iter()
        .find(|param| param.name.as_str() == key)
        .unwrap_or_else(|| panic!("no parameter {key}"))
        .value_type
        .clone()
}

/// The types and origins of the fields a reading or a session declares.
type Fields = Vec<(Name, ValueType, Origin)>;

fn reading_fields(kind: &DeviceType, reading: &str) -> Fields {
    let declared = kind
        .reading(&name(reading))
        .unwrap_or_else(|| panic!("not a reading"));
    declared
        .fields
        .iter()
        .map(|field| {
            (
                field.name.clone(),
                field.value_type.clone(),
                declared.origin,
            )
        })
        .collect()
}

fn session_fields(kind: &DeviceType, session: &str) -> Fields {
    let declared = kind
        .session(&name(session))
        .unwrap_or_else(|| panic!("not a session"));
    declared
        .fields
        .iter()
        .map(|known| {
            (
                known.field.name.clone(),
                known.field.value_type.clone(),
                known.origin,
            )
        })
        .collect()
}

/// The values of `name=value` cells of these fields.
fn values(cells: &[&str], fields: &Fields) -> Vec<TwinValue> {
    let declared = |key: &str| {
        fields
            .iter()
            .find(|(field, _, _)| field.as_str() == key)
            .unwrap_or_else(|| panic!("no field {key}"))
    };
    pairs(cells, |key| declared(key).1.clone())
        .into_iter()
        .map(|(field, value)| TwinValue {
            origin: declared(field.as_str()).2,
            name: field,
            value,
        })
        .collect()
}

/// What a call answered.
#[derive(Debug)]
enum Answer {
    Session(TwinSessionReply),
    Verb(TwinReply),
    Aggregate(TwinAggregateReply),
}

/// The session a handle of a case names: the sessions are numbered in the order their starts
/// are answered.
struct Case {
    kind: DeviceType,
    world: World,
    started: Vec<String>,
}

impl Case {
    fn session_of(&self, handle: &str) -> &str {
        &self.started[number(handle) as usize - 1]
    }

    /// Carries out a `call` line whose time was reached, and the fields its answer may have.
    fn call(&mut self, row: &[&str]) -> Result<(Answer, Fields), SessionError> {
        let bus = name("bus");
        let handle = || {
            SessionHandle(u32::try_from(number(row[3])).unwrap_or_else(|_| panic!("not a handle")))
        };
        match row[2] {
            "start" => {
                let session = self
                    .kind
                    .session(&name(row[3]))
                    .unwrap_or_else(|| panic!("not a session"));
                let args = pairs(&row[4..], |key| type_in(&session.params, key));
                let fields = session_fields(&self.kind, row[3]);
                let reply = self.world.session_start(&bus, &name(row[3]), &args)?;
                Ok((Answer::Session(reply), fields))
            }
            "update" => {
                let session = self.session_of(row[3]).to_owned();
                let declared = self
                    .kind
                    .session(&name(&session))
                    .unwrap_or_else(|| panic!("not a session"));
                let args = pairs(&row[4..], |key| type_in(&declared.params, key));
                let fields = session_fields(&self.kind, &session);
                let reply = self.world.session_update(handle(), &args)?;
                Ok((Answer::Session(reply), fields))
            }
            "read" | "stop" => {
                let fields = session_fields(&self.kind, self.session_of(row[3]));
                let reply = if row[2] == "read" {
                    self.world.session_read(handle())?
                } else {
                    self.world.session_stop(handle())?
                };
                Ok((Answer::Session(reply), fields))
            }
            "verb" => {
                let verb = self
                    .kind
                    .verb(&name(row[3]))
                    .unwrap_or_else(|| panic!("not a verb"));
                let args = pairs(&row[4..], |key| type_in(&verb.params, key));
                let reply = self.world.invoke(&bus, &name(row[3]), &args)?;
                Ok((Answer::Verb(reply), Vec::new()))
            }
            "reading" => {
                let reading = self
                    .kind
                    .reading(&name(row[3]))
                    .unwrap_or_else(|| panic!("not a reading"));
                let args = pairs(&row[4..], |key| type_in(&reading.params, key));
                let fields = reading_fields(&self.kind, row[3]);
                let reply = self.world.aggregate(&bus, &name(row[3]), &args)?;
                Ok((Answer::Aggregate(reply), fields))
            }
            other => panic!("no call `{other}`"),
        }
    }
}

/// Holds an answer against its `answer` line.
fn check(case: &str, call: &[&str], row: &[&str], answer: Answer, fields: &Fields, next: u32) {
    let at = format!("{case}: {call:?}");
    match (answer, row[1]) {
        (Answer::Session(TwinSessionReply::Rejected { detail }), "refused") => assert_pair(&detail),
        (Answer::Verb(reply), "done") => {
            assert_eq!(reply, TwinReply::Done { values: Vec::new() }, "{at}");
        }
        (Answer::Session(reply), cell) => {
            let word = cell
                .strip_prefix("state=")
                .unwrap_or_else(|| panic!("a state in {cell}"));
            let handle = match call[2] {
                "start" => next,
                _ => u32::try_from(number(call[3])).unwrap_or_else(|_| panic!("not a handle")),
            };
            let expected = TwinSessionReply::Done {
                handle: SessionHandle(handle),
                state: SessionState::parse(word).unwrap_or_else(|| panic!("not a state word")),
                values: values(&row[2..], fields),
            };
            assert_eq!(reply, expected, "{at}");
        }
        (Answer::Aggregate(reply), cell) => {
            let parts: Vec<u64> = cell
                .strip_prefix("basis=")
                .unwrap_or_else(|| panic!("a basis in {cell}"))
                .split(',')
                .map(number)
                .collect();
            let [samples, lost, from, to] = parts[..] else {
                panic!("{at}: {cell}");
            };
            let expected = TwinAggregateReply::Done {
                basis: TwinBasis {
                    samples,
                    lost,
                    from: Nanos(from),
                    to: Nanos(to),
                },
                values: values(&row[2..], fields),
            };
            assert_eq!(reply, expected, "{at}");
        }
        (answer, _) => panic!("{at} answered {answer:?}"),
    }
}

/// Every case of the timeline, on a world of the hand type (acceptance 1): the world is moved to
/// the time of a call, has by then produced exactly the events listed before it, and gives the
/// answer listed after it; a refused call leaves the world as it was, and no event comes that is
/// not listed. Catches a tick at another time or missed, an answer with another state, field or
/// basis, and an update that applies at once or not at all.
#[test]
fn the_world_gives_the_answers_and_events_of_the_hand_timeline() {
    let cases = cases();
    assert_eq!(cases.len(), 6);
    let mut calls = 0;
    for (case, rows) in &cases {
        let kind = rig_bus_v1();
        let mut run = Case {
            world: world_of(kind.clone()),
            kind,
            started: Vec::new(),
        };
        let mut listed: Vec<TwinEvent> = Vec::new();
        let mut answered: Option<(&Vec<&str>, Answer, Fields, World)> = None;
        for row in rows {
            match row[0] {
                "call" => {
                    assert!(answered.is_none(), "{case}: a call without its answer");
                    advance(&mut run.world, number(row[1]));
                    assert_eq!(
                        run.world.take_events(usize::MAX),
                        std::mem::take(&mut listed),
                        "{case}: before {row:?}"
                    );
                    let before = run.world.clone();
                    match run.call(row) {
                        Ok((answer, fields)) => answered = Some((row, answer, fields, before)),
                        Err(error) => panic!("{case}: {row:?}: {error:?}"),
                    }
                    calls += 1;
                }
                "answer" => {
                    let Some((call, answer, fields, before)) = answered.take() else {
                        panic!("{case}: an answer before a call");
                    };
                    if row[1] == "refused" {
                        assert_eq!(run.world, before, "{case}: {call:?}");
                    }
                    let next = u32::try_from(run.started.len() + 1)
                        .unwrap_or_else(|_| panic!("too many starts"));
                    check(case, call, row, answer, &fields, next);
                    if call[2] == "start" && row[1] != "refused" {
                        run.started.push(call[3].to_owned());
                    }
                }
                "event" => listed.push(TwinEvent {
                    role: name("bus"),
                    reading: name(row[2]),
                    at: Nanos(number(row[1])),
                    fields: values(&row[3..], &reading_fields(&run.kind, row[2])),
                }),
                other => panic!("{case}: no line `{other}`"),
            }
        }
        assert!(answered.is_none(), "{case}: a call without its answer");
        assert_eq!(run.world.take_events(usize::MAX), listed, "{case}: the end");
    }
    assert_eq!(calls, 21, "the calls of the timeline");
}
