//! `hbs check` with several `--dut` on the real `hbs.exe` (judgment D-28, `hbs_cli.md` 20.5.3):
//! each profile is checked as alone, its output after the line that names it; a summary row per
//! profile; the code is the worst. Each test names what it catches.

use super::{hbs, layout, text, turns, words};
use crate::support::{case_folder, supervised};

/// Acceptance 1 for `check`: `orion_io.hbt` with `--dut` nova_a and nova_b (outside its `duts`:
/// every test skipped, as alone) and orion (checked). The output of each profile follows the
/// line that names it; the rows say the tests and the skips with their reason; the code is 0.
/// Catches: the skipped lines without their profile, a row without the reason, a skipped profile
/// counted as a finding, a profile left out.
#[test]
fn each_profile_is_checked_as_alone_and_its_row_says_the_skips() {
    if supervised("fx_prof::check::each_profile_is_checked_as_alone_and_its_row_says_the_skips") {
        return;
    }
    let (exe, project) = layout(&case_folder());
    let ran = hbs(
        &exe,
        &words(&[
            "check",
            "tests/orion_io.hbt",
            "--dut",
            "duts/nova_a.dut.toml",
            "--dut",
            "duts/nova_b.dut.toml",
            "--dut",
            "duts/orion.dut.toml",
        ]),
        &project,
    );
    assert_eq!(ran.exit_code, Some(0), "{}", text(&ran.stderr));
    let skipped = "[Static check] Skipped (Not applicable): Button self test\n\
         [Static check] Skipped (Not applicable): Pull-up edge after power\n\
         [Static check] Skipped (Not applicable): Toggle and pulse\n\
         [Static check] Skipped (Not applicable): Meter overload event\n";
    assert_eq!(
        text(&ran.stdout),
        format!(
            "[Static check] DUT profile: nova_a\n{skipped}\
             [Static check] DUT profile: nova_b\n{skipped}\
             [Static check] DUT profile: orion\n\
             [Static check] Summary nova_a: exit 0, tests 4, Skipped (Not applicable) 4\n\
             [Static check] Summary nova_b: exit 0, tests 4, Skipped (Not applicable) 4\n\
             [Static check] Summary orion: exit 0, tests 4\n"
        )
    );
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
}

/// Findings on one profile only (`limits_static.hbt`: 20 V over nova_a's 16 V rail, inside
/// nova_b's 32 V): the diagnostic stands in nova_a's turn on the error stream, the rows say 1
/// and 0, and the code is 1. A profile file that is not there stops at its load (8.2) and is the
/// code 2, after every profile was checked and the rows were written. Catches: the last
/// profile's 0 taken, a diagnostic in the turn of another profile, a load error that stops the
/// other profiles or loses the rows.
#[test]
fn the_code_is_the_worst_profile_and_a_load_error_stops_only_its_profile() {
    if supervised(
        "fx_prof::check::the_code_is_the_worst_profile_and_a_load_error_stops_only_its_profile",
    ) {
        return;
    }
    let (exe, project) = layout(&case_folder());
    let ran = hbs(
        &exe,
        &words(&[
            "check",
            "tests/limits_static.hbt",
            "--dut",
            "duts/nova_a.dut.toml",
            "--dut",
            "duts/nova_b.dut.toml",
        ]),
        &project,
    );
    assert_eq!(ran.exit_code, Some(1), "{}", text(&ran.stderr));
    assert_eq!(
        text(&ran.stdout),
        "[Static check] DUT profile: nova_a\n\
         [Static check] DUT profile: nova_b\n\
         [Static check] Summary nova_a: exit 1, tests 1\n\
         [Static check] Summary nova_b: exit 0, tests 1\n"
    );
    let err = text(&ran.stderr);
    let (first, second) = err
        .split_once("hbs: DUT profile 2/2: duts/nova_b.dut.toml\n")
        .unwrap_or_else(|| panic!("{err}"));
    assert!(first.contains("error[limit-exceeded]"), "{err}");
    assert!(!second.contains("error["), "{err}");

    let ran = hbs(
        &exe,
        &words(&[
            "check",
            "tests/all_boards.hbt",
            "--dut",
            "duts/gone.dut.toml",
            "--dut",
            "duts/nova_a.dut.toml",
        ]),
        &project,
    );
    assert_eq!(ran.exit_code, Some(2), "{}", text(&ran.stderr));
    assert_eq!(
        text(&ran.stdout),
        "[Static check] DUT profile: nova_a\n\
         Summary gone: exit 2\n\
         [Static check] Summary nova_a: exit 0, tests 5\n"
    );
    let err = text(&ran.stderr);
    assert!(
        err.contains(
            "hbs: DUT profile 1/2: duts/gone.dut.toml\nhbs: duts/gone.dut.toml: could not read file: "
        ),
        "{err}"
    );
}
