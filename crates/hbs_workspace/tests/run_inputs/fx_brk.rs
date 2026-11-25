//! Package FX-BRK (FR-GAP-23, FR-UXB-30): what the breakpoint list of the run panel reads from
//! the workspace. The list and the gutter draw one answer (`BreakpointRow::shown`), remove-all
//! changes only the sets the person confirmed (`Documents::clear_breakpoints`), and a
//! document's file is checked against the disk and the open folder (FX-BRK judgment 3).
use super::*;
use crate::support::Recorder;
use hbs_workspace::{
    Breakpoint, BreakpointChange, BreakpointError, BreakpointRow, BreakpointTarget, Documents,
    resolve_source_breakpoints,
};

const DEBUG: &[u8] = b"test First\n  setup\n    wait 1 ms\n  step Go\n    wait 2 ms\n  teardown\n    wait 3 ms\ntest Second\n  wait 4 ms\n";

fn targets(rows: &[BreakpointRow]) -> Vec<BreakpointTarget> {
    rows.iter().map(|row| row.target.clone()).collect()
}

/// Catches a shown answer that is not the gutter's: rows resolved against the saved input
/// differ from `resolve_source_breakpoints`, a document in a debug run whose set the engine has
/// not accepted yet is not every row `Pending` (`중단점 확인 대기`), or a text newer than the
/// analysis loses the reason why its rows are pending.
#[gpui::test]
fn shown_rows_are_the_resolution_or_pending_with_the_reason(cx: &mut TestAppContext) {
    let scratch = Scratch::new("fx-brk-shown");
    let project = example_project(&scratch);
    let services = Services::new(&product_place(&scratch), cx);
    let file = scratch.write(&["example", "tests", "debug.hbt"], DEBUG);
    services
        .project
        .update(cx, |p, cx| p.open_folder(&project, cx))
        .unwrap();
    services.context.update(cx, |c, cx| {
        c.set(
            Some(Arc::from(project.join("duts/ecu_a.dut.toml"))),
            None,
            None,
            cx,
        )
    });
    let id = open(&services, &file, cx);
    let State::Ready(saved) = state(&services, id, cx) else {
        panic!("missing saved inputs")
    };
    let doc = services
        .documents
        .read_with(cx, |d, _| d.snapshot(id).unwrap());
    for row in [1, 2, 3, 6, 8] {
        services
            .documents
            .update(cx, |d, cx| d.toggle_breakpoint(id, doc.revision, row, cx))
            .unwrap();
    }
    let entries = services
        .documents
        .read_with(cx, |d, _| d.breakpoints(id).unwrap());
    let analysis = services
        .analysis
        .read_with(cx, |a, _| a.snapshot(id).unwrap());
    let work = cx.update(|cx| {
        let analysis = services.analysis.read(cx);
        services
            .documents
            .read(cx)
            .shown_breakpoints(Some(analysis), id)
            .unwrap()
    });
    let (rows, reason) = work();
    let resolved = resolve_source_breakpoints(
        &doc,
        &analysis,
        &saved,
        entries.clone(),
        hbs_workspace::DebugSelection::default(),
    )
    .unwrap();
    assert_eq!(rows, resolved.rows);
    assert_eq!(reason, None);
    assert_eq!(
        targets(&rows),
        [
            BreakpointTarget::Moved { row: 2 },
            BreakpointTarget::Here,
            BreakpointTarget::Moved { row: 4 },
            BreakpointTarget::Cleanup,
            BreakpointTarget::Here,
        ]
    );
    // In a debug run whose engine has not accepted this set: every row awaits confirmation.
    let (pending, why) = BreakpointRow::shown(
        &doc,
        &entries,
        Some(None),
        Some((analysis.clone(), saved.clone())),
        hbs_workspace::DebugSelection::default(),
    );
    assert_eq!(targets(&pending), vec![BreakpointTarget::Pending; 5]);
    assert_eq!(why, None);
    // Accepted by the engine: the run's answer, not a resolution of its own.
    let (accepted, _) = BreakpointRow::shown(
        &doc,
        &entries,
        Some(Some(Arc::new(resolved.clone()))),
        None,
        hbs_workspace::DebugSelection::default(),
    );
    assert_eq!(accepted, resolved.rows);
    // A text newer than the analysis: pending, and why.
    append(&services, id, "# newer\n", cx);
    let newer = services
        .documents
        .read_with(cx, |d, _| d.snapshot(id).unwrap());
    let (stale, why) = BreakpointRow::shown(
        &newer,
        &entries,
        None,
        Some((analysis, saved)),
        hbs_workspace::DebugSelection::default(),
    );
    assert_eq!(targets(&stale), vec![BreakpointTarget::Pending; 5]);
    assert_eq!(
        stale.iter().map(|r| r.row).collect::<Vec<_>>(),
        [Some(1), Some(2), Some(3), Some(6), Some(8)]
    );
    assert_eq!(why, Some(BreakpointError::Stale));
    scratch.finish();
}

/// Catches a remove-all that takes off a set the person did not confirm (a set changed after
/// the question, or a document closed since), that leaves a breakpoint, or that removes without
/// the `BreakpointChange` the gutter and a debug run follow.
#[gpui::test]
fn clear_breakpoints_takes_off_only_the_confirmed_sets(cx: &mut TestAppContext) {
    let scratch = Scratch::new("fx-brk-clear");
    let services = Services::new(&product_place(&scratch), cx);
    let first = scratch.write(&["first.hbt"], b"# one\n# two\n# three\n");
    let second = scratch.write(&["second.hbt"], b"# four\n# five\n");
    let a = open(&services, &first, cx);
    let b = open(&services, &second, cx);
    let toggle = |id, row, cx: &mut TestAppContext| {
        let revision = services
            .documents
            .read_with(cx, |d, _| d.snapshot(id).unwrap().revision);
        services
            .documents
            .update(cx, |d, cx| d.toggle_breakpoint(id, revision, row, cx))
            .unwrap();
    };
    toggle(a, 0, cx);
    toggle(a, 2, cx);
    toggle(b, 1, cx);
    let sets = |cx: &mut TestAppContext| {
        services.documents.read_with(cx, |d: &Documents, _| {
            d.breakpoint_documents()
                .into_iter()
                .map(|id| (id, d.breakpoints(id).unwrap()))
                .collect::<Vec<_>>()
        })
    };
    let asked = sets(cx);
    assert_eq!(asked.iter().map(|(id, _)| *id).collect::<Vec<_>>(), [a, b]);
    // A breakpoint set after the question: nothing is removed.
    toggle(b, 0, cx);
    let changes = Recorder::<BreakpointChange>::new(&services.documents, cx);
    assert_eq!(
        services
            .documents
            .update(cx, |d, cx| d.clear_breakpoints(&asked, cx)),
        Err(BreakpointError::Stale)
    );
    assert!(changes.take().is_empty());
    assert_eq!(
        sets(cx)
            .iter()
            .map(|(_, set)| set.entries().len())
            .collect::<Vec<_>>(),
        [2, 2]
    );
    // What is asked now is removed, every entry with its event.
    let asked = sets(cx);
    services
        .documents
        .update(cx, |d, cx| d.clear_breakpoints(&asked, cx))
        .unwrap();
    assert_eq!(changes.take().len(), 4);
    assert!(sets(cx).is_empty());
    for id in [a, b] {
        assert!(
            services.documents.read_with(cx, |d, _| d
                .breakpoints(id)
                .unwrap()
                .entries()
                .is_empty())
        );
        assert!(
            !services
                .documents
                .read_with(cx, |d, _| d.snapshot(id).unwrap().dirty)
        );
    }
    // A document closed after the question.
    toggle(a, 1, cx);
    let asked = sets(cx);
    services
        .documents
        .update(cx, |d, cx| d.close(a, cx))
        .unwrap();
    cx.run_until_parked();
    assert_eq!(
        services
            .documents
            .update(cx, |d, cx| d.clear_breakpoints(&asked, cx)),
        Err(BreakpointError::UnknownDocument)
    );
    scratch.finish();
}

/// Catches a deleted file that the list could not tell from one on disk (FX-BRK judgment 3),
/// a file outside the open folder reported inside it, a folder that cannot be resolved reported
/// as an answer, and a document file that is not the canonical path the checks compare.
#[gpui::test]
fn the_file_of_a_document_is_checked_on_disk_and_against_the_folder(cx: &mut TestAppContext) {
    let scratch = Scratch::new("fx-brk-files");
    let services = Services::new(&product_place(&scratch), cx);
    let inside = scratch.write(&["project", "tests", "inside.hbt"], b"# one\n");
    let outside = scratch.write(&["elsewhere", "outside.hbt"], b"# two\n");
    let folder = scratch.root().join("project");
    let id = open(&services, &inside, cx);
    let file = services
        .documents
        .read_with(cx, |d, _| d.document_file(id).unwrap());
    assert_eq!(file.as_ref(), std::fs::canonicalize(&inside).unwrap());
    assert_eq!(Documents::file_on_disk(&file), Ok(true));
    assert_eq!(Documents::file_inside(&file, &folder), Ok(true));
    let elsewhere = std::fs::canonicalize(&outside).unwrap();
    assert_eq!(Documents::file_inside(&elsewhere, &folder), Ok(false));
    std::fs::remove_file(&inside).unwrap();
    assert_eq!(Documents::file_on_disk(&file), Ok(false));
    // The document and its path stay: the list shows the fact, the person removes the rows.
    assert_eq!(
        services
            .documents
            .read_with(cx, |d, _| d.document_file(id).unwrap()),
        file
    );
    let gone = Documents::file_inside(&elsewhere, &scratch.root().join("absent"));
    assert_eq!(
        gone.map_err(|failure| failure.kind),
        Err(std::io::ErrorKind::NotFound)
    );
    scratch.finish();
}

/// Catches a breakpoint of a deleted file that is lost or dropped from the set: the document
/// keeps it, and the shown rows still place it on its line.
#[gpui::test]
fn a_deleted_files_breakpoints_stay_on_their_lines(cx: &mut TestAppContext) {
    let scratch = Scratch::new("fx-brk-deleted");
    let services = Services::new(&product_place(&scratch), cx);
    let file = scratch.write(&["gone.hbt"], b"# one\n# two\n");
    let id = open(&services, &file, cx);
    let doc = services
        .documents
        .read_with(cx, |d, _| d.snapshot(id).unwrap());
    services
        .documents
        .update(cx, |d, cx| d.toggle_breakpoint(id, doc.revision, 1, cx))
        .unwrap();
    std::fs::remove_file(&file).unwrap();
    let work = cx.update(|cx| {
        services
            .documents
            .read(cx)
            .shown_breakpoints(None, id)
            .unwrap()
    });
    let (rows, _) = work();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].row, Some(1));
    assert_eq!(rows[0].entry, Breakpoint::Set(doc.text.lines()[1].id));
    assert_eq!(
        services
            .documents
            .read_with(cx, |d, _| d.breakpoint_documents()),
        [id]
    );
    scratch.finish();
}
