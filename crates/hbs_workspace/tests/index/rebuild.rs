//! When the index is built again (`hbs_workspace.md` 27.16 items 6 and 9): after a `Saved` of
//! a test file's document the entry is `NotIndexed` at once and then holds the index of the
//! saved bytes, the other entries keep their values, the snapshots stay of the same scan and the
//! input generation rises only for the save; `rescan` builds every entry again, and a file
//! another program changed is seen only then (no file watching); a read that ends after the
//! folder was closed or scanned again is not placed.

use std::fs;
use std::sync::Arc;

use gpui::{Entity, TestAppContext};
use hbs_workspace::{
    EditMerge, FileIndex, Project, ProjectEvent, ProjectSnapshot, ProjectState, ScanLimits,
};

use super::{by_id, by_title, entry_of, known, tests_of};
use crate::documents::{edit, open, save, snapshot};
use crate::project::{ended, project, ready, scan, split};
use crate::support::{EventLog, Scratch, write_project};

/// The state of the project now, which must be `Ready`.
fn now(project: &Entity<Project>, cx: &mut TestAppContext) -> Arc<ProjectSnapshot> {
    ready(&project.read_with(cx, |project, _| project.state()))
}

/// The text `boot.hbt` holds after the test of `saved_boot_test` adds a second test to it.
const ADDED: &str = "test 둘째 시험\n  tags late\n";

/// The saved `boot.hbt`: `NotIndexed` placed at once after the raised input generation, then
/// the index of the saved bytes with each test's line (package AIC-F); every other entry keeps
/// its value, every snapshot is of the first scan (generation, entries, file list) and the input
/// generation rose once.
#[gpui::test]
fn a_saved_test_file_is_indexed_again(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2b-index-saved");
    write_project(&scratch);
    let root = scratch.root().to_path_buf();
    let (documents, project, events) = project(ScanLimits::PRODUCT, cx);
    let log = EventLog::new(&documents, cx);
    let first = scan(&project, &events, &root, cx);
    let boot = entry_of(&first, &["tests", "boot.hbt"]);
    let id = open(&documents, &log, &root.join("tests").join("boot.hbt"), cx);
    let end = snapshot(&documents, id, cx).text.as_bytes().len();
    edit(&documents, id, &[(end, end, ADDED)], EditMerge::NewStep, cx);
    cx.run_until_parked();
    events.take();
    log.take();
    let inputs = project.read_with(cx, |project, _| project.inputs());

    save(&documents, &log, id, cx);
    let saved = events.take();
    match saved.as_slice() {
        [
            ProjectEvent::InputsChanged(raised),
            ProjectEvent::Changed(state),
            ..,
        ] => {
            assert_eq!(*raised, inputs + 1);
            assert_eq!(ready(state).index(boot), Some(&FileIndex::NotIndexed));
        }
        other => panic!("not indexed again at once: {other:?}"),
    }
    let (states, raised) = split(&saved);
    assert_eq!(raised, [inputs + 1], "only the save raises the inputs");
    for state in &states {
        let placed = ready(state);
        assert_eq!(placed.generation(), first.generation());
        assert_eq!(placed.entries(), first.entries());
        assert!(Arc::ptr_eq(placed.files(), first.files()));
    }
    let last = now(&project, cx);
    assert_eq!(
        tests_of(&last, boot),
        [
            by_title("전원 켜기", known(&[])),
            by_title("둘째 시험", known(&["late"]))
        ]
    );
    // Package AIC-F: the read of the saved bytes places each test's line with its value.
    let saved_text = std::fs::read_to_string(root.join("tests").join("boot.hbt")).unwrap();
    let line_of = |head: &str| {
        let at = saved_text.lines().position(|line| line == head).unwrap();
        std::num::NonZeroU32::new(u32::try_from(at + 1).unwrap())
    };
    assert_eq!(last.test_line(boot, 0), line_of("test 전원 켜기"));
    assert_eq!(last.test_line(boot, 1), line_of("test 둘째 시험"));
    for entry in 0..first.entries().len() as u32 {
        if entry != boot {
            assert_eq!(last.index(entry), first.index(entry), "entry {entry}");
        }
    }
    assert!(last.unsaved().is_empty());
    scratch.finish();
}

/// A file another program changed keeps its index until `rescan`, which builds every entry
/// again in a scan of a later generation.
#[gpui::test]
fn a_rescan_indexes_again_and_nothing_is_watched(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2b-index-rescan");
    write_project(&scratch);
    let root = scratch.root().to_path_buf();
    let (_documents, project, events) = project(ScanLimits::PRODUCT, cx);
    let first = scan(&project, &events, &root, cx);
    let power = entry_of(&first, &["tests", "전원 시험", "power cycle.hbt"]);
    let boot = entry_of(&first, &["tests", "boot.hbt"]);
    let power_path = root.join("tests").join("전원 시험").join("power cycle.hbt");
    fs::write(&power_path, "test 바뀐 시험\n  id changed\n").unwrap();
    fs::write(root.join("tests").join("boot.hbt"), b"\xC0\n").unwrap();
    cx.run_until_parked();
    assert_eq!(
        events.take(),
        Vec::<ProjectEvent>::new(),
        "no file watching"
    );
    assert_eq!(now(&project, cx).index(power), first.index(power));

    let inputs = project.read_with(cx, |project, _| project.inputs());
    let rescanned = project.update(cx, |project, cx| project.rescan(cx));
    assert_eq!(rescanned, Ok(()));
    assert_eq!(events.take().len(), 1, "Scanning");
    cx.run_until_parked();
    let second = ended(events.take(), inputs + 1);
    assert!(second.generation() > first.generation());
    assert_eq!(
        tests_of(&second, power),
        [by_id("changed", "바뀐 시험", known(&[]))]
    );
    assert!(matches!(second.index(boot), Some(FileIndex::Unreadable(_))));
    scratch.finish();
}

/// What a test does when the snapshot with the saved entry `NotIndexed` is placed, before the
/// read of the saved bytes ends.
#[derive(Clone, Copy)]
enum Then {
    Close,
    Rescan,
}

/// Saves `boot.hbt` after adding a test and calls `then` on the project while the read of the
/// saved bytes runs; returns the project events from the save on and the first scan.
fn save_and_then(
    prefix: &str,
    then: Then,
    cx: &mut TestAppContext,
) -> (
    Scratch,
    Entity<Project>,
    Vec<ProjectEvent>,
    Arc<ProjectSnapshot>,
) {
    let scratch = Scratch::new(prefix);
    write_project(&scratch);
    let root = scratch.root().to_path_buf();
    let (documents, project, events) = project(ScanLimits::PRODUCT, cx);
    let log = EventLog::new(&documents, cx);
    let first = scan(&project, &events, &root, cx);
    let boot = entry_of(&first, &["tests", "boot.hbt"]);
    let id = open(&documents, &log, &root.join("tests").join("boot.hbt"), cx);
    let end = snapshot(&documents, id, cx).text.as_bytes().len();
    edit(&documents, id, &[(end, end, ADDED)], EditMerge::NewStep, cx);
    cx.run_until_parked();
    events.take();
    log.take();
    let _then = cx.update(|cx| {
        cx.subscribe(&project, move |project, event: &ProjectEvent, cx| {
            if let ProjectEvent::Changed(state) = event
                && let ProjectState::Ready(snapshot) = &**state
                && snapshot.index(boot) == Some(&FileIndex::NotIndexed)
            {
                project.update(cx, |project, cx| match then {
                    Then::Close => project.close(cx),
                    Then::Rescan => {
                        let rescanned = project.rescan(cx);
                        assert_eq!(rescanned, Ok(()));
                    }
                });
            }
        })
    });
    save(&documents, &log, id, cx);
    (scratch, project, events.take(), first)
}

/// The folder closed while the read of a saved file runs: nothing is placed after `NoFolder`.
#[gpui::test]
fn the_index_of_a_closed_folder_is_not_placed(cx: &mut TestAppContext) {
    let (scratch, project, saved, _first) = save_and_then("ws2b-index-closed", Then::Close, cx);
    let (states, _) = split(&saved);
    let Some(closed) = states
        .iter()
        .position(|state| **state == ProjectState::NoFolder)
    else {
        panic!("not closed: {saved:?}");
    };
    assert_eq!(
        closed,
        states.len() - 1,
        "nothing after NoFolder: {saved:?}"
    );
    assert_eq!(
        *project.read_with(cx, |project, _| project.state()),
        ProjectState::NoFolder
    );
    scratch.finish();
}

/// The folder scanned again while the read of a saved file runs: after `Scanning` only
/// snapshots of the new scan are placed, and it holds the index of the saved bytes.
#[gpui::test]
fn a_late_index_is_not_placed_over_a_new_scan(cx: &mut TestAppContext) {
    let (scratch, project, saved, first) = save_and_then("ws2b-index-late", Then::Rescan, cx);
    let (states, _) = split(&saved);
    let Some(scanning) = states
        .iter()
        .position(|state| matches!(**state, ProjectState::Scanning { .. }))
    else {
        panic!("no rescan: {saved:?}");
    };
    let later = &states[scanning + 1..];
    assert!(!later.is_empty());
    for state in later {
        assert!(ready(state).generation() > first.generation(), "{state:?}");
    }
    let last = now(&project, cx);
    let boot = entry_of(&last, &["tests", "boot.hbt"]);
    assert_eq!(
        tests_of(&last, boot),
        [
            by_title("전원 켜기", known(&[])),
            by_title("둘째 시험", known(&["late"]))
        ]
    );
    scratch.finish();
}
