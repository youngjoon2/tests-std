//! Package FX-GEN2 on the real `hbs.exe` and the real simulator: the procedure files of every
//! layer of a profile run and the record of version 3 names them (judgment D-22), a selection
//! reaches the check and the run (judgment D-20), `hbs check` names a profile a bench file of the
//! project keeps after it was removed (GEN-X-05), `hbs plan` counts the problems of a pack the
//! project pins (FX-DOC1 request 6f), and the reason of a listed profile that could not be read
//! is said in the console's language (FX-GEN-W request 2). Each test names what it catches.

use std::ffi::OsString;
use std::fs;

use hbs_record::InputKind;
use hbs_wire::record::mask_header;

use super::{hbs, layout, text};
use crate::support::{
    self, PROGRAM, Simulator, case_folder, lf_lines, record_lines, run_folder, supervised,
};

fn word(text: &str) -> OsString {
    OsString::from(text)
}

/// Acceptance 1 (judgment D-22, record version 3): the `procedures` cell runs on `nova_a`
/// (`settle` from the file `nova_base`'s procedure file imports) and on `nova_b` (its own
/// procedure file, then `nova_base`'s with `purge`, then the imported one), and the header of
/// the record names every procedure file, nearest layer first, each followed by the files its
/// imports reach, with the digest of the bytes the run read. Catches: the stop of before
/// FX-GEN2 (`Unavailable`, exit 2, no record), only the nearest layer's file in the header, a
/// layer's import left out, another order, and a header of an earlier version.
#[test]
fn procedures() {
    if supervised("fx_gen::fx_gen2::procedures") {
        return;
    }
    let (exe, project) = layout(&case_folder());
    for (dut, files) in [
        ("nova_a", &["duts/nova.proc.hbt", "duts/family.hbt"][..]),
        (
            "nova_b",
            &[
                "duts/nova_b.proc.hbt",
                "duts/nova.proc.hbt",
                "duts/family.hbt",
            ][..],
        ),
    ] {
        let out = project.join("runs").join(dut);
        let ran = hbs(
            &exe,
            &[
                &word("run"),
                &word("tests/procedures.hbt"),
                &word("--dut"),
                &project
                    .join("duts")
                    .join(format!("{dut}.dut.toml"))
                    .into_os_string(),
                &word("--simulated"),
                &word("--out"),
                &out.clone().into_os_string(),
            ],
            &project,
        );
        assert_eq!(ran.exit_code, Some(0), "{dut}: {}", text(&ran.stderr));
        let read = hbs_run_store::fold_run(&run_folder(&out)).unwrap();
        // Record version 3 named every procedure file; version 4 (FX-ASK1) keeps that.
        assert_eq!(read.header.record, hbs_record::RECORD_VERSION, "{dut}");
        let procedures: Vec<(&str, &hbs_schema::Digest)> = read
            .header
            .inputs
            .iter()
            .filter(|input| input.kind == InputKind::Procedure)
            .map(|input| (input.path.as_str(), &input.input))
            .collect();
        let paths: Vec<&str> = procedures.iter().map(|(path, _)| *path).collect();
        assert_eq!(paths, files, "{dut}");
        for (path, digest) in procedures {
            let bytes = fs::read(project.join(path)).unwrap();
            assert_eq!(*digest, hbs_files::digest(&bytes), "{dut} {path}");
        }
    }
}

/// Acceptance 3: a run whose lines are in the procedure files of two layers and in a file one
/// of them imports writes the hand-made reference record of version 3
/// (`fixtures/s8/procedure_layers/layers.run.jsonl`) byte for byte, its header masked: every
/// procedure file in the header and in the run input digest, the leaf's `boot` over its
/// parent's, the lines of each file under its own digest. The install is the frozen product's
/// (std 0.3.0, `product_unverified`), so the reference does not follow the product pack.
/// Catches: a procedure file missing from the header or the digest (the hand digest of the run
/// inputs differs), the farther layer's `boot` taken, another record version.
#[test]
fn the_reference_record_of_version_3() {
    if supervised("fx_gen::fx_gen2::the_reference_record_of_version_3") {
        return;
    }
    let case = case_folder();
    let exe = {
        let folder = case.join("install");
        fs::create_dir_all(&folder).unwrap();
        support::frozen_install(&folder, Simulator::Real)
    };
    let project = case.join("project");
    support::copy_tree(
        &support::in_repository("fixtures/s8/procedure_layers"),
        &project,
    );
    let out = project.join("runs");
    let ran = hbs(
        &exe,
        &[
            &word("run"),
            &word("tests/layers.hbt"),
            &word("--dut"),
            &word("duts/leaf.dut.toml"),
            &word("--simulated"),
            &word("--out"),
            &out.clone().into_os_string(),
        ],
        &project,
    );
    assert_eq!(ran.exit_code, Some(0), "{}", text(&ran.stderr));
    let written = record_lines(&run_folder(&out));
    let reference = include_str!("../../../../fixtures/s8/procedure_layers/layers.run.jsonl");
    let expected = lf_lines(reference);
    assert_eq!(written.len(), expected.len());
    // The reference of version 3 as a writer of this version writes it (FX-ASK1: only the
    // `record` member of the header changes; its inputs hold their `path_kind`).
    assert_eq!(
        mask_header(&written[0]).unwrap(),
        crate::support::reversioned(expected[0])
    );
    for (index, (line, reference)) in written.iter().zip(&expected).enumerate().skip(1) {
        assert_eq!(line, reference, "record line {}", index + 1);
    }
}

/// Acceptance 2 (judgment D-20, the selection): in a file whose test `Vessel` uses the role
/// `vessel` orion does not declare, `--test "Main only"` checks, plans and runs clean on orion,
/// and the test left out is neither run nor shown as skipped; without the selection the role is
/// the error it was. Catches: the selection not reaching the plan (`role-undeclared`, check 1,
/// run 2), a test left out shown as skipped, the role's error cleared without a selection.
#[test]
fn a_role_only_a_test_left_out_uses_stops_nothing() {
    if supervised("fx_gen::fx_gen2::a_role_only_a_test_left_out_uses_stops_nothing") {
        return;
    }
    let (exe, project) = layout(&case_folder());
    fs::write(
        project.join("tests").join("chosen.hbt"),
        "uses supply main\nuses lab.cell vessel\n\ntest Main only\n  expect main.output == off\n\ntest Vessel\n  vessel.vent\n",
    )
    .unwrap();
    let dut = project.join("duts").join("orion.dut.toml").into_os_string();
    let test = word("tests/chosen.hbt");
    let chosen = [word("--test"), word("Main only")];
    let with = |command: &str, selection: &[OsString], out: Option<&str>| {
        let mut args = vec![word(command), test.clone(), word("--dut"), dut.clone()];
        args.extend(selection.iter().cloned());
        if let Some(out) = out {
            args.extend([
                word("--simulated"),
                word("--out"),
                project.join("runs").join(out).into_os_string(),
            ]);
        }
        let args: Vec<&OsString> = args.iter().collect();
        hbs(&exe, &args, &project)
    };
    for command in ["check", "plan"] {
        let clean = with(command, &chosen, None);
        assert_eq!(
            clean.exit_code,
            Some(0),
            "{command}: {}",
            text(&clean.stderr)
        );
        assert!(!text(&clean.stderr).contains("role-undeclared"));
        let all = with(command, &[], None);
        assert_eq!(all.exit_code, Some(1), "{command}");
        assert!(
            text(&all.stderr).contains("error[role-undeclared]"),
            "{command}"
        );
    }
    let check = with("check", &chosen, None);
    assert!(text(&check.stdout).is_empty(), "{}", text(&check.stdout));
    let run = with("run", &chosen, Some("chosen"));
    assert_eq!(run.exit_code, Some(0), "{}", text(&run.stderr));
    let shown: Vec<String> = text(&run.stdout)
        .lines()
        .filter(|line| line.starts_with("[Simulation run]"))
        .map(str::to_owned)
        .collect();
    assert_eq!(
        shown,
        [
            "[Simulation run] DUT profile: orion",
            "[Simulation run] Passed: Main only"
        ]
    );
    let refused = with("run", &[], Some("all"));
    assert_eq!(refused.exit_code, Some(2), "{}", text(&refused.stderr));
}

/// GEN-X-05, the command line's share: a bench file of the project that keeps the wiring of a
/// profile the project no longer has is warned on that name by `hbs check`, as the app warns it;
/// a name the project has, a key that is no name and a bench file in a folder the scan leaves
/// out (`runs`) are not; the warning does not count. Catches: no warning (the gap of
/// GEN-X-05), a warning on a profile that is there, a warning counted as a finding.
#[test]
fn a_bench_file_that_names_a_removed_profile_is_warned() {
    if supervised("fx_gen::fx_gen2::a_bench_file_that_names_a_removed_profile_is_warned") {
        return;
    }
    let (exe, project) = layout(&case_folder());
    let benches = project.join("benches");
    fs::create_dir_all(&benches).unwrap();
    fs::write(
        benches.join("desk.bench.toml"),
        "schema = 1\n\n[dut.nova_a.wiring]\nmain = \"psu1\"\n\n[dut.retired.wiring]\nmain = \"psu1\"\n\n[dut.\"not a name\".wiring]\nmain = \"psu1\"\n",
    )
    .unwrap();
    let left_out = project.join("runs");
    fs::create_dir_all(&left_out).unwrap();
    fs::write(
        left_out.join("old.bench.toml"),
        "schema = 1\n\n[dut.gone.wiring]\nmain = \"psu1\"\n",
    )
    .unwrap();
    let check = hbs(
        &exe,
        &[
            &word("check"),
            &word("tests/all_boards.hbt"),
            &word("--dut"),
            &word("duts/nova_a.dut.toml"),
        ],
        &project,
    );
    assert_eq!(check.exit_code, Some(0), "{}", text(&check.stderr));
    let warned: Vec<String> = text(&check.stderr)
        .lines()
        .filter(|line| line.contains("dut-profile-unknown"))
        .map(str::to_owned)
        .collect();
    let [line] = warned.as_slice() else {
        panic!("{warned:?}");
    };
    assert!(
        line.ends_with(
            "desk.bench.toml:6:6 warning[dut-profile-unknown] DUT profile retired: missing (there is no profile of this name in the project)."
        ),
        "{line}"
    );
}

/// FX-DOC1 request 6f (`hbs_cli.md` 20.6: the exit of `plan` is that of 20.5 item 4): a problem
/// of the pack the project pins counts for `hbs plan` as it does for `hbs check`. Catches: plan
/// 0 where check is 1.
#[test]
fn plan_counts_the_problems_of_a_pinned_pack() {
    if supervised("fx_gen::fx_gen2::plan_counts_the_problems_of_a_pinned_pack") {
        return;
    }
    let (exe, project) = layout(&case_folder());
    let descriptor = project.join(".hbstudio/packs/lab/dmm.driver.toml");
    let written = fs::read_to_string(&descriptor).unwrap();
    assert!(written.contains("[verb.idle]\nsend = \"CONF:IDLE\"\n"));
    let args = |command: &str| {
        [
            word(command),
            word("tests/all_boards.hbt"),
            word("--dut"),
            word("duts/nova_a.dut.toml"),
        ]
    };
    for command in ["check", "plan"] {
        let args = args(command);
        let args: Vec<&OsString> = args.iter().collect();
        assert_eq!(hbs(&exe, &args, &project).exit_code, Some(0), "{command}");
    }
    fs::write(
        &descriptor,
        written.replace("[verb.idle]\nsend = \"CONF:IDLE\"\n", ""),
    )
    .unwrap();
    for command in ["check", "plan"] {
        let args = args(command);
        let args: Vec<&OsString> = args.iter().collect();
        let ran = hbs(&exe, &args, &project);
        assert!(text(&ran.stderr).contains("safe-verb-missing"), "{command}");
        assert_eq!(ran.exit_code, Some(1), "{command}: {}", text(&ran.stderr));
    }
}

/// FX-GEN-W request 2: the reason of a listed profile that could not be read is said in the
/// console's language, inside the plan's sentence of that language. Catches: the English reason
/// in the Korean sentence (the one text of before).
#[test]
fn the_reason_of_an_unreadable_listed_profile_is_in_the_console_language() {
    if supervised(
        "fx_gen::fx_gen2::the_reason_of_an_unreadable_listed_profile_is_in_the_console_language",
    ) {
        return;
    }
    let (exe, project) = layout(&case_folder());
    fs::write(project.join("duts").join("nova_b.dut.toml"), "schema = \n").unwrap();
    let check = |language: &str| {
        let ran = hbs_testkit::run_bounded(
            &exe,
            &[
                word("--lang"),
                word(language),
                word("check"),
                word("tests/listed.hbt"),
                word("--dut"),
                word("duts/nova_a.dut.toml"),
            ],
            &project,
            b"",
            PROGRAM,
        );
        assert_eq!(ran.exit_code, Some(0), "{language}: {}", text(&ran.stderr));
        text(&ran.stderr)
            .lines()
            .find(|line| line.contains("dut-profile-unreadable"))
            .map(str::to_owned)
            .unwrap_or_else(|| panic!("{language}: {}", text(&ran.stderr)))
    };
    let english = check("en");
    assert!(
        english.contains("DUT profile nova_b: could not read it: "),
        "{english}"
    );
    assert!(english.contains("invalid TOML"), "{english}");
    let korean = check("ko");
    assert!(
        korean.contains("DUT 프로필 `nova_b` 파일을 읽지 못했다: "),
        "{korean}"
    );
    assert!(korean.contains("TOML이 아니다"), "{korean}");
    assert!(!korean.contains("invalid TOML"), "{korean}");
}
