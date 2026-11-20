//! The project service of contract 27 (`hbs_workspace.md` 27.4), on real folders in scratch
//! folders: what a scan lists and in which order, with its bounds and the folders it cannot
//! read (`listing`); the states, one scan at a time, the input generation and the rescans the
//! documents start (`state`). The case list is 27.10, "프로젝트 훑기".
//!
//! Links are not made here: making one needs privileges a test may not have (27.12 check 6).
//! The link rule is tested on the crate's function that maps a directory entry to its
//! `EntryKind` (`src/scan.rs`), and the walk enters `Folder` entries only.

mod listing;
mod state;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{AppContext, Entity, TestAppContext};
use hbs_workspace::{
    Documents, EntryIssue, EntryKind, Project, ProjectEvent, ProjectSnapshot, ProjectState,
    ScanLimits,
};

use crate::support::Recorder;

/// A documents service and a project service over it, with a recorder of the project's
/// events.
pub fn project(
    limits: ScanLimits,
    cx: &mut TestAppContext,
) -> (Entity<Documents>, Entity<Project>, Recorder<ProjectEvent>) {
    let documents = cx.new(Documents::new);
    let project = cx.new(|cx| Project::new(documents.clone(), limits, cx));
    let events = Recorder::new(&project, cx);
    (documents, project, events)
}

/// Opens `root`; panics when the call refuses.
pub fn open_folder(project: &Entity<Project>, root: &Path, cx: &mut TestAppContext) {
    let opened = project.update(cx, |project, cx| project.open_folder(root, cx));
    assert_eq!(opened, Ok(()), "open_folder({})", root.display());
}

/// The snapshot of a `Ready` state.
pub fn ready(state: &ProjectState) -> Arc<ProjectSnapshot> {
    match state {
        ProjectState::Ready(snapshot) => Arc::clone(snapshot),
        other => panic!("not ready: {other:?}"),
    }
}

/// Opens `root`, parks the executor and returns the snapshot of the scan, checking the events:
/// `Scanning` without a previous snapshot and the raised input generation at once, `Ready`
/// and the raised input generation when the scan ends (`ended`).
pub fn scan(
    project: &Entity<Project>,
    events: &Recorder<ProjectEvent>,
    root: &Path,
    cx: &mut TestAppContext,
) -> Arc<ProjectSnapshot> {
    let inputs = project.read_with(cx, |project, _| project.inputs());
    open_folder(project, root, cx);
    let scanning = ProjectState::Scanning {
        root: Arc::from(root),
        previous: None,
    };
    assert_eq!(
        events.take(),
        [
            ProjectEvent::Changed(Arc::new(scanning)),
            ProjectEvent::InputsChanged(inputs + 1)
        ]
    );
    cx.run_until_parked();
    let snapshot = ended(events.take(), inputs + 2);
    assert_eq!(snapshot.root().as_ref(), root);
    let state = project.read_with(cx, |project, _| project.state());
    assert_eq!(ready(&state).root().as_ref(), root);
    snapshot
}

/// The snapshot a scan placed, from the events that came after it ran: `Ready` and the input
/// generation raised to `inputs`, first. A later part of the contract may place newer
/// snapshots of the same root after them (S2-CG plan G-16: the test index and `unsaved` of
/// package S2-G3b), so only these two are pinned and every later event must be a `Ready` of
/// the same root.
pub fn ended(events: Vec<ProjectEvent>, inputs: u64) -> Arc<ProjectSnapshot> {
    let snapshot = match events.as_slice() {
        [
            ProjectEvent::Changed(state),
            ProjectEvent::InputsChanged(raised),
            ..,
        ] => {
            assert_eq!(*raised, inputs, "{events:?}");
            ready(state)
        }
        other => panic!("the scan did not end: {other:?}"),
    };
    for later in &events[2..] {
        match later {
            ProjectEvent::Changed(state) => assert_eq!(ready(state).root(), snapshot.root()),
            other => panic!("not a later snapshot of the scan: {other:?}"),
        }
    }
    snapshot
}

/// The states and the raised input generations among `events`, in order.
pub fn split(events: &[ProjectEvent]) -> (Vec<Arc<ProjectState>>, Vec<u64>) {
    let mut states = Vec::new();
    let mut inputs = Vec::new();
    for event in events {
        match event {
            ProjectEvent::Changed(state) => states.push(Arc::clone(state)),
            ProjectEvent::InputsChanged(raised) => inputs.push(*raised),
        }
    }
    (states, inputs)
}

/// One entry as a test writes it: the path segments, the kind and the issue.
pub type Listed = (PathBuf, u16, EntryKind, Option<EntryIssue>);

/// The entries of a snapshot as `Listed` values.
pub fn listed(snapshot: &ProjectSnapshot) -> Vec<Listed> {
    snapshot
        .entries()
        .iter()
        .map(|entry| {
            (
                entry.path.to_path_buf(),
                entry.depth,
                entry.kind,
                entry.issue.clone(),
            )
        })
        .collect()
}

/// A folder entry without an issue.
pub fn folder(segments: &[&str]) -> Listed {
    entry(segments, EntryKind::Folder, None)
}

/// A file entry.
pub fn file(segments: &[&str]) -> Listed {
    entry(segments, EntryKind::File, None)
}

/// An entry of any kind with an issue.
pub fn entry(segments: &[&str], kind: EntryKind, issue: Option<EntryIssue>) -> Listed {
    (
        segments.iter().collect(),
        (segments.len() - 1) as u16,
        kind,
        issue,
    )
}
