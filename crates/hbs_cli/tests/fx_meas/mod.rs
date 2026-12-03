//! Package FX-MEAS (judgment 99): the line report through the real `hbs.exe` (`hbs export
//! --format csv-lines`, GEN-R-17) and the rail a role feeds (`$dut.role.<role>.rail.<field>`,
//! GEN-V-09) on the five boards of the regression fixture (`fixtures/s8/multi_profile`, its
//! board added in `multi_profile_variants/added`). Each test names the change it catches.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use hbs_testkit::{Bounded, run_bounded};

use crate::support::{self, PROGRAM, Simulator, case_folder, supervised};

mod group_file;

/// `hbs.exe` with `args`, in `cwd`, after the check of this PC's user pack place.
fn hbs(exe: &Path, args: &[OsString], cwd: &Path) -> Bounded {
    support::assert_user_place_holds_nothing();
    run_bounded(exe, args, cwd, b"", PROGRAM)
}

fn word(text: &str) -> OsString {
    OsString::from(text)
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// A run folder `records/<name>` with the record at `record` and, in `records/inputs`, the
/// run's copy of the test file at `test` named by its digest `hex`.
fn stored(records: &Path, name: &str, record: &str, test: &str, hex: &str) -> PathBuf {
    let folder = records.join(name);
    fs::create_dir_all(&folder).unwrap();
    fs::copy(support::in_repository(record), folder.join("run.jsonl")).unwrap();
    let inputs = records.join("inputs");
    fs::create_dir_all(&inputs).unwrap();
    fs::copy(support::in_repository(test), inputs.join(hex)).unwrap();
    folder
}

/// Acceptance 1 and the command line's part of acceptance 2: the real `hbs.exe` writes the hand
/// line report of the hand records of record version 1 (`suite`) and 3 (`sim_lost` cut by its
/// lost port, and `rails` with a measurement and the rail a role feeds), byte for byte, the same
/// bytes in either language, with nothing on stderr. Catches: a format the command line does
/// not take, bytes that follow the language, a report of the fold in place of the lines, a
/// record version the report does not read.
#[test]
fn the_line_report_of_hand_records_of_versions_1_and_3_is_the_hand_report() {
    if supervised("fx_meas::the_line_report_of_hand_records_of_versions_1_and_3_is_the_hand_report")
    {
        return;
    }
    let exe = Path::new(env!("CARGO_BIN_EXE_hbs"));
    let root = case_folder();
    let records = root.join("records");
    let cwd = root.join("caller");
    fs::create_dir_all(&cwd).unwrap();
    let cases = [
        (
            stored(
                &records,
                "suite",
                "fixtures/s2/runs/suite.run.jsonl",
                "fixtures/s2/example/tests/suite.hbt",
                "c5df6e40b9c880d5b10bc9723c612221bae45086bdbd5caf806008a3f2b1f5c2",
            ),
            hbs_record::fixtures::line_export_v2_of_v1(
                hbs_record::fixtures::LINES_SUITE,
                &[(27, "stimulus_unconfirmed")],
            ),
        ),
        (
            stored(
                &records,
                "sim_lost",
                "fixtures/s7/ports/sim_lost.run.jsonl",
                "fixtures/s1/project/tests/pass.hbt",
                "c47131d30694374a6d38dc6961e8ca7c109812a98edfc9d8ffea00d8eed8a53e",
            ),
            hbs_record::fixtures::line_export_v2_of_v1(
                hbs_record::fixtures::LINES_SIM_LOST_CUT,
                &[],
            ),
        ),
        (
            stored(
                &records,
                "rails",
                "fixtures/s9/measurements/rails.run.jsonl",
                "fixtures/s9/measurements/rails.hbt",
                "e2f088cbd2776c5e3929951ea3876f1b7d37fe6f42d5a4b60690e20ec0d1bb26",
            ),
            hbs_record::fixtures::line_export_v2_of_v1(hbs_record::fixtures::LINES_RAILS, &[]),
        ),
    ];
    for (folder, expected) in cases {
        for language in [None, Some("en"), Some("ko")] {
            let mut args = Vec::new();
            if let Some(code) = language {
                args.extend([word("--lang"), word(code)]);
            }
            args.extend([
                word("export"),
                folder.clone().into_os_string(),
                word("--format"),
                word("csv-lines"),
            ]);
            let out = hbs(exe, &args, &cwd);
            assert_eq!(out.exit_code, Some(0), "{}", text(&out.stderr));
            assert_eq!(text(&out.stdout), expected, "{}", folder.display());
            assert!(out.stderr.is_empty(), "{}", text(&out.stderr));
        }
    }
}

/// The hand record `rails` is what the real `hbs.exe` and simulator write for its test with
/// `board_a`: a real run's line report is the hand report of that record, byte for byte (the
/// report holds no masked member of the header). Catches: a hand record no run writes (a line
/// numbered or valued otherwise), so that its hand report would hold nothing real.
#[test]
fn a_real_run_of_the_rails_test_gives_the_hand_report_of_its_record() {
    if supervised("fx_meas::a_real_run_of_the_rails_test_gives_the_hand_report_of_its_record") {
        return;
    }
    let case = case_folder();
    let exe = support::install(&case.join("install"), Simulator::Real);
    let project = case.join("project");
    for (from, to) in [
        ("fixtures/s9/measurements/rails.hbt", "tests"),
        ("fixtures/s1/project/duts/board_a.dut.toml", "duts"),
        ("fixtures/s1/project/duts/board_a.sim.toml", "duts"),
    ] {
        let from = support::in_repository(from);
        let folder = project.join(to);
        fs::create_dir_all(&folder).unwrap();
        fs::copy(&from, folder.join(from.file_name().unwrap())).unwrap();
    }
    let out = project.join("runs");
    let ran = hbs(
        &exe,
        &[
            word("run"),
            word("tests/rails.hbt"),
            word("--dut"),
            word("duts/board_a.dut.toml"),
            word("--simulated"),
            word("--out"),
            out.clone().into_os_string(),
        ],
        &project,
    );
    // The range of line 19 fails: exit 1.
    assert_eq!(ran.exit_code, Some(1), "{}", text(&ran.stderr));
    let folder = fs::read_dir(&out)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.join("run.jsonl").is_file())
        .unwrap();
    let report = hbs(
        &exe,
        &[
            word("export"),
            folder.into_os_string(),
            word("--format"),
            word("csv-lines"),
        ],
        &project,
    );
    assert_eq!(report.exit_code, Some(0), "{}", text(&report.stderr));
    assert_eq!(
        text(&report.stdout),
        hbs_record::fixtures::line_export_v2_of_v1(hbs_record::fixtures::LINES_RAILS, &[])
    );
}

/// The report of export version 2 of the same record is still its own format beside the new
/// one, and a format the command line does not know is a usage error that writes nothing.
/// Catches: `csv` turned into the line report, an unknown format taken as one of the three.
#[test]
fn the_other_formats_stay_and_an_unknown_one_is_a_usage_error() {
    if supervised("fx_meas::the_other_formats_stay_and_an_unknown_one_is_a_usage_error") {
        return;
    }
    let exe = Path::new(env!("CARGO_BIN_EXE_hbs"));
    let root = case_folder();
    let folder = stored(
        &root.join("records"),
        "rails",
        "fixtures/s9/measurements/rails.run.jsonl",
        "fixtures/s9/measurements/rails.hbt",
        "e2f088cbd2776c5e3929951ea3876f1b7d37fe6f42d5a4b60690e20ec0d1bb26",
    );
    let export = |format: &str| {
        hbs(
            exe,
            &[
                word("--lang"),
                word("en"),
                word("export"),
                folder.clone().into_os_string(),
                word("--format"),
                word(format),
            ],
            &root,
        )
    };
    let csv = export("csv");
    assert_eq!(csv.exit_code, Some(0), "{}", text(&csv.stderr));
    let csv = text(&csv.stdout);
    assert!(
        csv.starts_with("export_version,kind,source,rehearsal,file,line,id,title,verdict,"),
        "{csv}"
    );
    assert!(
        csv.contains(",test,simulated,false,tests/rails.hbt,11,rails,Rail and measurements,fail,"),
        "{csv}"
    );
    for unknown in ["lines", "csv-line", "CSV-LINES"] {
        let refused = export(unknown);
        assert_eq!(refused.exit_code, Some(2), "{unknown}");
        assert!(refused.stdout.is_empty(), "{unknown}");
        assert!(
            text(&refused.stderr).contains("--format"),
            "{unknown}: {}",
            text(&refused.stderr)
        );
    }
}

/// FX-MEAS2 (FX-MEAS request 2): a usage error of `export` ends with the usage line that names
/// the three formats, in the chosen language, as `hbs help` does (`tests/fx_cli`). Catches: the
/// usage line `junit|csv` that left the line report out, a usage line in the other language.
#[test]
fn a_usage_error_of_export_names_the_three_formats_in_the_chosen_language() {
    if supervised("fx_meas::a_usage_error_of_export_names_the_three_formats_in_the_chosen_language")
    {
        return;
    }
    let exe = Path::new(env!("CARGO_BIN_EXE_hbs"));
    let root = case_folder();
    let english = "Usage: hbs export <run-folder>... --format junit|csv|csv-lines";
    for (language, usage) in [
        (None, english),
        (Some("en"), english),
        (
            Some("ko"),
            "사용법: hbs export <실행 폴더>... --format junit|csv|csv-lines",
        ),
    ] {
        let mut args = Vec::new();
        if let Some(code) = language {
            args.extend([word("--lang"), word(code)]);
        }
        args.extend([
            word("export"),
            root.clone().into_os_string(),
            word("--format"),
            word("lines"),
        ]);
        let refused = hbs(exe, &args, &root);
        assert_eq!(refused.exit_code, Some(2), "{language:?}");
        assert!(refused.stdout.is_empty(), "{language:?}");
        let stderr = text(&refused.stderr);
        assert_eq!(stderr.lines().last(), Some(usage), "{language:?}: {stderr}");
    }
}

/// The five boards of the regression fixture (`nova_base`, `nova_a`, `nova_b`, `orion` and the
/// added `nova_c`) and the rail the supply role feeds on each.
const BOARDS: [(&str, &str, &str, bool); 5] = [
    // board, the minimum of the rail `main` feeds, the supply's voltage, the family test runs
    ("nova_base", "9 V", "12", true),
    ("nova_a", "9 V", "12", true),
    ("nova_b", "18 V", "24", true),
    ("nova_c", "9 V", "12", false),
    ("orion", "4.5 V", "5", false),
];

/// Acceptance 3 and 4: the common test `all_boards.hbt` watches the supply against
/// `$dut.role.main.rail.min`, the rail the role `main` feeds on each board (`vbat` of the nova
/// family at 9 V, the one `nova_b` writes at 18 V, `v5` of orion at 4.5 V), where it named the
/// variable `rail_floor` every profile repeated before. On all five boards the plan binds that
/// board's own rail, the run answers as the hand expectation and the line report of the run
/// shows the watched line with its source and the voltage it read. Catches: the path refused
/// (the gap of GEN-V-09), a rail of another board or layer (`nova_b` reading 9 V), a board
/// whose run changed with the path, a report that does not name the bound's source.
#[test]
fn the_common_test_reads_the_rail_each_board_feeds_on_all_five_boards() {
    if supervised("fx_meas::the_common_test_reads_the_rail_each_board_feeds_on_all_five_boards") {
        return;
    }
    let case = case_folder();
    let exe = support::install(&case.join("install"), Simulator::Real);
    let project = case.join("project");
    support::copy_tree(
        &support::in_repository("fixtures/s8/multi_profile"),
        &project,
    );
    fs::copy(
        support::in_repository("fixtures/s8/multi_profile_variants/added/duts/nova_c.dut.toml"),
        project.join("duts").join("nova_c.dut.toml"),
    )
    .unwrap();
    let common = fs::read_to_string(project.join("tests").join("all_boards.hbt")).unwrap();
    let watched = common
        .lines()
        .position(|line| line == "  watch always main.voltage > $dut.role.main.rail.min")
        .map(|at| at + 1)
        .unwrap();
    assert!(!common.contains("rail_floor"), "{common}");
    for (board, floor, supply, family) in BOARDS {
        let profile = format!("duts/{board}.dut.toml");
        let run = |command: &str, more: &[OsString]| {
            let mut args = vec![
                word("--lang"),
                word("en"),
                word(command),
                word("tests/all_boards.hbt"),
                word("--dut"),
                word(&profile),
            ];
            args.extend(more.iter().cloned());
            hbs(&exe, &args, &project)
        };
        let check = run("check", &[]);
        assert_eq!(check.exit_code, Some(0), "{board}: {}", text(&check.stderr));
        let plan = run("plan", &[]);
        assert_eq!(plan.exit_code, Some(0), "{board}: {}", text(&plan.stderr));
        let bound = format!("$dut.role.main.rail.min({floor})");
        assert!(
            text(&plan.stdout).contains(&bound),
            "{board}: {}",
            text(&plan.stdout)
        );
        let out = project.join("runs").join(board);
        let ran = run(
            "run",
            &[
                word("--simulated"),
                word("--out"),
                out.clone().into_os_string(),
            ],
        );
        assert_eq!(ran.exit_code, Some(0), "{board}: {}", text(&ran.stderr));
        let verdicts: Vec<String> = text(&ran.stdout)
            .lines()
            .filter(|line| line.starts_with("[Simulation run] ") && line.contains(": "))
            .filter(|line| !line.contains("DUT profile"))
            .map(str::to_owned)
            .collect();
        let light = if family {
            "[Simulation run] Passed: Light sensor on the nova fixture"
        } else {
            "[Simulation run] Skipped (Required feature missing): Light sensor on the nova fixture"
        };
        assert_eq!(
            verdicts,
            [
                "[Simulation run] Passed: Boot and idle current",
                "[Simulation run] Passed: Test point voltage",
                "[Simulation run] Passed: Measurement series",
                "[Simulation run] Passed: Soak without panic",
                light,
            ],
            "{board}"
        );
        let folder = fs::read_dir(&out).unwrap().next().unwrap().unwrap().path();
        let report = hbs(
            &exe,
            &[
                word("export"),
                folder.into_os_string(),
                word("--format"),
                word("csv-lines"),
            ],
            &project,
        );
        assert_eq!(
            report.exit_code,
            Some(0),
            "{board}: {}",
            text(&report.stderr)
        );
        let report = text(&report.stdout);
        let rows: Vec<Vec<&str>> = report
            .split("\r\n")
            .skip(1)
            .filter(|row| !row.is_empty())
            .map(|row| row.split(',').collect())
            .collect();
        let watched_line = watched.to_string();
        let watch: Vec<&Vec<&str>> = rows
            .iter()
            .filter(|row| {
                row.get(11) == Some(&"tests/all_boards.hbt")
                    && row.get(12) == Some(&watched_line.as_str())
            })
            .collect();
        let [watch] = watch.as_slice() else {
            panic!("{board}: one row of line {watched}: {report}");
        };
        // dut, title; kind, mode, verdict; value, unit; op, min, min_from.
        assert_eq!(
            [
                watch[3], watch[7], watch[9], watch[14], watch[16], watch[18], watch[19],
                watch[22], watch[23], watch[25]
            ],
            [
                board,
                "Soak without panic",
                "verdict",
                "watch_always",
                "pass",
                supply,
                "V",
                ">",
                "",
                "role.main.rail.min"
            ],
            "{board}: {report}"
        );
        // The measurement of `let v = meter.dcv`, three rounds, is in the report.
        assert_eq!(
            rows.iter()
                .filter(|row| row.get(9) == Some(&"measurement") && row.get(15) == Some(&"v"))
                .count(),
            3,
            "{board}: {report}"
        );
    }
}
