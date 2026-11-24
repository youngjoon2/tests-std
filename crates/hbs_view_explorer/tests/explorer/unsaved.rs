//! A test file with unsaved edits (`hbs_view_explorer.md` 49.3 items 2 and 3, case list "저장
//! 안 된 테스트 파일과 그 테스트 행"): its row says `저장 안 됨` and its test rows say that they
//! are of the saved bytes; a file that is no test says nothing. The edits are line moves of
//! real documents of the harness's `Documents`, so the project places the snapshots.

use std::path::Path;

use gpui::TestAppContext;
use hbs_view_explorer::{ExpandedSet, ExplorerRow, TagFilter, visible_rows};
use hbs_workspace::{DocumentId, ProjectSnapshot};

use super::{absolute, file, folder, project, ready, test_row};
use crate::support::ExplorerHarness;

/// Opens the document of the entry at the relative `path` and returns its id.
pub fn open(h: &mut ExplorerHarness, snapshot: &ProjectSnapshot, path: &str) -> DocumentId {
    let documents = h.documents.clone();
    let path = absolute(snapshot, path);
    h.cx.update(|_, cx| documents.update(cx, |documents, cx| documents.open(&path, cx)))
        .unwrap();
    h.draw();
    let ids = h.cx.update(|_, cx| documents.read(cx).ids());
    let id = *ids.last().unwrap();
    let opened =
        h.cx.update(|_, cx| documents.read(cx).snapshot(id))
            .unwrap();
    assert_eq!(&*opened.path, &*path);
    id
}

/// Moves the line at `line` one place down: the bytes change, so the document has unsaved
/// edits.
pub fn move_down(h: &mut ExplorerHarness, id: DocumentId, line: u32) {
    let documents = h.documents.clone();
    h.cx.update(|_, cx| {
        documents.update(cx, |documents, cx| {
            let base = documents.snapshot(id).unwrap().revision;
            documents.move_lines(id, base, line..line + 1, 1, cx)
        })
    })
    .unwrap();
    h.draw();
}

fn undo(h: &mut ExplorerHarness, id: DocumentId) {
    let documents = h.documents.clone();
    h.cx.update(|_, cx| documents.update(cx, |documents, cx| documents.undo(id, cx)))
        .unwrap();
    h.draw();
}

fn power_expanded() -> ExpandedSet {
    let mut set = ExpandedSet::new();
    for path in [
        "tests",
        r"tests\전원 시험",
        r"tests\전원 시험\power cycle.hbt",
    ] {
        set.insert(Path::new(path).into());
    }
    set
}

fn power_rows(file_note: Option<&str>, test_note: &str) -> Vec<ExplorerRow> {
    vec![
        folder(0, 0, "drafts", false),
        folder(1, 0, "tests", true),
        folder(2, 1, "전원 시험", true),
        file(3, 2, "power cycle.hbt", Some(true), file_note),
        test_row(3, 0, 3, "전원 껐다 켜기", Some(test_note)),
        file(4, 1, "boot.hbt", Some(false), None),
        file(5, 0, "README.md", None, None),
    ]
}

#[gpui::test]
fn a_test_file_with_unsaved_edits_and_its_tests_say_so(cx: &mut TestAppContext) {
    let (mut h, scratch, first) = project("explorer-unsaved", cx);
    let set = power_expanded();
    let none = TagFilter::default();
    assert_eq!(
        visible_rows(hbs_ui::UiLanguage::Korean, &first, &set, &none),
        power_rows(None, "smoke power")
    );
    let builds = h.frame().builds;
    // `  main.off` is line 5 of `power cycle.hbt`.
    let power = open(&mut h, &first, r"tests\전원 시험\power cycle.hbt");
    move_down(&mut h, power, 5);
    let edited = ready(&mut h);
    assert_eq!(edited.generation(), first.generation(), "the same scan");
    assert_eq!(edited.unsaved(), [3]);
    let saved_bytes = "smoke power · 저장된 내용 기준";
    assert_eq!(
        visible_rows(hbs_ui::UiLanguage::Korean, &edited, &set, &none),
        power_rows(Some("저장 안 됨"), saved_bytes)
    );
    // While filtering too.
    assert_eq!(
        visible_rows(
            hbs_ui::UiLanguage::Korean,
            &edited,
            &ExpandedSet::new(),
            &TagFilter::new("smoke")
        ),
        [
            folder(1, 0, "tests", true),
            folder(2, 1, "전원 시험", true),
            file(3, 2, "power cycle.hbt", Some(true), Some("저장 안 됨")),
            test_row(3, 0, 3, "전원 껐다 켜기", Some(saved_bytes)),
        ]
    );
    // The view built the new snapshot of the same scan.
    let frame = h.frame();
    assert_eq!(frame.builds, builds + 1);
    assert_eq!(frame.generation, Some(first.generation()));

    // A file that is no test has no note, also with unsaved edits.
    let readme = open(&mut h, &first, "README.md");
    move_down(&mut h, readme, 0);
    let both = ready(&mut h);
    assert_eq!(both.unsaved(), [3, 5]);
    assert_eq!(
        visible_rows(hbs_ui::UiLanguage::Korean, &both, &set, &none),
        power_rows(Some("저장 안 됨"), saved_bytes)
    );

    // Undo brings back the saved bytes: the notes go.
    undo(&mut h, power);
    let back = ready(&mut h);
    assert_eq!(back.unsaved(), [5]);
    assert_eq!(
        visible_rows(hbs_ui::UiLanguage::Korean, &back, &set, &none),
        power_rows(None, "smoke power")
    );
    scratch.finish();
}
