//! Record version 7 (contract change P3-C2, package P3-N3R, ADR 0061 and ADR 0062; `hbs_record.md`
//! "기록 판 7"): the fold of a session's lines, of the `artifact` lines, of the header's secrets
//! and of the session ends (`fixtures/s15/record7/session-ends.cases`), and the version's lines,
//! members and spellings in the records of earlier versions. The records are built by hand here.

use hbs_record::version7::{
    ArtifactEvent, ArtifactOutcome, Basis, SafeSessionLine, SecretMarker, SecretStore,
    SecretsHeader, SessionPart, SessionWord,
};
use hbs_record::{
    EndState, Enter, Event, EventBody, ExitCode, Flow, FoldError, InputKind, InputRef, Leave,
    LineOutcome, LineValue, RECORD_VERSION, ReadCause, RefusalError, ResourceEvent, ResourceOp,
    ResourceOutcome, RunResult, ScopeKind, exit_code, fold,
};
use hbs_schema::fixtures::{digest, name, step};
use hbs_schema::{
    ClockName, Detail, EffectClass, InconclusiveReason, Nanos, ScopeSeg, Source, StepRef, Verdict,
};

use crate::support::record::{
    act, enter, file, header_of, header_version, in_body, in_setup, in_teardown, judged, leave,
    numbered, numbered_as, read, safe,
};

const CASES: &str = include_str!("../../../../fixtures/s15/record7/session-ends.cases");

/// A session's line: what `part` says of the session `id` of the handle `hb`.
fn session(
    at: Option<StepRef>,
    op: ResourceOp,
    outcome: ResourceOutcome,
    part: SessionPart,
) -> ResourceEvent {
    ResourceEvent {
        step: at,
        op,
        handle: name("hb"),
        reading: None,
        session: Some(Box::new(SessionPart {
            session: (op == ResourceOp::Start).then(|| (name("bus"), name("periodic"))),
            at: (op == ResourceOp::Ended).then_some(Nanos(5)),
            clock: (op == ResourceOp::Ended).then_some(ClockName::Virtual),
            ..part
        })),
        outcome,
        engine_release: false,
        path: None,
        items: None,
        detail: None,
    }
}

/// The part of a line of the session `id` that leaves it in `state`.
fn of(id: &str, state: Option<SessionWord>) -> SessionPart {
    SessionPart {
        session_id: Some(id.to_owned()),
        state,
        ..SessionPart::default()
    }
}

fn started(at: StepRef, id: &str) -> EventBody {
    EventBody::Resource(session(
        Some(at),
        ResourceOp::Start,
        ResourceOutcome::Done,
        of(id, Some(SessionWord::Running)),
    ))
}

fn stopped(at: StepRef, id: &str) -> EventBody {
    EventBody::Resource(session(
        Some(at),
        ResourceOp::Stop,
        ResourceOutcome::Done,
        of(id, Some(SessionWord::Stopped)),
    ))
}

fn ended(id: &str, state: SessionWord) -> EventBody {
    EventBody::Resource(session(
        None,
        ResourceOp::Ended,
        ResourceOutcome::Done,
        of(id, Some(state)),
    ))
}

fn artifact(at: Option<StepRef>, handle: bool, call: &str, outcome: ArtifactOutcome) -> EventBody {
    EventBody::Artifact(ArtifactEvent {
        step: at,
        handle: handle.then(|| name("hb")),
        call: call.to_owned(),
        name: name("trace"),
        media: "text/csv".to_owned(),
        path: format!("artifacts/{call}/trace"),
        bytes: None,
        digest: None,
        reported: None,
        outcome,
        detail: None,
    })
}

/// A record of this version: these lines between the header and the tail.
fn record(lines: Vec<EventBody>) -> Vec<Event> {
    let mut bodies = vec![header_version(RECORD_VERSION)];
    bodies.extend(lines);
    bodies.push(EventBody::Tail);
    numbered(bodies)
}

fn folded(lines: Vec<EventBody>) -> RunResult {
    fold(&record(lines)).unwrap_or_else(|error| panic!("{error:?}"))
}

/// Test 1 around these lines.
fn in_test(lines: Vec<EventBody>) -> Vec<EventBody> {
    let mut all = vec![enter(1)];
    all.extend(lines);
    all.push(leave(1, Flow::RanToEnd));
    all
}

/// The line of one fact of a hand case, all of them of the session `r1`.
fn fact(text: &str) -> EventBody {
    let cells: Vec<&str> = text.split(':').collect();
    let known = |word: &str| SessionWord::parse(word).unwrap_or_else(|| panic!("{text}"));
    match cells.as_slice() {
        ["ended", word] => ended("r1", known(word)),
        ["safe", commanded, word, reason @ ..] => {
            let EventBody::Safe(mut line) = safe(LineOutcome::Done) else {
                panic!("safe() gives a safe line");
            };
            line.sessions.push(SafeSessionLine {
                session_id: "r1".to_owned(),
                commanded: match *commanded {
                    "true" => Some(true),
                    "false" => Some(false),
                    _ => None,
                },
                state: known(word),
                reason: (!reason.is_empty()).then(|| Detail {
                    kind: "io".to_owned(),
                    text: None,
                }),
            });
            EventBody::Safe(line)
        }
        [op, outcome, word] => {
            let (Some(op), Some(outcome)) =
                (ResourceOp::parse(op), ResourceOutcome::parse(outcome))
            else {
                panic!("{text}");
            };
            let mut part = of("r1", (*word != "-").then(|| known(word)));
            if outcome == ResourceOutcome::Refused {
                part.session_id = None;
            }
            EventBody::Resource(session(Some(in_body(1, 1)), op, outcome, part))
        }
        _ => panic!("{text}"),
    }
}

/// The session ends of a record whose test holds these facts, in their order.
fn ends_of(facts: &str) -> Vec<(String, EndState)> {
    folded(in_test(facts.split(';').map(fact).collect()))
        .session_ends
        .into_iter()
        .map(|row| (row.session_id, row.end))
        .collect()
}

/// Every hand case of the session ends, folded: a session has no row only when the run saw its
/// stop done or its start never took the handle; any other end is `commanded`, `failed` or
/// `unknown`, never `confirmed`. Catches a session left running that no row says, a row of a
/// session that ended as asked, and an end read from a fact other than the last.
#[test]
fn the_session_end_cases_fold_as_written() {
    let mut lines = CASES.lines();
    assert_eq!(lines.next(), Some("hbs-session-ends 1"));
    let mut cases = 0;
    for line in lines.filter(|line| !line.starts_with('#')) {
        let cells: Vec<&str> = line.split('|').collect();
        let ["case", case, facts, end] = cells.as_slice() else {
            panic!("{line}");
        };
        let expected: Vec<(String, EndState)> = EndState::parse(end)
            .map(|end| ("r1".to_owned(), end))
            .into_iter()
            .collect();
        assert_eq!(expected.is_empty(), *end == "none", "{case}");
        assert_eq!(ends_of(facts), expected, "{case}");
        cases += 1;
    }
    assert_eq!(cases, 14);
}

/// A start whose outcome is not `done` took the handle when nobody knows the session's state: it
/// has a row as every held handle does (the lead's ruling of package P3-N3R). Catches a session
/// that may run and no row says, because its start reads as refused.
#[test]
fn a_start_that_took_its_handle_has_a_row_whatever_its_outcome() {
    let unknown = [("r1".to_owned(), EndState::Unknown)];
    for outcome in ["device_rejected", "failed"] {
        assert_eq!(ends_of(&format!("start:{outcome}:unknown")), unknown);
        assert_eq!(ends_of(&format!("start:{outcome}:failed")), []);
        let released = format!("start:{outcome}:unknown;stop:done:stopped");
        assert_eq!(ends_of(&released), []);
    }
    for outcome in ["adapter_rejected", "not_sent"] {
        assert_eq!(ends_of(&format!("start:{outcome}:-")), []);
    }
}

/// Two sessions of one handle have a row each, in the order of their starts, and a safe line's
/// element of a session the run did not start is none of its rows. Catches rows kept by handle,
/// which would lose the first session, and a row made up for another run's session.
#[test]
fn each_session_of_the_run_has_its_own_row() {
    let lines = vec![
        started(in_body(1, 1), "r1"),
        started(in_body(1, 2), "r2"),
        ended("r1", SessionWord::Finished),
        ended("r9", SessionWord::Unknown),
    ];
    let run = folded(in_test(lines));
    let rows: Vec<(&str, EndState)> = run
        .session_ends
        .iter()
        .map(|row| (row.session_id.as_str(), row.end))
        .collect();
    assert_eq!(
        rows,
        [("r1", EndState::Commanded), ("r2", EndState::Unknown)]
    );
}

/// A row of a session end is in the exit code as a channel's end state: 4 on a bench, 2 in a
/// simulation, over the tests' verdicts. Catches a run that ends 0 with a session left running.
#[test]
fn a_session_end_is_in_the_exit_code() {
    for (source, code) in [
        (Source::Bench, ExitCode::Unconfirmed),
        (Source::Simulated, ExitCode::Errored),
    ] {
        let run = |last: EventBody| {
            let EventBody::Header(mut header) = header_of(source) else {
                panic!("a header");
            };
            header.record = RECORD_VERSION;
            let mut bodies = vec![EventBody::Header(header)];
            bodies.extend(in_test(vec![
                started(in_body(1, 1), "r1"),
                judged(in_body(1, 2), Verdict::Pass),
                last,
            ]));
            bodies.push(EventBody::Tail);
            let run = fold(&numbered_as(source, bodies)).unwrap_or_else(|e| panic!("{e:?}"));
            assert_eq!(run.tests[0].verdict, Verdict::Pass);
            exit_code(&run)
        };
        assert_eq!(run(stopped(in_body(1, 3), "r1")), ExitCode::Clean);
        assert_eq!(run(ended("r1", SessionWord::Finished)), code);
    }
}

/// Rule 2: a session's `start`, `update` or `stop` that did not end `done` folds as an action
/// that did not: an error of the body, a failed setup, a failed cleanup with the cause's kind. One
/// that ended `done` gives nothing. A stream's lines fold as before. Catches a refused update that
/// leaves its test passed, and a rule that reaches a stream's `stop`.
#[test]
fn a_session_call_that_did_not_end_done_folds_as_an_action() {
    let outcomes = [
        ResourceOutcome::Failed,
        ResourceOutcome::DeviceRejected,
        ResourceOutcome::AdapterRejected,
        ResourceOutcome::Unknown,
        ResourceOutcome::NotSent,
        ResourceOutcome::Refused,
    ];
    let line = |at: StepRef, op, outcome| {
        let mut part = of("r1", None);
        if outcome == ResourceOutcome::Refused {
            part.refusal = Some(RefusalError::EffectRefused {
                effect: EffectClass::Energize,
            });
        }
        EventBody::Resource(session(Some(at), op, outcome, part))
    };
    for op in [ResourceOp::Start, ResourceOp::Update, ResourceOp::Stop] {
        for outcome in outcomes {
            let of_body = folded(in_test(vec![line(in_body(1, 1), op, outcome)]));
            assert_eq!(of_body.tests[0].verdict, Verdict::Error, "{op:?}");
            let of_setup = folded(in_test(vec![line(in_setup(1, 1), op, outcome)]));
            assert!(of_setup.tests[0].setup_failed, "{op:?} {outcome:?}");
            let of_teardown = folded(in_test(vec![
                judged(in_body(1, 1), Verdict::Pass),
                line(in_teardown(1, 2), op, outcome),
            ]));
            let test = &of_teardown.tests[0];
            assert_eq!(test.verdict, Verdict::Pass);
            assert!(test.cleanup_failed);
            let kind = match outcome {
                ResourceOutcome::Refused => "effect_refused",
                other => other.as_str(),
            };
            assert_eq!(of_teardown.cleanup_failures[0].kind, kind);
        }
        let done = folded(in_test(vec![line(
            in_body(1, 1),
            op,
            ResourceOutcome::Done,
        )]));
        assert_eq!(done.tests[0].verdict, Verdict::NoVerdict);
    }
    let mut stream = session(
        Some(in_body(1, 1)),
        ResourceOp::Stop,
        ResourceOutcome::NotStarted,
        SessionPart::default(),
    );
    stream.session = None;
    let run = folded(in_test(vec![EventBody::Resource(stream)]));
    assert_eq!(run.tests[0].verdict, Verdict::NoVerdict);
}

fn file_scope(scope: ScopeKind, part: ScopeSeg, line: u32) -> (EventBody, EventBody, StepRef) {
    let at = step(&file(), line, &[ScopeSeg::File, part]);
    let enter = EventBody::Enter(Enter {
        step: at.clone(),
        scope,
        title: None,
        at: Nanos(0),
        clock: ClockName::Virtual,
        iter: None,
    });
    let leave = EventBody::Leave(Leave {
        step: at.clone(),
        scope,
        flow: Flow::RanToEnd,
        at: Nanos(0),
        clock: ClockName::Virtual,
        reason: None,
    });
    (enter, leave, at)
}

/// Rule 3: a session that ended `failed` or `unknown` by itself warns the open test, the open file
/// scope, or outside both the file whose scope started it, and turns no verdict; one that
/// `finished` warns nobody. Outside every scope and file it warns the run. Catches a warning lost
/// between tests or where a file's teardown joins its setup, and a session's end that fails a test.
#[test]
fn a_session_that_ended_by_itself_warns_where_it_ended() {
    let (enter_setup, leave_setup, in_file) = file_scope(ScopeKind::FileSetup, ScopeSeg::Setup, 2);
    let (enter_teardown, leave_teardown, _) =
        file_scope(ScopeKind::FileTeardown, ScopeSeg::Teardown, 90);
    let mut lines = vec![
        ended("r7", SessionWord::Unknown),
        enter_setup,
        started(in_file.clone(), "r1"),
        started(in_file.clone(), "r2"),
        leave_setup,
    ];
    lines.extend(in_test(vec![
        started(in_body(1, 1), "r3"),
        judged(in_body(1, 2), Verdict::Pass),
        ended("r3", SessionWord::Failed),
        ended("r3", SessionWord::Finished),
    ]));
    lines.extend([
        ended("r1", SessionWord::Unknown),
        enter_teardown,
        ended("r2", SessionWord::Failed),
        leave_teardown,
    ]);
    let run = folded(lines);
    let ids = |warnings: &[hbs_record::version7::SessionEndWarning]| -> Vec<(String, SessionWord)> {
        warnings
            .iter()
            .map(|warning| (warning.session_id.clone(), warning.state))
            .collect()
    };
    let pair = |id: &str, state| (id.to_owned(), state);
    assert_eq!(
        ids(&run.tests[0].session_ends),
        [pair("r3", SessionWord::Failed)]
    );
    assert_eq!(run.tests[0].verdict, Verdict::Pass);
    assert_eq!(
        ids(&run.files[0].session_ends),
        [
            pair("r1", SessionWord::Unknown),
            pair("r2", SessionWord::Failed)
        ]
    );
    assert!(!run.files[0].cleanup_failed);
    assert_eq!(
        ids(&run.session_warnings),
        [pair("r7", SessionWord::Unknown)]
    );
}

/// Rule 1: an `ended` line stands anywhere and has no step. Catches one read as a line of a step.
#[test]
fn an_ended_line_has_no_step() {
    let EventBody::Resource(mut line) = ended("r1", SessionWord::Finished) else {
        panic!("a resource line");
    };
    line.step = Some(in_body(1, 1));
    assert_eq!(
        fold(&record(in_test(vec![EventBody::Resource(line)]))),
        Err(FoldError::Misplaced { n: 2 })
    );
    let outside = EventBody::Resource(session(
        Some(in_body(1, 1)),
        ResourceOp::Update,
        ResourceOutcome::Done,
        of("r1", Some(SessionWord::Running)),
    ));
    assert_eq!(
        fold(&record(vec![outside])),
        Err(FoldError::Misplaced { n: 1 })
    );
}

/// Rule 4: an `artifact` line gives no verdict, whatever its outcome, and is kept as recorded by
/// the test or the file scope it stands in, or by the run; with a step it has its step's place.
/// Catches an artifact that fails its test, an outcome left out, and a line kept twice.
#[test]
fn artifacts_are_kept_where_they_stand() {
    let (enter_setup, leave_setup, in_file) = file_scope(ScopeKind::FileSetup, ScopeSeg::Setup, 2);
    let mut lines = vec![
        enter_setup,
        artifact(Some(in_file), false, "cmd1", ArtifactOutcome::Saved),
        leave_setup,
    ];
    let of_test: Vec<EventBody> = ArtifactOutcome::ALL
        .into_iter()
        .map(|outcome| artifact(Some(in_body(1, 1)), false, "c1", outcome))
        .collect();
    let mut body = vec![judged(in_body(1, 1), Verdict::Pass)];
    body.extend(of_test.clone());
    body.push(artifact(None, true, "c2", ArtifactOutcome::Missing));
    lines.extend(in_test(body));
    lines.push(artifact(None, true, "c3", ArtifactOutcome::Incomplete));
    let run = folded(lines);
    let calls = |kept: &[ArtifactEvent]| -> Vec<(String, ArtifactOutcome)> {
        kept.iter().map(|a| (a.call.clone(), a.outcome)).collect()
    };
    assert_eq!(
        calls(&run.files[0].artifacts),
        [("cmd1".to_owned(), ArtifactOutcome::Saved)]
    );
    let mut expected: Vec<(String, ArtifactOutcome)> = ArtifactOutcome::ALL
        .into_iter()
        .map(|outcome| ("c1".to_owned(), outcome))
        .collect();
    expected.push(("c2".to_owned(), ArtifactOutcome::Missing));
    assert_eq!(calls(&run.tests[0].artifacts), expected);
    assert_eq!(
        calls(&run.artifacts),
        [("c3".to_owned(), ArtifactOutcome::Incomplete)]
    );
    assert_eq!(run.tests[0].verdict, Verdict::Pass);
    assert_eq!(exit_code(&run), ExitCode::Clean);
    assert!(run.attachments.is_empty());
    let outside = artifact(Some(in_body(1, 1)), false, "c1", ArtifactOutcome::Saved);
    assert_eq!(
        fold(&record(vec![outside])),
        Err(FoldError::Misplaced { n: 1 })
    );
}

/// The engine releases what a file's or a run suite's setup held after the last test, outside every
/// open scope, at the setup's step: the artifacts of that release stand right after it and are the
/// scope's (rule 4). At another step they have no place there. Catches a record that does not fold
/// because a release made an artifact, and an artifact kept by the run instead of its scope.
#[test]
fn the_artifacts_of_a_release_outside_every_scope_are_the_scope_s() {
    for (root, kind) in [
        (ScopeSeg::File, ScopeKind::FileSetup),
        (ScopeSeg::Suite, ScopeKind::SuiteSetup),
    ] {
        let at = step(&file(), 2, &[root, ScopeSeg::Setup]);
        let EventBody::Header(mut header) = header_version(RECORD_VERSION) else {
            panic!("a header");
        };
        header.suite = Some(hbs_record::version5::SuiteHeader {
            name: name("nightly"),
            input: digest('9'),
            stop_on: Vec::new(),
        });
        let EventBody::Action(mut release) = act(
            at.clone(),
            hbs_record::ActionOutcome::Issued(LineOutcome::Done),
        ) else {
            panic!("an action");
        };
        release.engine_release = true;
        let folded = |made: StepRef| {
            let mut bodies = vec![
                EventBody::Header(header.clone()),
                EventBody::Enter(Enter {
                    step: at.clone(),
                    scope: kind,
                    title: None,
                    at: Nanos(0),
                    clock: ClockName::Virtual,
                    iter: None,
                }),
                EventBody::Leave(Leave {
                    step: at.clone(),
                    scope: kind,
                    flow: Flow::RanToEnd,
                    at: Nanos(0),
                    clock: ClockName::Virtual,
                    reason: None,
                }),
            ];
            bodies.extend(in_test(vec![judged(in_body(1, 1), Verdict::Pass)]));
            bodies.extend([
                EventBody::Action(release.clone()),
                artifact(Some(made.clone()), false, "c1", ArtifactOutcome::Saved),
                artifact(Some(made), false, "c1", ArtifactOutcome::NotProduced),
                EventBody::Tail,
            ]);
            fold(&numbered(bodies))
        };
        let run = folded(at.clone()).unwrap_or_else(|error| panic!("{root:?}: {error:?}"));
        let scope = run.suite_scope.as_ref().or(run.files.first());
        let kept: Vec<ArtifactOutcome> = scope
            .map(|scope| scope.artifacts.iter().map(|a| a.outcome).collect())
            .unwrap_or_default();
        assert_eq!(
            kept,
            [ArtifactOutcome::Saved, ArtifactOutcome::NotProduced],
            "{root:?}"
        );
        assert!(run.artifacts.is_empty() && run.tests[0].artifacts.is_empty());
        assert_eq!(folded(in_body(1, 1)), Err(FoldError::Misplaced { n: 7 }));
    }
}

/// An `attach` of a session makes its saved artifacts attachments of the result, those recorded
/// after it too, and only its own: not another session's of the same handle name, nor one that
/// was not saved. Catches an attach that attaches nothing, one that names a file that is not
/// there, and one that takes the artifacts of the handle's earlier session.
#[test]
fn an_attached_session_gives_its_saved_artifacts() {
    let attach = |id: &str| {
        EventBody::Resource(session(
            Some(in_body(1, 9)),
            ResourceOp::Attach,
            ResourceOutcome::Done,
            of(id, None),
        ))
    };
    let of_call = |call: &str, outcome| artifact(Some(in_body(1, 5)), true, call, outcome);
    let run = folded(in_test(vec![
        started(in_body(1, 1), "r1"),
        stopped(in_body(1, 2), "r1"),
        of_call("c1", ArtifactOutcome::Saved),
        started(in_body(1, 3), "r2"),
        stopped(in_body(1, 4), "r2"),
        of_call("c3", ArtifactOutcome::Saved),
        of_call("c3", ArtifactOutcome::Mismatch),
        attach("r2"),
        of_call("c4", ArtifactOutcome::Saved),
    ]));
    assert_eq!(
        run.attachments,
        ["artifacts/c3/trace", "artifacts/c4/trace"]
    );
}

/// Rule 5: the result carries the header's `secrets` as recorded. Catches a result that drops it.
#[test]
fn the_result_carries_the_header_s_secrets() {
    let secrets = SecretsHeader {
        store: SecretStore::NotRead,
        names: vec![name("diag_key")],
    };
    let EventBody::Header(mut header) = header_version(RECORD_VERSION) else {
        panic!("a header");
    };
    header.secrets = Some(secrets.clone());
    let run = fold(&numbered(vec![EventBody::Header(header), EventBody::Tail])).unwrap();
    assert_eq!(run.secrets, Some(secrets));
    assert_eq!(folded(Vec::new()).secrets, None);
}

/// The records of version 1 to 6 have no place for anything of version 7: its lines, its members,
/// its spellings and its markers are `Misplaced` where they stand, and fold in version 7. Catches
/// a member of version 7 taken in an older record, and one refused in its own.
#[test]
fn nothing_of_version_7_stands_in_an_earlier_record() {
    let marker = || LineValue::Secret(SecretMarker::Stored(name("diag_key")));
    let basis = Basis {
        samples: 2,
        lost: 0,
        from: Nanos(0),
        to: Nanos(5),
        clock: ClockName::Virtual,
    };
    let read_with = |change: &dyn Fn(&mut hbs_record::ReadEvent)| {
        let EventBody::Read(mut line) = read(in_body(1, 1), ReadCause::Line, LineOutcome::Done)
        else {
            panic!("a read line");
        };
        change(&mut line);
        EventBody::Read(line)
    };
    let judged_with = |change: &dyn Fn(&mut hbs_record::VerdictEvent)| {
        let EventBody::Verdict(mut line) = judged(in_body(1, 1), Verdict::Pass) else {
            panic!("a verdict line");
        };
        change(&mut line);
        EventBody::Verdict(line)
    };
    let mut secret_argument = act(
        in_body(1, 1),
        hbs_record::ActionOutcome::Issued(LineOutcome::Done),
    );
    if let EventBody::Action(line) = &mut secret_argument {
        line.args.push((name("key"), marker()));
    }
    let unfit = act(
        in_body(1, 1),
        hbs_record::ActionOutcome::Refused(RefusalError::ArgUnfit(vec![hbs_record::UnfitArg {
            from: "arg:key".to_owned(),
            got: marker(),
        }])),
    );
    let EventBody::Safe(mut safed) = safe(LineOutcome::Done) else {
        panic!("a safe line");
    };
    safed.sessions.push(SafeSessionLine {
        session_id: "r1".to_owned(),
        commanded: Some(true),
        state: SessionWord::Stopped,
        reason: None,
    });
    let mut bare_update = session(
        Some(in_body(1, 1)),
        ResourceOp::Update,
        ResourceOutcome::NotStarted,
        SessionPart::default(),
    );
    bare_update.session = None;
    let bodies = vec![
        started(in_body(1, 1), "r1"),
        ended("r1", SessionWord::Finished),
        EventBody::Resource(bare_update),
        artifact(None, false, "c1", ArtifactOutcome::NotProduced),
        read_with(&|line| line.handle = Some(name("hb"))),
        read_with(&|line| line.basis = Some(basis)),
        read_with(&|line| line.args.push((name("key"), marker()))),
        judged_with(&|line| line.basis = Some(basis)),
        judged_with(&|line| line.value = Some(marker())),
        judged_with(&|line| line.verdict = Verdict::Inconclusive(InconclusiveReason::SamplesLost)),
        EventBody::Safe(safed),
        secret_argument,
        unfit,
    ];
    let of = |version: u32, body: &EventBody| {
        let mut all = vec![header_version(version)];
        all.extend(in_test(vec![body.clone()]));
        all.push(EventBody::Tail);
        fold(&numbered(all))
    };
    for body in &bodies {
        for version in 1..RECORD_VERSION {
            assert_eq!(
                of(version, body),
                Err(FoldError::Misplaced { n: 2 }),
                "{body:?}"
            );
        }
        assert!(of(RECORD_VERSION, body).is_ok(), "{body:?}");
    }

    let headers: [&dyn Fn(&mut hbs_record::Header); 2] = [
        &|header| {
            header.secrets = Some(SecretsHeader {
                store: SecretStore::Read,
                names: vec![name("diag_key")],
            });
        },
        &|header| {
            header.inputs.push(InputRef {
                kind: InputKind::Table,
                path: "profiles/ramp.csv".to_owned(),
                input: digest('3'),
            });
        },
    ];
    for version in 1..=RECORD_VERSION {
        let expected = |at: u64| match version {
            RECORD_VERSION => None,
            _ => Some(FoldError::Misplaced { n: at }),
        };
        for change in headers {
            let EventBody::Header(mut header) = header_version(version) else {
                panic!("a header");
            };
            change(&mut header);
            let events = numbered(vec![EventBody::Header(header), EventBody::Tail]);
            assert_eq!(fold(&events).err(), expected(0), "{version}");
        }
        for at in [0, 1] {
            let mut events = numbered(vec![header_version(version), enter(1)]);
            events[at].redacted = Some(1);
            assert_eq!(fold(&events).err(), expected(at as u64), "{version}");
        }
    }
}
