//! The view's real parts (`hbs_view_explorer.md` 49.2, 49.7, 49.9): the constructor over the
//! project's state, the two setters that keep their value, the kind of a project state, and
//! focus. What the view builds and draws from them is package S2-G5's (`tests/explorer`).

use std::io::ErrorKind;
use std::path::Path;
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_view_explorer::ExplorerState;
use hbs_workspace::fixtures::snapshot_small;
use hbs_workspace::{IoFailure, ProjectState};

use crate::support::ExplorerHarness;

fn failed() -> ProjectState {
    ProjectState::Failed {
        root: Arc::from(Path::new(r"C:\hbs-fixture\없는 폴더")),
        failure: IoFailure {
            kind: ErrorKind::NotFound,
            os_code: Some(3),
            message: "The system cannot find the path specified. (os error 3)".to_owned(),
        },
    }
}

#[test]
fn the_state_kind_names_each_project_state() {
    assert_eq!(
        ExplorerState::of(&ProjectState::NoFolder),
        ExplorerState::NoFolder
    );
    let root: Arc<Path> = Arc::from(Path::new(r"C:\hbs-fixture\프로젝트 폴더"));
    assert_eq!(
        ExplorerState::of(&ProjectState::Scanning {
            root: Arc::clone(&root),
            previous: None
        }),
        ExplorerState::Scanning
    );
    assert_eq!(
        ExplorerState::of(&ProjectState::Scanning {
            root,
            previous: Some(snapshot_small())
        }),
        ExplorerState::Scanning
    );
    assert_eq!(
        ExplorerState::of(&ProjectState::Ready(snapshot_small())),
        ExplorerState::Ready
    );
    assert_eq!(ExplorerState::of(&failed()), ExplorerState::Failed);
}

#[gpui::test]
fn a_new_explorer_shows_the_projects_state_with_no_filter_and_no_build(cx: &mut TestAppContext) {
    let mut h = ExplorerHarness::new(cx);
    let frame = h.frame();
    assert_eq!(frame.state, ExplorerState::NoFolder);
    assert_eq!(frame.filter.as_ref(), "");
    // No folder: no snapshot, so no rows, no generation and no build (49.6 item 5, 49.7).
    assert_eq!(frame.generation, None);
    assert!(frame.rows.is_empty());
    assert_eq!((frame.builds, frame.dropped), (0, 0));
    // Drawing again builds nothing (49.6 item 7).
    h.draw();
    h.draw();
    let again = h.frame();
    assert_eq!((again.builds, again.dropped), (0, 0));
}

#[gpui::test]
fn the_filter_text_is_kept_as_given(cx: &mut TestAppContext) {
    let mut h = ExplorerHarness::new(cx);
    for text in ["smoke", "  smoke   power ", "Smoke", "스모크", ""] {
        h.set_filter(text);
        h.draw();
        assert_eq!(h.frame().filter.as_ref(), text);
    }
}

#[gpui::test]
fn the_last_project_state_given_is_the_one_shown(cx: &mut TestAppContext) {
    let mut h = ExplorerHarness::new(cx);
    let root: Arc<Path> = Arc::from(Path::new(r"C:\hbs-fixture\프로젝트 폴더"));
    let states = [
        (
            ProjectState::Scanning {
                root: Arc::clone(&root),
                previous: None,
            },
            ExplorerState::Scanning,
        ),
        (ProjectState::Ready(snapshot_small()), ExplorerState::Ready),
        (
            ProjectState::Scanning {
                root,
                previous: Some(snapshot_small()),
            },
            ExplorerState::Scanning,
        ),
        (failed(), ExplorerState::Failed),
        (ProjectState::NoFolder, ExplorerState::NoFolder),
    ];
    for (state, kind) in states {
        h.set_state(state);
        h.draw();
        assert_eq!(h.frame().state, kind);
    }
}

#[gpui::test]
fn focus_given_to_the_explorer_lands_on_the_tree_not_the_field(cx: &mut TestAppContext) {
    let mut h = ExplorerHarness::new(cx);
    let tree = h.tree_focus();
    let filter = h.filter_focus();
    assert_ne!(tree, filter);
    h.focus(&tree);
    assert!(h.is_focused(&tree));
    assert!(!h.is_focused(&filter));
    h.focus(&filter);
    assert!(h.is_focused(&filter));
    assert!(!h.is_focused(&tree));
}
