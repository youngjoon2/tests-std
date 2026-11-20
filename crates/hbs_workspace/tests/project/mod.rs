//! The project service of contract 27: the folder scan, the state, the input generation
//! (`hbs_workspace.md` 27.4). Package S2-G3 writes the behaviour tests from the case list of
//! 27.10 here; `support::write_project` writes the folder of `fixtures::PROJECT_FILES`.
//!
//! Until then this module holds the test that sees the stage stubs (S2-CG decisions 9):
//! `open_folder` and `rescan` answer `NotInThisStage`, and nothing changes or is emitted.

use std::sync::Arc;

use gpui::{AppContext, TestAppContext};
use hbs_workspace::{Documents, Project, ProjectError, ProjectEvent, ProjectState, ScanLimits};

use crate::support::{Recorder, Scratch, write_project};

#[gpui::test]
fn open_folder_rescan_and_close_change_nothing_in_the_skeleton(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-project-stub");
    write_project(&scratch);
    let documents = cx.new(Documents::new);
    let project = cx.new(|cx| Project::new(documents, ScanLimits::PRODUCT, cx));
    let events = Recorder::<ProjectEvent>::new(&project, cx);
    let before = project.read_with(cx, |project, _| project.state());

    let root = scratch.root().to_path_buf();
    let opened = project.update(cx, |project, cx| project.open_folder(&root, cx));
    assert_eq!(opened, Err(ProjectError::NotInThisStage));
    let rescanned = project.update(cx, |project, cx| project.rescan(cx));
    assert_eq!(rescanned, Err(ProjectError::NotInThisStage));
    project.update(cx, |project, cx| project.close(cx));
    cx.run_until_parked();

    assert_eq!(events.take(), Vec::<ProjectEvent>::new());
    let after = project.read_with(cx, |project, _| project.state());
    assert!(Arc::ptr_eq(&before, &after));
    assert_eq!(*after, ProjectState::NoFolder);
    assert_eq!(project.read_with(cx, |project, _| project.inputs()), 0);
    scratch.finish();
}
