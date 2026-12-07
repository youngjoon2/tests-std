//! Package P3-N3W: the host side of bundle E (`hbs_wire.md`, "P3-C2") while it runs no session.
//! What the codec now reads and this host does not act on is not understood, as it was when the
//! codec did not know it: the answers are the hand transcripts' own lines.

#![cfg(test)]

use hbs_engine::{CallKind, CallReply, ExchangeOutcome, UnknownCause};
use hbs_link::intake::{self, Received};
use hbs_link::{FieldDeclaration, ReadingDeclaration, reply};
use hbs_rpc::{Intake, Message, MessageKind};
use hbs_schema::{Name, Origin, UnitTable, ValueType};
use hbs_wire::device::{Body, Invoked, Method, SafeDone};

const SIM: &str = include_str!("../../../../fixtures/s15/bundle_e/session.transcript");
const BENCH: &str = include_str!("../../../../fixtures/s15/bundle_e/bench.transcript");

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
    let (outcome, channels) = reply::safe_done(&message, "twin", "twin");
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
    let (outcome, channels) = reply::safe_done(&plain, "twin", "twin");
    assert_eq!((outcome, channels.len()), (ExchangeOutcome::Done, 1));
    let (outcome, channels) = reply::session_safe(&plain, &device);
    assert_eq!((outcome, channels.len()), (ExchangeOutcome::Done, 1));
}

/// A call's answer with a basis or with artifacts is not understood, with its text; without them
/// the same answer is done. Catches a basis dropped (its reading would be judged whatever it lost)
/// and reported artifacts dropped.
#[test]
fn a_call_answer_with_a_basis_or_artifacts_is_not_understood() {
    let field = |text: &str, value_type| FieldDeclaration {
        name: name(text),
        value_type,
    };
    let units = UnitTable::product();
    let duration = units.lookup("ms").unwrap().dimension.clone();
    let rate = ReadingDeclaration {
        fields: vec![
            field("count", ValueType::Int),
            field("max_gap", ValueType::Quantity(duration)),
        ],
        origin: Origin::Measured,
    };
    let basis = answer::<Invoked>(SIM, |invoked| invoked.basis.is_some());
    let artifacts = answer::<Invoked>(BENCH, |invoked| invoked.artifacts.is_some());
    for ((message, invoked), kind, reading, values) in [
        (basis, CallKind::Reading, Some(&rate), 2),
        (artifacts, CallKind::Verb, None, 0),
    ] {
        let got = reply::invoked(&message, kind, reading, &units);
        let text = message.field("result").unwrap().get();
        assert!(
            matches!(
                &got,
                CallReply::Unknown { cause: UnknownCause::NotUnderstood, detail }
                    if detail.text.as_deref() == Some(text)
            ),
            "{got:?}"
        );
        let plain = with_result(
            &message,
            &Invoked {
                basis: None,
                artifacts: None,
                ..invoked
            },
        );
        let got = reply::invoked(&plain, kind, reading, &units);
        assert!(
            matches!(&got, CallReply::Done { values: taken } if taken.len() == values),
            "{got:?}"
        );
    }
}

/// The adapter's messages of bundle E on a connection that runs no session: each request of the
/// bundle sent back at the host is a request to refuse (`Received::Request`, answered
/// `unsupported`), and a session event is a message of no known use, which may be dropped. None is
/// a stream's. Catches a request of the adapter left unanswered and an event taken for a stream's
/// items.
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
                assert_eq!(received, Received::Other);
            } else {
                assert!(matches!(received, Received::Request(_)), "{received:?}");
            }
            assert_eq!(intake::classify(&message), Intake::Lossy, "{method:?}");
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
