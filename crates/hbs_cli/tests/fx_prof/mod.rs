//! Package FX-PROF (judgment 99: D-28 and the second part of GEN-V-13): the profile axis on the
//! command line and the bench file check.
//!
//! - `args`: `parse_args` takes `--dut` more than once for `run --simulated` and `check`, one
//!   `--dut` for `plan` and a bench run, and the form `check --bench <file>` (`hbs_cli.md`
//!   20.3.1, 20.5.2).
//! - Here: `hbs run … --simulated` with several `--dut` on the real `hbs.exe` and the real
//!   simulator, over a copy of the regression fixture `fixtures/s8/multi_profile` (judgment
//!   D-28, `hbs_cli.md` 20.7.1).
//! - `check`: `hbs check` with several `--dut` (20.5.3).
//! - `bench`: `hbs check --bench` on bench files written for the fixture project (this folder's
//!   `*.bench.toml`, by hand), and on copies with a profile removed (20.5.2).
//!
//! Every process test starts its processes and waits for their end (exit, EOF): no sleep. The
//! expected lines are written by hand from the fixture's files; each test names what it catches.

mod args;
mod bench;
mod check;

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use hbs_testkit::{Bounded, run_bounded};
use hbs_wire::record::mask_header;

use crate::support::{self, PROGRAM, Simulator, case_folder, record_lines, run_folder, supervised};

/// `hbs.exe --lang en` with `args`, in `cwd`.
fn hbs(exe: &Path, args: &[OsString], cwd: &Path) -> Bounded {
    support::assert_user_place_holds_nothing();
    let mut all = vec![OsString::from("--lang"), OsString::from("en")];
    all.extend(args.iter().cloned());
    run_bounded(exe, &all, cwd, b"", PROGRAM)
}

fn words(words: &[&str]) -> Vec<OsString> {
    words.iter().map(OsString::from).collect()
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

/// `hbs run <test> (--dut duts/<p>.dut.toml)... --simulated --out <out>` in `project`.
fn run(exe: &Path, project: &Path, test: &str, duts: &[&str], out: &Path) -> Bounded {
    let mut args = words(&["run", test]);
    for dut in duts {
        args.push(OsString::from("--dut"));
        args.push(OsString::from(format!("duts/{dut}.dut.toml")));
    }
    args.extend(words(&["--simulated", "--out"]));
    args.push(out.as_os_str().to_os_string());
    hbs(exe, &args, project)
}

/// The result lines of one profile's run as `hbs run` writes them alone (`hbs_cli.md` 7.1): the
/// profile's line, a line per verdict (after `[Simulation run] `), the record folder.
fn result_lines(profile: &str, verdicts: &[&str], folder: &Path) -> Vec<String> {
    let mut lines = vec![format!("[Simulation run] DUT profile: {profile}")];
    lines.extend(
        verdicts
            .iter()
            .map(|verdict| format!("[Simulation run] {verdict}")),
    );
    lines.push(format!("Record: {}", folder.display()));
    lines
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

const ORION_IO: [&str; 4] = [
    "Passed: Button self test",
    "Passed: Pull-up edge after power",
    "Passed: Toggle and pulse",
    "Passed: Meter overload event",
];

const ORION_IO_SKIPPED: [&str; 4] = [
    "Skipped (Not applicable): Button self test",
    "Skipped (Not applicable): Pull-up edge after power",
    "Skipped (Not applicable): Toggle and pulse",
    "Skipped (Not applicable): Meter overload event",
];

/// The lines of the error stream that name each profile's turn, in order (20.7.1).
fn turns(err: &str) -> Vec<&str> {
    err.lines()
        .filter(|line| line.starts_with("hbs: DUT profile "))
        .collect()
}

/// Acceptance 1 (judgment D-28): `all_boards.hbt` with `--dut` nova_a, nova_b and orion. Each
/// profile is a run of its own under `<out>\<profile>` with the result lines it has alone; the
/// summary names each profile with its code, its verdicts and its folder; the code is 0. Each
/// record is the record of the same profile run alone (header masked). Catches: one record for
/// three profiles, the profiles' folders in one place, a profile run with another's values, a
/// missing or reordered row, a row without its folder or its counts, a record that differs from
/// a run of one profile.
#[test]
fn each_profile_is_a_run_of_its_own_and_the_summary_names_each() {
    if supervised("fx_prof::each_profile_is_a_run_of_its_own_and_the_summary_names_each") {
        return;
    }
    let (exe, project) = layout(&case_folder());
    let out = project.join("runs").join("multi");
    let ran = run(
        &exe,
        &project,
        "tests/all_boards.hbt",
        &["nova_a", "nova_b", "orion"],
        &out,
    );
    assert_eq!(ran.exit_code, Some(0), "{}", text(&ran.stderr));
    let mut folders: Vec<String> = fs::read_dir(&out)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    folders.sort();
    assert_eq!(folders, ["nova_a", "nova_b", "orion"]);
    let folder = |profile: &str| run_folder(&out.join(profile));
    let mut expected = Vec::new();
    expected.extend(result_lines("nova_a", &BOOT, &folder("nova_a")));
    expected.extend(result_lines("nova_b", &BOOT, &folder("nova_b")));
    expected.extend(result_lines("orion", &BOOT_ORION, &folder("orion")));
    expected.push(format!(
        "[Simulation run] Summary nova_a: exit 0, tests 5, Passed 5, Record: {}",
        folder("nova_a").display()
    ));
    expected.push(format!(
        "[Simulation run] Summary nova_b: exit 0, tests 5, Passed 5, Record: {}",
        folder("nova_b").display()
    ));
    expected.push(format!(
        "[Simulation run] Summary orion: exit 0, tests 5, Passed 4, Skipped (Required feature missing) 1, Record: {}",
        folder("orion").display()
    ));
    let shown = text(&ran.stdout);
    assert_eq!(shown.lines().collect::<Vec<_>>(), expected, "{shown}");
    let err = text(&ran.stderr);
    assert_eq!(
        turns(&err),
        [
            "hbs: DUT profile 1/3: duts/nova_a.dut.toml",
            "hbs: DUT profile 2/3: duts/nova_b.dut.toml",
            "hbs: DUT profile 3/3: duts/orion.dut.toml",
        ],
        "{err}"
    );
    // Each record is the record of the profile run alone, outside the masked header fields.
    for profile in ["nova_a", "nova_b", "orion"] {
        let alone = project.join("runs").join("alone").join(profile);
        let single = run(&exe, &project, "tests/all_boards.hbt", &[profile], &alone);
        assert_eq!(single.exit_code, Some(0), "{profile}");
        let several = record_lines(&folder(profile));
        let one = record_lines(&run_folder(&alone));
        assert_eq!(several.len(), one.len(), "{profile}");
        assert_eq!(
            mask_header(&several[0]).unwrap(),
            mask_header(&one[0]).unwrap(),
            "{profile}"
        );
        assert_eq!(several[1..], one[1..], "{profile}");
    }
}

/// Acceptance 1, a profile the tests do not apply to (judgment D-28 with D-20): `orion_io.hbt`
/// runs on orion; on nova_a, outside its `duts`, every test is skipped with the reason and the
/// run is 3, as it is alone; a profile file that is not there stops at its load with the message
/// of 8.2, no folder, code 2. The rows say each, and the code is the worst: 2. Without that
/// profile it is 0 (a profile that ran nothing does not hide one that ran), and with only
/// profiles the tests do not apply to it is 3. Catches: the numeric maximum (3 over 0), a skipped
/// profile said without its reason, a missing profile that stops the others, a row with a folder
/// that was not made.
#[test]
fn a_profile_the_tests_do_not_apply_to_runs_as_alone_and_its_row_says_why() {
    if supervised("fx_prof::a_profile_the_tests_do_not_apply_to_runs_as_alone_and_its_row_says_why")
    {
        return;
    }
    let (exe, project) = layout(&case_folder());
    let out = project.join("runs").join("mixed");
    let ran = run(
        &exe,
        &project,
        "tests/orion_io.hbt",
        &["orion", "nova_a", "gone"],
        &out,
    );
    assert_eq!(ran.exit_code, Some(2), "{}", text(&ran.stderr));
    let folder = |profile: &str| run_folder(&out.join(profile));
    let mut expected = Vec::new();
    expected.extend(result_lines("orion", &ORION_IO, &folder("orion")));
    expected.extend(result_lines("nova_a", &ORION_IO_SKIPPED, &folder("nova_a")));
    expected.push(format!(
        "[Simulation run] Summary orion: exit 0, tests 4, Passed 4, Record: {}",
        folder("orion").display()
    ));
    expected.push(format!(
        "[Simulation run] Summary nova_a: exit 3, tests 4, Skipped (Not applicable) 4, Record: {}",
        folder("nova_a").display()
    ));
    expected.push("Summary gone: exit 2, No record".to_owned());
    let shown = text(&ran.stdout);
    assert_eq!(shown.lines().collect::<Vec<_>>(), expected, "{shown}");
    let err = text(&ran.stderr);
    let after = err
        .split_once("hbs: DUT profile 3/3: duts/gone.dut.toml\n")
        .map(|(_, after)| after)
        .unwrap_or_else(|| panic!("{err}"));
    assert!(
        after.starts_with("hbs: duts/gone.dut.toml: could not read file: "),
        "{err}"
    );
    assert!(!out.join("gone").exists());

    let without = project.join("runs").join("without");
    let ran = run(
        &exe,
        &project,
        "tests/orion_io.hbt",
        &["nova_a", "orion"],
        &without,
    );
    assert_eq!(ran.exit_code, Some(0), "{}", text(&ran.stderr));

    let none = project.join("runs").join("none");
    let ran = run(
        &exe,
        &project,
        "tests/orion_io.hbt",
        &["nova_a", "nova_b"],
        &none,
    );
    assert_eq!(ran.exit_code, Some(3), "{}", text(&ran.stderr));
    let rows: Vec<String> = text(&ran.stdout)
        .lines()
        .filter(|line| line.contains("Summary"))
        .map(str::to_owned)
        .collect();
    assert_eq!(
        rows,
        [
            format!(
                "[Simulation run] Summary nova_a: exit 3, tests 4, Skipped (Not applicable) 4, Record: {}",
                run_folder(&none.join("nova_a")).display()
            ),
            format!(
                "[Simulation run] Summary nova_b: exit 3, tests 4, Skipped (Not applicable) 4, Record: {}",
                run_folder(&none.join("nova_b")).display()
            ),
        ]
    );
}

/// `nova_can.hbt` on nova_a (clean, 0), nova_b (its heartbeat fails by the design, GEN-V-10: 1)
/// and orion (every test skipped, two reasons: 3): the code is 1. A row counts the verdicts by
/// word in the order of the verdict axis of ux 3 (통과 before 실패) and the reasons of one
/// verdict in the order they first come. Catches: the clean profile's 0 or the last profile's 3
/// taken, the counts in the order the tests came (실패 first on nova_b), the two skip reasons
/// merged.
#[test]
fn a_failure_on_one_profile_is_the_code_and_its_row_counts_each_word() {
    if supervised("fx_prof::a_failure_on_one_profile_is_the_code_and_its_row_counts_each_word") {
        return;
    }
    let (exe, project) = layout(&case_folder());
    let out = project.join("runs").join("can");
    let ran = run(
        &exe,
        &project,
        "tests/nova_can.hbt",
        &["nova_a", "nova_b", "orion"],
        &out,
    );
    assert_eq!(ran.exit_code, Some(1), "{}", text(&ran.stderr));
    let rows: Vec<String> = text(&ran.stdout)
        .lines()
        .filter(|line| line.contains("Summary"))
        .map(str::to_owned)
        .collect();
    let folder = |profile: &str| run_folder(&out.join(profile)).display().to_string();
    assert_eq!(
        rows,
        [
            format!(
                "[Simulation run] Summary nova_a: exit 0, tests 3, Passed 3, Record: {}",
                folder("nova_a")
            ),
            format!(
                "[Simulation run] Summary nova_b: exit 1, tests 3, Passed 2, Failed 1, Record: {}",
                folder("nova_b")
            ),
            format!(
                "[Simulation run] Summary orion: exit 3, tests 3, Skipped (Required feature missing) 1, Skipped (Not applicable) 2, Record: {}",
                folder("orion")
            ),
        ]
    );
}
