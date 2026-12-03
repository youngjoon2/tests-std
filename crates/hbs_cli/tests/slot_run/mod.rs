//! Package SLOT-N2 (acceptance 7, ADR 0067): a test file with a slot runs to its end through the
//! real `hbs.exe` and simulator. The hand file `fixtures/s13/slot/csv/d_same_slot.hbt` (one slot
//! of 10 ms whose two `expect` lines watch the frames the gateway model routes from `BUS_A` to
//! `BUS_B` and `BUS_C`) runs with the hand profiles of `fixtures/s13/slot/project/duts/`: with
//! `gw` both frames come inside the slot and the test passes; with `gw_late` the frame on `BUS_C`
//! comes 12 ms after the send, after the slot's end, and its line fails. The record is of
//! version 6 and holds the slot's `slot` line; the CSV report is of export version 3. Each run
//! is awaited to its exit (`run_bounded`).

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use crate::support::{self, Simulator, supervised};

const TEST: &str = include_str!("../../../../fixtures/s13/slot/csv/d_same_slot.hbt");

fn word(text: &str) -> OsString {
    OsString::from(text)
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// A project with the hand test and the hand profiles, and an install of the real programs:
/// the path of `hbs.exe` and of the project.
fn prepared(case: &Path) -> (PathBuf, PathBuf) {
    let hbs = support::install(&case.join("install"), Simulator::Real);
    let project = case.join("project");
    fs::create_dir_all(project.join("tests")).unwrap();
    fs::write(project.join("tests").join("d_same_slot.hbt"), TEST).unwrap();
    let duts = project.join("duts");
    fs::create_dir_all(&duts).unwrap();
    for name in [
        "gw.dut.toml",
        "gw.sim.toml",
        "gw_late.dut.toml",
        "gw_late.sim.toml",
    ] {
        fs::copy(
            support::in_repository(&format!("fixtures/s13/slot/project/duts/{name}")),
            duts.join(name),
        )
        .unwrap();
    }
    (hbs, project)
}

/// `hbs run --simulated` of the hand test with the profile `dut`, into `runs-<dut>`: its exit
/// code, what it printed and its run folder.
fn run(hbs: &Path, project: &Path, dut: &str) -> (Option<i64>, String, PathBuf) {
    let out = format!("runs-{dut}");
    let ran = support::run_hbs(
        hbs,
        &[
            word("run"),
            word("tests/d_same_slot.hbt"),
            word("--dut"),
            word(&format!("duts/{dut}.dut.toml")),
            word("--simulated"),
            word("--out"),
            word(&out),
        ],
        project,
    );
    let folder = support::run_folder(&project.join(&out));
    (ran.exit_code, text(&ran.stdout), folder)
}

/// The record's line of kind `k` whose step is at `line` of the test file.
fn line_of(lines: &[String], k: &str, line: u32) -> String {
    let kind = format!("{{\"k\":\"{k}\",");
    let at = format!("\"line\":{line},");
    lines
        .iter()
        .find(|written| written.starts_with(&kind) && written.contains(&at))
        .unwrap_or_else(|| panic!("no {k} line at {line}: {lines:#?}"))
        .clone()
}

/// The slot's lines pass on `gw` (exit 0, the slot kept its time) and the line of `BUS_C` fails
/// on `gw_late` (exit 1), the record of version 6 with the slot's `slot` line in both. Catches a
/// slot plan refused or run without its slot (`not-in-this-stage`, the stage refusal of judgment
/// J177), a slot line judged after the slot's end, and a late frame counted in the slot.
#[test]
fn a_test_with_a_slot_runs_to_its_end_in_the_simulator() {
    if supervised("slot_run::a_test_with_a_slot_runs_to_its_end_in_the_simulator") {
        return;
    }
    let case = support::case_folder();
    let (hbs, project) = prepared(&case);

    let (code, out, folder) = run(&hbs, &project, "gw");
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("[시뮬레이션 실행] 통과: 1\n"), "{out}");
    let lines = support::record_lines(&folder);
    assert!(lines[0].contains("\"record\":6,"), "{}", lines[0]);
    for line in [9, 11] {
        let judged = line_of(&lines, "verdict", line);
        assert!(judged.contains("\"verdict\":\"pass\""), "{judged}");
    }
    let slot = line_of(&lines, "slot", 7);
    for member in [
        "\"length\":10000000,",
        "\"anchor\":\"start\",",
        "\"nominal\":[0,10000000],",
        "\"held_to\":10000000,",
    ] {
        assert!(slot.contains(member), "{member}: {slot}");
    }
    let csv = support::run_hbs(
        &hbs,
        &[
            word("export"),
            folder.into_os_string(),
            word("--format"),
            word("csv"),
        ],
        &project,
    );
    assert_eq!(csv.exit_code, Some(0), "{}", text(&csv.stderr));
    let csv = text(&csv.stdout);
    assert!(
        csv.starts_with("export_version,kind,") && csv.contains(",origin,warnings\r\n3,test,"),
        "{csv}"
    );

    let (code, out, folder) = run(&hbs, &project, "gw_late");
    assert_eq!(code, Some(1), "{out}");
    assert!(out.contains("[시뮬레이션 실행] 실패: 1\n"), "{out}");
    let lines = support::record_lines(&folder);
    assert!(line_of(&lines, "verdict", 9).contains("\"verdict\":\"pass\""));
    assert!(line_of(&lines, "verdict", 11).contains("\"verdict\":\"fail\""));
    assert!(line_of(&lines, "slot", 7).contains("\"held_to\":10000000,"));
}
