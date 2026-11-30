//! The facts of the performed operations (3's "결과" column, 7) from typed inputs.

use std::num::{NonZeroU32, NonZeroU64};

use super::{all_lines, heads};
use hbs_record::started_by::{AgentApproval, AgentName, StartedBy, StartedByRecord};
use hbs_schema::Source;
use hbs_wire::WireError;
use hbs_wire::operate::{
    Approval, Arming, Basis, BenchFact, BenchStart, BenchState, Choice, DeviceFact, DiagnosticFact,
    DiagnosticScope, DiagnosticsFacts, DocumentState, EndState, Fact, Facts, Frame, Freshness,
    Halt, LookSetting, OPERATIONS, OperateError, Operation, PackFact, PackPlace, PacksFacts,
    PersonLineKind, PersonQuestion, PlanFacts, PreflightProblem, ProfileFact, RecordEntry,
    RecordFacts, RecordTest, RecordsFacts, RequestId, RunFacts, RunSelection, RunStarted,
    RunTargetChoice, SafeVia, SettingInput, Severity, SimulationStart, StateFacts, TestEntry,
    TestFile, TestFileTests, TestsFacts, Text, TimeLeft, Unreadable, VerdictCount, Word, Words,
    encode_outcome, performed,
};

pub(super) fn text(value: &str) -> Text {
    Text::new(value).unwrap_or_else(|| panic!("an empty text"))
}

pub(super) fn words(en: &str, ko: &str) -> Words {
    Words {
        en: en.to_owned(),
        ko: ko.to_owned(),
    }
}

fn spelled(spelling: &str, en: &str, ko: &str) -> Word {
    Word {
        spelling: Some(text(spelling)),
        words: words(en, ko),
    }
}

fn line(n: u32) -> NonZeroU32 {
    NonZeroU32::new(n).unwrap_or_else(|| panic!("line 0"))
}

fn id(text: &str) -> RequestId {
    RequestId(text.to_owned())
}

fn start(file: &str) -> Operation {
    Operation::StartSimulation(SimulationStart {
        file: file.to_owned(),
        test: None,
        tag: None,
        profile: None,
        debug: false,
    })
}

fn bench_start(file: &str) -> Operation {
    Operation::StartBenchRun(BenchStart {
        file: file.to_owned(),
        test: None,
        tag: None,
        debug: false,
    })
}

fn masked_start() -> RunStarted {
    RunStarted {
        engine_run: text("*"),
        record: Some(text("*")),
        debug: false,
    }
}

/// The `get_state` facts of `look.operate`, typed by hand.
fn look_state() -> StateFacts {
    StateFacts {
        project: Some(text("example")),
        documents: vec![DocumentState {
            path: text("welcome.hbt"),
            unsaved: false,
            saving: false,
            active: true,
        }],
        documents_outside: 0,
        dut: Choice::Chosen(text("board")),
        bench: Choice::NotChosen,
        target: Choice::Chosen(RunTargetChoice::Simulated),
        bench_state: BenchState {
            state: words("Disconnected", "연결 안 됨"),
            connected: false,
        },
        run_state: words("No active run", "진행 중인 실행 없음"),
        without_approval: false,
        turn: NonZeroU64::MIN,
    }
}

/// Every `performed` reply of the references is written from hand-typed facts: `get_state`
/// (`look`), the simulation starts (`allowed-simulation`, `without-approval`), the two bench
/// starts with their `arming` (`bench-arming`, `bench-armed`), `import_test`
/// (`import-proposal`), `new_project` (`new-project`), `save_document` (`kind-allowed`,
/// `withdrawn`) and `stop_run` (`without-approval`), and no other performed reply is left
/// unwritten. Catches any member of those facts in another order or spelling, `arming` or
/// `review` dropped, a `null` choice written as something else, and `debug` left out when it is
/// false.
#[test]
fn every_performed_reply_of_the_references_is_written_from_typed_facts() {
    let save = || Operation::SaveDocument {
        path: "welcome.hbt".to_owned(),
    };
    let saved = || Facts::SaveDocument {
        path: text("welcome.hbt"),
    };
    let cases: Vec<(&str, &str, u64, Operation, Approval, Facts)> = vec![
        (
            "look",
            "op:2",
            1,
            Operation::GetState,
            Approval::None,
            Facts::GetState(look_state()),
        ),
        (
            "allowed-simulation",
            "op:2",
            1,
            start("welcome.hbt"),
            Approval::Asked,
            Facts::StartSimulation(masked_start()),
        ),
        (
            "without-approval",
            "op:2",
            1,
            start("welcome.hbt"),
            Approval::WithoutApproval,
            Facts::StartSimulation(masked_start()),
        ),
        (
            "without-approval",
            "op:3",
            2,
            Operation::StopRun,
            Approval::None,
            Facts::StopRun,
        ),
        (
            "bench-arming",
            "op:3",
            2,
            bench_start("welcome.hbt"),
            Approval::Asked,
            Facts::StartBenchRun {
                started: masked_start(),
                arming: Arming::ArmedByPerson,
            },
        ),
        (
            "bench-armed",
            "op:2",
            1,
            bench_start("welcome.hbt"),
            Approval::WithoutApproval,
            Facts::StartBenchRun {
                started: masked_start(),
                arming: Arming::ConfirmedByPerson,
            },
        ),
        (
            "import-proposal",
            "op:2",
            1,
            Operation::ImportTest {
                source: "legacy/old.csv".to_owned(),
                target: "tests/old.hbt".to_owned(),
            },
            Approval::Asked,
            Facts::ImportTest {
                target: text("tests/old.hbt"),
            },
        ),
        (
            "new-project",
            "op:3",
            2,
            Operation::NewProject {
                folder: r"C:\EXAMPLE\projects".to_owned(),
                project: "bench_a".to_owned(),
                profile: "board_a".to_owned(),
            },
            Approval::Asked,
            Facts::NewProject {
                project: text("bench_a"),
                profile: text("board_a"),
            },
        ),
        (
            "kind-allowed",
            "op:2",
            1,
            save(),
            Approval::KindAllowed,
            saved(),
        ),
        (
            "kind-allowed",
            "op:3",
            2,
            save(),
            Approval::KindAllowed,
            saved(),
        ),
        ("withdrawn", "op:3", 2, save(), Approval::Asked, saved()),
    ];
    let mut written = Vec::new();
    for (case, request, card, operation, approval, facts) in cases {
        let outcome = performed(&operation, card, approval, &facts).unwrap();
        let line = encode_outcome(&id(request), &outcome).unwrap();
        assert!(
            heads(case, "p<").contains(&line.as_str()),
            "{case}: {line} is no reply of the reference"
        );
        written.push(line);
    }
    for reply in all_lines() {
        if reply.head == "p<" && reply.body.contains("\"outcome\":\"performed\"") {
            assert!(
                written.iter().any(|line| line == reply.body),
                "{}:{}: no typed facts wrote this reply",
                reply.case,
                reply.number
            );
        }
    }
}

/// The facts of every operation that has them, with every member filled, are the bytes of
/// 3's "결과" column in its order, written by hand. Catches a member of any of the thirty-four
/// in another order or under another name, a `null` written where the column has a value or
/// the other way round, a state word without its spelling, a page's `next_offset` or
/// `truncated` not written, and tags that are not known written as a list (package AIC-F).
#[test]
fn the_facts_of_every_operation_are_the_columns_members_in_order() {
    let pair = || words("Connected", "연결됨");
    let agent = StartedByRecord::Read(StartedBy::Agent {
        agent: AgentName::Claude,
        approval: AgentApproval::Asked,
    });
    let diagnostic = || DiagnosticFact {
        path: text("tests/a.hbt"),
        line: line(3),
        column: line(5),
        severity: Severity::Unresolved,
        kind: text("unknown_command"),
        excerpt: "psu.sett".to_owned(),
    };
    let diagnostic_text = r#"{"path":"tests/a.hbt","line":3,"column":5,"severity":"unresolved","kind":"unknown_command","excerpt":"psu.sett"}"#;
    let cases: Vec<(Facts, String)> = vec![
        (
            Facts::ListTests(TestsFacts {
                files: vec![
                    TestFile {
                        path: text("tests/a.hbt"),
                        basis: Basis::Document,
                        tests: TestFileTests::Read(vec![
                            TestEntry {
                                id: Some(text("T1")),
                                title: "Boot".to_owned(),
                                tags: Fact::Known(vec![text("smoke"), text("power")]),
                                line: line(4),
                            },
                            TestEntry {
                                id: None,
                                title: "Idle".to_owned(),
                                tags: Fact::Known(vec![]),
                                line: line(9),
                            },
                            TestEntry {
                                id: None,
                                title: "Broken".to_owned(),
                                tags: Fact::Unknown(words("Could not read tags", "태그를 읽지 못함")),
                                line: line(12),
                            },
                        ]),
                    },
                    TestFile {
                        path: text("tests/b.hbt"),
                        basis: Basis::Saved,
                        tests: TestFileTests::Unreadable(words("Not UTF-8", "UTF-8이 아님")),
                    },
                ],
            }),
            r#"{"files":[{"path":"tests/a.hbt","basis":"document","tests":[{"id":"T1","title":"Boot","tags":["smoke","power"],"line":4},{"id":null,"title":"Idle","tags":[],"line":9},{"id":null,"title":"Broken","tags":{"unknown":{"en":"Could not read tags","ko":"태그를 읽지 못함"}},"line":12}]},{"path":"tests/b.hbt","basis":"saved","tests":[],"unreadable":{"en":"Not UTF-8","ko":"UTF-8이 아님"}}],"truncated":false}"#.to_owned(),
        ),
        (
            Facts::GetDiagnostics(DiagnosticsFacts {
                scope: DiagnosticScope::Project,
                freshness: Freshness::Stale,
                diagnostics: vec![diagnostic()],
                not_run: vec![words("Plan", "계획")],
            }),
            format!(
                r#"{{"scope":"project","freshness":"stale","diagnostics":[{diagnostic_text}],"not_run":[{{"en":"Plan","ko":"계획"}}],"truncated":false}}"#
            ),
        ),
        (
            Facts::GetPlan(PlanFacts {
                path: text("tests/a.hbt"),
                profile: text("board"),
                freshness: Freshness::Current,
                basis: Basis::Saved,
                plan: "test Boot\n".to_owned(),
                diagnostics: vec![diagnostic()],
            }),
            format!(
                r#"{{"path":"tests/a.hbt","profile":"board","freshness":"current","basis":"saved","plan":"test Boot\n","diagnostics":[{diagnostic_text}]}}"#
            ),
        ),
        (
            Facts::ListRecords(RecordsFacts {
                total: 70,
                offset: 64,
                records: vec![
                    RecordEntry {
                        id: text("20261127T000000Z-1"),
                        started_utc: Fact::Known(text("2026-11-27T00:00:00Z")),
                        target: Fact::Known(Source::Simulated),
                        exit_code: Some(0),
                        complete: Some(true),
                        started_by: Fact::Known(Some(agent.clone())),
                        unreadable: None,
                    },
                    RecordEntry {
                        id: text("stray"),
                        started_utc: Fact::Unavailable(words("Not a run folder", "실행 폴더가 아님")),
                        target: Fact::Unknown(words("Unknown", "알 수 없음")),
                        exit_code: None,
                        complete: None,
                        started_by: Fact::Known(None),
                        unreadable: Some(words("Not a run folder", "실행 폴더가 아님")),
                    },
                ],
            }),
            r#"{"total":70,"offset":64,"next_offset":66,"records":[{"id":"20261127T000000Z-1","started_utc":"2026-11-27T00:00:00Z","target":"simulated","exit_code":0,"complete":true,"started_by":{"by":"agent","agent":"claude","approval":"asked"}},{"id":"stray","started_utc":{"unavailable":{"en":"Not a run folder","ko":"실행 폴더가 아님"}},"target":{"unknown":{"en":"Unknown","ko":"알 수 없음"}},"exit_code":null,"complete":null,"started_by":null,"unreadable":{"en":"Not a run folder","ko":"실행 폴더가 아님"}}]}"#.to_owned(),
        ),
        (
            Facts::GetRecord(RecordFacts {
                id: text("20261127T000000Z-1"),
                target: Source::Bench,
                dut: text("board"),
                started_utc: text("2026-11-27T00:00:00Z"),
                started_by: Some(StartedByRecord::Unrecognized(
                    r#"{"by":"robot"}"#.to_owned(),
                )),
                complete: false,
                exit_code: None,
                flags: vec![text("debug")],
                offset: 0,
                tests: vec![RecordTest {
                    title: "Boot".to_owned(),
                    id: None,
                    verdict: spelled("passed", "Passed", "통과"),
                    evidence: vec![words(
                        "Event 3 · Simulation · Value 12.0 V · Origin Measurement",
                        "사건 3 · 시뮬레이션 · 값 12.0 V · 출처 측정",
                    )],
                }],
                end_states: vec![EndState {
                    role: text("psu"),
                    channel: text("out1"),
                    state: Word {
                        spelling: None,
                        words: words("Off", "꺼짐"),
                    },
                }],
                total_tests: 1,
            }),
            r#"{"id":"20261127T000000Z-1","target":"bench","dut":"board","started_utc":"2026-11-27T00:00:00Z","started_by":{"unrecognized":{"by":"robot"}},"complete":false,"exit_code":null,"flags":["debug"],"tests":[{"title":"Boot","id":null,"verdict":{"spelling":"passed","en":"Passed","ko":"통과"},"evidence":[{"en":"Event 3 · Simulation · Value 12.0 V · Origin Measurement","ko":"사건 3 · 시뮬레이션 · 값 12.0 V · 출처 측정"}]}],"end_states":[{"role":"psu","channel":"out1","state":{"en":"Off","ko":"꺼짐"}}],"total_tests":1,"next_offset":null}"#.to_owned(),
        ),
        (
            Facts::ListPacks(PacksFacts {
                packs: vec![PackFact {
                    id: text("std"),
                    version: text("0.3.0"),
                    place: PackPlace::Product,
                    state: spelled("product", "Product", "제품"),
                }],
                problems: vec![words("Two packs of one id", "같은 id의 팩 둘")],
            }),
            r#"{"packs":[{"id":"std","version":"0.3.0","place":"product","state":{"spelling":"product","en":"Product","ko":"제품"}}],"problems":[{"en":"Two packs of one id","ko":"같은 id의 팩 둘"}]}"#.to_owned(),
        ),
        (
            Facts::ListProfiles(hbs_wire::operate::ProfilesFacts {
                profiles: vec![ProfileFact {
                    name: text("board_b"),
                    path: text("duts/board_b.toml"),
                    extends: vec![text("board")],
                }],
                unreadable: vec![Unreadable {
                    path: text("duts/x.toml"),
                    reason: words("Not UTF-8", "UTF-8이 아님"),
                }],
            }),
            r#"{"profiles":[{"name":"board_b","path":"duts/board_b.toml","extends":["board"]}],"unreadable":[{"path":"duts/x.toml","reason":{"en":"Not UTF-8","ko":"UTF-8이 아님"}}]}"#.to_owned(),
        ),
        (
            Facts::ListBenches(hbs_wire::operate::BenchesFacts {
                benches: vec![BenchFact {
                    name: text("desk1"),
                    path: text("benches/desk1.toml"),
                    devices: vec![DeviceFact {
                        name: text("psu"),
                        driver: text("std"),
                    }],
                }],
                unreadable: vec![],
            }),
            r#"{"benches":[{"name":"desk1","path":"benches/desk1.toml","devices":[{"name":"psu","driver":"std"}]}],"unreadable":[]}"#.to_owned(),
        ),
        (
            Facts::OpenFolder {
                project: text("example"),
            },
            r#"{"project":{"name":"example"}}"#.to_owned(),
        ),
        (
            Facts::NewProject {
                project: text("bench_a"),
                profile: text("board_a"),
            },
            r#"{"project":{"name":"bench_a"},"profile":"board_a"}"#.to_owned(),
        ),
        (
            Facts::OpenExample {
                project: text("example"),
            },
            r#"{"project":{"name":"example"}}"#.to_owned(),
        ),
        (
            Facts::OpenDocument {
                path: text("tests/a.hbt"),
                already_open: true,
            },
            r#"{"path":"tests/a.hbt","already_open":true}"#.to_owned(),
        ),
        (
            Facts::NewTest {
                path: text("tests/a.hbt"),
            },
            r#"{"path":"tests/a.hbt"}"#.to_owned(),
        ),
        (
            Facts::SaveDocument {
                path: text("tests/a.hbt"),
            },
            r#"{"path":"tests/a.hbt"}"#.to_owned(),
        ),
        (
            Facts::ImportTest {
                target: text("tests/a.hbt"),
            },
            r#"{"target":"tests/a.hbt","review":"proposed"}"#.to_owned(),
        ),
        (
            Facts::ExportTest {
                target: text("out/a.csv"),
            },
            r#"{"target":"out/a.csv"}"#.to_owned(),
        ),
        (
            Facts::ExportRecord {
                path: text("out/a.xml"),
            },
            r#"{"path":"out/a.xml"}"#.to_owned(),
        ),
        (
            Facts::SetSetting {
                key: LookSetting::ContentFontSize,
                value: SettingInput::Integer(15),
            },
            r#"{"key":"content_font_size","value":15}"#.to_owned(),
        ),
        (
            Facts::ChooseDut {
                profile: text("board"),
            },
            r#"{"dut":{"name":"board"}}"#.to_owned(),
        ),
        (
            Facts::ChooseBench {
                bench: text("desk1"),
            },
            r#"{"bench":{"name":"desk1"}}"#.to_owned(),
        ),
        (
            Facts::ChooseTarget {
                target: RunTargetChoice::Bench,
            },
            r#"{"target":"bench"}"#.to_owned(),
        ),
        (
            Facts::StartSimulation(RunStarted {
                engine_run: text("run-7"),
                record: None,
                debug: true,
            }),
            r#"{"engine_run":"run-7","record":null,"target":"simulated","debug":true}"#.to_owned(),
        ),
        (Facts::DebugControl, r#"{"status":"requested"}"#.to_owned()),
        (
            Facts::SetBreakpoint {
                path: text("tests/a.hbt"),
                line: line(12),
                stops_at: Fact::Known(Some(line(14))),
            },
            r#"{"path":"tests/a.hbt","line":12,"stops_at":14}"#.to_owned(),
        ),
        (
            Facts::SetBreakpoint {
                path: text("tests/a.hbt"),
                line: line(12),
                stops_at: Fact::Known(None),
            },
            r#"{"path":"tests/a.hbt","line":12,"stops_at":null}"#.to_owned(),
        ),
        (
            Facts::SetBreakpoint {
                path: text("tests/a.hbt"),
                line: line(12),
                stops_at: Fact::Unknown(words(
                    "Breakpoint awaiting confirmation",
                    "중단점 확인 대기",
                )),
            },
            r#"{"path":"tests/a.hbt","line":12,"stops_at":{"unknown":{"en":"Breakpoint awaiting confirmation","ko":"중단점 확인 대기"}}}"#.to_owned(),
        ),
        (
            Facts::ReplayPlan {
                path: text("tests/a.hbt"),
                freshness: Freshness::Current,
            },
            r#"{"path":"tests/a.hbt","freshness":"current"}"#.to_owned(),
        ),
        (
            Facts::BenchDiscover {
                driver: text("std"),
                transport: text("serial"),
                found: 0,
            },
            r#"{"driver":"std","transport":"serial","found":0}"#.to_owned(),
        ),
        (
            Facts::BenchConnect {
                bench: text("desk1"),
                state: pair(),
            },
            r#"{"bench":{"name":"desk1"},"state":{"en":"Connected","ko":"연결됨"}}"#.to_owned(),
        ),
        (
            Facts::BenchPreflight {
                problems: vec![PreflightProblem {
                    kind: text("limit"),
                    subject: text("psu"),
                    text: words("Over the limit", "한계를 넘음"),
                }],
            },
            r#"{"problems":[{"kind":"limit","subject":"psu","text":{"en":"Over the limit","ko":"한계를 넘음"}}]}"#.to_owned(),
        ),
        (
            Facts::StartBenchRun {
                started: RunStarted {
                    engine_run: text("run-8"),
                    record: Some(text("20261127T000000Z-2")),
                    debug: false,
                },
                arming: Arming::ConfirmedByPerson,
            },
            r#"{"engine_run":"run-8","record":"20261127T000000Z-2","target":"bench","debug":false,"arming":"confirmed_by_person"}"#.to_owned(),
        ),
        (
            Facts::BenchClose {
                state: words("Disconnected", "연결 안 됨"),
            },
            r#"{"state":{"en":"Disconnected","ko":"연결 안 됨"}}"#.to_owned(),
        ),
        (Facts::StopRun, r#"{"status":"requested"}"#.to_owned()),
        (Facts::PauseRun, r#"{"status":"requested"}"#.to_owned()),
        (
            Facts::MakeSafe {
                via: SafeVia::Ledger,
            },
            r#"{"status":"requested","via":"ledger"}"#.to_owned(),
        ),
    ];
    assert_path_is_private(Facts::GetState(look_state())).unwrap();
    let mut rows: Vec<usize> = cases.iter().map(|(facts, _)| facts.index()).collect();
    rows.push(Facts::GetState(look_state()).index());
    rows.push(Facts::GetRun(None).index());
    rows.sort_unstable();
    // `set_breakpoint` has a case for each kind of `stops_at`.
    rows.dedup();
    // Every row: get_state and get_run have their own tests.
    assert_eq!(rows, (0..OPERATIONS.len()).collect::<Vec<_>>());
    for (facts, expected) in cases {
        let operation = operation_of(&facts);
        let approval = if operation.grade().needs_approval() {
            Approval::Asked
        } else {
            Approval::None
        };
        let outcome = performed(&operation, 1, approval, &facts).unwrap();
        let hbs_wire::operate::Outcome::Performed { facts: written, .. } = outcome else {
            panic!("not performed");
        };
        assert_eq!(written.get(), expected, "{}", facts.name());
        assert_path_is_private(facts).unwrap();
    }
}

/// Exercise every typed route that can carry text; a newly added operation must be classified.
fn assert_path_is_private(mut facts: Facts) -> Result<(), OperateError> {
    let path = r"C:\EXAMPLE\private-leaf";
    let field = || text(path);
    match &mut facts {
        Facts::GetState(s) => s.project = Some(field()),
        Facts::ListTests(s) => s.files[0].path = field(),
        Facts::GetDiagnostics(s) => s.diagnostics[0].excerpt = path.into(),
        Facts::GetPlan(s) => s.plan = path.into(),
        Facts::GetRun(Some(s)) => s.file = field(),
        Facts::GetRecord(s) => s.dut = field(),
        Facts::ListRecords(s) => s.records[0].id = field(),
        Facts::ListPacks(s) => s.problems[0].en = path.into(),
        Facts::ListProfiles(s) => s.profiles[0].extends.push(field()),
        Facts::ListBenches(s) => s.benches[0].devices[0].driver = field(),
        Facts::OpenFolder { project }
        | Facts::OpenExample { project }
        | Facts::NewProject { project, .. } => *project = field(),
        Facts::OpenDocument { path, .. }
        | Facts::NewTest { path }
        | Facts::SaveDocument { path }
        | Facts::ExportRecord { path }
        | Facts::ReplayPlan { path, .. }
        | Facts::SetBreakpoint { path, .. } => *path = field(),
        Facts::ImportTest { target } | Facts::ExportTest { target } => *target = field(),
        Facts::ChooseDut { profile } => *profile = field(),
        Facts::ChooseBench { bench } | Facts::BenchConnect { bench, .. } => *bench = field(),
        Facts::StartSimulation(s) | Facts::StartBenchRun { started: s, .. } => {
            s.engine_run = field()
        }
        Facts::BenchDiscover { driver, .. } => *driver = field(),
        Facts::BenchPreflight { problems } => problems[0].text.ko = path.into(),
        Facts::BenchClose { state } => state.ko = path.into(),
        Facts::SetSetting { value, .. } => *value = SettingInput::Text(path.into()),
        Facts::GetRun(None)
        | Facts::ChooseTarget { .. }
        | Facts::DebugControl
        | Facts::PauseRun
        | Facts::StopRun
        | Facts::MakeSafe { .. } => return Ok(()),
    }
    let op = operation_of(&facts);
    let approval = if op.grade().needs_approval() {
        Approval::Asked
    } else {
        Approval::None
    };
    let outcome = performed(&op, 1, approval, &facts)?;
    let line = encode_outcome(&id("op:1"), &outcome)?;
    assert!(!line.contains("private-leaf"), "{}", facts.name());
    assert!(line.contains("[path withheld]"), "{}", facts.name());
    Ok(())
}

#[test]
fn all_fact_encodings_mask_absolute_paths_including_embedded_and_opaque_fields() {
    let secret = r"C:\EXAMPLE private\private-leaf";
    let cases = [
        Facts::ExportTest {
            target: text(secret),
        },
        Facts::ListPacks(PacksFacts {
            packs: vec![],
            problems: vec![words(
                &format!("problem at {secret}"),
                r"\\EXAMPLE\share\private-leaf",
            )],
        }),
        Facts::ListRecords(RecordsFacts {
            total: 1,
            offset: 0,
            records: vec![RecordEntry {
                id: text("record"),
                started_utc: Fact::Known(text("time")),
                target: Fact::Known(Source::Simulated),
                exit_code: None,
                complete: None,
                started_by: Fact::Known(Some(StartedByRecord::Unrecognized(
                    r#"{"source":[{"\u0043:/private-leaf":1}]}"#.into(),
                ))),
                unreadable: None,
            }],
        }),
    ];
    for facts in cases {
        let op = operation_of(&facts);
        let approval = if op.grade().needs_approval() {
            Approval::Asked
        } else {
            Approval::None
        };
        let outcome = performed(&op, 1, approval, &facts).unwrap();
        let line = encode_outcome(&id("op:1"), &outcome).unwrap();
        assert!(!line.contains("private-leaf"), "{}", facts.name());
        assert!(line.contains("[path withheld]"));
    }
}

fn operation_of(facts: &Facts) -> Operation {
    let path = || "tests/a.hbt".to_owned();
    match facts.index() {
        0 => Operation::GetState,
        1 => Operation::ListTests { file: None },
        2 => Operation::GetDiagnostics { file: None },
        3 => Operation::GetPlan {
            file: path(),
            profile: None,
        },
        4 => Operation::GetRun,
        5 => Operation::ListRecords { offset: None },
        6 => Operation::GetRecord {
            id: "x".to_owned(),
            offset: None,
        },
        7 => Operation::ListPacks,
        8 => Operation::ListProfiles,
        9 => Operation::ListBenches,
        10 => Operation::OpenFolder { path: path() },
        11 => Operation::NewProject {
            folder: path(),
            project: "p".to_owned(),
            profile: "d".to_owned(),
        },
        12 => Operation::OpenExample { folder: path() },
        13 => Operation::OpenDocument { path: path() },
        14 => Operation::NewTest { path: path() },
        15 => Operation::SaveDocument { path: path() },
        16 => Operation::ImportTest {
            source: path(),
            target: path(),
        },
        17 => Operation::ExportTest {
            source: path(),
            target: path(),
        },
        18 => Operation::ExportRecord {
            id: "x".to_owned(),
            format: hbs_wire::operate::RecordFormat::Junit,
            path: path(),
        },
        19 => Operation::SetSetting {
            key: LookSetting::Language,
            value: SettingInput::Text("ko".to_owned()),
        },
        20 => Operation::ChooseDut {
            profile: "board".to_owned(),
        },
        21 => Operation::ChooseBench {
            bench: "desk1".to_owned(),
        },
        22 => Operation::ChooseTarget {
            target: RunTargetChoice::Bench,
        },
        23 => start("tests/a.hbt"),
        24 => Operation::DebugControl {
            action: hbs_wire::operate::DebugAction::Continue,
        },
        25 => Operation::SetBreakpoint {
            file: path(),
            line: 12,
            on: true,
        },
        26 => Operation::ReplayPlan {
            file: path(),
            profile: None,
        },
        27 => Operation::BenchDiscover {
            driver: "std".to_owned(),
            transport: "serial".to_owned(),
        },
        28 => Operation::BenchConnect,
        29 => Operation::BenchPreflight,
        30 => bench_start("tests/a.hbt"),
        31 => Operation::BenchClose,
        32 => Operation::StopRun,
        33 => Operation::PauseRun,
        34 => Operation::MakeSafe,
        row => panic!("no operation at {row}"),
    }
}

/// The inputs do not take an unknown value as a value (7): an empty text is no [`Text`]; an
/// unknown choice is written as `{"unavailable":…}`, a value the model does not know as
/// `{"unavailable":…}` or `{"unknown":…}`, never as `false`, 0 or an empty text; a pair with
/// an empty text is not written; a spelling this version does not know keeps the spelling and
/// says so; the tabs outside the project are their count, never their paths. Catches an empty
/// name passed through, an unavailable choice written as `null` or `false`, an unknown spelling
/// written as a known word, and the count of the tabs outside the project left out or misplaced.
#[test]
fn an_unknown_value_is_never_written_as_a_value() {
    assert_eq!(Text::new(""), None);
    assert!(NonZeroU64::new(0).is_none(), "no turn 0");
    let mut state = look_state();
    state.project = None;
    state.documents_outside = 2;
    state.bench = Choice::Unavailable(words("Registry not ready", "레지스트리 준비 중"));
    let outcome = performed(
        &Operation::GetState,
        1,
        Approval::None,
        &Facts::GetState(state),
    )
    .unwrap();
    let hbs_wire::operate::Outcome::Performed { facts, .. } = &outcome else {
        panic!("not performed");
    };
    assert!(facts.get().starts_with(r#"{"project":null,"documents":"#));
    // The tabs outside the project are a count after the project's tabs, never their paths.
    assert!(
        facts
            .get()
            .contains(r#""active":true}],"documents_outside":2,"choices":"#)
    );
    assert!(facts.get().contains(
        r#""bench":{"unavailable":{"en":"Registry not ready","ko":"레지스트리 준비 중"}}"#
    ));
    let mut empty = look_state();
    empty.run_state = words("", "진행 중인 실행 없음");
    assert!(matches!(
        performed(
            &Operation::GetState,
            1,
            Approval::None,
            &Facts::GetState(empty)
        ),
        Err(OperateError::Wire(WireError::Unencodable { .. }))
    ));
    let word = Word::unrecognized(text("future_state"));
    assert_eq!(word.spelling, Some(text("future_state")));
    assert_eq!(
        word.words,
        words(
            "Value unknown to this version future_state",
            "이 버전이 모르는 값 future_state"
        )
    );
}

/// The facts and the approval belong to the operation: facts of another operation, `none` for
/// a change and an approval for a look are refused, and so are a card 0 and a page past its
/// bound or its total. Catches a builder that answers a card with another operation's facts or
/// says a change was not approved.
#[test]
fn facts_and_approval_must_be_the_operations() {
    let refused = |result: Result<hbs_wire::operate::Outcome, OperateError>| {
        assert!(
            matches!(
                result,
                Err(OperateError::Wire(WireError::Unencodable { .. }))
            ),
            "{result:?}"
        );
    };
    let save = Operation::SaveDocument {
        path: "a.hbt".to_owned(),
    };
    let saved = Facts::SaveDocument {
        path: text("a.hbt"),
    };
    refused(performed(&Operation::GetState, 1, Approval::None, &saved));
    refused(performed(&save, 1, Approval::None, &saved));
    refused(performed(
        &Operation::StopRun,
        1,
        Approval::Asked,
        &Facts::StopRun,
    ));
    assert!(performed(&save, 1, Approval::WithoutApproval, &saved).is_ok());
    refused(performed(&save, 0, Approval::Asked, &saved));
    let entry = RecordEntry {
        id: text("r"),
        started_utc: Fact::Known(text("2026-11-27T00:00:00Z")),
        target: Fact::Known(Source::Simulated),
        exit_code: Some(0),
        complete: Some(true),
        started_by: Fact::Known(None),
        unreadable: None,
    };
    let past = Facts::ListRecords(RecordsFacts {
        total: 1,
        offset: 1,
        records: vec![entry.clone()],
    });
    refused(performed(
        &Operation::ListRecords { offset: Some(1) },
        1,
        Approval::None,
        &past,
    ));
    let over = Facts::ListRecords(RecordsFacts {
        total: 100,
        offset: 0,
        records: vec![entry; 65],
    });
    refused(performed(
        &Operation::ListRecords { offset: None },
        1,
        Approval::None,
        &over,
    ));
}

/// What `bench_discover` returns is the count only, and a bench device is its name, type and
/// driver only (7's masking): the inputs are taken apart with no rest, so an input that grows a
/// field (an address, an identity) does not compile here, and the facts written hold just
/// those members. Catches an address or a serial carried into the agent's facts.
#[test]
fn no_input_carries_where_a_device_is() {
    let facts = Facts::BenchDiscover {
        driver: text("std"),
        transport: text("serial"),
        found: 3,
    };
    let Facts::BenchDiscover {
        driver,
        transport,
        found,
    } = &facts
    else {
        panic!("not bench_discover");
    };
    assert_eq!(
        (driver.as_str(), transport.as_str(), *found),
        ("std", "serial", 3)
    );
    let outcome = performed(
        &Operation::BenchDiscover {
            driver: "std".to_owned(),
            transport: "serial".to_owned(),
        },
        1,
        Approval::Asked,
        &facts,
    )
    .unwrap();
    let hbs_wire::operate::Outcome::Performed { facts: written, .. } = outcome else {
        panic!("not performed");
    };
    let members: Vec<String> =
        serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(written.get())
            .unwrap()
            .keys()
            .cloned()
            .collect();
    assert_eq!(members, ["driver", "transport", "found"]);
    let DeviceFact { name, driver } = DeviceFact {
        name: text("psu"),
        driver: text("std"),
    };
    assert_eq!((name.as_str(), driver.as_str()), ("psu", "std"));
}

fn count(verdict: Word, n: u64) -> VerdictCount {
    VerdictCount {
        verdict,
        count: NonZeroU64::new(n).unwrap_or_else(|| panic!("count 0")),
    }
}

fn get_run(run: Option<RunFacts>) -> Result<String, OperateError> {
    let facts = Facts::GetRun(run);
    let outcome = performed(&Operation::GetRun, 1, Approval::None, &facts)?;
    assert_path_is_private(facts)?;
    let hbs_wire::operate::Outcome::Performed { facts, .. } = outcome else {
        panic!("not performed");
    };
    Ok(facts.get().to_owned())
}

/// `get_run`'s facts (3.1, judgment W1) are the column's members in order, written by hand for
/// a run with several verdicts, one with a single verdict, one without a record, and no run at
/// all: `verdicts` is `[{"verdict": 낱말, "count": n}]` in the order given, `null` without a
/// record; `person.left` is whole seconds on the engine's clock or `{"unavailable": 글}`;
/// `position` is the frames outermost first or `null`. Catches a member of `get_run` in another
/// order, `verdicts` written as an object or `[]` for a run without a record, a count written as
/// a word, the clock of `left` left out, `started_by` written for a run without it, and the
/// `line` of a halt at no step left out instead of `null` (package AIC-F).
#[test]
fn get_runs_facts_are_the_columns_members_in_order() {
    let agent = StartedByRecord::Read(StartedBy::Agent {
        agent: AgentName::Claude,
        approval: AgentApproval::Asked,
    });
    let several = RunFacts {
        state: words("Running", "실행 중"),
        stage: words("Simulation run", "시뮬레이션 실행"),
        file: text("welcome.hbt"),
        selection: RunSelection {
            tests: vec![text("T1")],
            tags: vec![text("smoke")],
        },
        profile: text("board"),
        engine_run: Some(text("run-7")),
        record: Some(text("20261127T000000Z-1")),
        position: Some(vec![
            Frame {
                kind: text("test"),
                title: "Boot".to_owned(),
                line: line(4),
            },
            Frame {
                kind: text("step"),
                title: "psu.set".to_owned(),
                line: line(6),
            },
        ]),
        person: Some(PersonQuestion {
            line: PersonLineKind::Ask,
            text: "Is the LED on?".to_owned(),
            left: TimeLeft::Seconds(42),
        }),
        halt: None,
        verdicts: Some(vec![
            count(spelled("passed", "Passed", "통과"), 3),
            count(spelled("failed", "Failed", "실패"), 1),
        ]),
        started_by: Some(agent),
    };
    assert_eq!(
        get_run(Some(several)).unwrap(),
        r#"{"run":{"state":{"en":"Running","ko":"실행 중"},"stage":{"en":"Simulation run","ko":"시뮬레이션 실행"},"file":"welcome.hbt","selection":{"tests":["T1"],"tags":["smoke"]},"profile":"board","engine_run":"run-7","record":"20261127T000000Z-1","position":[{"kind":"test","title":"Boot","line":4},{"kind":"step","title":"psu.set","line":6}],"person":{"line":"ask","text":"Is the LED on?","left":{"seconds":42,"clock":"engine"}},"halt":null,"verdicts":[{"verdict":{"spelling":"passed","en":"Passed","ko":"통과"},"count":3},{"verdict":{"spelling":"failed","en":"Failed","ko":"실패"},"count":1}],"started_by":{"by":"agent","agent":"claude","approval":"asked"}}}"#
    );
    let single = RunFacts {
        state: words("Halted", "멈춤"),
        stage: words("Bench run", "벤치 실행"),
        file: text("welcome.hbt"),
        selection: RunSelection {
            tests: vec![],
            tags: vec![],
        },
        profile: text("board"),
        engine_run: Some(text("run-8")),
        record: Some(text("20261127T000000Z-2")),
        position: None,
        person: Some(PersonQuestion {
            line: PersonLineKind::Operator,
            text: "Connect the probe".to_owned(),
            left: TimeLeft::Unavailable(words("Not measured", "재지 않음")),
        }),
        halt: Some(Halt {
            state: words("Halted at a breakpoint", "중단점에서 멈춤"),
            line: Some(line(12)),
        }),
        verdicts: Some(vec![count(
            spelled(
                "inconclusive",
                "Inconclusive (no sample)",
                "판정 불가(표본 없음)",
            ),
            1,
        )]),
        started_by: None,
    };
    assert_eq!(
        get_run(Some(single)).unwrap(),
        r#"{"run":{"state":{"en":"Halted","ko":"멈춤"},"stage":{"en":"Bench run","ko":"벤치 실행"},"file":"welcome.hbt","selection":{"tests":[],"tags":[]},"profile":"board","engine_run":"run-8","record":"20261127T000000Z-2","position":null,"person":{"line":"operator","text":"Connect the probe","left":{"unavailable":{"en":"Not measured","ko":"재지 않음"}}},"halt":{"state":{"en":"Halted at a breakpoint","ko":"중단점에서 멈춤"},"line":12},"verdicts":[{"verdict":{"spelling":"inconclusive","en":"Inconclusive (no sample)","ko":"판정 불가(표본 없음)"},"count":1}],"started_by":null}}"#
    );
    let without_record = RunFacts {
        state: words("Start refused", "시작 거부됨"),
        stage: words("Simulation run", "시뮬레이션 실행"),
        file: text("welcome.hbt"),
        selection: RunSelection {
            tests: vec![],
            tags: vec![text("smoke")],
        },
        profile: text("board"),
        engine_run: None,
        record: None,
        position: None,
        person: None,
        halt: None,
        verdicts: None,
        started_by: None,
    };
    assert_eq!(
        get_run(Some(without_record.clone())).unwrap(),
        r#"{"run":{"state":{"en":"Start refused","ko":"시작 거부됨"},"stage":{"en":"Simulation run","ko":"시뮬레이션 실행"},"file":"welcome.hbt","selection":{"tests":[],"tags":["smoke"]},"profile":"board","engine_run":null,"record":null,"position":null,"person":null,"halt":null,"verdicts":null,"started_by":null}}"#
    );
    assert_eq!(get_run(None).unwrap(), r#"{"run":null}"#);
    // A record without tests has no verdict: an empty list, not null.
    let mut no_tests = without_record.clone();
    no_tests.record = Some(text("20261127T000000Z-3"));
    no_tests.verdicts = Some(vec![]);
    assert!(
        get_run(Some(no_tests))
            .unwrap()
            .contains(r#""verdicts":[],"#)
    );
    // A halt at no step is its state with a `null` line (the run panel's band shows no line).
    let mut stepless = without_record.clone();
    stepless.halt = Some(Halt {
        state: words("Paused", "일시 정지"),
        line: None,
    });
    assert!(
        get_run(Some(stepless))
            .unwrap()
            .contains(r#""halt":{"state":{"en":"Paused","ko":"일시 정지"},"line":null},"#)
    );
    // No position is null; a position of no frame is not written.
    let mut empty = without_record;
    empty.position = Some(vec![]);
    assert!(matches!(
        get_run(Some(empty)),
        Err(OperateError::Wire(WireError::Unencodable { .. }))
    ));
}
