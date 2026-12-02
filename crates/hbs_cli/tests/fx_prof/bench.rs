//! `hbs check --bench` on the real `hbs.exe` (GEN-V-13, `hbs_cli.md` 20.5.2), over a copy of
//! the regression fixture project with the bench files of this folder (written by hand for it:
//! the fixture has one driver, `lab.dmm_scpi` of the project pack, for the type `lab.dmm`). No
//! device, port or driver process is opened: the install has no driver at all. Each test names
//! what it catches.

use std::ffi::OsString;
use std::fs;
use std::path::Path;

use super::{hbs, layout, text, words};
use crate::support::{self, case_folder, supervised};

/// Copies the bench file `name` of this folder into `<project>\benches`.
fn bench(project: &Path, name: &str) {
    let benches = project.join("benches");
    fs::create_dir_all(&benches).unwrap();
    fs::copy(
        support::in_repository(&format!("crates/hbs_cli/tests/fx_prof/{name}")),
        benches.join(name),
    )
    .unwrap();
}

/// `hbs check --bench benches/<name>` in `project`.
fn check_bench(exe: &Path, project: &Path, name: &str) -> hbs_testkit::Bounded {
    hbs(
        exe,
        &[
            OsString::from("check"),
            OsString::from("--bench"),
            OsString::from(format!("benches/{name}")),
        ],
        project,
    )
}

/// The first line of `hbs check --bench` when the bench has no local layer beside it (ADR 0057,
/// `hbs_cli.md` "P2-C · 로컬 벤치 층").
const NO_LOCAL_LAYER: &str = "hbs: bench local layer: none";

/// The hint of a role of `profile` without a wire, at the profile's key on `line`.
fn unwired(line: usize, profile: &str, role: &str) -> String {
    format!(
        "benches/desk.bench.toml:{line}:6 hint[role-not-wired] DUT profile {profile}: role {role} has no wire. Preflight refuses a test that uses it on this bench."
    )
}

/// The line of a profile checked, with its file in the project.
fn checked(project: &Path, profile: &str) -> String {
    format!(
        "[Static check] DUT profile: {profile} ({})",
        project
            .join("duts")
            .join(format!("{profile}.dut.toml"))
            .display()
    )
}

/// Acceptance 2, the fixture's bench file `desk.bench.toml`: its one device's driver is the
/// project pack's and implements `lab.dmm`, every profile wires `meter` to it through
/// `[wiring]`, and its `dut` table names nova_a, nova_b and orion, each a profile of the project
/// whose other roles have no wire (a hint each, at the profile's key, in the profile's role
/// order). Nothing is an error: the code is 0. Then nova_b is removed from the copy: its key is
/// the warning of 20.5.1, nova_b is not checked, the others are as before, and the code stays 0.
/// Catches: the removed profile's name not said (the gap of GEN-V-13), a profile checked that the
/// bench does not name (nova_base), the common wire not counted for a profile, a hint counted as
/// a finding, a removed profile still checked.
#[test]
fn the_fixture_bench_and_a_copy_without_a_board() {
    if supervised("fx_prof::bench::the_fixture_bench_and_a_copy_without_a_board") {
        return;
    }
    let (exe, project) = layout(&case_folder());
    bench(&project, "desk.bench.toml");
    let ran = check_bench(&exe, &project, "desk.bench.toml");
    assert_eq!(ran.exit_code, Some(0), "{}", text(&ran.stderr));
    let nova = ["main", "uart", "bus", "vessel", "gauge"];
    let mut expected: Vec<String> = vec![NO_LOCAL_LAYER.to_owned()];
    expected.extend(nova.iter().map(|role| unwired(11, "nova_a", role)));
    expected.extend(nova.iter().map(|role| unwired(13, "nova_b", role)));
    expected.extend(
        ["main", "uart", "btn"]
            .iter()
            .map(|role| unwired(15, "orion", role)),
    );
    let err = text(&ran.stderr);
    assert_eq!(err.lines().collect::<Vec<_>>(), expected, "{err}");
    assert_eq!(
        text(&ran.stdout).lines().collect::<Vec<_>>(),
        [
            checked(&project, "nova_a"),
            checked(&project, "nova_b"),
            checked(&project, "orion"),
        ]
    );

    fs::remove_file(project.join("duts").join("nova_b.dut.toml")).unwrap();
    fs::remove_file(project.join("duts").join("nova_b.proc.hbt")).unwrap();
    let ran = check_bench(&exe, &project, "desk.bench.toml");
    assert_eq!(ran.exit_code, Some(0), "{}", text(&ran.stderr));
    let mut expected = vec![
        NO_LOCAL_LAYER.to_owned(),
        "benches/desk.bench.toml:13:6 warning[dut-profile-unknown] DUT profile nova_b: missing (there is no profile of this name in the project).".to_owned(),
    ];
    expected.extend(nova.iter().map(|role| unwired(11, "nova_a", role)));
    expected.extend(
        ["main", "uart", "btn"]
            .iter()
            .map(|role| unwired(15, "orion", role)),
    );
    let err = text(&ran.stderr);
    assert_eq!(err.lines().collect::<Vec<_>>(), expected, "{err}");
    assert_eq!(
        text(&ran.stdout).lines().collect::<Vec<_>>(),
        [checked(&project, "nova_a"), checked(&project, "orion")]
    );
}

/// Acceptance 2, a bench file with each fault of its wiring (`wrong.bench.toml`): a device whose
/// driver no pack declares, a wire to a device the bench does not have, orion's `meter` wired
/// twice (in `[wiring]` and in its own table), orion's `btn` (`lab.gpio`) wired to the
/// multimeter's driver, and a wire of orion's table for a role orion does not have. The errors
/// count: the code is 1. Catches: an unknown driver or device taken, the duplicate wire taken
/// (the first match), a type mismatch not seen, a leftover wire counted as an error.
#[test]
fn each_fault_of_the_wiring_is_its_finding() {
    if supervised("fx_prof::bench::each_fault_of_the_wiring_is_its_finding") {
        return;
    }
    let (exe, project) = layout(&case_folder());
    bench(&project, "wrong.bench.toml");
    let ran = check_bench(&exe, &project, "wrong.bench.toml");
    assert_eq!(ran.exit_code, Some(1), "{}", text(&ran.stderr));
    let err = text(&ran.stderr);
    assert_eq!(
        err.lines().collect::<Vec<_>>(),
        [
            NO_LOCAL_LAYER,
            "benches/wrong.bench.toml:9:10 error[driver-unknown] Device psu1: driver acme.psu: no selected pack declares it.",
            "benches/wrong.bench.toml:18:8 error[wire-device-unknown] Wire scope: device scope is not in this bench file.",
            "benches/wrong.bench.toml:19:9 error[wire-duplicate] DUT profile orion: role meter is wired more than once: dmm1, dmm1. No wire selected.",
            "benches/wrong.bench.toml:16:7 error[driver-type-mismatch] DUT profile orion: role btn (type lab.gpio@1): driver lab.dmm_scpi of device dmm1 does not implement it (implements: lab.dmm@1).",
            "benches/wrong.bench.toml:20:10 warning[role-unknown] DUT profile orion has no role vessel. This wire is not used.",
        ],
        "{err}"
    );
    assert_eq!(
        text(&ran.stdout).lines().collect::<Vec<_>>(),
        [checked(&project, "orion")]
    );
}

/// The limits (judgment D-26): the hand pack `fixtures/s7/d26` (type `example.psu@1`: group
/// `guard` declares `protects = "hardware"`, group `protection` declares nothing) added to the
/// copy and pinned, its profile `rig_a` (role `main` feeds `vbat`) wired by
/// `guarded.bench.toml`. With the driver's groups `["guard"]` the rail is protected by the
/// device; with `["protection"]` the bound is the software's alone, the warning of ux 3's
/// 「소프트웨어 한계뿐」, which does not count. Catches: a group chosen by its name, the
/// warning without a bound, the warning counted.
#[test]
fn a_limit_without_a_protection_the_driver_declares_is_the_software_s_alone() {
    if supervised(
        "fx_prof::bench::a_limit_without_a_protection_the_driver_declares_is_the_software_s_alone",
    ) {
        return;
    }
    let case = case_folder();
    let source = support::in_repository("fixtures/s7/d26");
    for group in ["guard", "protection"] {
        let (exe, project) = layout(&case.join(group));
        let manifest = project.join("hbstudio.toml");
        let pinned = fs::read_to_string(&manifest).unwrap();
        assert_eq!(pinned.matches("[pack]\n").count(), 1);
        fs::write(
            &manifest,
            pinned.replace("[pack]\n", "[pack]\n\"example.guarded\" = \"=0.1.0\"\n"),
        )
        .unwrap();
        let pack = project.join(".hbstudio/packs/example.guarded");
        fs::create_dir_all(pack.join("types")).unwrap();
        fs::copy(
            source.join("types/psu.type.toml"),
            pack.join("types/psu.type.toml"),
        )
        .unwrap();
        fs::copy(
            source.join(format!("{group}.driver.toml")),
            pack.join("psu.driver.toml"),
        )
        .unwrap();
        let written = fs::read_to_string(source.join("pack.toml")).unwrap();
        assert_eq!(written.matches("groups = [\"guard\"]").count(), 1);
        fs::write(
            pack.join("pack.toml"),
            written.replace("groups = [\"guard\"]", &format!("groups = [\"{group}\"]")),
        )
        .unwrap();
        fs::copy(
            source.join("rig.dut.toml"),
            project.join("duts").join("rig_a.dut.toml"),
        )
        .unwrap();
        bench(&project, "guarded.bench.toml");
        let ran = check_bench(&exe, &project, "guarded.bench.toml");
        assert_eq!(ran.exit_code, Some(0), "{group}: {}", text(&ran.stderr));
        let err = text(&ran.stderr);
        let limits: Vec<&str> = err
            .lines()
            .filter(|line| line.starts_with("benches/guarded.bench.toml"))
            .collect();
        let expected: &[&str] = if group == "guard" {
            &[]
        } else {
            &[
                "benches/guarded.bench.toml:9:8 warning[software-limit-only] DUT profile rig_a: role main: Software limit only. Driver example.guarded of device psu declares no group that type example.psu@1 declares as hardware protection (protects = \"hardware\").",
            ]
        };
        assert_eq!(limits, expected, "{group}: {err}");
        assert!(!err.contains("error["), "{group}: {err}");
        assert_eq!(
            text(&ran.stdout).lines().collect::<Vec<_>>(),
            [checked(&project, "rig_a")],
            "{group}"
        );
    }
}

/// A file whose name is not `<name>.bench.toml` and a file that is not there are load errors:
/// the message, code 2, nothing on the output. A bench outside any project checks no profile
/// and says so. Catches: another code, a profile line made up without a project.
#[test]
fn a_load_error_is_2_and_no_project_checks_no_profile() {
    if supervised("fx_prof::bench::a_load_error_is_2_and_no_project_checks_no_profile") {
        return;
    }
    let (exe, project) = layout(&case_folder());
    bench(&project, "desk.bench.toml");
    fs::copy(
        project.join("benches").join("desk.bench.toml"),
        project.join("benches").join("desk.toml"),
    )
    .unwrap();
    let ran = check_bench(&exe, &project, "desk.toml");
    assert_eq!(ran.exit_code, Some(2), "{}", text(&ran.stderr));
    assert!(ran.stdout.is_empty());
    // The name rule of the two layers (`hbs_cli.md` "P2-C · 로컬 벤치 층"): a file that is not
    // `<name>.bench.toml` has no local layer's place, before anything is read.
    assert_eq!(
        text(&ran.stderr),
        "hbs: benches/desk.toml: not a bench file name (<name>.bench.toml)\n"
    );
    let ran = check_bench(&exe, &project, "gone.bench.toml");
    assert_eq!(ran.exit_code, Some(2), "{}", text(&ran.stderr));
    assert!(ran.stdout.is_empty());
    assert!(
        text(&ran.stderr).starts_with("hbs: benches/gone.bench.toml: could not read file: "),
        "{}",
        text(&ran.stderr)
    );
    // Outside a project: the drivers of the fixture's pack are not there either.
    let alone = case_folder().join("alone");
    fs::create_dir_all(&alone).unwrap();
    fs::copy(
        project.join("benches").join("desk.bench.toml"),
        alone.join("desk.bench.toml"),
    )
    .unwrap();
    let ran = hbs(
        &exe,
        &words(&["check", "--bench", "desk.bench.toml"]),
        &alone,
    );
    assert_eq!(ran.exit_code, Some(1), "{}", text(&ran.stderr));
    assert_eq!(
        text(&ran.stdout),
        "[Static check] No DUT profiles checked\n"
    );
    assert_eq!(
        text(&ran.stderr),
        format!(
            "{NO_LOCAL_LAYER}\ndesk.bench.toml:5:10 error[driver-unknown] Device dmm1: driver lab.dmm_scpi: no selected pack declares it.\n"
        )
    );
}

/// Package LB-N (ADR 0057): a local layer beside the bench is named by the first line, before
/// any other, and its values are checked as the bench's (a local `unit` here); a local layer with
/// a key of the shared layer is refused with its finding at its place and the contract's line,
/// exit 2, nothing on the output; a local layer that cannot be read (a folder of its name) is
/// its line and exit 2. Catches the local layer not read, read without its line, a refused local
/// layer turned into a check of the shared layer alone, and a finding counted as a check's.
#[test]
fn a_local_layer_is_named_first_and_a_refused_one_stops_the_check() {
    if supervised("fx_prof::bench::a_local_layer_is_named_first_and_a_refused_one_stops_the_check")
    {
        return;
    }
    let (exe, project) = layout(&case_folder());
    bench(&project, "desk.bench.toml");
    let local = project.join("benches").join("desk.bench.local.toml");
    fs::write(
        &local,
        "schema = 1\nbench = \"desk\"\n\n[device.dmm1]\nunit = 3\n",
    )
    .unwrap();
    let ran = check_bench(&exe, &project, "desk.bench.toml");
    assert_eq!(ran.exit_code, Some(0), "{}", text(&ran.stderr));
    let err = text(&ran.stderr);
    assert_eq!(
        err.lines().next(),
        Some("hbs: bench local layer: benches/desk.bench.local.toml"),
        "{err}"
    );
    assert!(!err.contains("error["), "{err}");

    fs::write(
        &local,
        "schema = 1\nbench = \"desk\"\n\n[device.dmm1]\ndriver = \"lab.other\"\n",
    )
    .unwrap();
    let ran = check_bench(&exe, &project, "desk.bench.toml");
    assert_eq!(ran.exit_code, Some(2), "{}", text(&ran.stderr));
    assert!(ran.stdout.is_empty());
    let err = text(&ran.stderr);
    let lines: Vec<&str> = err.lines().collect();
    assert_eq!(
        lines.first().copied(),
        Some("hbs: bench local layer: benches/desk.bench.local.toml"),
        "{err}"
    );
    assert!(
        lines.iter().any(|line| line
            .starts_with("benches/desk.bench.local.toml:5:1 error[local-key-not-allowed] ")),
        "{err}"
    );
    assert_eq!(
        lines.last().copied(),
        Some("hbs: bench local layer benches/desk.bench.local.toml: unavailable (1 problems)"),
        "{err}"
    );

    fs::remove_file(&local).unwrap();
    fs::create_dir_all(&local).unwrap();
    let ran = check_bench(&exe, &project, "desk.bench.toml");
    assert_eq!(ran.exit_code, Some(2), "{}", text(&ran.stderr));
    assert!(ran.stdout.is_empty());
    let err = text(&ran.stderr);
    assert!(
        err.starts_with(
            "hbs: bench local layer benches/desk.bench.local.toml: unavailable (could not read file: "
        ) && err.lines().count() == 1,
        "{err}"
    );

    // Fix round 1, F1 (judgment J131): a link without its target is a name that cannot be
    // read, never an absent layer: the check stops, it does not go on with the team file alone.
    fs::remove_dir(&local).unwrap();
    let gone = project.join("benches").join("gone.toml");
    fs::write(&gone, "schema = 1\n").unwrap();
    std::os::windows::fs::symlink_file(&gone, &local).unwrap();
    fs::remove_file(&gone).unwrap();
    let ran = check_bench(&exe, &project, "desk.bench.toml");
    assert_eq!(ran.exit_code, Some(2), "{}", text(&ran.stderr));
    assert!(ran.stdout.is_empty());
    let err = text(&ran.stderr);
    assert!(
        err.starts_with(
            "hbs: bench local layer benches/desk.bench.local.toml: unavailable (could not read file: "
        ) && err.lines().count() == 1,
        "{err}"
    );
}
