//! Package SLOT-N2 (acceptance 7, ADR 0067): a test file with a slot runs to its end through the
//! real `hbs.exe` and simulator. The hand file `fixtures/s13/slot/csv/d_same_slot.hbt` (one slot
//! of 10 ms whose two `expect` lines watch the frames the gateway model routes from `BUS_A` to
//! `BUS_B` and `BUS_C`) runs with the hand profiles of `fixtures/s13/slot/project/duts/`: with
//! `gw` both frames come inside the slot and the test passes; with `gw_late` the frame on `BUS_C`
//! comes 12 ms after the send, after the slot's end, and its line fails. The record is of
//! version 6 and holds the slot's `slot` line; the CSV report is of export version 3. Each run
//! is awaited to its exit (`run_bounded`).
//!
//! The same test closes criterion 6 of package SLOT-N3, which judgment J188 put after SLOT-N2
//! (package SLOT-G): the `.hbt` the CSV conversion makes of `d_same_slot.csv` (the hand pair
//! `fixtures/s13/slot/csv/d_same_slot.hbt`) prints `통과: 1` on `gw` and fails its `BUS_C` line
//! on `gw_late`.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use hbs_record::EventBody;
use hbs_record::version6::{SlotAnchor, SlotEvent};
use hbs_schema::Nanos;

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

/// The record in `folder`, read as typed lines.
fn record(folder: &Path) -> Vec<EventBody> {
    hbs_run_store::read_run(folder)
        .unwrap_or_else(|error| panic!("{error:?}"))
        .events
        .into_iter()
        .map(|event| event.body)
        .collect()
}

/// The record version its header states.
fn version(lines: &[EventBody]) -> u32 {
    match lines.first() {
        Some(EventBody::Header(header)) => header.record,
        other => panic!("a header first: {other:?}"),
    }
}

/// The verdict word of the verdict line of the step at `line`.
fn verdict_at(lines: &[EventBody], line: u32) -> &'static str {
    lines
        .iter()
        .find_map(|body| match body {
            EventBody::Verdict(verdict) if verdict.step.line == line => {
                Some(verdict.verdict.kind().as_str())
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("no verdict line at {line}: {lines:#?}"))
}

/// The `slot` line whose step is at `line`.
fn slot_at(lines: &[EventBody], line: u32) -> &SlotEvent {
    lines
        .iter()
        .find_map(|body| match body {
            EventBody::Slot(slot) if slot.step.line == line => Some(slot),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no slot line at {line}: {lines:#?}"))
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
    let lines = record(&folder);
    assert_eq!(version(&lines), 6);
    for line in [9, 11] {
        assert_eq!(verdict_at(&lines, line), "pass");
    }
    let slot = slot_at(&lines, 7);
    assert_eq!(slot.length, 10_000_000);
    assert_eq!(slot.anchor, SlotAnchor::Start);
    assert_eq!(
        (slot.nominal.start, slot.nominal.end),
        (Nanos(0), Nanos(10_000_000))
    );
    assert_eq!(slot.held_to, Some(Nanos(10_000_000)));
    assert!(slot.overrun.is_none());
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
    let lines = record(&folder);
    assert_eq!(verdict_at(&lines, 9), "pass");
    assert_eq!(verdict_at(&lines, 11), "fail");
    assert_eq!(slot_at(&lines, 7).held_to, Some(Nanos(10_000_000)));
}
