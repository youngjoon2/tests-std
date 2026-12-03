//! FX-ASK2 (ADR 0043): a bench run of the engine mode asks the client's person, over the real
//! `hbs.exe engine` owner with the real standard driver and the loopback replay peer for the fan
//! (no equipment, no port). The engine's clock is real here: the profile's pause limit (2 s, the
//! engine constant shortened) bounds each wait, and the engine ends an unanswered line at it on
//! its own clock, the device as it is meanwhile.
use super::*;
use hbs_record::{EventBody, OperatorAnswer};
use hbs_schema::{ClockName, InconclusiveReason, Verdict};

/// The person's step, the fan's start, then a question nobody answers.
const TEST: &str = "uses demo.fan cooler\n\ntest Asked at the bench\n  operator \"Plug the fan\"\n  cooler.start\n  ask \"Is it spinning?\"\n";

fn answer(run: &str, token: u64, answer: c::PersonReply) -> c::PersonAnswer {
    c::PersonAnswer {
        run: run.into(),
        token,
        answer: Known::Known(answer),
    }
}

/// The bench half of goal 1. The `operator` is asked on the engine clock with the profile's
/// limit, refuses the answer of an `ask` and takes the confirmation, and the run goes on (the fan
/// starts); the `ask` refuses the client's `timeout` before the limit (the engine is as it was and
/// the run goes on), and at the limit the engine ends it `timeout` by itself: the asking ends, the
/// record has the line with that answer over at least the limit, judged 판정 불가(운영자 응답 시간
/// 넘김). The slips: a bench host that answers `none` or never asks, the answer of another line
/// taken, a refused answer that stops the run or ends the asking, a wait the engine does not end
/// at its limit (or whose end the client is not told), the limit taken unshortened from the
/// engine constant.
#[test]
fn a_bench_run_asks_the_person_and_its_limit_ends_on_the_engines_clock() {
    if support::supervised(
        "bench_run::interactive::person::a_bench_run_asks_the_person_and_its_limit_ends_on_the_engines_clock",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    // The peer answers every request in full: the call deadline (5 s, the product's) bounds each
    // exchange, not the demo pack's 200 ms (package LOAD-6).
    case.patient_driver();
    fs::write(
        case.project.join("duts/rig_a.dut.toml"),
        "schema=1\nname='rig_a'\npause_limit='2 s'\n[role.cooler]\ntype='demo.fan'\n",
    )
    .unwrap();
    // START, then the end's safe STOP and STATE?; then the explicit close: STOP and STATE?.
    let peer = case.peer("person.bytes", &[(18, b"STOPPED\n"), (12, b"STOPPED\n")]);
    let req = case.request(peer.port(), TEST, "runs");
    let mut client = Client::open(&case.folder);
    let opened: c::BenchObservation =
        client.ok(c::Method::Connect, &inputs(&case, req.bench.clone()));
    let armed: c::BenchObservation = client.ok(c::Method::Arm, &approve(&opened));
    assert_eq!(
        armed.state,
        Known::Known(c::BenchPhase::Armed),
        "{:?}",
        armed.detail
    );
    let start = super::safety::run_request_with(
        &case,
        &req,
        armed.session,
        super::safety::PATIENT_REGISTRY,
    );
    let c::StartReply::Started(run) = client.ok(c::Method::Start, &start) else {
        panic!("the bench run did not start")
    };
    while client.persons.is_empty() {
        client.read();
    }
    let told = client.persons[0].clone();
    assert_eq!(
        (
            told.run.as_str(),
            told.token,
            told.line.clone(),
            told.text.as_str(),
            told.limit_ms,
            told.at.0.clone(),
            told.step.line,
        ),
        (
            run.run.as_str(),
            1,
            Known::Known(c::PersonLine::Operator),
            "Plug the fan",
            2_000,
            Known::Known(ClockName::Engine),
            4,
        )
    );
    // The wait's length left when the client is told: at most the limit, the engine's clock
    // having gone on since it asked (the clock is real).
    let left = told.until.0 - told.at.1.0;
    assert!(left > 0 && left <= 2_000_000_000, "{left} ns left");
    let unfit = client.refused(
        c::Method::PersonAnswer,
        &answer(&run.run, 1, c::PersonReply::Yes),
    );
    assert_eq!(unfit.data.detail.as_deref(), Some("answer_unfit"));
    let _: c::StopRequested = client.ok(
        c::Method::PersonAnswer,
        &answer(&run.run, 1, c::PersonReply::Confirmed),
    );
    while client.person_ends.is_empty() {
        client.read();
    }
    // The line took the client's answer: its end names no answer of the engine's (FX-ASK3).
    assert_eq!(
        (
            client.person_ends[0].token,
            client.person_ends[0].answer.clone()
        ),
        (1, None)
    );
    while client.persons.len() < 2 {
        client.read();
    }
    let asked = client.persons[1].clone();
    assert_eq!(
        (asked.token, asked.line.clone(), asked.step.line),
        (2, Known::Known(c::PersonLine::Ask), 6)
    );
    // The client's `timeout` before the engine's limit: refused by the engine, which is as it
    // was; the asking stays open.
    let early = client.refused(
        c::Method::PersonAnswer,
        &answer(&run.run, 2, c::PersonReply::Timeout),
    );
    assert_eq!(
        early.data.detail.as_deref(),
        Some("person_answer_refused"),
        "{early:?}"
    );
    assert_eq!(client.person_ends.len(), 1);
    // No answer: the engine ends the wait at its limit on its own clock, and its end names the
    // answer it gave the line (FX-ASK3 F1: the client can say how the line ended).
    while client.person_ends.len() < 2 {
        client.read();
    }
    assert_eq!(
        (
            client.person_ends[1].token,
            client.person_ends[1].answer.clone()
        ),
        (2, Some(Known::Known(c::PersonReply::Timeout)))
    );
    while client.finished.is_empty() {
        client.read();
    }
    let ended = client.finished.pop().unwrap();
    assert_eq!(ended.run, run.run);
    let saved = hbs_run_store::read_run(Path::new(&run.directory)).unwrap();
    let operator = saved
        .events
        .iter()
        .find_map(|e| match &e.body {
            EventBody::Operator(line) => Some(line.clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no operator line"));
    assert_eq!(operator.answer, OperatorAnswer::Confirmed);
    let ask = saved
        .events
        .iter()
        .find_map(|e| match &e.body {
            EventBody::Ask(line) => Some(line.clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no ask line"));
    assert_eq!(ask.answer, OperatorAnswer::Timeout);
    assert!(
        ask.t.end.0 - ask.t.start.0 >= 2_000_000_000,
        "the wait ended before its limit: {:?}",
        ask.t
    );
    assert!(saved.events.iter().any(|e| matches!(
        &e.body,
        EventBody::Verdict(v) if v.verdict == Verdict::Inconclusive(InconclusiveReason::OperatorTimeout)
    )));
    let closed: c::BenchObservation = client.ok(
        c::Method::CloseBench,
        &c::BenchConnection {
            session: armed.session,
        },
    );
    assert!(closed.closed, "{closed:?}");
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    let child = client.child.finish();
    assert_eq!(child.exit_code, Some(0));
}
