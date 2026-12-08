//! Hand values for the run panel and results. The record fixtures themselves are hand-authored.
use super::*;
use hbs_engine_client::ProtocolFault;
use hbs_record::{EventBody, fixtures as r};
use hbs_schema::ScopeSeg;
use hbs_schema::fixtures::{digest, step};

pub const INCOMPLETE_RECORD: &str = include_str!("incomplete.run.jsonl");
/// A hand record (package UXR-TEST) of the test file `tests/boot.hbt` with six tests, one of
/// each verdict a rerun of the failed tests sorts: [`MIXED_TITLES`] in order are `통과`, `실패`,
/// `판정 불가(표본 없음)`, `오류`, `중단(정지)` and the unrun `미평가(정지)`. Its DUT profile is
/// `duts/ecu_a.dut.toml` and its target the simulation; every path is from the project root.
/// The test file's digest is [`MIXED_FILE_DIGEST`], which a test replaces with the digest of
/// the file it writes.
pub const MIXED_RECORD: &str = include_str!("mixed.run.jsonl");
/// The digest of the test file [`MIXED_RECORD`] names, a hand value.
pub const MIXED_FILE_DIGEST: &str =
    "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
/// The titles of the tests of [`MIXED_RECORD`], in record order.
pub const MIXED_TITLES: [&str; 6] = ["Passes", "Fails", "Undecided", "Errs", "Stopped", "Unrun"];
pub const MISMATCH_ATTACHMENT: &str = include_str!("mismatch.trace.jsonl");
/// A hand record of version 2 (judgment D-1) of a run a person stopped: the first stop cut the
/// body of test 1 at line 12 (`Power on`, `중단(정지)`), its teardown had a node error at line 15
/// (`teardown_expired`), a second stop came where no test stood, and test 2 (`Output is off`,
/// line 20) did not run (`미평가(정지)`). The test file is `tests/two.hbt`; the run is `00000001`
/// started `20260101T000000Z`, so its folder is `20260101T000000Z-00000001`.
pub const STOPPED_RECORD: &str = include_str!("stopped.run.jsonl");
/// A hand record of version 2 of a run whose two stops both came while the body of test 1
/// stood at line 12: the test is `중단(두 번째 정지)` and test 2 did not run. Its folder is
/// `20260101T000000Z-00000002`.
pub const SECOND_STOP_RECORD: &str = include_str!("second-stop.run.jsonl");

/// A hand record of version 2 whose export is the hand references of FX-STOP,
/// `fixtures/s7/stop/first-stop.csv` and `first-stop.xml` (FX-RES, the screen's export): the
/// first stop cut `Power on draws nominal current` (line 3 of `fixtures/s7/stop/two.hbt`) before
/// any verdict line, and `Output is off between tests` (line 14) did not run. The test file's
/// path is absolute, so the export names it by its digest. The run is `00000001` started
/// `20260101T000000Z`.
pub const FIRST_STOP_RECORD: &str = include_str!("first-stop.run.jsonl");
/// The test file of [`FIRST_STOP_RECORD`], and the name of its copy in the record folder's
/// `inputs` (the hex digits of its digest).
pub const FIRST_STOP_INPUT: &[u8] = include_bytes!("../../../../fixtures/s7/stop/two.hbt");
pub const FIRST_STOP_INPUT_NAME: &str =
    "51c3ecdd2fe2ca552b6ebd23b6eb034f82830b66e175d4368aefea8517b858d0";

/// A hand record of version 2 for the screens' words of every end and every `let` source
/// (FX-UI2e). It is no run an engine writes: one run has one end. It puts the ends side by side
/// so that both screens show each one's words at once, and the fold takes it. Test 1 (`Power
/// on`, line 10 of `tests/two.hbt`) holds the `let` of a reading (`v = main.voltage`, line 11),
/// of a code command's output (`s`, `demo.spin_sample@1` output `speed`, line 12), of a copied
/// name with its origin (`w = $s`, line 13) and of one without (`l = $level`, a loop variable,
/// line 14); a passing line (15), a person's stop (16) and the line it cut,
/// `not_evaluated(stopped)` (17). Then a lost control side, a lost port and one `not_run` line
/// for each reason of `hbs_cli.md` 7.6 in its table's order: `Test 2` (`stopped`) to `Test 11`
/// (`run_error`), lines 20 to 29. The run is `00000004`.
pub const ENDS_RECORD: &str = include_str!("ends.run.jsonl");
/// A hand record of version 5 of computed values (package CALC-G, ADR 0059): test 1 (`Computed
/// values`, line 3 of `tests/calc.hbt`) holds the `let` of a reading (`v`, line 4), of a
/// computed value from a measured input (`dv`, `calc.abs_diff@1`, line 5) and the passing line
/// on it (6), of a computed value from two origins, setpoint readback then measured in the
/// record's order (`p`, `calc.power@1`, line 7), of one from plan values only (`r`,
/// `calc.ratio@1`, an empty list, line 8), a copy of `p` (`q`, line 9), and two lines
/// indeterminate for weak evidence: one whose input was the 「unknown」 word of its field
/// (`state`, `weak: not_known`, line 10) and one from a commanded unconfirmed input beside a
/// measured one (line 11). The run is `00000007`.
pub const COMPUTED_RECORD: &str = include_str!("computed.run.jsonl");
/// A hand record of version 2 of FX-ENG4's port-lost run, whose export is that package's hand
/// references `fixtures/s7/ends/port-lost.csv` and `port-lost.xml`: `fixtures/s7/stop/two.hbt`
/// on `board_a`, the port lost while `main.on` (line 6) was outstanding, the first test an error,
/// `Output is off between tests` (line 14) unrun for the lost port, the end state unknown. The
/// test file is [`FIRST_STOP_INPUT`] at an absolute path, so the export names it by its digest.
/// The run is `00000001`.
pub const PORT_LOST_RECORD: &str = include_str!("port-lost.run.jsonl");
/// A hand record of version 2 of a simulation run preflight refused (FX-DOC1 6e): the profile
/// `board_a` names no simulation model (`dut-model-missing`, the header has no `sim_model`), the
/// role `main` cannot be simulated (`cannot-simulate`) and the image `app` is missing
/// (`image-missing`, a kind ux 3 has no word for). The run is `00000005`.
pub const PREFLIGHT_REFUSED_RECORD: &str = include_str!("preflight-refused.run.jsonl");

/// FX-END's hand reference of record version 3, `fixtures/s7/ends/make-safe.run.jsonl`: a "make
/// safe" cut the only test (`Output switches without a check`, `tests/no_verdict.hbt`) at line 7
/// of its body, with its own `run_end` line (`safety_requested`); the test is
/// `중단(안전 상태로)`. The run is `00000001` started `20260101T000000Z`.
pub const MAKE_SAFE_RECORD: &str = include_str!("../../../../fixtures/s7/ends/make-safe.run.jsonl");
/// A hand record of version 3 of an end that came after the run's first end (FX-UI3, the screens'
/// part of FX-ENG5's later end; the fold of this build takes it): a person's stop cut the body of
/// test 1 at line 12 (`Power on`, `중단(정지)`) and the line it cut (13), then a "make safe" came
/// in its teardown at line 15 and skipped the rest of it (`run_end` `safety_requested`: a failed
/// cleanup of that spelling), and test 2 (`Output is off`, line 20) did not run. The test file is
/// `tests/two.hbt`; the run is `00000006`.
pub const LATER_END_RECORD: &str = include_str!("later-end.run.jsonl");
/// FX-ENG5's hand reference of record version 3, `fixtures/s7/ends/cut-lines.run.jsonl`
/// (FX-CLEAN): a "make safe" came at line 11 of the body of the only test (`Power on draws
/// nominal current`, `tests/pass.hbt`; `중단(안전 상태로)`) and cut the judging line 12 it left
/// (`not_evaluated(safety_requested)`, `미평가(안전 상태로)`). The run is `00000001` started
/// `20260101T000000Z`.
pub const CUT_LINES_RECORD: &str = include_str!("../../../../fixtures/s7/ends/cut-lines.run.jsonl");
/// FX-ENG5's hand reference of record version 3, `fixtures/s7/ends/stop-then-make-safe.run.jsonl`
/// (FX-CLEAN): a person's stop at line 11 of the body of the only test (`Power on draws nominal
/// current`; `중단(정지)`) cut the judging line 12 (`not_evaluated(stopped)`, `미평가(정지)`),
/// and a "make safe" came after it in the teardown at line 14 (a later end). The run is
/// `00000001` started `20260101T000000Z`.
pub const STOP_THEN_MAKE_SAFE_RECORD: &str =
    include_str!("../../../../fixtures/s7/ends/stop-then-make-safe.run.jsonl");

/// FX-MEAS's hand record of version 3, `fixtures/s9/measurements/rails.run.jsonl`, for the
/// screens' line export (FX-MEAS2): `rails.hbt` on `board_a`, a judging line of the file's
/// setup, a measurement, bounds through the rail a role feeds, a failed range and the line it
/// left unrun. Its line report is [`rails_lines`]. The run is `00000001`.
pub const RAILS_RECORD: &str = include_str!("../../../../fixtures/s9/measurements/rails.run.jsonl");
/// The test file of [`RAILS_RECORD`], and the name of its copy in the record folder's `inputs`.
pub const RAILS_INPUT: &[u8] = include_bytes!("../../../../fixtures/s9/measurements/rails.hbt");
pub const RAILS_INPUT_NAME: &str =
    "e2f088cbd2776c5e3929951ea3876f1b7d37fe6f42d5a4b60690e20ec0d1bb26";
/// The line report of [`RAILS_RECORD`], the bytes of `hbs export --format csv-lines` for it: the
/// hand report of line report version 1 (`hbs_record::fixtures::LINES_RAILS`) as version 2
/// writes it (SLOT-N2: its lines have no note).
pub fn rails_lines() -> String {
    r::line_export_v2_of_v1(r::LINES_RAILS, &[])
}

/// A hand report of export version 2 as version 3 writes it (SLOT-N2), for the tests of the
/// screens whose crates read no record fixture themselves.
pub fn export_v3_of_v2(v2: &str) -> String {
    r::export_v3_of_v2(v2)
}

/// The record in `folder` read as `Runs::open_record` reads it, on this thread.
pub fn read_record(folder: &Path) -> Result<Arc<RunResults>, ResultsError> {
    crate::load::record(folder)
}

/// Present a hand-authored snapshot through the same entity event as a live run.
pub fn publish(runs: &mut Runs, snapshot: RunsSnapshot, cx: &mut Context<Runs>) {
    runs.snapshot = Arc::new(snapshot);
    cx.emit(RunsEvent::Changed(runs.snapshot()));
}

pub fn request() -> RunRequest {
    let file = RunInputFile {
        path: Path::new("C:/example/tests/example.hbt").into(),
        digest: digest('a'),
    };
    let profile = RunInputFile {
        path: Path::new("C:/example/duts/example.dut.toml").into(),
        digest: digest('b'),
    };
    RunRequest {
        target: RunTarget::Simulated,
        file: file.clone(),
        scope: RunScope::File,
        profile_chain: Arc::from([profile.clone()]),
        inputs: Arc::from([file, profile]),
        input_digest: digest('c'),
        out: Path::new("C:/example/records").into(),
    }
}

/// The hand-authored event values supply the original verdict fields and source.
/// The expected aggregation comes separately from the hand-authored result.
pub fn pass_results() -> RunResults {
    let mut events = r::events_pass().into_iter();
    let header = match events.next().map(|e| e.body) {
        Some(EventBody::Header(h)) => h,
        _ => panic!("pass reference has no header"),
    };
    let ends = events
        .clone()
        .filter_map(|e| match e.body {
            EventBody::EndState(channel) => Some(RecordedEndState {
                number: e.n,
                source: e.source,
                channel,
            }),
            _ => None,
        })
        .collect::<Vec<_>>();
    let verdicts = events
        .filter_map(|e| match e.body {
            EventBody::Verdict(judgement) => Some(RecordedVerdict {
                number: e.n,
                source: e.source,
                judgement,
                answer: None,
            }),
            _ => None,
        })
        .collect::<Vec<_>>();
    RunResults::new(
        Arc::new(header),
        Arc::new(r::result_pass()),
        RecordedDetails {
            refusal: None,
            verdicts: verdicts.into(),
            end_states: ends.into(),
            problems: Arc::from([]),
        },
        Arc::from([]),
        Arc::from([]),
    )
}
/// The hand pass record ([`pass_results`]) with hand slot facts of record version 6 (ADR 0067,
/// package SLOT-G): its test's slot at line 4 overran by 2 ms (its lines,
/// `TestResult::slot_overruns`), its file scope's slot at line 2 overran by 1.5 ms (the next
/// slot's preparation, `FileResult::slot_overruns`), and its first verdict line is the second
/// event of an ordered expectation (`ordinal` 2) whose end read asked 2 ms after E (`read_late`).
/// The verdicts are the pass record's: an overrun is a warning, never a verdict. The screens'
/// tests of the slot words read it; nothing folds it again.
pub fn slot_overran_results() -> RunResults {
    use hbs_record::version6::{Overrun, OverrunCause};
    let pass = pass_results();
    let mut folded = pass.result().clone();
    let mut verdicts = pass.verdicts().to_vec();
    let Some(test) = folded.tests.first_mut() else {
        panic!("the pass record has a test")
    };
    let mut slot = test.step.clone();
    slot.line = 4;
    test.slot_overruns.push((
        slot.clone(),
        Overrun {
            by: 2_000_000,
            cause: OverrunCause::Lines,
            step: None,
        },
    ));
    slot.line = 2;
    folded.files.push(hbs_record::FileResult {
        input: test.step.input.clone(),
        setup_failed: false,
        cleanup_failed: false,
        engine_released: false,
        slot_overruns: vec![(
            slot,
            Overrun {
                by: 1_500_000,
                cause: OverrunCause::Prepare,
                step: None,
            },
        )],
        setup: None,
        teardown: None,
        session_ends: Vec::new(),
        artifacts: Vec::new(),
    });
    let Some(first) = verdicts.first_mut() else {
        panic!("the pass record has a verdict line")
    };
    first.judgement.ordinal = Some(2);
    first.judgement.read_late = Some(2_000_000);
    RunResults::new(
        Arc::new(pass.header().clone()),
        Arc::new(folded),
        RecordedDetails {
            refusal: None,
            verdicts: verdicts.into(),
            end_states: pass.end_states().to_vec().into(),
            problems: Arc::from([]),
        },
        Arc::from([]),
        Arc::from([]),
    )
}
/// `results` as a read of its record from the run folder place of the project `root` gives it
/// (FX-MRG2): [`RunResults::project_root`] is `root`. Nothing on disk is looked at.
pub fn in_project(mut results: RunResults, root: &Path) -> RunResults {
    results.project = Some(root.into());
    results
}
fn snapshot(
    phase: Phase,
    frames: Vec<Frame>,
    folder: Option<&Path>,
    outcome: Option<RunOutcome>,
) -> RunsSnapshot {
    from_view(view(phase, frames, folder, outcome))
}

fn view(
    phase: Phase,
    frames: Vec<Frame>,
    folder: Option<&Path>,
    outcome: Option<RunOutcome>,
) -> RunView {
    RunView {
        debug: None,
        debug_received: None,
        id: RunId(1),
        generation: 1,
        // A run with a folder started: the engine named it (the hand folders end in `example`).
        engine_run: folder.map(|_| Arc::from("example")),
        // The station's monitors the hand screens publish carry no number (0): any is the run's.
        monitor_from: 0,
        request: Arc::new(request()),
        choices: Arc::default(),
        in_series: false,
        phase,
        stops: AcceptedStops::None,
        stop_pending: false,
        frames: frames.into(),
        folder: folder.map(Arc::from),
        outcome: outcome.map(Arc::new),
        person: None,
        person_end: None,
    }
}

fn from_view(view: RunView) -> RunsSnapshot {
    RunsSnapshot {
        last: Some(view.request.clone()),
        last_choices: view.choices.clone(),
        current: Some(Arc::new(view)),
        series: None,
        history: HistoryState::NotRead,
    }
}

/// FX-START: a series of DUT profiles of the hand runs `ended` (each with its profile as the
/// leaf of its request's chain), of which the ones in `ended` ended, with `stopped` as its
/// stop, as the run panel shows it after the series' last run.
pub fn series(
    profiles: &[&str],
    ended: Vec<RunView>,
    stopped: Option<hbs_schema::language::LocalizedText>,
) -> RunsSnapshot {
    let ended: Vec<Arc<RunView>> = ended.into_iter().map(Arc::new).collect();
    let mut snapshot = match ended.last() {
        Some(last) => from_view((**last).clone()),
        None => starting(),
    };
    snapshot.series = Some(Arc::new(crate::RunSeries {
        profiles: profiles.iter().map(|p| Arc::from(Path::new(p))).collect(),
        ended: ended.into(),
        stopped,
    }));
    snapshot
}

/// FX-START: an ended run of the profile `profile` with the exit code `code` (design 7: 0 to 4),
/// as a series holds it (no record read: the outcome's results are `NoRecord`). A run without a
/// code ended with its outcome unknown.
pub fn ended_run(profile: &str, code: Option<u8>) -> RunView {
    let exit = code.map(|code| match code {
        0 => ExitCode::Clean,
        1 => ExitCode::Failed,
        2 => ExitCode::Errored,
        3 => ExitCode::NothingRan,
        _ => ExitCode::Unconfirmed,
    });
    let cause = match exit {
        Some(_) => EndCause::Finished,
        None => EndCause::OutcomeUnknown(hbs_engine_client::EngineEnd::Unknown),
    };
    let mut view = view(Phase::Ended, vec![], None, None);
    let request = Arc::make_mut(&mut view.request);
    let mut chain = request.profile_chain.to_vec();
    if let Some(leaf) = chain.first_mut() {
        leaf.path = Arc::from(Path::new(profile));
    }
    request.profile_chain = chain.into();
    view.in_series = true;
    view.outcome = Some(Arc::new(RunOutcome {
        cause,
        exit,
        results: Err(ResultsError::NoRecord),
    }));
    view
}

/// FX-START: a run under way of no series, as one started after a series ended or stopped.
pub fn run_of_no_series() -> RunView {
    let mut view = running_view();
    view.id = RunId(99);
    view
}

pub fn starting() -> RunsSnapshot {
    snapshot(Phase::Starting, vec![], None, None)
}

pub fn running() -> RunsSnapshot {
    from_view(running_view())
}
fn running_view() -> RunView {
    view(
        Phase::Running,
        running_frames(8),
        Some(Path::new("C:/example/records/20260101T000000Z-example")),
        None,
    )
}
fn running_frames(leaf_line: u32) -> Vec<Frame> {
    let input = digest('a');
    let mut scopes = vec![ScopeSeg::File, ScopeSeg::Test(1)];
    let mut frames = vec![Frame {
        kind: Known::Known(FrameKind::Test),
        title: "Power".into(),
        step: step(&input, 3, &scopes),
        iteration: vec![],
    }];
    scopes.push(ScopeSeg::Call(6));
    frames.push(Frame {
        kind: Known::Known(FrameKind::Group),
        title: "group".into(),
        step: step(&input, 6, &scopes),
        iteration: vec![],
    });
    scopes.push(ScopeSeg::Step(1));
    frames.push(Frame {
        kind: Known::Known(FrameKind::Step),
        title: "step".into(),
        step: step(&input, leaf_line, &scopes),
        iteration: vec![],
    });
    frames
}
/// The engine accepted the person's first stop: the run goes through cleanup.
pub fn stop_requested() -> RunsSnapshot {
    stopping(AcceptedStops::Cleanup)
}
/// The engine accepted the second stop as well: the run skips cleanup.
pub fn second_stop_requested() -> RunsSnapshot {
    stopping(AcceptedStops::SkippingCleanup)
}
fn stopping(stops: AcceptedStops) -> RunsSnapshot {
    let mut view = running_view();
    view.phase = Phase::StopRequested;
    view.stops = stops;
    from_view(view)
}
pub fn ended() -> RunsSnapshot {
    snapshot(
        Phase::Ended,
        vec![],
        Some(Path::new("C:/example/records/20260101T000000Z-example")),
        Some(RunOutcome {
            cause: EndCause::Finished,
            exit: Some(ExitCode::Clean),
            results: Ok(Arc::new(pass_results())),
        }),
    )
}
/// A run a person stopped and that ended with `results` read from its record folder `folder`.
/// A run that ended by itself with the record `results` read from `folder` (`EndCause::Finished`,
/// the exit code the fold gives).
pub fn finished(folder: &Path, results: Arc<RunResults>) -> RunsSnapshot {
    from_view(view(
        Phase::Ended,
        vec![],
        Some(folder),
        Some(RunOutcome {
            cause: EndCause::Finished,
            exit: Some(hbs_record::exit_code(results.result())),
            results: Ok(results),
        }),
    ))
}
pub fn stopped(folder: &Path, results: Arc<RunResults>) -> RunsSnapshot {
    let mut ended = view(
        Phase::Ended,
        vec![],
        Some(folder),
        Some(RunOutcome {
            cause: EndCause::Stopped,
            exit: Some(hbs_record::exit_code(results.result())),
            results: Ok(results),
        }),
    );
    ended.stops = AcceptedStops::Cleanup;
    from_view(ended)
}
pub fn outcome_unknown() -> RunsSnapshot {
    snapshot(
        Phase::Ended,
        vec![],
        None,
        Some(RunOutcome {
            cause: EndCause::OutcomeUnknown(EngineEnd::Protocol(ProtocolFault::Unexpected {
                raw: "unknown response".into(),
            })),
            exit: None,
            results: Err(ResultsError::NoRecord),
        }),
    )
}
/// Ended without a record, with three distinguishable observed causes.
pub fn unsuccessful_ends() -> [RunsSnapshot; 3] {
    use hbs_engine_client::{ClientError, RefusalData, Target};
    [
        EndCause::Refused(NotStarted {
            target: Known::Known(Target::Simulated),
            reason: RefusalData::Usage {
                detail: "선택이 없음".into(),
            },
            message: "엔진이 시작 요청을 거부함 · 선택이 없음".into(),
            words: None,
        }),
        EndCause::EngineEnded(EngineEnd::Unknown),
        EndCause::ClientError(Arc::new(ClientError::NotReady)),
    ]
    .map(|cause| {
        snapshot(
            Phase::Ended,
            vec![],
            None,
            Some(RunOutcome {
                cause,
                exit: None,
                results: Err(ResultsError::NoRecord),
            }),
        )
    })
}
pub fn history() -> RunsSnapshot {
    let mut result = ended();
    let missing: Arc<Path> = Path::new("C:/example/records/20260102T000000Z-example").into();
    result.history = HistoryState::Ready(Arc::from([
        RunEntry {
            owned_bytes: Err(hbs_schema::human_text!(
                "Record size unavailable",
                "기록 크기 없음"
            )),
            folder: Path::new("C:/example/records/20260101T000000Z-example").into(),
            started_utc: Some("20260101T000000Z".into()),
            target: Some(hbs_schema::Source::Simulated),
            refusal: None,
            source: Some(hbs_schema::Source::Simulated),
            header: Some(Arc::new(pass_results().header().clone())),
            verdicts: Some(HistoryVerdicts::from_result(pass_results().result())),
            tests: Arc::from([]),
            state: EntryState::Recorded {
                complete: true,
                exit: ExitCode::Clean,
            },
        },
        RunEntry {
            owned_bytes: Err(hbs_schema::human_text!(
                "Record size unavailable",
                "기록 크기 없음"
            )),
            folder: missing.clone(),
            started_utc: Some("20260102T000000Z".into()),
            target: None,
            refusal: None,
            source: None,
            header: None,
            verdicts: None,
            tests: Arc::from([]),
            state: EntryState::Unreadable(ResultsError::Read {
                path: missing,
                detail: hbs_schema::human_text!("Could not read record", "기록을 읽지 못함"),
            }),
        },
    ]));
    result
}

/// Independently hand-counted result of every stage-one and stage-two reference.
pub type ReferenceExpectation = (&'static str, fn() -> hbs_record::RunResult);
pub const REFERENCE_RESULTS: &[ReferenceExpectation] = &[
    ("s1/fail_current", r::result_fail_current),
    ("s1/fail_teardown", r::result_fail_teardown),
    ("s1/foreign_setpoint", r::result_foreign_setpoint),
    ("s1/limit_static", r::result_limit_static),
    ("s1/no_verdict", r::result_no_verdict),
    ("s1/nothing", r::result_nothing),
    ("s1/pass", r::result_pass),
    ("s1/peer_faults", r::result_peer_faults),
    ("s1/sim_lost", r::result_sim_lost),
    ("s2/a_fail_current", r::result_fail_current),
    ("s2/a_fail_teardown", r::result_fail_teardown),
    ("s2/a_foreign_setpoint", r::result_foreign_setpoint),
    ("s2/a_limit_static", r::result_limit_static),
    ("s2/a_no_verdict", r::result_no_verdict),
    ("s2/a_nothing", r::result_nothing),
    ("s2/a_pass", r::result_pass),
    ("s2/a_peer_faults", reissued_peer_faults),
    ("s2/a_sim_lost", r::result_sim_lost),
    ("s2/pair", r::result_pair),
    ("s2/s1_boot", r::result_s1_boot),
    ("s2/s2_flash", r::result_s2_flash),
    ("s2/s3_cycle", r::result_s3_cycle),
    ("s2/stream_faults", r::result_stream_faults),
    ("s2/suite", r::result_suite),
    ("demo/demo_fan", r::result_demo_fan),
    ("demo/demo_fan_limit", r::result_demo_fan_limit),
];
fn reissued_peer_faults() -> hbs_record::RunResult {
    let mut result = r::result_peer_faults();
    result.tests[0].engine_released = true;
    result
}

/// A progress frame can precede a later halt with a different leaf source location.
pub fn paused_debug(bench: bool) -> RunsSnapshot {
    let mut v = running_view();
    let req = Arc::make_mut(&mut v.request);
    req.target = if bench {
        RunTarget::Bench { session: 7 }
    } else {
        RunTarget::Simulated
    };
    let frames = running_frames(11);
    v.debug = Some(Arc::new(DebugChanged {
        run: "example".into(),
        token: 43,
        state: Known::Known(DebugState::AtBreakpoint),
        target: Known::Known(if bench {
            hbs_engine_client::Target::Bench
        } else {
            hbs_engine_client::Target::Simulated
        }),
        step: frames.last().map(|frame| frame.step.clone()),
        frames,
        at: Some((
            Known::Known(if bench {
                hbs_schema::ClockName::Engine
            } else {
                hbs_schema::ClockName::Virtual
            }),
            hbs_schema::Nanos(130),
        )),
        until: bench.then_some(hbs_schema::Nanos(2_000_000_130)),
        inspection: None,
    }));
    from_view(v)
}

/// A value in the record line's spelling, as a name's or a stopping verdict's value comes in an
/// inspection (UXR-W3J): the wire's own writer, for hand inspections of the views' tests.
pub fn spelled(value: &hbs_schema::Value) -> crate::ArgValue {
    hbs_engine_client::manual_argument(value)
        .unwrap_or_else(|error| panic!("{value:?} has no spelling: {error:?}"))
}
