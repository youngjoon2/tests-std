//! The seven simulator scenarios of plan 1.3 run by `hbs.exe` with the real `hbs-sim.exe`
//! (ACC-1.6, `hbs_cli.md` 16): an install layout built in a folder whose name holds Hangul and a
//! space, the project's files copied into another such folder, the run folder in a third.
//!
//! Each case holds: the exit code (0, 1, 1, 2, 2, 3, 0), the record against the reference
//! record byte for byte after `mask_header`, the four members `mask_header` hides (the inputs'
//! paths as given, the version of the `hbs.exe` that ran, the run id and start time in their
//! forms), the stdout lines against `hbs_cli.md` 10 byte for byte with the folder line last, the
//! stderr lines of `hbs_cli.md` 10, and the digests the command line computed against
//! `fixtures/s1/digests/runs.txt` and the texts it names (S1-7 request 1, decision 16 of package
//! S1-C). The test file and the profile are given relative to the working folder and not
//! normalized (a `.` segment), as a user may give them.
//!
//! The slips these catch: any byte of a record line the host writes or passes on (the header,
//! the inputs and their order, a fault, the tail), an input path other than the one given (made
//! absolute or normalized, the model's not by `resolve_sibling`, the type's not by the install
//! layout), another version than the one of the build, a run id or start time out of form or
//! not naming the folder, a step of the session the simulator answers differently, a result line
//! or exit code that is not the fold of the record, a diagnostic or host message missing from
//! stderr, and an input digest other than the documented one.

use std::fs;
use std::path::{Path, PathBuf};

use hbs_record::fixtures::{TEXT_DIGESTS_RUNS, tool};
use hbs_record::{Event, EventBody, Header, InputKind};
use hbs_schema::{Digest, UnitTable};
use hbs_testkit::run_bounded;
use hbs_wire::record::decode_line;

use super::{Scenario, scenario};
use crate::support::{
    PROGRAM, Simulator, arguments, assert_record, assert_run_names, case_folder, in_repository,
    input_paths, install, lines_of, project, record_lines, result_lines, run_folder, supervised,
    text_of,
};

/// One scenario as `hbs.exe` ran it.
pub struct Ran {
    pub code: Option<i64>,
    pub stdout: Vec<String>,
    pub stderr: Vec<String>,
    /// The install folder.
    pub install: PathBuf,
    pub out: PathBuf,
    /// The test file and the profile as they were given.
    pub test: PathBuf,
    pub dut: PathBuf,
    pub folder: PathBuf,
}

/// Runs `scenario` in the worker's case folder with `simulator` as `hbs-sim.exe`.
pub fn run_scenario(scenario: &Scenario, simulator: Simulator<'_>) -> Ran {
    let case = case_folder();
    let folder = case.join("설치 폴더");
    let hbs = install(&folder, simulator);
    project(&case.join("프로젝트 폴더"));
    let out = case.join("기록 폴더");
    // Relative to the working folder of `hbs.exe` (the case folder), with a `.` segment.
    let given = Path::new("프로젝트 폴더").join(".");
    let test = given
        .join("tests")
        .join(format!("{}.hbt", scenario.test_file));
    let dut = given
        .join("duts")
        .join(format!("{}.dut.toml", scenario.dut));
    let ran = run_bounded(&hbs, &arguments(&test, &dut, &out), &case, b"", PROGRAM);
    Ran {
        code: ran.exit_code,
        stdout: lines_of(&ran.stdout),
        stderr: lines_of(&ran.stderr),
        install: folder,
        folder: run_folder(&out),
        out,
        test,
        dut,
    }
}

/// The diagnostic lines `hbs_cli.md` 10 names for a scenario, each as its start and its end
/// (the message between is the planner's and no contract), and its `hbs:` lines in full. The
/// warnings of the static checks of contract 25 are those of the scenario's stage-2 twin
/// (`hbs_plan.md` 4.13.4, `plan_<id>_s2()`): `needs-hold` at the node range of the `expect` in
/// a window without `for`, `energize-unset` at `main.on` with no `main.set` before it.
fn expected_stderr(id: &str, test: &Path) -> (Vec<(String, &'static str)>, Vec<String>) {
    let at =
        |line: u32, column: u32, kind: &str| format!("{}:{line}:{column} {kind} ", test.display());
    let window = |line: u32| (at(line, 7, "warning[window-from-send]"), "");
    let hold = |line: u32| (at(line, 7, "warning[needs-hold]"), "");
    match id {
        "pass" | "fail_current" => (vec![hold(9), window(10)], vec![]),
        "fail_teardown" => (vec![window(8), hold(18), window(19)], vec![]),
        "foreign_setpoint" => (vec![(at(4, 3, "warning[energize-unset]"), "")], vec![]),
        "limit_static" => (
            vec![(
                at(5, 22, "error[limit-exceeded]"),
                " (한계 rail.vbat.max 16 V, arg:voltage 20 V)",
            )],
            vec!["hbs: 사전 점검이 계획을 거부했다(진단 1개). 테스트를 돌리지 않았다".to_owned()],
        ),
        "nothing" => (
            vec![],
            vec!["hbs: 테스트가 없다. 시뮬레이터를 띄우지 않았다".to_owned()],
        ),
        "sim_lost" => (
            vec![hold(9), window(10)],
            vec!["hbs: 시뮬레이터와의 연결을 잃었다: 출력이 닫혔다".to_owned()],
        ),
        _ => (vec![], vec![]),
    }
}

/// The header of the record in `folder`.
pub fn header(folder: &Path) -> Header {
    let lines = record_lines(folder);
    // A header line holds no quantity: any table reads it.
    let event: Event = decode_line(&lines[0], &UnitTable::product()).unwrap().value;
    match event.body {
        EventBody::Header(header) => header,
        other => panic!("the first line is no header: {other:?}"),
    }
}

/// The input digest of `id` and the registry digest are the values of `runs.txt`, and the
/// texts it names are what the header's inputs and registry make (`hbs_record.md` 11.1).
fn assert_digests(id: &str, header: &Header) {
    let listed = |name: &str| {
        let path = format!("fixtures/s1/runs/digest_texts/{name}");
        let found = TEXT_DIGESTS_RUNS.lines().skip(1).find_map(|line| {
            let (digest, listed) = line.split_once("  ")?;
            (listed == path).then(|| Digest::new(digest).unwrap())
        });
        let digest = found.unwrap_or_else(|| panic!("{path} is not in runs.txt"));
        let text = fs::read(in_repository(&path)).unwrap();
        assert_eq!(hbs_files::digest(&text), digest, "{path}");
        (digest, String::from_utf8(text).unwrap())
    };
    let (registry, registry_text) = listed("registry.txt");
    assert_eq!(header.registry, registry, "{id}: the registry digest");
    let types: String = header
        .inputs
        .iter()
        .filter(|input| input.kind == InputKind::Type)
        .zip(&header.roles)
        .map(|(input, role)| format!("type {} {}\n", role.type_id, input.input.as_str()))
        .collect();
    assert_eq!(registry_text, types, "{id}: registry.txt");
    let (run, run_text) = listed(&format!("run_{id}.txt"));
    assert_eq!(header.input_digest, run, "{id}: the input digest");
    let mut inputs: String = header
        .inputs
        .iter()
        .filter(|input| input.kind != InputKind::Type)
        .map(|input| format!("{} {}\n", input.kind.as_str(), input.input.as_str()))
        .collect();
    inputs.push_str(&format!("registry {}\n", header.registry.as_str()));
    assert_eq!(run_text, inputs, "{id}: run_{id}.txt");
}

/// The members of the header that the reference record masks (`hbs_wire.md` 8, `hbs_cli.md`
/// 6.3, 13 12): the inputs' paths as the request gave them (the model's by `resolve_sibling`:
/// the profile's folder as given and its `sim` text; the type's by the install layout beside
/// `hbs.exe`), the version of this build, and the run id and start time in their forms.
fn assert_unmasked_header(scenario: &Scenario, ran: &Ran) {
    let header = header(&ran.folder);
    let id = scenario.id;
    let model = format!(
        r"{}\{}.sim.toml",
        text_of(ran.dut.parent().unwrap()),
        scenario.dut
    );
    let types = ran
        .install
        .join("packs")
        .join("std")
        .join("types")
        .join("supply.type.toml");
    assert_eq!(
        input_paths(&header),
        [
            (InputKind::Test, text_of(&ran.test)),
            (InputKind::Dut, text_of(&ran.dut)),
            (InputKind::Sim, model),
            (InputKind::Type, text_of(&types)),
        ],
        "{id}: the inputs' paths"
    );
    assert_eq!(
        header.tool,
        tool("hbs".to_owned(), env!("CARGO_PKG_VERSION").to_owned()),
        "{id}: the tool"
    );
    assert_run_names(&header, &ran.folder);
}

/// Everything `hbs_cli.md` 16 asks of one scenario run.
pub fn assert_scenario(scenario: &Scenario, ran: &Ran) {
    let id = scenario.id;
    assert_eq!(ran.code, Some(scenario.exit as i64), "{id}: exit code");
    assert_record(&ran.folder, scenario.record, id);
    assert_unmasked_header(scenario, ran);
    assert_eq!(
        ran.stdout,
        result_lines(scenario.lines, &ran.folder),
        "{id}: stdout"
    );
    let (diagnostics, messages) = expected_stderr(id, &ran.test);
    let expected = |line: &str| {
        diagnostics
            .iter()
            .any(|(start, end)| line.starts_with(start.as_str()) && line.ends_with(end))
    };
    for (start, end) in &diagnostics {
        assert!(
            ran.stderr
                .iter()
                .any(|line| line.starts_with(start.as_str()) && line.ends_with(end)),
            "{id}: no stderr line {start:?} ... {end:?}: {:?}",
            ran.stderr
        );
    }
    let said: Vec<&String> = ran
        .stderr
        .iter()
        .filter(|line| line.starts_with("hbs: "))
        .collect();
    assert_eq!(
        said,
        messages.iter().collect::<Vec<_>>(),
        "{id}: the hbs lines"
    );
    for line in &ran.stderr {
        assert!(
            line.starts_with("hbs: ") || expected(line),
            "{id}: a stderr line nobody expects: {line}"
        );
    }
    assert_digests(id, &header(&ran.folder));
    // The inputs are stored by their digests in the shared input store of `out`.
    for input in header(&ran.folder).inputs {
        let stored = ran.out.join("inputs").join(input.input.hex());
        assert!(stored.is_file(), "{id}: {} is not stored", stored.display());
    }
}

fn real(id: &str) {
    let scenario = scenario(id);
    let ran = run_scenario(scenario, Simulator::Real);
    assert_scenario(scenario, &ran);
}

#[test]
fn pass() {
    if supervised("scenarios::real::pass") {
        return;
    }
    real("pass");
}

#[test]
fn fail_current() {
    if supervised("scenarios::real::fail_current") {
        return;
    }
    real("fail_current");
}

#[test]
fn fail_teardown() {
    if supervised("scenarios::real::fail_teardown") {
        return;
    }
    real("fail_teardown");
}

#[test]
fn limit_static() {
    if supervised("scenarios::real::limit_static") {
        return;
    }
    real("limit_static");
}

#[test]
fn foreign_setpoint() {
    if supervised("scenarios::real::foreign_setpoint") {
        return;
    }
    real("foreign_setpoint");
}

#[test]
fn nothing() {
    if supervised("scenarios::real::nothing") {
        return;
    }
    real("nothing");
}

#[test]
fn no_verdict() {
    if supervised("scenarios::real::no_verdict") {
        return;
    }
    real("no_verdict");
}
