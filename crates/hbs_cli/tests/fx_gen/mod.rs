//! Package FX-GEN (judgment 99): the test project of the generality review as a regression
//! fixture (`fixtures/s8/multi_profile`, GEN-V and GEN-X merged). Each test copies the project
//! into its case folder and runs the real `hbs.exe` with the real simulator over a table of
//! test file × DUT profile: `fmt --check`, `check`, `plan`, `run --simulated` and, when the run
//! wrote a record, `export --format junit` and `--format csv`. The exit codes, the verdict
//! lines of the run and the key columns of the exported rows (test, verdict, DUT profile) are
//! held against the hand-written expectation of each cell. The variants change a copy (a board
//! removed, a board added, the common group edited, the pack's descriptor broken) and run again.
//!
//! A code command `host_only` runs in a simulation (judgment D-8: FX-ENG3 the engine and
//! preflight, FX-SIMCMD the host) when this PC permits its pack, by the bench's rule; the real
//! `hbs.exe` reads this PC's store, which permits no pack of the fixture, so its run is refused
//! as `code-host-unavailable` with that reason (`fx_simcmd` runs one to its end with a store that
//! permits it). That cell depends on the machine (the kind of S3-CS; the FR judgment on the
//! FX-SIMCMD requests): its expectation holds while this PC's machine store does not permit the
//! pack `lab`. If the owner permits `lab` on this PC, the run starts the command and the cell's
//! expectation changes (`fixtures/README.md`, `s8/multi_profile`). A run of a farther layer's
//! procedure file runs since the record names every
//! procedure file (judgment D-22, record version 3, FX-GEN2). A negative limit at run time is
//! the guard's since FX-ENG2 (judgment D-25).

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use hbs_testkit::{Bounded, run_bounded};

use crate::support::{self, PROGRAM, Simulator, case_folder, supervised};

mod fx_gen2;

/// `hbs.exe --lang en` with `args`, in `cwd`.
fn hbs(exe: &Path, args: &[&OsString], cwd: &Path) -> Bounded {
    support::assert_user_place_holds_nothing();
    let mut all = vec![OsString::from("--lang"), OsString::from("en")];
    all.extend(args.iter().map(|arg| (*arg).clone()));
    run_bounded(exe, &all, cwd, b"", PROGRAM)
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// An install with the real simulator and a copy of the fixture project beside it.
fn layout(case: &Path) -> (PathBuf, PathBuf) {
    let exe = support::install(&case.join("install"), Simulator::Real);
    let project = case.join("project");
    support::copy_tree(
        &support::in_repository("fixtures/s8/multi_profile"),
        &project,
    );
    (exe, project)
}

/// The exit codes of the two exports and the key columns of the CSV rows (kind, title,
/// verdict, DUT profile).
type Exported = (Option<i64>, Option<i64>, Vec<[String; 4]>);

/// What one cell of the table answered.
struct Ran {
    /// `fmt --check`, `check`, `plan`, `run`.
    codes: [Option<i64>; 4],
    check_err: String,
    plan_out: String,
    run_out: Vec<String>,
    run_err: String,
    /// When the run wrote a record: the exit codes of the two exports and the key columns of
    /// the CSV rows (kind, title, verdict, DUT profile).
    export: Option<Exported>,
}

/// The six commands of one cell: `tests/<file>.hbt` with `duts/<dut>.dut.toml`.
fn cell(exe: &Path, project: &Path, file: &str, dut: &str) -> Ran {
    let test = project
        .join("tests")
        .join(format!("{file}.hbt"))
        .into_os_string();
    let profile = project
        .join("duts")
        .join(format!("{dut}.dut.toml"))
        .into_os_string();
    let out = project.join("runs").join(format!("{file}-{dut}"));
    let word = |text: &str| OsString::from(text);
    let fmt = hbs(exe, &[&word("fmt"), &test, &word("--check")], project);
    let check = hbs(
        exe,
        &[&word("check"), &test, &word("--dut"), &profile],
        project,
    );
    let plan = hbs(
        exe,
        &[&word("plan"), &test, &word("--dut"), &profile],
        project,
    );
    let run = hbs(
        exe,
        &[
            &word("run"),
            &test,
            &word("--dut"),
            &profile,
            &word("--simulated"),
            &word("--out"),
            &out.clone().into_os_string(),
        ],
        project,
    );
    let folder = fs::read_dir(&out).ok().and_then(|mut entries| {
        entries
            .next()
            .map(|entry| entry.unwrap().path())
            .filter(|folder| folder.join("run.jsonl").is_file())
    });
    let export = folder.map(|folder| {
        let folder = folder.into_os_string();
        let junit = hbs(
            exe,
            &[&word("export"), &folder, &word("--format"), &word("junit")],
            project,
        );
        let csv = hbs(
            exe,
            &[&word("export"), &folder, &word("--format"), &word("csv")],
            project,
        );
        let rows = text(&csv.stdout)
            .lines()
            .skip(1)
            .map(|row| {
                let columns: Vec<&str> = row.split(',').collect();
                [1, 7, 8, 12].map(|at| columns.get(at).copied().unwrap_or("").to_owned())
            })
            .collect();
        (junit.exit_code, csv.exit_code, rows)
    });
    Ran {
        codes: [
            fmt.exit_code,
            check.exit_code,
            plan.exit_code,
            run.exit_code,
        ],
        check_err: text(&check.stderr),
        plan_out: text(&plan.stdout),
        run_out: text(&run.stdout)
            .lines()
            .filter(|line| line.starts_with("[Simulation run]"))
            .map(str::to_owned)
            .collect(),
        run_err: text(&run.stderr),
        export,
    }
}

/// One expected cell: the four exit codes, the verdict lines of the run (`<word>: <title>`
/// after `[Simulation run] `, after the run's line of its DUT profile when it wrote a record),
/// and whether the run wrote a record. The exported rows are the
/// verdict lines again (`pass`, `fail`, `no_verdict`, `error`, `skipped`) with the DUT profile;
/// a run refused before its tests is the one `run` row `error`.
struct Expect {
    file: &'static str,
    dut: &'static str,
    codes: [i64; 4],
    lines: &'static [&'static str],
    record: bool,
}

const fn expect(
    file: &'static str,
    dut: &'static str,
    codes: [i64; 4],
    lines: &'static [&'static str],
    record: bool,
) -> Expect {
    Expect {
        file,
        dut,
        codes,
        lines,
        record,
    }
}

/// The export verdict word of a run line's verdict.
fn exported(line: &str) -> (&str, &str) {
    let (word, title) = line.split_once(": ").unwrap();
    let verdict = match word {
        "Passed" => "pass",
        "Failed" => "fail",
        "No verdict" => "no_verdict",
        "Error" => "error",
        skipped if skipped.starts_with("Skipped") => "skipped",
        other => panic!("{other}"),
    };
    (verdict, title)
}

/// Runs every cell of `table` and holds it against its expectation.
fn hold(exe: &Path, project: &Path, table: &[Expect]) -> Vec<Ran> {
    let mut answers = Vec::new();
    for want in table {
        let ran = cell(exe, project, want.file, want.dut);
        let at = format!("{} × {}", want.file, want.dut);
        assert_eq!(
            ran.codes,
            want.codes.map(Some),
            "{at}: check {} run {}",
            ran.check_err,
            ran.run_err
        );
        // A run that wrote a record shows its DUT profile once, before its verdict lines
        // (FX-STOP, `hbs_cli.md` 7.5); FX-GEN was written before it (FX-ENG2 fixes the merge).
        let profile = want
            .record
            .then(|| format!("[Simulation run] DUT profile: {}", want.dut));
        let lines: Vec<String> = profile
            .into_iter()
            .chain(
                want.lines
                    .iter()
                    .map(|line| format!("[Simulation run] {line}")),
            )
            .collect();
        assert_eq!(ran.run_out, lines, "{at}: {}", ran.run_err);
        match (&ran.export, want.record) {
            (Some((junit, csv, rows)), true) => {
                assert_eq!((*junit, *csv), (Some(0), Some(0)), "{at}");
                let wanted: Vec<[String; 4]> = if want.lines.is_empty() {
                    vec![["run", "", "error", want.dut].map(str::to_owned)]
                } else {
                    want.lines
                        .iter()
                        .map(|line| {
                            let (verdict, title) = exported(line);
                            ["test", title, verdict, want.dut].map(str::to_owned)
                        })
                        .collect()
                };
                assert_eq!(rows, &wanted, "{at}");
            }
            (None, false) => {}
            (export, record) => panic!("{at}: record {record}, export {:?}", export.is_some()),
        }
        answers.push(ran);
    }
    answers
}

const BOOT: [&str; 5] = [
    "Passed: Boot and idle current",
    "Passed: Test point voltage",
    "Passed: Measurement series",
    "Passed: Soak without panic",
    "Passed: Light sensor on the nova fixture",
];

const BOOT_ORION: [&str; 5] = [
    "Passed: Boot and idle current",
    "Passed: Test point voltage",
    "Passed: Measurement series",
    "Passed: Soak without panic",
    "Skipped (Required feature missing): Light sensor on the nova fixture",
];

const NEGATIVES: [&str; 3] = [
    "Failed: Deliberate current failure",
    "Failed: Line that never comes",
    "No verdict: Nothing judged",
];

/// The files every board runs: one test file for every board (its own procedure `dut.boot`
/// and its own values), deliberate failures, a family test beside a test of every board, and a
/// static limit that differs by board. Catches: a board whose procedure or values are not its
/// own, a listed family profile that stops the other boards (D-19, D-21), a limit of another
/// board.
#[test]
fn the_common_files_run_on_every_board_with_its_own_procedures_and_values() {
    if supervised("fx_gen::the_common_files_run_on_every_board_with_its_own_procedures_and_values")
    {
        return;
    }
    let (exe, project) = layout(&case_folder());
    hold(
        &exe,
        &project,
        &[
            expect("all_boards", "nova_a", [0, 0, 0, 0], &BOOT, true),
            expect("all_boards", "nova_b", [0, 0, 0, 0], &BOOT, true),
            expect("all_boards", "orion", [0, 0, 0, 0], &BOOT_ORION, true),
            expect("negatives", "nova_a", [0, 0, 0, 1], &NEGATIVES, true),
            expect("negatives", "nova_b", [0, 0, 0, 1], &NEGATIVES, true),
            expect("negatives", "orion", [0, 0, 0, 1], &NEGATIVES, true),
            expect(
                "listed",
                "nova_a",
                [0, 0, 0, 0],
                &["Passed: Family selection", "Passed: Any board"],
                true,
            ),
            expect(
                "listed",
                "orion",
                [0, 0, 0, 0],
                &[
                    "Skipped (Not applicable): Family selection",
                    "Passed: Any board",
                ],
                true,
            ),
            expect("limits_static", "nova_a", [0, 1, 1, 2], &[], true),
            expect(
                "limits_static",
                "nova_b",
                [0, 0, 0, 0],
                &["Passed: Twenty volts on the rail"],
                true,
            ),
            expect("limits_static", "orion", [0, 1, 1, 2], &[], true),
        ],
    );
}

/// The files of some boards: on the other boards their tests are skipped with the reason, and
/// a role only those tests use is no error (D-20): orion runs the CAN file, the nova boards the
/// orion file, and both exit 3 (no test ran). A `duts` line of two profiles calls `dut.boot`
/// (D-19). nova_b's heartbeat fails by the design (a window under `call` opens when the call
/// ends, GEN-V-10). Catches: `role-undeclared` on the `uses` line of a role of the other board,
/// `unresolved` for the second profile's `dut.boot`.
#[test]
fn files_of_some_boards_skip_on_the_others_without_an_error() {
    if supervised("fx_gen::files_of_some_boards_skip_on_the_others_without_an_error") {
        return;
    }
    let (exe, project) = layout(&case_folder());
    let orion_skips: &[&str] = &[
        "Skipped (Not applicable): Button self test",
        "Skipped (Not applicable): Pull-up edge after power",
        "Skipped (Not applicable): Toggle and pulse",
        "Skipped (Not applicable): Meter overload event",
    ];
    let ran = hold(
        &exe,
        &project,
        &[
            expect(
                "nova_can",
                "nova_a",
                [0, 0, 0, 0],
                &[
                    "Passed: Heartbeat frame",
                    "Passed: Boot on both nova boards",
                    "Passed: Bus quiet while powered off",
                ],
                true,
            ),
            expect(
                "nova_can",
                "nova_b",
                [0, 0, 0, 1],
                &[
                    "Failed: Heartbeat frame",
                    "Passed: Boot on both nova boards",
                    "Passed: Bus quiet while powered off",
                ],
                true,
            ),
            expect(
                "nova_can",
                "orion",
                [0, 0, 0, 3],
                &[
                    "Skipped (Required feature missing): Heartbeat frame",
                    "Skipped (Not applicable): Boot on both nova boards",
                    "Skipped (Not applicable): Bus quiet while powered off",
                ],
                true,
            ),
            expect("orion_io", "nova_a", [0, 0, 0, 3], orion_skips, true),
            expect("orion_io", "nova_b", [0, 0, 0, 3], orion_skips, true),
            expect(
                "orion_io",
                "orion",
                [0, 0, 0, 0],
                &[
                    "Passed: Button self test",
                    "Passed: Pull-up edge after power",
                    "Passed: Toggle and pulse",
                    "Passed: Meter overload event",
                ],
                true,
            ),
            expect(
                "limits_orion",
                "nova_a",
                [0, 0, 0, 3],
                &["Skipped (Not applicable): Reference from a measured value"],
                true,
            ),
            expect(
                "limits_orion",
                "orion",
                [0, 0, 0, 2],
                &["Error: Reference from a measured value"],
                true,
            ),
        ],
    );
    for answer in &ran {
        assert!(
            !answer.check_err.contains("role-undeclared"),
            "{}",
            answer.check_err
        );
    }
}

/// D-19, D-22, D-23: each listed profile is held against its own procedure files and roles,
/// with words that name the profile; a procedure file's import and a farther layer's procedure
/// file give their groups, and a run runs their lines (FX-GEN2: the record names every
/// procedure file it used, `fx_gen2::procedures`). Catches: a listed profile's procedure file
/// not read, `unresolved` for an imported or inherited group, a run that stops on a farther
/// layer's or an imported procedure file.
#[test]
fn each_profile_has_its_own_procedures_and_roles() {
    if supervised("fx_gen::each_profile_has_its_own_procedures_and_roles") {
        return;
    }
    let (exe, project) = layout(&case_folder());
    let ran = hold(
        &exe,
        &project,
        &[
            expect(
                "procedures",
                "nova_a",
                [0, 0, 0, 0],
                &[
                    "Passed: Family settle",
                    "Skipped (Not applicable): Purge from the family",
                ],
                true,
            ),
            expect(
                "procedures",
                "nova_b",
                [0, 0, 0, 0],
                &["Passed: Family settle", "No verdict: Purge from the family"],
                true,
            ),
            expect(
                "procedures",
                "orion",
                [0, 0, 0, 3],
                &[
                    "Skipped (Not applicable): Family settle",
                    "Skipped (Not applicable): Purge from the family",
                ],
                true,
            ),
            expect("selftest_listed", "nova_a", [0, 1, 1, 2], &[], true),
            expect("selftest_listed", "orion", [0, 1, 1, 2], &[], true),
        ],
    );
    for answer in &ran[..2] {
        assert!(
            !answer.run_err.contains("Unavailable"),
            "{}",
            answer.run_err
        );
    }
    // nova_b's plan expands `settle` from the import of its parent layer's procedure file and
    // `purge` from that file (D-22).
    assert!(
        ran[1].plan_out.contains("wait 12 ms"),
        "{}",
        ran[1].plan_out
    );
    // On nova_a and on orion, where nova_a is a listed profile, the procedure is said missing
    // in nova_a's own procedure file; the listed nova_a's missing role is said with its name.
    for answer in &ran[3..] {
        assert!(
            answer
                .check_err
                .contains("DUT profile nova_a: its procedure file has no group selftest."),
            "{}",
            answer.check_err
        );
    }
    assert!(
        ran[3].check_err.contains("error[role-undeclared]"),
        "{}",
        ran[3].check_err
    );
    assert!(
        ran[4]
            .check_err
            .contains("error[role-undeclared] DUT profile nova_a does not declare the role btn."),
        "{}",
        ran[4].check_err
    );
}

/// The types of the project pack: a gauge type that reads kPa another type file of the pack
/// declares (D-24); a negative setpoint under a limit whose `min` is below zero, which the plan
/// and the engine's guard take (D-25, the guard since FX-ENG2: the test has no judging line, so
/// it has no verdict); a `host_only` code command a simulation runs (D-8) when this PC permits
/// its pack, which `hbs run --simulated` refuses as `code-host-unavailable` with the reason that
/// this PC does not permit the fixture's pack (the run would start the command otherwise: the
/// cell depends on this PC's machine store not permitting `lab`, see the module's note);
/// unresolved lines; orion, which has no cell, holds the test that applies to it as an error.
/// Catches: the gauge type removed by a file-scoped unit rule, `limit-negative` in the plan of
/// the nova boards, the guard's `negative` refusal of -1 kPa under min -2 kPa (the error of
/// before FX-ENG2), `cannot-simulate` for a `host_only` code command (the answer of before
/// FX-ENG3, against judgment D-8), and a refusal without the pack's reason (the answer of before
/// FX-SIMCMD, whose host admitted no code command in a simulation).
#[test]
fn the_pack_types_at_run_time() {
    if supervised("fx_gen::the_pack_types_at_run_time") {
        return;
    }
    let (exe, project) = layout(&case_folder());
    let ran = hold(
        &exe,
        &project,
        &[
            expect(
                "cell",
                "nova_a",
                [0, 0, 0, 0],
                &["Passed: Cell commands"],
                true,
            ),
            expect(
                "cell",
                "nova_b",
                [0, 0, 0, 0],
                &["Passed: Cell commands"],
                true,
            ),
            expect("cell", "orion", [0, 1, 1, 2], &[], true),
            // D-25: the guard takes -1 kPa under min -2 kPa (FX-ENG2).
            expect(
                "signed",
                "nova_a",
                [0, 0, 0, 0],
                &["No verdict: Vacuum setpoint"],
                true,
            ),
            expect("signed", "orion", [0, 1, 1, 2], &[], true),
            // D-8: `host_only` runs in a simulation when this PC permits its pack; this PC's
            // store permits no pack of the fixture, so preflight refuses it with that reason.
            expect("code", "nova_a", [0, 0, 0, 2], &[], true),
            expect("broken", "nova_a", [0, 1, 1, 2], &[], true),
            expect("broken", "orion", [0, 1, 1, 2], &[], true),
        ],
    );
    assert!(
        !ran[3].check_err.contains("limit-negative"),
        "{}",
        ran[3].check_err
    );
    assert!(
        ran[5].run_err.contains(
            "code-host-unavailable: lab.sample@1: the selected pack is not permitted to run"
        ) && !ran[5].run_err.contains("cannot-simulate"),
        "{}",
        ran[5].run_err
    );
}

/// A board removed (nova_b and its procedure file): the files that name it in `duts` warn on
/// that name with its cause and still run on the boards that remain (D-21); the removed board
/// itself is a load error. Catches: the error of before that refused the whole file.
#[test]
fn a_removed_board_leaves_a_warning_and_the_others_run() {
    if supervised("fx_gen::a_removed_board_leaves_a_warning_and_the_others_run") {
        return;
    }
    let (exe, project) = layout(&case_folder());
    let profile = project.join("duts").join("nova_b.dut.toml");
    fs::remove_file(&profile).unwrap();
    fs::remove_file(project.join("duts").join("nova_b.proc.hbt")).unwrap();
    let ran = hold(
        &exe,
        &project,
        &[
            expect(
                "listed",
                "nova_a",
                [0, 0, 0, 0],
                &["Passed: Family selection", "Passed: Any board"],
                true,
            ),
            expect(
                "nova_can",
                "nova_a",
                [0, 0, 0, 0],
                &[
                    "Passed: Heartbeat frame",
                    "Passed: Boot on both nova boards",
                    "Passed: Bus quiet while powered off",
                ],
                true,
            ),
            expect("all_boards", "orion", [0, 0, 0, 0], &BOOT_ORION, true),
        ],
    );
    for answer in &ran[..2] {
        assert!(
            answer.check_err.contains(
                "warning[dut-profile-unknown] DUT profile nova_b: missing (there is no profile of this name)."
            ),
            "{}",
            answer.check_err
        );
    }
    let check = hbs(
        &exe,
        &[
            &OsString::from("check"),
            &project.join("tests").join("listed.hbt").into_os_string(),
            &OsString::from("--dut"),
            &profile.into_os_string(),
        ],
        &project,
    );
    assert_eq!(check.exit_code, Some(2));
}

/// A board added: nova_c extends nova_base and writes `features = ["can_bus"]`, which leaves
/// out `nova_family` (the hint `features-dropped`, D-27); it runs every common file, its
/// family-only test is skipped, and the boards there before answer as before. Catches: an
/// added board that needs code, a feature lost without a word.
#[test]
fn an_added_board_runs_the_common_files_and_names_the_features_it_drops() {
    if supervised("fx_gen::an_added_board_runs_the_common_files_and_names_the_features_it_drops") {
        return;
    }
    let (exe, project) = layout(&case_folder());
    fs::copy(
        support::in_repository("fixtures/s8/multi_profile_variants/added/duts/nova_c.dut.toml"),
        project.join("duts").join("nova_c.dut.toml"),
    )
    .unwrap();
    let ran = hold(
        &exe,
        &project,
        &[
            expect(
                "all_boards",
                "nova_c",
                [0, 0, 0, 0],
                &[
                    "Passed: Boot and idle current",
                    "Passed: Test point voltage",
                    "Passed: Measurement series",
                    "Passed: Soak without panic",
                    "Skipped (Required feature missing): Light sensor on the nova fixture",
                ],
                true,
            ),
            expect(
                "nova_can",
                "nova_c",
                [0, 0, 0, 0],
                &[
                    "Passed: Heartbeat frame",
                    "Skipped (Not applicable): Boot on both nova boards",
                    "Skipped (Not applicable): Bus quiet while powered off",
                ],
                true,
            ),
            expect("all_boards", "nova_a", [0, 0, 0, 0], &BOOT, true),
        ],
    );
    assert!(
        ran[0].check_err.contains("features-dropped")
            && ran[0].check_err.contains("nova_family (nova_base)"),
        "{}",
        ran[0].check_err
    );
}

/// The common group edited once (`commands/common.hbt` gains a wait): every board's plan has
/// it and every board still runs. The pack's descriptor broken (the safe verb's `send` taken
/// out): `hbs check` counts the problem of the pack the project pins (GEN-V-13). A test that
/// writes more record lines than a record holds is warned by the plan (GEN-R-19). Catches: a
/// common edit that one board does not see, a pinned pack's problem that leaves the check
/// clean, a record limit found only at run time.
#[test]
fn a_common_edit_reaches_every_board_and_the_pack_and_record_limits_are_told() {
    if supervised(
        "fx_gen::a_common_edit_reaches_every_board_and_the_pack_and_record_limits_are_told",
    ) {
        return;
    }
    let (exe, project) = layout(&case_folder());
    fs::copy(
        support::in_repository("fixtures/s8/multi_profile_variants/edited/commands/common.hbt"),
        project.join("commands").join("common.hbt"),
    )
    .unwrap();
    let ran = hold(
        &exe,
        &project,
        &[
            expect("all_boards", "nova_a", [0, 0, 0, 0], &BOOT, true),
            expect("all_boards", "orion", [0, 0, 0, 0], &BOOT_ORION, true),
        ],
    );
    for answer in &ran {
        assert!(answer.plan_out.contains("wait 5 ms"), "{}", answer.plan_out);
    }
    // GEN-R-19.
    fs::write(
        project.join("tests").join("soak_long.hbt"),
        "uses supply main\n\ntest Long soak\n  repeat 600000\n    main.off\n    wait 1 ms\n",
    )
    .unwrap();
    let word = |text: &str| OsString::from(text);
    let dut = project
        .join("duts")
        .join("nova_a.dut.toml")
        .into_os_string();
    let long = project.join("tests").join("soak_long.hbt").into_os_string();
    let check = hbs(
        &exe,
        &[&word("check"), &long, &word("--dut"), &dut],
        &project,
    );
    assert_eq!(check.exit_code, Some(0), "{}", text(&check.stderr));
    assert!(
        text(&check.stderr).contains(
            "warning[record-lines-exceeded] A run of this test writes at least 1200000 record lines; a record holds 1000000."
        ),
        "{}",
        text(&check.stderr)
    );
    // GEN-V-13.
    let descriptor = project.join(".hbstudio/packs/lab/dmm.driver.toml");
    let written = fs::read_to_string(&descriptor).unwrap();
    assert!(written.contains("[verb.idle]\nsend = \"CONF:IDLE\"\n"));
    fs::write(
        &descriptor,
        written.replace("[verb.idle]\nsend = \"CONF:IDLE\"\n", ""),
    )
    .unwrap();
    let all = project
        .join("tests")
        .join("all_boards.hbt")
        .into_os_string();
    let check = hbs(
        &exe,
        &[&word("check"), &all, &word("--dut"), &dut],
        &project,
    );
    assert!(
        text(&check.stderr).contains("safe-verb-missing"),
        "{}",
        text(&check.stderr)
    );
    assert_eq!(check.exit_code, Some(1), "{}", text(&check.stderr));
}
