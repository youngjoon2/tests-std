//! Package P3-N3W: the host side of bundle E (`hbs_wire.md`, "P3-C2") while it runs no session.
//! What the codec now reads and this host does not act on is not understood, as it was when the
//! codec did not know it: the answers are the hand transcripts' own lines. Package P3-AGG: the
//! basis of an aggregate reading's answer reaches the engine.

#![cfg(test)]

use hbs_engine::{CallKind, CallReply, ExchangeOutcome, UnknownCause};
use hbs_link::intake::{self, Received};
use hbs_link::{FieldDeclaration, ReadingDeclaration, reply};
use hbs_rpc::{Intake, Message, MessageKind};
use hbs_schema::{ClockName, Name, Origin, UnitTable, ValueType};
use hbs_wire::Known;
use hbs_wire::device::{Body, Invoked, Method, Outcome, SafeDone};
use hbs_wire::session::Basis;

const SIM: &str = include_str!("../../../../fixtures/s15/bundle_e/session.transcript");
const BENCH: &str = include_str!("../../../../fixtures/s15/bundle_e/bench.transcript");
const BASIS: &str = include_str!("../../../../fixtures/s15/aggregate/basis.cases");

fn name(text: &str) -> Name {
    Name::new(text).unwrap()
}

/// The messages of a transcript whose lines begin with `prefix`.
fn messages(transcript: &'static str, prefix: &'static str) -> Vec<Message> {
    transcript
        .lines()
        .filter_map(|line| line.strip_prefix(prefix))
        .map(|line| Message::parse(line.as_bytes()).unwrap())
        .collect()
}

/// The first answer of `transcript` whose result reads as `T` and passes `pick`.
fn answer<T: Body>(transcript: &'static str, pick: impl Fn(&T) -> bool) -> (Message, T) {
    messages(transcript, "< ")
        .into_iter()
        .find_map(|message| {
            let read = T::decode(message.field("result")?).ok()?;
            let taken = read.unknown_fields.is_empty() && pick(&read.value);
            taken.then_some((message, read.value))
        })
        .unwrap()
}

/// `message` with the result `body`.
fn with_result(message: &Message, body: &impl Body) -> Message {
    let result = message.field("result").unwrap().get();
    let body = body.encode().unwrap();
    let line = message.raw().replace(result, body.get());
    assert_ne!(line, message.raw());
    Message::parse(line.as_bytes()).unwrap()
}

/// An answer to `device.safe` that speaks of sessions answers a plan this host did not store, so
/// the whole answer is not understood, with its text; without them the same answer is done. Both
/// forms of the host's reading are held: a role's and a device's. Catches the sessions of an
/// answer dropped and its channels taken as if nothing else had been said.
#[test]
fn a_safe_answer_that_speaks_of_sessions_is_not_understood() {
    let (message, done) = answer::<SafeDone>(SIM, |done| done.sessions.is_some());
    let text = message.field("result").unwrap().get().to_owned();
    let device = [("twin".to_owned(), "twin".to_owned())];
    let unknown = |outcome: &ExchangeOutcome| {
        matches!(
            outcome,
            ExchangeOutcome::Unknown { cause: UnknownCause::NotUnderstood, detail }
                if detail.text.as_deref() == Some(text.as_str())
        )
    };
    let opened = [("twin", "twin")];
    let (outcome, channels, _) = reply::safe_planned(&message, &opened, &[]);
    assert!(unknown(&outcome), "{outcome:?}");
    assert!(channels.is_empty());
    let (outcome, channels) = reply::session_safe(&message, &device);
    assert!(unknown(&outcome), "{outcome:?}");
    assert!(channels.is_empty());

    let plain = with_result(
        &message,
        &SafeDone {
            sessions: None,
            ..done
        },
    );
    let (outcome, channels, _) = reply::safe_planned(&plain, &opened, &[]);
    assert_eq!((outcome, channels.len()), (ExchangeOutcome::Done, 1));
    let (outcome, channels) = reply::session_safe(&plain, &device);
    assert_eq!((outcome, channels.len()), (ExchangeOutcome::Done, 1));
}

/// The fields the hand transcript's answers of `rate` hold, declared an aggregate or a plain level.
fn rate(aggregate: bool, units: &UnitTable) -> ReadingDeclaration {
    let field = |text: &str, value_type| FieldDeclaration {
        name: name(text),
        value_type,
    };
    let duration = units.lookup("ms").unwrap().dimension.clone();
    ReadingDeclaration {
        fields: vec![
            field("count", ValueType::Int),
            field("max_gap", ValueType::Quantity(duration)),
        ],
        origin: Origin::Measured,
        aggregate,
    }
}

/// Whether `got` is the answer `message` not understood, with its text.
fn not_understood(message: &Message, got: &CallReply) -> bool {
    let text = message.field("result").unwrap().get();
    matches!(
        got,
        CallReply::Unknown { cause: UnknownCause::NotUnderstood, detail }
            if detail.text.as_deref() == Some(text)
    )
}

/// A call's answer with artifacts is not understood, with its text; without them the same answer
/// is done. Catches reported artifacts dropped.
#[test]
fn a_call_answer_with_artifacts_is_not_understood() {
    let units = UnitTable::product();
    let (message, invoked) = answer::<Invoked>(BENCH, |invoked| invoked.artifacts.is_some());
    let got = reply::invoked(&message, CallKind::Verb, None, &units);
    assert!(not_understood(&message, &got), "{got:?}");
    let plain = with_result(
        &message,
        &Invoked {
            artifacts: None,
            ..invoked
        },
    );
    let got = reply::invoked(&plain, CallKind::Verb, None, &units);
    assert_eq!(got, CallReply::Done { values: Vec::new() });
}

/// The answer to an aggregate reading holds a basis, and no other answer does: a basis on a level
/// that is no aggregate, on a verb and on a call the device refused, an aggregate's answer without
/// one and one on a clock this version does not know are not understood. Catches a basis dropped
/// or not asked for (its reading would be judged whatever it lost).
#[test]
fn a_basis_stands_on_an_aggregates_answer_and_nowhere_else() {
    let units = UnitTable::product();
    let (message, invoked) = answer::<Invoked>(SIM, |invoked| invoked.basis.is_some());
    let plain = with_result(
        &message,
        &Invoked {
            basis: None,
            ..invoked.clone()
        },
    );
    let read = |message: &Message, aggregate| {
        reply::invoked(
            message,
            CallKind::Reading,
            Some(&rate(aggregate, &units)),
            &units,
        )
    };
    let basis = invoked.basis.clone().unwrap();
    let CallReply::Aggregate { values, basis: got } = read(&message, true) else {
        panic!("{:?}", read(&message, true));
    };
    assert_eq!(values.len(), 2);
    assert_eq!(
        (got.samples, got.lost, got.from.0, got.to.0, got.clock),
        (
            basis.samples,
            basis.lost,
            basis.from_ns,
            basis.to_ns,
            ClockName::Virtual
        )
    );
    assert!(matches!(read(&plain, false), CallReply::Done { values } if values.len() == 2));
    for (message, aggregate) in [(&message, false), (&plain, true)] {
        let got = read(message, aggregate);
        assert!(not_understood(message, &got), "{got:?}");
    }
    let verb = with_result(
        &message,
        &Invoked {
            values: Vec::new(),
            ..invoked.clone()
        },
    );
    let got = reply::invoked(&verb, CallKind::Verb, None, &units);
    assert!(not_understood(&verb, &got), "{got:?}");
    let refused = with_result(
        &message,
        &Invoked {
            outcome: Known::Known(Outcome::Rejected),
            values: Vec::new(),
            ..invoked.clone()
        },
    );
    let got = read(&refused, true);
    assert!(not_understood(&refused, &got), "{got:?}");
    let clock = with_result(
        &message,
        &Invoked {
            basis: Some(Basis {
                clock: Known::Unrecognized("sundial".to_owned()),
                ..basis
            }),
            ..invoked
        },
    );
    let got = read(&clock, true);
    assert!(not_understood(&clock, &got), "{got:?}");
}

/// An aggregate's answer may leave out a declared field that has no value, down to all of them; a
/// plain level's may not, and neither may hold one that is not declared. Catches
/// a largest of nothing that makes the count of the same answer not understood, and the rule of
/// every other reading loosened with it.
#[test]
fn only_an_aggregates_answer_may_leave_out_a_field() {
    let units = UnitTable::product();
    let (message, invoked) = answer::<Invoked>(SIM, |invoked| invoked.basis.is_some());
    let given = invoked.values.clone();
    let read = |values: Vec<_>, aggregate: bool| {
        let body = Invoked {
            values,
            basis: invoked.basis.clone().filter(|_| aggregate),
            ..invoked.clone()
        };
        let raw = message.field("result").unwrap().get();
        let line = message.raw().replace(raw, body.encode().unwrap().get());
        let message = Message::parse(line.as_bytes()).unwrap();
        reply::invoked(
            &message,
            CallKind::Reading,
            Some(&rate(aggregate, &units)),
            &units,
        )
    };
    for left in 0..=given.len() {
        let got = read(given[..left].to_vec(), true);
        assert!(
            matches!(&got, CallReply::Aggregate { values, .. } if values.len() == left),
            "{got:?}"
        );
        let got = read(given[..left].to_vec(), false);
        assert_eq!(
            matches!(got, CallReply::Done { .. }),
            left == given.len(),
            "{got:?}"
        );
    }
    let mut other = given.clone();
    other[1].0 = "other".to_owned();
    let got = read(other, true);
    assert!(matches!(got, CallReply::Unknown { .. }), "{got:?}");
}

/// Every hand case of the aggregate rule as an answer's basis: the host takes the answer as not
/// understood exactly where the case says so (no basis, a span that runs backwards), and hands
/// the others to the engine to judge. Catches a span that runs backwards handed on, and a lost
/// item or a short span refused before the engine judged it.
#[test]
fn the_hand_cases_the_host_does_not_understand_are_the_ones_it_refuses() {
    let units = UnitTable::product();
    let (message, invoked) = answer::<Invoked>(SIM, |invoked| invoked.basis.is_some());
    let mut refused = 0;
    for line in BASIS.lines().filter(|line| line.starts_with("case|")) {
        let cells: Vec<&str> = line.split('|').collect();
        let [_, case, _, basis, cover] = cells.as_slice() else {
            panic!("not five cells: {line}");
        };
        let basis = (*basis != "none").then(|| {
            let parts: Vec<u64> = basis.split(',').map(|part| part.parse().unwrap()).collect();
            Basis {
                samples: parts[0],
                lost: parts[1],
                from_ns: parts[2],
                to_ns: parts[3],
                clock: Known::Known(ClockName::Virtual),
            }
        });
        let answered = Invoked {
            basis,
            ..invoked.clone()
        };
        let raw = message.field("result").unwrap().get();
        let line = message.raw().replace(raw, answered.encode().unwrap().get());
        let answered = Message::parse(line.as_bytes()).unwrap();
        let got = reply::invoked(
            &answered,
            CallKind::Reading,
            Some(&rate(true, &units)),
            &units,
        );
        if *cover == "not_understood" {
            assert!(not_understood(&answered, &got), "{case}: {got:?}");
            refused += 1;
        } else {
            assert!(
                matches!(got, CallReply::Aggregate { .. }),
                "{case}: {got:?}"
            );
        }
    }
    assert_eq!(refused, 2);
}

/// The adapter's messages of bundle E: each request of the bundle sent back at the host is a
/// request to refuse (`Received::Request`, answered `unsupported`), and a session event is one,
/// with a place of its own (SE1). None is a stream's. Catches a request of the adapter left
/// unanswered, an event taken for a stream's items, and an event that may be dropped.
#[test]
fn the_messages_of_bundle_e_reach_no_stream_and_no_request_goes_unanswered() {
    let mut seen = Vec::new();
    for transcript in [SIM, BENCH] {
        for message in messages(transcript, "> ")
            .into_iter()
            .chain(messages(transcript, "< "))
        {
            let method = match &message.kind {
                MessageKind::Request { method, .. } | MessageKind::Notification { method } => {
                    Method::parse(method).unwrap()
                }
                MessageKind::Response { .. } => continue,
            };
            if !Method::ALL[19..].contains(&method) {
                continue;
            }
            seen.push(method);
            let received = intake::received(&message);
            if method == Method::DeviceSessionEvent {
                assert_eq!(received, Received::SessionEvent);
                let places = hbs_link::SESSION_EVENT_BUDGET;
                assert_eq!(intake::classify(&message), Intake::Budgeted { places });
            } else {
                assert!(matches!(received, Received::Request(_)), "{received:?}");
                assert_eq!(intake::classify(&message), Intake::Lossy, "{method:?}");
            }
        }
    }
    for method in &Method::ALL[19..] {
        assert!(seen.contains(method), "{method:?}");
    }
}

/// A plan that stops a session is not sent: the host does not read the answer of a `device.safe`
/// that would carry it out, and starts no session. The same plan without the entry goes to the
/// endpoint (which, in memory, has no process). Catches the plan sent on, and sent with the entry
/// left out.
#[cfg(feature = "fixtures")]
#[test]
fn a_plan_that_stops_a_session_is_not_sent() {
    use hbs_link::fixtures::{PracticeEndpoint, practice};
    use hbs_link::{ControlRequest, EndpointRole, LinkErrorKind};
    use hbs_wire::device::{SafePlan, SafePlanEntry};

    let endpoint = name("bus");
    let mut host = practice(vec![(
        endpoint.clone(),
        PracticeEndpoint::Memory,
        EndpointRole::Simulator,
    )])
    .unwrap();
    let entry = |target: &str, session: Option<&str>| SafePlanEntry {
        endpoint: "e1".to_owned(),
        channel: "e1".to_owned(),
        target: target.to_owned(),
        delay_ms: 0,
        grace_ms: 0,
        session_id: session.map(str::to_owned),
    };
    let mut sent = |plan: Vec<SafePlanEntry>| {
        let plan = SafePlan {
            device: "d1".to_owned(),
            revision: 1,
            plan,
        };
        host.control(&endpoint, ControlRequest::SafePlan(plan))
            .unwrap_err()
    };
    for plan in [
        vec![entry("profile", Some("r1")), entry("bus_off", None)],
        vec![entry("bus_off", None), entry("bus_off", Some("r1"))],
    ] {
        let error = sent(plan);
        assert_eq!(error.kind, LinkErrorKind::Protocol);
        assert!(error.detail.contains("session"), "{error:?}");
    }
    assert_eq!(
        sent(vec![entry("bus_off", None)]).kind,
        LinkErrorKind::Closed
    );
}

/// Every hand case of `safe-reply.cases` (SR2 to SR4): understood or not against the plans the
/// device may hold, and what it says of the sessions. Catches an answer of one plan taken with the
/// sessions of another, a channel several verbs act on refused, and an invented repeat taken.
#[test]
fn the_hand_cases_of_a_safe_answer_are_read_against_the_plans() {
    use hbs_record::SafePlanLine;
    const CASES: &str = include_str!("../../../../fixtures/s15/bundle_e/safe-reply.cases");
    let (any, _) = answer::<SafeDone>(SIM, |done| done.sessions.is_some());
    let blocks: Vec<&str> = CASES.split("\ncase ").skip(1).collect();
    assert_eq!(blocks.len(), 27);
    for block in blocks {
        let case = block.lines().next().unwrap();
        let mut opened: Vec<(&str, &str)> = Vec::new();
        let mut plans: Vec<Vec<SafePlanLine>> = Vec::new();
        let (mut message, mut understood, mut sessions) = (None, true, Vec::new());
        for line in block.lines().skip(1) {
            let words: Vec<&str> = line.split(' ').collect();
            match words[0] {
                "opened" => {
                    opened = words[1..]
                        .iter()
                        .map(|place| place.split_once('/').unwrap())
                        .collect();
                }
                // The plan stored last, and one that may be.
                word if word.starts_with("stor") || word == "maybe" => {
                    let items = words[2..].iter().filter(|item| **item != "-");
                    let plan = items.map(|item| {
                        let parts: Vec<&str> = item.split(':').collect();
                        SafePlanLine {
                            channel: parts[1].split_once('/').unwrap().1.to_owned(),
                            target: name(parts[2]),
                            delay_ms: 0,
                            grace_ms: 0,
                            session_id: parts.get(3).map(|id| (*id).to_owned()),
                        }
                    });
                    plans.push(plan.collect());
                }
                "reply" => {
                    let result = line.strip_prefix("reply ").unwrap();
                    let was = any.field("result").unwrap().get();
                    let line = any.raw().replace(was, result);
                    message = Some(Message::parse(line.as_bytes()).unwrap());
                }
                "expect" if words[1] == "not_understood" => understood = false,
                "expect" if words[1] == "session" => {
                    sessions.push(format!("{} {} {}", words[2], words[3], words[4]));
                }
                _ => {}
            }
        }
        let (outcome, _, said) = reply::safe_planned(&message.unwrap(), &opened, &plans);
        assert_eq!(
            outcome == ExchangeOutcome::Done,
            understood,
            "{case}: {outcome:?}"
        );
        let said: Vec<String> = said
            .iter()
            .map(|said| {
                let commanded = said.commanded.unwrap();
                format!("{} {commanded} {}", said.session_id, said.state.as_str())
            })
            .collect();
        assert_eq!(said, sessions, "{case}");
    }
}
