//! Python and CSV tests from the command line (ADR 0076, package PY1), in the project of
//! `templates/python_tests`: its command set, its profile and its model.
//!
//! No interpreter is on the PC of a test, so the permitted one is the replay peer of
//! `hbs_testkit` with a hand transcript of what the product's runner says: the tests hold what
//! the engine does with what a process asks for, whatever that process is. That the runner of a
//! real Python says these lines is not held here.

use std::fs;
use std::path::{Path, PathBuf};

use hbs_catalog::PackPlace;
use hbs_cli::{CheckRequest, HostLimits, InputRef, Install};
use hbs_machine_store::read::{StoreRoot, TrustEntry, TrustRecord};
use hbs_record::{EventBody, ExitCode};
use hbs_schema::Verdict;

use crate::support::{self, Simulator, case_folder, supervised};

const PACK: &str = "example.gateway_commands";
const HEAD: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";

struct Case {
    folder: PathBuf,
    project: PathBuf,
    install: Install,
    interpreter: PathBuf,
}

/// One thing the scripted test asks for, from line `line` of its file.
fn ask(line: u32, want: &str) -> String {
    format!(r#""method":"test.ask","params":{{"parent":"@RUN@","line":{line},{want}}}"#)
}
/// How the scripted test ends.
fn ends(end: &str) -> String {
    format!(r#""result":{end}"#)
}

/// The transcript of a process that runs tests: what each asks, in order. An `! ...` line ends
/// it.
fn script(digest: &str, tests: &[&[String]]) -> String {
    let mut lines = format!(
        "hbs-transcript 1 a running test\n> initialize\n< {{\"jsonrpc\":\"2.0\",\"id\":\"rpc:1\",\
         \"result\":{{\"protocol\":1,\"adapter\":{{\"name\":\"peer\",\"version\":\"1\"}},\
         \"manifest_sha256\":\"{digest}\"}}}}\n"
    );
    let mut ticket = 0;
    for (at, said) in tests.iter().enumerate() {
        let run = format!("rpc:{}", at + 2);
        for line in *said {
            lines.push_str("> the run, or an answer\n");
            if line.starts_with('!') {
                lines.push_str(line);
                lines.push('\n');
                return lines;
            }
            ticket += 1;
            let id = if line.starts_with("\"method\"") {
                format!("t{ticket}")
            } else {
                run.clone()
            };
            let body = line.replace("@RUN@", &run);
            lines.push_str(&format!(
                "< {{\"jsonrpc\":\"2.0\",\"id\":\"{id}\",{body}}}\n"
            ));
        }
    }
    lines.push_str("! hold\n");
    lines
}

impl Case {
    /// The template's project with the file `name`, and the command set permitted with the
    /// interpreter the peer stands for when `tests` says what that does.
    fn new(name: &str, text: &str, tests: Option<&[&[String]]>) -> Case {
        let folder = case_folder();
        let exe = support::install(&folder.join("install"), Simulator::Real);
        let project = folder.join("project");
        support::copy_tree(&support::in_repository("templates/python_tests"), &project);
        fs::write(project.join("tests").join(name), text).unwrap();
        let pack = project.join(".hbstudio").join("packs").join(PACK);
        let digest = hbs_files::pack_digest(&["pack.toml", "commands.py"].map(|file| {
            let bytes = fs::read(pack.join(file)).unwrap();
            (file.into(), hbs_files::digest(&bytes))
        }));
        let interpreter = folder.join("interpreter.exe");
        fs::copy(support::built("hbs-peer.exe"), &interpreter).unwrap();
        let root = StoreRoot::new(folder.join("machine")).unwrap();
        if let Some(tests) = tests {
            fs::write(
                hbs_testkit::peer::script_path(&interpreter),
                script(digest.hex(), tests),
            )
            .unwrap();
            let entry = TrustEntry {
                pack: hbs_schema::fixtures::type_name(PACK),
                version: hbs_bench::Version {
                    major: 1,
                    minor: 0,
                    patch: 0,
                },
                place: PackPlace::Project,
                digest,
                interpreter: Some(interpreter.clone()),
                development_folder: None,
                listed_files: None,
            };
            hbs_machine_store::fixtures::write_trust(
                &root,
                &TrustRecord {
                    entries: vec![entry],
                },
            )
            .unwrap();
        }
        let install = Install::beside(&exe)
            .with_user_packs(folder.join("user packs"))
            .with_machine_root(root);
        Case {
            folder,
            project,
            install,
            interpreter,
        }
    }

    fn file(&self, name: &str) -> InputRef {
        InputRef {
            path: self.project.join(name),
            expected: None,
        }
    }

    /// `hbs run tests/<name> --simulated`: its exit code, the lines on its output and its error
    /// stream, and the lines of its record.
    fn run(&self, name: &str) -> (ExitCode, String, String, Vec<EventBody>) {
        let request = support::request(
            &self.project.join("tests").join(name),
            &self.project.join("duts/gateway.dut.toml"),
            &self.folder.join("runs"),
        );
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = hbs_cli::run(
            &request,
            &self.install,
            &HostLimits::PRODUCT,
            "example",
            &mut out,
            &mut err,
        );
        let err = String::from_utf8(err).unwrap();
        let code = code.unwrap_or_else(|error| panic!("{error:?}: {err}"));
        let run = hbs_run_store::read_run(&support::run_folder(&request.out)).unwrap();
        let lines = run.events.into_iter().map(|event| event.body).collect();
        (code, String::from_utf8(out).unwrap(), err, lines)
    }
}

/// The roles and verbs of the actions of a record with how each went, and whether the engine
/// released what the test left.
fn actions(lines: &[EventBody]) -> Vec<(String, &'static str, bool)> {
    lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Action(action) => Some((
                format!("{}.{}", action.role.as_str(), action.verb.as_str()),
                action.outcome.as_str(),
                action.engine_release,
            )),
            _ => None,
        })
        .collect()
}

const POWER: [&str; 2] = [
    r#""want":"do","role":"main","verb":"set","args":{"voltage":{"text":"12 V"},"limit":{"text":"2 A"}}"#,
    r#""want":"do","role":"main","verb":"on","args":{}"#,
];

/// A CSV test: its rows reach the process as calls of the command set's functions, and the
/// engine judges what the slot saw though the expectation is asked for after the frame came
/// (`wait` inside the slot). A second test asks for a voltage over the profile's limit: that
/// call is refused as asked, nothing is cut to fit, and the test is an error.
#[test]
fn a_csv_test_is_judged_by_the_engine_and_a_call_over_the_limit_is_refused() {
    if supervised(
        "python_tests::a_csv_test_is_judged_by_the_engine_and_a_call_over_the_limit_is_refused",
    ) {
        return;
    }
    let first = [
        ask(2, POWER[0]),
        ask(2, POWER[1]),
        ask(
            3,
            r#""want":"slot","title":"slot 10 ms","length_ns":10000000"#,
        ),
        ask(3, r#""want":"call","title":"SendCanMsgOnce""#),
        ask(
            3,
            r#""want":"do","role":"BUS_A","verb":"send","args":{"id":{"int":"256"},"data":{"bytes":"0102"}}"#,
        ),
        ask(3, r#""want":"leave""#),
        ask(3, r#""want":"wait","length_ns":5000000"#),
        ask(
            4,
            r#""want":"expect","role":"BUS_B","reading":"frame","args":{"id":{"int":"256"}},"test":"equals","values":[{"bytes":"0102"}]"#,
        ),
        ask(4, r#""want":"leave""#),
        ends(r#"{"end":"returned"}"#),
    ];
    let second = [
        ask(
            5,
            r#""want":"do","role":"main","verb":"set","args":{"voltage":{"text":"40 V"},"limit":{"text":"2 A"}}"#,
        ),
        "! hold".to_owned(),
    ];
    let text = format!(
        "{HEAD}1,1,PsuOn,,,\n1,2,SendCanMsgOnce,network=BUS_A;id=0x100;data=0102,10,tx\n\
         1,2,ExpectCanRx,network=BUS_B;id=0x100;data=0102,,\n2,1,PsuOn,,,\n"
    );
    let case = Case::new("a.csv", &text, Some(&[&first, &second]));
    let (code, out, err, lines) = case.run("a.csv");
    assert_eq!(code, ExitCode::Errored, "{err}");
    assert!(out.contains("[시뮬레이션 실행] 통과: 1\n"), "{out}{err}");
    assert!(out.contains("[시뮬레이션 실행] 오류: 2\n"), "{out}{err}");
    let verdicts: Vec<_> = lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Verdict(verdict) => Some((verdict.step.line, verdict.verdict)),
            _ => None,
        })
        .collect();
    assert_eq!(verdicts, [(4, Verdict::Pass)]);
    let done = |verb: &str, released| (verb.to_owned(), "done", released);
    assert_eq!(
        actions(&lines)[..5],
        [
            done("main.set", false),
            done("main.on", false),
            done("BUS_A.send", false),
            done("main.off", true),
            ("main.set".to_owned(), "refused", false),
        ]
    );
    let received = fs::read_to_string(hbs_testkit::peer::journal_path(&case.interpreter)).unwrap();
    let row = r#"{"line":3,"command":"SendCanMsgOnce","args":{"network":{"text":"BUS_A"},"id":{"int":"256"},"data":{"text":"0102"}},"time_ms":10}"#;
    assert!(received.contains(row), "{received}");
}

/// A test whose code raises and one whose process dies are errors, each on its line; what each
/// held is released by the engine, and the record is whole.
#[test]
fn a_test_that_raises_or_dies_is_an_error_and_what_it_held_is_released() {
    if supervised(
        "python_tests::a_test_that_raises_or_dies_is_an_error_and_what_it_held_is_released",
    ) {
        return;
    }
    let raises = [
        ask(2, POWER[0]),
        ask(2, POWER[1]),
        ends(r#"{"end":"raised","line":2,"text":"KeyError: 'missing'"}"#),
    ];
    let dies = [ask(3, POWER[0]), ask(3, POWER[1]), "! exit 3".to_owned()];
    let text = format!("{HEAD}1,1,PsuOn,,,\n2,1,PsuOn,,,\n");
    let case = Case::new("a.csv", &text, Some(&[&raises, &dies]));
    let (code, out, err, lines) = case.run("a.csv");
    assert_eq!(code, ExitCode::Errored, "{err}");
    let causes: Vec<_> = lines
        .iter()
        .filter_map(|line| match line {
            EventBody::NodeError(error) => Some((error.step.line, error.cause.kind.as_str())),
            _ => None,
        })
        .collect();
    assert_eq!(causes, [(2, "test_raised"), (3, "test_process")], "{out}");
    assert!(out.contains("KeyError: 'missing'"), "{out}");
    let released = actions(&lines)
        .into_iter()
        .filter(|(verb, outcome, engine)| verb == "main.off" && *outcome == "done" && *engine)
        .count();
    assert_eq!(released, 2, "{lines:#?}");
    assert!(matches!(lines.last(), Some(EventBody::Tail)));
}

/// A test that asks for nothing more and does not end (a loop without an end) is ended after
/// the real-time limit, and what it held is released.
#[test]
fn a_test_that_never_answers_is_ended_and_what_it_held_is_released() {
    if supervised("python_tests::a_test_that_never_answers_is_ended_and_what_it_held_is_released") {
        return;
    }
    let loops = [ask(2, POWER[0]), ask(2, POWER[1]), "! hold".to_owned()];
    let case = Case::new("a.csv", &format!("{HEAD}1,1,PsuOn,,,\n"), Some(&[&loops]));
    let (code, out, err, lines) = case.run("a.csv");
    assert_eq!(code, ExitCode::Errored, "{err}");
    assert!(out.contains("test_not_answering"), "{out}");
    assert!(err.contains("실제 시간 5000 ms"), "{err}");
    assert!(
        actions(&lines).contains(&("main.off".to_owned(), "done", true)),
        "{lines:#?}"
    );
    assert!(matches!(lines.last(), Some(EventBody::Tail)));
}

/// A row whose command or argument does not resolve is said with its line and its text, by the
/// check and by the run, which runs nothing; no permission is needed to be told so, and no
/// interpreter starts. A bench run of either form is refused with why.
#[test]
fn a_row_that_does_not_resolve_is_shown_and_nothing_runs() {
    if supervised("python_tests::a_row_that_does_not_resolve_is_shown_and_nothing_runs") {
        return;
    }
    let text =
        format!("{HEAD}1,1,ClearDtc,,,x\n1,2,SendCanMsgOnce,network=BUS_A;id=zz;data=01,,\n");
    let case = Case::new("a.csv", &text, None);
    let request = CheckRequest {
        tests: vec![case.file("tests/a.csv")],
        dut: case.file("duts/gateway.dut.toml"),
        selection: hbs_plan::Selection::default(),
        suite: None,
    };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = hbs_cli::check(&request, &case.install, &mut out, &mut err).unwrap();
    let checked = String::from_utf8(err).unwrap();
    assert_eq!(code, hbs_cli::CheckCode::Findings, "{checked}");
    for (line, original) in [(2, "1,1,ClearDtc,,,x"), (3, "network=BUS_A;id=zz;data=01")] {
        assert!(
            checked.contains(&format!("a.csv:{line}:1 unresolved")),
            "{checked}"
        );
        assert!(checked.contains(original), "{checked}");
    }
    let (code, _, err, lines) = case.run("a.csv");
    assert_eq!(code, ExitCode::Errored, "{err}");
    assert!(actions(&lines).is_empty());
    assert!(!hbs_testkit::peer::journal_path(&case.interpreter).exists());
    for name in ["tests/a.csv", "tests/gateway.py"] {
        let args = [
            "run",
            name,
            "--dut",
            "duts/gateway.dut.toml",
            "--bench",
            "none.bench.toml",
        ]
        .into_iter()
        .chain(["--arm", "EXAMPLE0001", "--out", "bench"])
        .map(Into::into)
        .collect::<Vec<_>>();
        let hbs = case.folder.join("install").join("hbs.exe");
        let ran = support::run_hbs(&hbs, &args, Path::new(&case.project));
        let said = String::from_utf8(ran.stderr).unwrap();
        assert_eq!(ran.exit_code, Some(2), "{said}");
        assert!(
            said.contains("파이썬·CSV 테스트의 벤치 실행은 아직 없음"),
            "{said}"
        );
        assert!(!case.project.join("bench").exists());
    }
}
