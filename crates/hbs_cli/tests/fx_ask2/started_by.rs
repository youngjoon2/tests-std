//! Contract 59, 8 (ADR 0045; package AIC-R), the engine's share: a start that says who started the
//! run (`requested_by`, the start of the hand transcript `fixtures/s10/control/agent-start.transcript`)
//! writes it into the record header as `started_by`, as received; the record is the hand record
//! `fixtures/s10/control/agent-started.run.jsonl` (the source record of FX-ASK2 with that one member
//! in its header). The same run started without the member writes no member: the source record.
use super::*;

const AGENT_START: &str = include_str!("../../../../fixtures/s10/control/agent-start.transcript");
const AGENT_RECORD: &str = include_str!("../../../../fixtures/s10/control/agent-started.run.jsonl");

/// The params of the agent transcript's line after `> ` with `method`.
fn agent_sent(method: c::Method) -> Message {
    let line = AGENT_START
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .find(|line| method_of(line).as_deref() == Some(method.as_str()))
        .unwrap_or_else(|| panic!("the agent transcript has no {}", method.as_str()));
    Message::parse(line.as_bytes()).unwrap()
}

/// The agent transcript's start of `project`'s files into `output`, pinned as `start` pins the
/// FX-ASK2 transcript's, with or without its member `requested_by`.
fn agent_started(
    engine: &mut Engine,
    project: &Path,
    output: &Path,
    with_member: bool,
) -> c::Started {
    let mut start = c::Start::decode(agent_sent(c::Method::Start).field("params").unwrap())
        .unwrap()
        .value;
    assert_eq!(
        start.requested_by,
        Some(Known::Known(c::StartedBy::Agent {
            agent: c::AgentName::Claude,
            approval: c::AgentApproval::Asked,
        }))
    );
    if !with_member {
        start.requested_by = None;
    }
    start.tests = vec![pin(project, "tests/answered.hbt")];
    start.profile_chain = vec![pin(project, "duts/board_a.dut.toml")];
    start.output_parent = output.to_str().unwrap().to_owned();
    let reply = |message: Message| {
        c::StartReply::decode(message.field("result").unwrap())
            .unwrap()
            .value
    };
    let c::StartReply::NotStarted(refused) =
        reply(engine.call(c::Method::Start, &start.encode().unwrap()))
    else {
        panic!("the placeholder run input digest started a run");
    };
    let c::RefusalData::DigestMismatch {
        path: None, actual, ..
    } = refused.reason
    else {
        panic!("{:?}", refused.reason);
    };
    start.input_sha256 = Some(actual);
    let c::StartReply::Started(started) =
        reply(engine.call(c::Method::Start, &start.encode().unwrap()))
    else {
        panic!("the pinned start did not start");
    };
    started
}

/// The next notification other than the run's monitor batches: the start subscribed the run's
/// monitor (`"monitor":true`), whose batches go on without the client's credit and change nothing
/// of the run or its record (FX-SIMMON).
fn next_of_the_run(engine: &mut Engine) -> Message {
    loop {
        let message = engine.next();
        if method_of(message.raw()).as_deref() != Some(c::Method::RunMonitorChanged.as_str()) {
            return message;
        }
    }
}

/// The run of `answered.hbt` to its end, each asking answered as the FX-ASK2 transcript answers
/// it: the run's folder.
fn run_to_its_end(engine: &mut Engine, started: &c::Started) -> PathBuf {
    for answer in lines_of("> ", c::Method::PersonAnswer) {
        let asked = next_of_the_run(engine);
        assert_eq!(
            method_of(asked.raw()).as_deref(),
            Some(c::Method::PersonAsked.as_str()),
            "{}",
            asked.raw()
        );
        let given = c::PersonAnswer::decode(
            Message::parse(answer.as_bytes())
                .unwrap()
                .field("params")
                .unwrap(),
        )
        .unwrap()
        .value;
        let Known::Known(word) = given.answer else {
            panic!("{answer}");
        };
        let taken = engine.answer(&started.run, given.token, word);
        assert!(taken.field("result").is_some(), "{}", taken.raw());
        let ended = next_of_the_run(engine);
        assert_eq!(
            method_of(ended.raw()).as_deref(),
            Some(c::Method::PersonEnded.as_str()),
            "{}",
            ended.raw()
        );
    }
    let finished = next_of_the_run(engine);
    assert_eq!(
        method_of(finished.raw()).as_deref(),
        Some(c::Method::Finished.as_str()),
        "{}",
        finished.raw()
    );
    PathBuf::from(&started.directory)
}

/// The record of `folder` is `reference`: its header masked (`hbs_wire.md` 8) is the hand header
/// with the record version this build writes (`support::reversioned`; the hand records are of
/// version 4), every other line the hand line.
fn assert_is(folder: &Path, reference: &str, context: &str) {
    let written = support::record_lines(folder);
    let expected = support::lf_lines(reference);
    assert_eq!(
        written.len(),
        expected.len(),
        "{context}: lines of the record"
    );
    // The hand references are of record version 4: as a writer of this version writes them
    // (contract change P2-C raised it to 5; only the header's `record` changes).
    assert_eq!(
        hbs_wire::record::mask_header(&written[0]).unwrap(),
        support::reversioned(expected[0]),
        "{context}: the header"
    );
    for (n, (line, hand)) in written.iter().zip(&expected).enumerate().skip(1) {
        assert_eq!(line, hand, "{context}: record line {n}");
    }
}

/// Acceptance 1 (package AIC-R): the engine takes the agent transcript's start and writes the hand
/// record, its header with `started_by` as the start's `requested_by` said, last before `source`,
/// every other byte of it (masked) and every line after it the source record's. The same start
/// without the member writes the source record, its header without the member. The slips: the
/// member dropped on the way to the header, written in another place or form, checked or changed
/// by the engine, written for a start that said nothing.
#[test]
fn the_engine_writes_who_the_start_says_started_the_run_into_its_header() {
    if support::supervised(
        "fx_ask2::started_by::the_engine_writes_who_the_start_says_started_the_run_into_its_header",
    ) {
        return;
    }
    let (executable, project, output) = case();
    let mut engine = Engine::launch(&executable, &project);
    let hello = engine.call(
        c::Method::Initialize,
        agent_sent(c::Method::Initialize).field("params").unwrap(),
    );
    assert!(hello.field("result").is_some(), "{}", hello.raw());
    let started = agent_started(&mut engine, &project, &output, true);
    let folder = run_to_its_end(&mut engine, &started);
    assert_is(&folder, AGENT_RECORD, "the agent's run");

    let started = agent_started(&mut engine, &project, &output, false);
    let folder = run_to_its_end(&mut engine, &started);
    assert_is(&folder, RECORD, "the person's run");
    engine.shutdown();
}
