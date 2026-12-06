//! The frame record for each project state (`hbs_view_explorer.md` 49.7 item 1, case list
//! "상태마다"): the state line, the rows, the generation and whether the tree is drawn, given
//! through `set_project_state` and through the project's events (49.7 item 2).

use std::io::ErrorKind;
use std::path::Path;
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_ui::icons::Icon;
use hbs_view_explorer::{
    EXPLORER_NO_FOLDER, EXPLORER_SCANNING, ExplorerFrame, ExplorerRow, ExplorerRowKind,
    ExplorerState,
};
use hbs_workspace::fixtures::{PROJECT_ROOT, snapshot_small};
use hbs_workspace::{EntryKind, IoFailure, ProjectEntry, ProjectSnapshot, ProjectState, ScanState};

use super::{file, folder, project, ready, row};
use crate::support::{ExplorerHarness, Scratch, write_project};

/// The rows of a snapshot of the invented project with nothing expanded.
fn closed() -> Vec<ExplorerRow> {
    vec![
        folder(0, 0, "drafts", false),
        folder(1, 0, "tests", false),
        file(5, 0, "README.md", None, None),
    ]
}

/// The parts of a frame a state decides, the tree reduced to whether it was drawn and
/// whether it was empty.
fn parts(
    frame: &ExplorerFrame,
) -> (
    ExplorerState,
    Option<&str>,
    Vec<ExplorerRow>,
    Option<u64>,
    Option<bool>,
) {
    (
        frame.state,
        frame.message.as_ref().map(|message| message.as_ref()),
        frame.rows.to_vec(),
        frame.generation,
        frame.tree.as_ref().map(|tree| tree.empty),
    )
}

fn failure(message: &str) -> IoFailure {
    IoFailure {
        kind: ErrorKind::NotFound,
        os_code: Some(3),
        message: message.to_owned(),
    }
}

#[gpui::test]
fn no_folder_and_a_first_scan_show_their_line_and_no_tree(cx: &mut TestAppContext) {
    let mut h = ExplorerHarness::new(cx);
    let frame = h.frame();
    assert_eq!(
        parts(&frame),
        (
            ExplorerState::NoFolder,
            Some(EXPLORER_NO_FOLDER),
            vec![],
            None,
            None
        )
    );
    h.set_state(ProjectState::Scanning {
        root: Arc::from(Path::new(PROJECT_ROOT)),
        previous: None,
    });
    h.draw();
    let frame = h.frame();
    // Not "no folder" and not an empty tree while the scan runs (FB-5).
    assert_eq!(
        parts(&frame),
        (
            ExplorerState::Scanning,
            Some(EXPLORER_SCANNING),
            vec![],
            None,
            None
        )
    );
    assert_eq!((frame.builds, frame.dropped), (0, 0));
}

#[gpui::test]
fn a_ready_snapshot_shows_its_rows_and_a_rescan_keeps_them_under_the_line(cx: &mut TestAppContext) {
    let mut h = ExplorerHarness::new(cx);
    let snapshot = snapshot_small();
    h.set_state(ProjectState::Ready(Arc::clone(&snapshot)));
    h.draw();
    let frame = h.frame();
    assert_eq!(
        parts(&frame),
        (ExplorerState::Ready, None, closed(), Some(1), Some(false))
    );
    assert_eq!(frame.builds, 1);
    assert_eq!(
        frame.tree.unwrap().rows.len(),
        3,
        "the tree paints the rows"
    );
    // A rescan of the same root shows the previous rows with the state line; the shown
    // snapshot is the same `Arc`, so nothing is built.
    h.set_state(ProjectState::Scanning {
        root: Arc::clone(snapshot.root()),
        previous: Some(Arc::clone(&snapshot)),
    });
    h.draw();
    let frame = h.frame();
    assert_eq!(
        parts(&frame),
        (
            ExplorerState::Scanning,
            Some(EXPLORER_SCANNING),
            closed(),
            Some(1),
            Some(false)
        )
    );
    assert_eq!(frame.builds, 1);
    h.set_state(ProjectState::Ready(Arc::clone(&snapshot)));
    h.draw();
    assert_eq!(h.frame().builds, 1, "the same snapshot");
    // Another `Arc` of an equal snapshot (as the project places when the unsaved entries
    // change) is built again.
    h.set_state(ProjectState::Ready(Arc::new((*snapshot).clone())));
    h.draw();
    let frame = h.frame();
    assert_eq!(frame.builds, 2);
    assert_eq!(frame.rows.to_vec(), closed());
}

#[gpui::test]
fn a_failed_root_is_one_row_with_the_reason(cx: &mut TestAppContext) {
    let mut h = ExplorerHarness::new(cx);
    h.set_state(ProjectState::Failed {
        root: Arc::from(Path::new(r"C:\hbs-fixture\없는 폴더")),
        failure: failure("The system cannot find the path specified. (os error 3)"),
    });
    h.draw();
    let root_row = row(
        None,
        None,
        0,
        "없는 폴더",
        ExplorerRowKind::Issue,
        Some(
            "쓸 수 없음(읽지 못함: 운영체제 원문: The system cannot find the path specified. (os error 3))",
        ),
        Some(Icon::Warning),
    );
    let frame = h.frame();
    assert_eq!(
        parts(&frame),
        (
            ExplorerState::Failed,
            None,
            vec![root_row.clone()],
            None,
            Some(false)
        )
    );
    // The filter is not used on the failed root's row, and nothing is built.
    h.set_filter("smoke");
    h.draw();
    let frame = h.frame();
    assert_eq!(frame.rows.to_vec(), [root_row]);
    assert_eq!(frame.builds, 0);
    // A root without a last segment is named whole; a system text of only spaces is no text.
    h.set_state(ProjectState::Failed {
        root: Arc::from(Path::new(r"C:\")),
        failure: failure("  "),
    });
    h.draw();
    assert_eq!(
        h.frame().rows.to_vec(),
        [row(
            None,
            None,
            0,
            r"C:\",
            ExplorerRowKind::Issue,
            Some("쓸 수 없음(읽지 못함)"),
            Some(Icon::Warning),
        )]
    );
}

#[gpui::test]
fn an_empty_tree_is_drawn_for_an_empty_folder_and_for_a_filter_that_keeps_nothing(
    cx: &mut TestAppContext,
) {
    let mut h = ExplorerHarness::new(cx);
    let root: Arc<Path> = Arc::from(Path::new(PROJECT_ROOT));
    let empty =
        ProjectSnapshot::new(Arc::clone(&root), 2, Vec::new(), ScanState::Complete).unwrap();
    h.set_state(ProjectState::Ready(Arc::new(empty)));
    h.draw();
    // The tree is drawn with its empty label `EXPLORER_NO_ROWS`, without a state line.
    assert_eq!(
        parts(&h.frame()),
        (ExplorerState::Ready, None, vec![], Some(2), Some(true))
    );
    let readme = ProjectSnapshot::new(
        root,
        3,
        vec![ProjectEntry {
            path: Arc::from(Path::new("README.md")),
            depth: 0,
            kind: EntryKind::File,
            issue: None,
        }],
        ScanState::Complete,
    )
    .unwrap();
    h.set_state(ProjectState::Ready(Arc::new(readme)));
    h.draw();
    assert_eq!(
        h.frame().rows.to_vec(),
        [file(0, 0, "README.md", None, None)]
    );
    h.set_filter("smoke");
    h.draw();
    assert_eq!(
        parts(&h.frame()),
        (ExplorerState::Ready, None, vec![], Some(3), Some(true))
    );
}

#[gpui::test]
fn the_view_follows_the_projects_events(cx: &mut TestAppContext) {
    let scratch = Scratch::new("explorer-states-events");
    write_project(&scratch);
    let mut h = ExplorerHarness::new(cx);
    let project = h.project.clone();
    // The state changes at once; the scan has not run yet.
    let root = scratch.root().to_path_buf();
    h.cx.update(|_, cx| project.update(cx, |project, cx| project.open_folder(&root, cx)))
        .unwrap();
    let frame = h.frame();
    assert_eq!(frame.state, ExplorerState::Scanning);
    assert_eq!(frame.message.as_deref(), Some(EXPLORER_SCANNING));
    assert!(frame.rows.is_empty());
    h.draw();
    let first = ready(&mut h);
    let frame = h.frame();
    assert_eq!(
        parts(&frame),
        (
            ExplorerState::Ready,
            None,
            closed(),
            Some(first.generation()),
            Some(false)
        )
    );
    // A rescan keeps the rows under the state line, then shows those of the new scan.
    h.cx.update(|_, cx| project.update(cx, |project, cx| project.rescan(cx)))
        .unwrap();
    let frame = h.frame();
    assert_eq!(frame.state, ExplorerState::Scanning);
    assert_eq!(frame.rows.to_vec(), closed());
    assert_eq!(frame.generation, Some(first.generation()));
    h.draw();
    let second = ready(&mut h);
    assert_ne!(second.generation(), first.generation());
    let frame = h.frame();
    assert_eq!(frame.rows.to_vec(), closed());
    assert_eq!(frame.generation, Some(second.generation()));
    // Closing the folder.
    h.cx.update(|_, cx| project.update(cx, |project, cx| project.close(cx)));
    h.draw();
    assert_eq!(
        parts(&h.frame()),
        (
            ExplorerState::NoFolder,
            Some(EXPLORER_NO_FOLDER),
            vec![],
            None,
            None
        )
    );
    // A folder that is not there.
    let missing = scratch.root().join("없음");
    h.open_folder(&missing).unwrap();
    let state = h.cx.update(|_, cx| project.read(cx).state());
    let ProjectState::Failed { failure, .. } = &*state else {
        panic!("the missing folder is {state:?}");
    };
    let note = match failure.message.trim() {
        "" => "쓸 수 없음(읽지 못함)".to_owned(),
        text => format!("쓸 수 없음(읽지 못함: 운영체제 원문: {text})"),
    };
    assert_eq!(
        parts(&h.frame()),
        (
            ExplorerState::Failed,
            None,
            vec![row(
                None,
                None,
                0,
                "없음",
                ExplorerRowKind::Issue,
                Some(&note),
                Some(Icon::Warning),
            )],
            None,
            Some(false)
        )
    );
    scratch.finish();
}

#[gpui::test]
fn a_new_explorer_shows_a_project_that_is_already_ready(cx: &mut TestAppContext) {
    // The harness's explorer was made before the folder opened; a second one made after
    // reads the project's ready state and builds its rows.
    let (mut h, scratch, snapshot) = project("explorer-states-late", cx);
    let services = hbs_view_explorer::ExplorerServices {
        project: h.project.clone(),
        navigator: h.navigator.clone(),
    };
    let late = h.cx.update(|window, cx| {
        let appearance = gpui::AppContext::new(cx, |cx| hbs_ui::UiAppearance::defaults(window, cx));
        appearance.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        hbs_view_explorer::create_explorer(services, appearance, 20, window, cx)
    });
    late.update(&mut h.cx, |v, cx| v.show_folders(true, cx));
    h.draw();
    let frame = h.cx.update(|_, cx| late.read(cx).frame(cx));
    assert_eq!(frame.state, ExplorerState::Ready);
    assert_eq!(frame.rows.to_vec(), closed());
    assert_eq!(frame.generation, Some(snapshot.generation()));
    assert_eq!(frame.builds, 2);
    scratch.finish();
}

/// Package FU3-UI (owner check 3, the mock's `.row .chev` and `.row .ico`): the folder view's
/// root row draws its chevron and folder as the tree draws its rows' glyphs, 0.85 rem centred
/// in a 1 rem slot, at UI 14 and 18. Catches the 1 rem glyphs of before.
#[gpui::test]
fn the_root_row_of_the_folder_view_draws_the_tree_rows_glyphs(cx: &mut TestAppContext) {
    let mut h = ExplorerHarness::new(cx);
    h.set_state(ProjectState::Ready(snapshot_small()));
    for base in [14_u8, 18] {
        let font = hbs_ui::metrics::FontSize::new(i32::from(base)).unwrap();
        let appearance = h.appearance.clone();
        h.cx.update(|_, cx| {
            appearance.update(cx, |a, cx| {
                a.set_fonts(font, hbs_ui::metrics::FontSize::CONTENT_DEFAULT, cx)
            })
        });
        h.draw();
        let rem = f32::from(base);
        let step = |at_14: f32| (at_14 * rem / 14.).round();
        for selector in ["project-root-chevron", "project-root-icon"] {
            let glyph = h.cx.debug_bounds(selector).unwrap();
            assert!(
                (glyph.size.width - gpui::px(step(12.))).abs() <= gpui::px(0.5)
                    && (glyph.size.height - gpui::px(step(12.))).abs() <= gpui::px(0.5),
                "{selector} at UI {base}: {glyph:?}"
            );
        }
        let chevron = h.cx.debug_bounds("project-root-chevron").unwrap();
        let folder = h.cx.debug_bounds("project-root-icon").unwrap();
        // As a tree row's (review L2): the chevron centred in its gap-step slot at the row's
        // start, the folder on the start line after the row's gap.
        let row = h.cx.debug_bounds("project-root-chevron").unwrap();
        let _ = row;
        let slot_centre = step(8.) / 2.;
        let folder_left = step(8.) + step(4.);
        assert!(
            ((folder.left() - chevron.center().x) - gpui::px(folder_left - slot_centre)).abs()
                <= gpui::px(0.5),
            "{chevron:?} {folder:?} at UI {base}"
        );
    }
}
