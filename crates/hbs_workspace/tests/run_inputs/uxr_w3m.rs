//! Package UXR-W3M (contract change UXR-C4, ADR 0072 decision 2; `ux.md` 7.2 「중단점의 유지와
//! 켜고 끄기」, ACC-7.47): the breakpoints the project keeps when a document closes, their strict
//! reattachment when it opens again, turning a breakpoint off and on, and the kept breakpoints of
//! a closed input file in a debug run.
use super::*;
use hbs_workspace::{
    Breakpoint, BreakpointBasis, BreakpointError, DebugSelection, KeptBreakpoint, KeptFile,
};

const TEST: &[u8] = b"test First\n  wait 1 ms\n  wait 2 ms\n  wait 1 ms\n";

fn kept(line: u32, text: &str, on: bool) -> KeptBreakpoint {
    KeptBreakpoint {
        line,
        text: Arc::from(text),
        on,
    }
}

fn canonical(path: &Path) -> Arc<Path> {
    Arc::from(std::fs::canonicalize(path).unwrap_or_else(|e| panic!("{path:?}: {e}")))
}

fn keep_folder(s: &Services, root: &Path, files: Vec<KeptFile>, cx: &mut TestAppContext) {
    let root = canonical(root);
    s.documents
        .update(cx, |d, cx| d.keep_breakpoints_of(Some(root), files, cx));
}

fn close(s: &Services, id: DocumentId, cx: &mut TestAppContext) {
    s.documents
        .update(cx, |d, cx| d.close(id, cx))
        .unwrap_or_else(|e| panic!("close: {e:?}"));
    cx.run_until_parked();
}

fn toggle(s: &Services, id: DocumentId, row: usize, cx: &mut TestAppContext) {
    let revision = s
        .documents
        .read_with(cx, |d, _| d.snapshot(id).map(|doc| doc.revision))
        .unwrap_or_else(|| panic!("no document {id:?}"));
    s.documents
        .update(cx, |d, cx| d.toggle_breakpoint(id, revision, row, cx))
        .unwrap_or_else(|e| panic!("F9: {e:?}"));
}

fn line_id(s: &Services, id: DocumentId, row: usize, cx: &mut TestAppContext) -> hbs_text::LineId {
    s.documents
        .read_with(cx, |d, _| {
            d.snapshot(id).map(|doc| doc.text.lines()[row].id)
        })
        .unwrap_or_else(|| panic!("no document {id:?}"))
}

fn entries(s: &Services, id: DocumentId, cx: &mut TestAppContext) -> Vec<Breakpoint> {
    s.documents
        .read_with(cx, |d, _| {
            d.breakpoints(id).map(|set| set.entries().to_vec())
        })
        .unwrap_or_else(|| panic!("no document {id:?}"))
}

fn kept_files(s: &Services, cx: &mut TestAppContext) -> Vec<KeptFile> {
    s.documents.read_with(cx, |d, _| d.kept_files())
}

/// ACC-7.47, first sentence: a document of the folder closes and its breakpoints are kept as
/// line number, text and on/off (the one turned off stays off); opened again, each is on its
/// line, in its order, on or off as it was, and nothing stays kept. Catches a close that drops
/// the breakpoints, a reopen that does not take them, and one that turns an `Off` on.
#[gpui::test]
fn a_closed_documents_breakpoints_come_back_on_their_lines(cx: &mut TestAppContext) {
    let scratch = Scratch::new("w3m-keep");
    let s = Services::new(&product_place(&scratch), cx);
    let file = scratch.write(&["project", "tests", "keep.hbt"], TEST);
    keep_folder(&s, &scratch.root().join("project"), Vec::new(), cx);
    let id = open(&s, &file, cx);
    toggle(&s, id, 2, cx);
    toggle(&s, id, 1, cx);
    let off = line_id(&s, id, 1, cx);
    s.documents
        .update(cx, |d, cx| d.set_breakpoint_enabled(id, off, false, cx))
        .unwrap();
    close(&s, id, cx);
    let files = kept_files(&s, cx);
    assert_eq!(files.len(), 1);
    assert_eq!(*files[0].file, *canonical(&file));
    assert_eq!(
        *files[0].breakpoints,
        [kept(3, "  wait 2 ms", true), kept(2, "  wait 1 ms", false)]
    );
    let again = open(&s, &file, cx);
    let (two, one) = (line_id(&s, again, 2, cx), line_id(&s, again, 1, cx));
    assert_eq!(
        entries(&s, again, cx),
        [Breakpoint::Set(two), Breakpoint::Off(one)]
    );
    assert!(kept_files(&s, cx).is_empty());
    scratch.finish();
}

/// ACC-7.47 and acceptance 2 of the brief (no move to a similar line): the file changed while
/// it was closed, so that the kept line 2 now holds other text and the same text stands on line
/// 4. Opened, line 2 and line 4 hold no breakpoint, and the kept one stays kept with its line
/// number and text (`중단점 위치 잃음` on the screen). Catches a reattachment that moves the
/// breakpoint to the line with the same text, and one that drops it.
#[gpui::test]
fn a_kept_breakpoint_whose_line_changed_is_lost_and_not_moved(cx: &mut TestAppContext) {
    let scratch = Scratch::new("w3m-lost");
    let s = Services::new(&product_place(&scratch), cx);
    let file = scratch.write(&["project", "keep.hbt"], TEST);
    keep_folder(&s, &scratch.root().join("project"), Vec::new(), cx);
    let id = open(&s, &file, cx);
    toggle(&s, id, 2, cx);
    close(&s, id, cx);
    std::fs::write(
        &file,
        b"test First\n  wait 1 ms\n  wait 5 ms\n  wait 2 ms\n",
    )
    .unwrap();
    let again = open(&s, &file, cx);
    assert_eq!(entries(&s, again, cx), []);
    let files = kept_files(&s, cx);
    assert_eq!(files.len(), 1);
    assert_eq!(*files[0].breakpoints, [kept(3, "  wait 2 ms", true)]);
    assert_eq!(
        s.documents
            .read_with(cx, |d, _| d.document_at(&files[0].file)),
        Some(again),
        "the lost one is kept for the open document"
    );
    // Closed again, the lost one stays kept after the document's own (none).
    close(&s, again, cx);
    assert_eq!(
        *kept_files(&s, cx)[0].breakpoints,
        [kept(3, "  wait 2 ms", true)]
    );
    scratch.finish();
}

/// A reload that loses a breakpoint keeps its line number and text from before the reload, so
/// that closing the document keeps it with them. Catches a close that drops an in-session lost
/// breakpoint.
#[gpui::test]
fn a_breakpoint_a_reload_lost_is_kept_with_its_line_and_text(cx: &mut TestAppContext) {
    let scratch = Scratch::new("w3m-reload");
    let s = Services::new(&product_place(&scratch), cx);
    let file = scratch.write(&["project", "keep.hbt"], TEST);
    keep_folder(&s, &scratch.root().join("project"), Vec::new(), cx);
    let id = open(&s, &file, cx);
    toggle(&s, id, 2, cx);
    std::fs::write(&file, b"test First\n  wait 1 ms\n  wait 9 ms\n").unwrap();
    s.documents.update(cx, |d, cx| d.reload(id, cx)).unwrap();
    cx.run_until_parked();
    assert!(matches!(entries(&s, id, cx)[..], [Breakpoint::Lost(_)]));
    close(&s, id, cx);
    assert_eq!(
        *kept_files(&s, cx)[0].breakpoints,
        [kept(3, "  wait 2 ms", true)]
    );
    scratch.finish();
}

/// A document outside the kept folder keeps its breakpoints only while it is open (`ux.md`
/// 7.2), and without a kept folder nothing is kept. Catches a close that keeps them anyway.
#[gpui::test]
fn a_document_outside_the_folder_keeps_nothing(cx: &mut TestAppContext) {
    let scratch = Scratch::new("w3m-outside");
    let s = Services::new(&product_place(&scratch), cx);
    let inside = scratch.write(&["project", "keep.hbt"], TEST);
    let outside = scratch.write(&["other", "keep.hbt"], TEST);
    let id = open(&s, &inside, cx);
    toggle(&s, id, 1, cx);
    close(&s, id, cx);
    assert!(kept_files(&s, cx).is_empty(), "no kept folder");
    keep_folder(&s, &scratch.root().join("project"), Vec::new(), cx);
    let id = open(&s, &outside, cx);
    toggle(&s, id, 1, cx);
    close(&s, id, cx);
    assert!(kept_files(&s, cx).is_empty());
    scratch.finish();
}

/// The folder's breakpoints as they would be kept (`folder_breakpoints`) carry an open
/// document's set and the kept ones of closed files; given to a new folder setting, an open
/// document takes those of its file by the strict rule. Catches a quit that keeps only the
/// closed files' breakpoints, and a folder setting that does not reattach open documents.
#[gpui::test]
fn the_folder_breakpoints_carry_open_and_kept_ones_and_reattach(cx: &mut TestAppContext) {
    let scratch = Scratch::new("w3m-folder");
    let s = Services::new(&product_place(&scratch), cx);
    let a = scratch.write(&["project", "a.hbt"], TEST);
    let b = scratch.write(&["project", "b.hbt"], TEST);
    let root = scratch.root().join("project");
    keep_folder(&s, &root, Vec::new(), cx);
    let first = open(&s, &a, cx);
    toggle(&s, first, 3, cx);
    let second = open(&s, &b, cx);
    toggle(&s, second, 0, cx);
    close(&s, second, cx);
    let all = s.documents.read_with(cx, |d, _| d.folder_breakpoints());
    assert_eq!(
        all.iter()
            .map(|f| (f.file.to_path_buf(), f.breakpoints.to_vec()))
            .collect::<Vec<_>>(),
        [
            (
                canonical(&a).to_path_buf(),
                vec![kept(4, "  wait 1 ms", true)]
            ),
            (
                canonical(&b).to_path_buf(),
                vec![kept(1, "test First", true)]
            ),
        ]
    );
    // As in the next start: no kept folder while `a` opens, then the folder with what was kept.
    close(&s, first, cx);
    s.documents
        .update(cx, |d, cx| d.keep_breakpoints_of(None, Vec::new(), cx));
    let id = open(&s, &a, cx);
    assert_eq!(entries(&s, id, cx), []);
    keep_folder(&s, &root, all, cx);
    let line = line_id(&s, id, 3, cx);
    assert_eq!(entries(&s, id, cx), [Breakpoint::Set(line)]);
    assert_eq!(kept_files(&s, cx).len(), 1, "b stays kept");
    scratch.finish();
}

/// ACC-7.47: `F9` on a line whose breakpoint is off takes it away (it does not turn it on), and
/// turning a breakpoint on and off keeps its place and sends one `BreakpointChange` each; a lost
/// breakpoint is not turned on or off (`NoLine`). A kept breakpoint of a closed file is turned
/// off and removed by its place, refused with `Stale` after the kept ones changed.
#[gpui::test]
fn turning_on_and_off_and_f9_on_an_off_line(cx: &mut TestAppContext) {
    let scratch = Scratch::new("w3m-toggle");
    let s = Services::new(&product_place(&scratch), cx);
    let file = scratch.write(&["project", "keep.hbt"], TEST);
    keep_folder(&s, &scratch.root().join("project"), Vec::new(), cx);
    let id = open(&s, &file, cx);
    toggle(&s, id, 1, cx);
    toggle(&s, id, 2, cx);
    let (one, two) = (line_id(&s, id, 1, cx), line_id(&s, id, 2, cx));
    let changes =
        crate::support::Recorder::<hbs_workspace::BreakpointChange>::new(&s.documents, cx);
    s.documents
        .update(cx, |d, cx| d.set_breakpoint_enabled(id, one, false, cx))
        .unwrap();
    assert_eq!(changes.take().len(), 1);
    assert_eq!(
        entries(&s, id, cx),
        [Breakpoint::Off(one), Breakpoint::Set(two)]
    );
    toggle(&s, id, 1, cx);
    assert_eq!(entries(&s, id, cx), [Breakpoint::Set(two)], "F9 removes");
    let free = line_id(&s, id, 0, cx);
    assert_eq!(
        s.documents
            .update(cx, |d, cx| d.set_breakpoint_enabled(id, free, false, cx)),
        Err(BreakpointError::NoLine)
    );
    close(&s, id, cx);
    let file = canonical(&file);
    let version = s.documents.read_with(cx, |d, _| d.kept_version());
    s.documents
        .update(cx, |d, cx| d.set_kept_enabled(&file, 0, false, version, cx))
        .unwrap();
    assert_eq!(
        *kept_files(&s, cx)[0].breakpoints,
        [kept(3, "  wait 2 ms", false)]
    );
    assert_eq!(
        s.documents
            .update(cx, |d, cx| d.remove_kept_breakpoint(&file, 0, version, cx)),
        Err(BreakpointError::Stale)
    );
    let version = s.documents.read_with(cx, |d, _| d.kept_version());
    s.documents
        .update(cx, |d, cx| d.remove_kept_breakpoint(&file, 0, version, cx))
        .unwrap();
    assert!(kept_files(&s, cx).is_empty());
    scratch.finish();
}

/// ACC-7.47 (closed group file) at the workspace: a debug run's breakpoints take the kept ones
/// that are on of an imported file whose document is not open, against the bytes on disk: the
/// one that stands gives the node of its line in that file; the one turned off gives none; the
/// one whose line no longer holds its text gives none and is counted as lost. Catches a run
/// that only sees open documents, one that sends an `Off` breakpoint to the engine, and one
/// that places a lost breakpoint on a line.
#[gpui::test]
fn a_debug_run_uses_the_kept_breakpoints_of_a_closed_input(cx: &mut TestAppContext) {
    let scratch = Scratch::new("w3m-closed");
    let project = example_project(&scratch);
    let s = Services::new(&crate::support::frozen_product_place(&scratch), cx);
    let test = scratch.write(
        &["example", "tests", "closed.hbt"],
        b"import 'group.hbt'\ntest Closed\n  call pause\n  call pause\n",
    );
    let group = scratch.write(
        &["example", "tests", "group.hbt"],
        b"group pause\n  wait 1 ms\n  wait 2 ms\n",
    );
    s.project
        .update(cx, |p, cx| p.open_folder(&project, cx))
        .unwrap();
    s.context.update(cx, |c, cx| {
        c.set(
            Some(Arc::from(project.join("duts/ecu_a.dut.toml"))),
            None,
            None,
            cx,
        )
    });
    keep_folder(
        &s,
        &project,
        vec![KeptFile {
            file: canonical(&group),
            breakpoints: Arc::from([
                kept(2, "  wait 1 ms", true),
                kept(3, "  wait 2 ms", false),
                kept(3, "  wait 7 ms", true),
            ]),
        }],
        cx,
    );
    let id = open(&s, &test, cx);
    cx.run_until_parked();
    let State::Ready(saved) = state(&s, id, cx) else {
        panic!("{:?}", state(&s, id, cx))
    };
    let analysis = s.analysis.read_with(cx, |a, _| a.snapshot(id).unwrap());
    let basis = Arc::new(BreakpointBasis {
        analysis,
        saved,
        selection: DebugSelection::default(),
    });
    let captured = s.documents.read_with(cx, |d, _| basis.capture(d));
    let resolved = basis.clone().resolve(captured).unwrap();
    assert_eq!(resolved.lost, 1);
    let group = basis.analysis.plan.as_ref().unwrap().files()[1].clone();
    let group_lines: Vec<u32> = resolved
        .steps
        .iter()
        .filter(|step| step.input == group)
        .map(|step| step.line)
        .collect();
    assert_eq!(
        group_lines,
        [2, 2],
        "line 2 once per call, line 3 not at all"
    );
    assert!(cx.read(|cx| resolved.current(s.documents.read(cx))));
    scratch.finish();
}
