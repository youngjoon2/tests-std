//! What `run` does after the inputs are checked, for runs that start no simulator (a plan with
//! no test, a simulator that cannot be launched): the exit code is the fold of the record even
//! when the output cannot be written (`hbs_cli.md` 6.2, 13, 1), a profile without a model says
//! so first (7.1), an `out` the store cannot make is a store error (8.3), a launch that fails
//! is the fault `launch_failed` with its reason (6.4, 8.5), and the header holds the inputs'
//! paths as given, the version received and the run's names (6.3, 13 12).
//!
//! The slips these catch: an exit code that is not the record's when stdout fails, a record left
//! incomplete by that failure, the model line missing or after other lines, a store error that
//! claims a run folder, an input path made absolute, normalized or taken from elsewhere, a
//! version other than the one `run` received, and a run id or start time out of form.

use std::fs;
use std::io::{self, Write};
use std::path::Path;

use hbs_cli::CliError;
use hbs_record::fixtures::tool;
use hbs_record::{EventBody, ExitCode, FaultKind, InputKind};
use hbs_run_store::StoreError;
use hbs_schema::UnitTable;
use hbs_wire::record::{decode_line, mask_header};

use crate::load::Case;
use crate::scenarios::real::header;
use crate::scenarios::{RUN_NOTHING, RUN_PASS};
use crate::support::{
    assert_record, assert_run_names, input_paths, lines_of, record_lines, request, run_folder,
    text_of,
};

/// An output that takes nothing.
struct Broken;

impl Write for Broken {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::new(
            io::ErrorKind::BrokenPipe,
            "the reader is gone",
        ))
    }

    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::new(
            io::ErrorKind::BrokenPipe,
            "the reader is gone",
        ))
    }
}

#[test]
fn an_output_that_fails_keeps_the_exit_code_of_the_fold() {
    let case = Case::new("cli-results-output");
    let request = request(
        &case.test("nothing.hbt"),
        &case.dut("board_a.dut.toml"),
        &case.out,
    );
    let mut err = Vec::new();
    let result = hbs_cli::run(
        &request,
        &case.install,
        &hbs_cli::HostLimits::PRODUCT,
        "0.0.0",
        &mut Broken,
        &mut err,
    );
    let detail = "the reader is gone".to_owned();
    assert_eq!(
        result,
        Err(CliError::Output {
            detail: detail.clone(),
            code: ExitCode::NothingRan
        })
    );
    assert_eq!(result.unwrap_err().exit_code(), ExitCode::NothingRan);
    let said = lines_of(&err);
    assert!(
        said.contains(&format!("hbs: 결과를 쓰지 못했다: 운영체제 원문: {detail}")),
        "{said:?}"
    );
    // The record is whole: the truth does not depend on the output.
    assert_record(&run_folder(&case.out), RUN_NOTHING, "nothing");
    case.remove();
}

#[test]
fn a_profile_without_a_model_says_so_first() {
    let case = Case::new("cli-results-model");
    let dut = case.dut("board_a.dut.toml");
    let text = fs::read_to_string(&dut).unwrap();
    assert_eq!(text.matches("sim = \"board_a.sim.toml\"\n").count(), 1);
    fs::write(&dut, text.replace("sim = \"board_a.sim.toml\"\n", "")).unwrap();
    let (result, out, err) = case.run(&request(&case.test("nothing.hbt"), &dut, &case.out));
    assert_eq!(result, Ok(ExitCode::NothingRan));
    let folder = run_folder(&case.out);
    assert_eq!(
        lines_of(&out),
        [
            crate::support::profile_line("board_a"),
            "[시뮬레이션 실행] DUT 모델 없음".to_owned(),
            format!("기록: {}", folder.display())
        ]
    );
    let header = header(&folder);
    assert_eq!(header.sim_model, None);
    assert_eq!(
        header
            .inputs
            .iter()
            .map(|input| input.kind)
            .collect::<Vec<_>>(),
        [InputKind::Test, InputKind::Dut, InputKind::Type]
    );
    // The decoder's warning for the profile is on the error stream (7.3).
    let warning = format!("{}:1:1 warning[sim-model-missing] ", dut.display());
    assert!(
        lines_of(err.as_bytes())
            .iter()
            .any(|line| line.starts_with(&warning)),
        "{err}"
    );
    case.remove();
}

#[test]
fn an_out_the_store_cannot_make_is_a_store_error_without_a_run_folder() {
    let case = Case::new("cli-results-store");
    // `out` is a file: the store cannot make the folder.
    fs::write(&case.out, b"").unwrap();
    let request = request(
        &case.test("nothing.hbt"),
        &case.dut("board_a.dut.toml"),
        &case.out,
    );
    let (result, out, err) = case.run(&request);
    let Err(CliError::Store(StoreError::Create { path, detail })) = &result else {
        panic!("{result:?}");
    };
    assert_eq!(
        result.as_ref().unwrap_err().exit_code(),
        ExitCode::Unconfirmed
    );
    assert!(out.is_empty());
    let said = lines_of(err.as_bytes());
    assert_eq!(
        said.last().unwrap(),
        &format!(
            "hbs: {}: 만들지 못했다: 엔진 원문: {detail}",
            path.display()
        )
    );
    assert!(
        !said
            .iter()
            .any(|line| line.starts_with("hbs: 기록이 미완이다")),
        "no run folder exists to be incomplete: {said:?}"
    );
    case.remove();
}

#[test]
fn a_simulator_that_cannot_be_launched_is_launch_failed() {
    // The install has the std pack but no `hbs-sim.exe`: `hbs_rpc` refuses the launch before
    // starting anything (`hbs_cli.md` 6.4).
    let case = Case::new("cli-results-launch");
    let request = request(
        &case.test("pass.hbt"),
        &case.dut("board_a.dut.toml"),
        &case.out,
    );
    let (result, out, err) = case.run(&request);
    assert_eq!(result, Ok(ExitCode::Errored));
    let folder = run_folder(&case.out);
    assert_eq!(
        lines_of(&out),
        [
            crate::support::profile_line("board_a"),
            format!("기록: {}", folder.display())
        ]
    );
    let lines = record_lines(&folder);
    assert_eq!(
        mask_header(&lines[0]).unwrap(),
        crate::support::archived_header(RUN_PASS.lines().next().unwrap())
    );
    let events: Vec<EventBody> = lines[1..]
        .iter()
        // A re-issued stage-1 record: its header declares no unit, so its table is the
        // product table.
        .map(|line| decode_line(line, &UnitTable::product()).unwrap().value.body)
        .collect();
    let [EventBody::Fault(fault), EventBody::Tail] = events.as_slice() else {
        panic!("{events:?}");
    };
    assert_eq!(fault.kind, FaultKind::LaunchFailed);
    assert_eq!((fault.at, fault.clock), (None, None));
    let detail = fault.detail.clone().unwrap();
    assert_eq!(detail.kind, "launch");
    let text = detail.text.unwrap();
    assert!(
        lines_of(err.as_bytes()).contains(&format!(
            "hbs: 시뮬레이터를 띄우지 못했다: {}: {text}",
            case.install.sim_host().display()
        )),
        "{err}"
    );
    case.remove();
}

#[test]
fn the_header_holds_the_inputs_as_given_the_version_received_and_the_run_names() {
    let case = Case::new("cli-results-header");
    // Paths as a request may give them: with a `.` segment, which neither the store nor the
    // record may take away.
    let given = case.project.join(".");
    let test = given.join("tests").join("nothing.hbt");
    let dut = given.join("duts").join("board_a.dut.toml");
    let mut out = Vec::new();
    let mut err = Vec::new();
    let result = hbs_cli::run(
        &request(&test, &dut, &case.out),
        &case.install,
        &hbs_cli::HostLimits::PRODUCT,
        "9.8.7-test",
        &mut out,
        &mut err,
    );
    assert_eq!(result, Ok(ExitCode::NothingRan));
    let folder = run_folder(&case.out);
    let header = header(&folder);
    assert_eq!(header.tool, tool("hbs".to_owned(), "9.8.7-test".to_owned()));
    // The model: the profile's folder as given and the profile's `sim` text
    // (`resolve_sibling`); the type: the install layout beside `hbs.exe` (`Install`).
    let model = format!(r"{}\board_a.sim.toml", text_of(&given.join("duts")));
    let types = Path::new(&case.root)
        .join("설치 폴더")
        .join("packs")
        .join("std")
        .join("types")
        .join("supply.type.toml");
    assert_eq!(
        input_paths(&header),
        [
            (InputKind::Test, text_of(&test)),
            (InputKind::Dut, text_of(&dut)),
            (InputKind::Sim, model),
            (InputKind::Type, text_of(&types)),
        ]
    );
    assert_run_names(&header, &folder);
    case.remove();
}
