//! Keys, pointer and activation (`hbs_view_explorer.md` 49.8, case list "활성"): on a
//! recording navigator, a file goes to its start, a test to its key, a link to its start; a
//! folder and a test file with tests expand; an `Issue` row does nothing; an event that names
//! a row of an earlier source does nothing.

use std::io::ErrorKind;
use std::path::Path;
use std::sync::Arc;

use gpui::{KeyDownEvent, Keystroke, PlatformInput, TestAppContext};
use hbs_view_explorer::ExplorerRowKind;
use hbs_workspace::{
    EntryKind, IoFailure, NavRequest, NavTarget, Navigator, NavigatorEvent, ProjectEntry,
    ProjectSnapshot, ProjectState, ScanState, TestKey,
};

use super::{absolute, chevron, double_click, labels, painted, project};
use crate::support::ExplorerHarness;

fn requested(path: Arc<Path>, target: NavTarget) -> NavigatorEvent {
    NavigatorEvent::Requested(NavRequest { path, target })
}

/// The labels of the rows the explorer holds now.
fn shown(h: &mut ExplorerHarness) -> Vec<String> {
    labels(&h.frame().rows)
        .into_iter()
        .map(str::to_owned)
        .collect()
}

#[gpui::test]
fn enter_activates_a_leaf_and_expands_what_can_expand(cx: &mut TestAppContext) {
    let (mut h, scratch, snapshot) = project("explorer-activate-keys", cx);
    let navigator = h.navigator.clone();
    let events = h.record::<Navigator, NavigatorEvent>(&navigator);
    let tree = h.tree_focus();
    h.focus(&tree);
    assert_eq!(shown(&mut h), ["drafts", "tests", "README.md"]);

    // A file that is no test: its start.
    assert!(!h.key("end"));
    assert!(!h.key("enter"));
    assert_eq!(
        events.take(),
        [requested(
            absolute(&snapshot, "README.md"),
            NavTarget::Start
        )]
    );
    // A folder: `enter` expands and collapses, `right` expands; nothing is requested.
    assert!(!h.key("home"));
    assert!(!h.key("enter"));
    assert_eq!(
        h.frame().rows[0].kind,
        ExplorerRowKind::Folder { expanded: true }
    );
    assert!(!h.key("enter"));
    assert_eq!(
        h.frame().rows[0].kind,
        ExplorerRowKind::Folder { expanded: false }
    );
    assert!(!h.key("down"));
    assert!(!h.key("right"));
    assert!(!h.key("down"));
    assert!(!h.key("enter"));
    assert_eq!(
        shown(&mut h),
        [
            "drafts",
            "tests",
            "전원 시험",
            "power cycle.hbt",
            "boot.hbt",
            "README.md"
        ]
    );
    // A test file with tests: `enter` expands it and opens nothing (49.8 item 4).
    assert!(!h.key("down"));
    assert!(!h.key("enter"));
    assert_eq!(
        h.frame().rows[3].kind,
        ExplorerRowKind::File {
            expanded: Some(true)
        }
    );
    assert!(events.take().is_empty());
    // A test with an `id`: its key is the id.
    assert!(!h.key("down"));
    assert!(!h.key("enter"));
    assert_eq!(
        events.take(),
        [requested(
            absolute(&snapshot, r"tests\전원 시험\power cycle.hbt"),
            NavTarget::Test(TestKey::Id(Arc::from("power_cycle")))
        )]
    );
    // A test without one: its title as written.
    assert!(!h.key("down"));
    assert!(!h.key("right"));
    assert!(!h.key("down"));
    assert_eq!(h.frame().rows[6].label.as_ref(), "전원 켜기");
    assert!(!h.key("enter"));
    assert_eq!(
        events.take(),
        [requested(
            absolute(&snapshot, r"tests\boot.hbt"),
            NavTarget::Test(TestKey::Title(Arc::from("전원 켜기")))
        )]
    );
    // `space` does what `enter` does.
    assert!(!h.key("space"));
    assert_eq!(events.take().len(), 1);
    assert!(!h.key("up"));
    assert!(!h.key("space"));
    assert_eq!(
        h.frame().rows[5].kind,
        ExplorerRowKind::File {
            expanded: Some(false)
        }
    );
    assert!(events.take().is_empty());
    scratch.finish();
}

#[gpui::test]
fn a_double_press_activates_and_a_chevron_press_expands(cx: &mut TestAppContext) {
    let (mut h, scratch, snapshot) = project("explorer-activate-pointer", cx);
    let navigator = h.navigator.clone();
    let events = h.record::<Navigator, NavigatorEvent>(&navigator);
    // A double press on a folder changes its expansion.
    let tests = painted(&mut h, 1).bounds.center();
    double_click(&mut h, tests);
    assert_eq!(
        shown(&mut h),
        ["drafts", "tests", "전원 시험", "boot.hbt", "README.md"]
    );
    double_click(&mut h, tests);
    assert_eq!(shown(&mut h), ["drafts", "tests", "README.md"]);
    // A chevron press expands too.
    let at = chevron(&mut h, 1);
    super::click(&mut h, at);
    let at = chevron(&mut h, 3);
    super::click(&mut h, at);
    assert_eq!(
        shown(&mut h),
        [
            "drafts",
            "tests",
            "전원 시험",
            "boot.hbt",
            "전원 켜기",
            "README.md"
        ]
    );
    assert!(
        events.take().is_empty(),
        "one press only selects or expands"
    );
    // A double press on a test file with tests opens it at its start (49.8 item 4).
    let boot = painted(&mut h, 3).bounds.center();
    double_click(&mut h, boot);
    assert_eq!(
        events.take(),
        [requested(
            absolute(&snapshot, r"tests\boot.hbt"),
            NavTarget::Start
        )]
    );
    // A double press on a test goes to it.
    let test = painted(&mut h, 4).bounds.center();
    double_click(&mut h, test);
    assert_eq!(
        events.take(),
        [requested(
            absolute(&snapshot, r"tests\boot.hbt"),
            NavTarget::Test(TestKey::Title(Arc::from("전원 켜기")))
        )]
    );
    scratch.finish();
}

#[gpui::test]
fn a_link_goes_to_its_start_and_an_issue_row_does_nothing(cx: &mut TestAppContext) {
    let mut h = ExplorerHarness::new(cx);
    let navigator = h.navigator.clone();
    let events = h.record::<Navigator, NavigatorEvent>(&navigator);
    let snapshot = Arc::new(
        ProjectSnapshot::new(
            Arc::from(Path::new(r"C:\hbs-fixture\링크 폴더")),
            1,
            vec![ProjectEntry {
                path: Arc::from(Path::new("모음")),
                depth: 0,
                kind: EntryKind::Link,
                issue: None,
            }],
            ScanState::Truncated { limit: 1 },
        )
        .unwrap(),
    );
    h.set_state(ProjectState::Ready(Arc::clone(&snapshot)));
    let tree = h.tree_focus();
    h.focus(&tree);
    assert_eq!(shown(&mut h), ["항목이 너무 많아 일부만 보입니다", "모음"]);
    // The truncation row.
    assert!(!h.key("home"));
    assert!(!h.key("enter"));
    assert!(events.take().is_empty());
    // The link.
    assert!(!h.key("down"));
    assert!(!h.key("enter"));
    assert_eq!(
        events.take(),
        [requested(absolute(&snapshot, "모음"), NavTarget::Start)]
    );
    // The failed root's row.
    h.set_state(ProjectState::Failed {
        root: Arc::from(Path::new(r"C:\hbs-fixture\없는 폴더")),
        failure: IoFailure {
            kind: ErrorKind::NotFound,
            os_code: Some(3),
            message: "없음".to_owned(),
        },
    });
    h.draw();
    assert!(!h.key("home"));
    assert!(!h.key("enter"));
    let row = painted(&mut h, 0).bounds.center();
    double_click(&mut h, row);
    assert!(events.take().is_empty());
}

#[gpui::test]
fn an_event_for_a_row_of_an_earlier_source_does_nothing(cx: &mut TestAppContext) {
    let (mut h, scratch, _snapshot) = project("explorer-activate-late", cx);
    let navigator = h.navigator.clone();
    let events = h.record::<Navigator, NavigatorEvent>(&navigator);
    let tree = h.tree_focus();
    h.focus(&tree);
    assert!(!h.key("end"));
    // The tree activates `README.md`, and in the same update, before the view hears of it,
    // the view gets the rows of another state: the event names a row it no longer shows.
    let view = h.view.clone();
    let failed = Arc::new(ProjectState::Failed {
        root: Arc::from(Path::new(r"C:\hbs-fixture\없는 폴더")),
        failure: IoFailure {
            kind: ErrorKind::NotFound,
            os_code: Some(3),
            message: "없음".to_owned(),
        },
    });
    h.cx.update(|window, cx| {
        let enter = KeyDownEvent {
            keystroke: Keystroke::parse("enter").unwrap(),
            is_held: false,
            prefer_character_input: false,
        };
        window.dispatch_event(PlatformInput::KeyDown(enter), cx);
        view.update(cx, |view, cx| view.set_project_state(failed, cx));
    });
    h.draw();
    assert!(events.take().is_empty());
    assert_eq!(shown(&mut h), ["없는 폴더"]);
    // A toggle request that comes late changes nothing either.
    h.open_folder(scratch.root()).unwrap();
    h.focus(&tree);
    assert!(!h.key("down"));
    assert_eq!(shown(&mut h), ["drafts", "tests", "README.md"]);
    let builds = h.frame().builds;
    h.cx.update(|window, cx| {
        let right = KeyDownEvent {
            keystroke: Keystroke::parse("right").unwrap(),
            is_held: false,
            prefer_character_input: false,
        };
        window.dispatch_event(PlatformInput::KeyDown(right), cx);
        let failed = Arc::new(ProjectState::Failed {
            root: Arc::from(Path::new(r"C:\hbs-fixture\없는 폴더")),
            failure: IoFailure {
                kind: ErrorKind::NotFound,
                os_code: Some(3),
                message: "없음".to_owned(),
            },
        });
        view.update(cx, |view, cx| view.set_project_state(failed, cx));
    });
    h.draw();
    assert_eq!(h.frame().builds, builds, "no expansion, no build");
    assert_eq!(shown(&mut h), ["없는 폴더"]);
    scratch.finish();
}

/// A snapshot of one file at depth 0 under the invented root of `wide_snapshot`.
fn one_file(name: &str, generation: u64) -> Arc<ProjectSnapshot> {
    Arc::new(
        ProjectSnapshot::new(
            Arc::from(Path::new(crate::support::WIDE_ROOT)),
            generation,
            vec![ProjectEntry {
                path: Arc::from(Path::new(name)),
                depth: 0,
                kind: EntryKind::File,
                issue: None,
            }],
            ScanState::Complete,
        )
        .unwrap(),
    )
}

#[gpui::test]
fn a_row_is_read_in_the_snapshot_its_rows_were_built_from(cx: &mut TestAppContext) {
    let mut h = ExplorerHarness::new(cx);
    let navigator = h.navigator.clone();
    let events = h.record::<Navigator, NavigatorEvent>(&navigator);
    let first = one_file("a.txt", 1);
    h.set_state(ProjectState::Ready(Arc::clone(&first)));
    let tree = h.tree_focus();
    h.focus(&tree);
    assert!(!h.key("home"));
    // A newer snapshot whose entry 0 is another file arrives; its build has not run when the
    // tree, still showing the first rows, activates entry 0.
    h.set_state(ProjectState::Ready(one_file("b.txt", 2)));
    assert!(!h.key("enter"));
    assert_eq!(
        events.take(),
        [requested(absolute(&first, "a.txt"), NavTarget::Start)]
    );
    assert_eq!(shown(&mut h), ["b.txt"]);
}
