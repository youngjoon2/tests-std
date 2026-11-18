#![allow(clippy::unwrap_used, clippy::expect_used)] // Headless contract assertions.

use super::*;
use crate::preview::{prepare, slot_command_error};
use gpui::{AppContext, Entity, TestAppContext};
use hbs_doc::{Column, EditError};
use hbs_plan::SlotKey;
use hbs_project::{
    service::{OpenDocument, Project},
    slots::{
        Newline, Numbers, SlotCommand, SlotError, SlotPosition, SlotPreview, SlotPreviewStatus,
    },
};
use std::{
    fs,
    future::Future,
    path::PathBuf,
    pin::pin,
    sync::Arc,
    task::{Context, Poll, Waker},
};

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";
const RAW: &str = concat!(
    "TC#,Sequence,Command,Params,WindowTime,Description\n",
    "1,1,Fake,,100,normal\n",
    "1,1,Fake,,100\n",
    "1,1,Fake,,odd,time\n",
    "# fake comment\n",
    "\n",
    "2,1,Fake,,200,CRLF\r\n",
    "1,2,Fake,,200,other slot\n",
    "1,1,Fake,,100,last",
);

struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new(source: &str) -> Self {
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target")
            .canonicalize()
            .unwrap();
        let mut serial = 0;
        loop {
            let root = base.join(format!("t112-preview-{}-{serial}", std::process::id()));
            match fs::create_dir(&root) {
                Ok(()) => {
                    fs::write(root.join("fake.csv"), source).unwrap();
                    return Self { root };
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => serial += 1,
                Err(error) => panic!("fixture directory: {error}"),
            }
        }
    }

    fn open(&self, cx: &mut TestAppContext) -> (Entity<Project>, Entity<OpenDocument>) {
        let project = cx.new(|cx| Project::new(self.root.clone(), cx));
        let task = project.update(cx, |project, cx| project.open("fake.csv".into(), cx));
        cx.run_until_parked();
        let document = completed(task).unwrap();
        (project, document)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            fs::remove_dir_all(&self.root).unwrap();
        }
    }
}

fn completed<T>(future: impl Future<Output = T>) -> T {
    match pin!(future)
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("test executor did not finish the operation"),
    }
}

fn request(
    document: &Entity<OpenDocument>,
    command: SlotCommand,
    cx: &mut TestAppContext,
) -> Result<Arc<SlotPreview>, SlotError> {
    document.update(cx, |document, cx| {
        document.request_slot_preview(document.snapshot().stamp.clone(), command, cx)
    });
    cx.run_until_parked();
    document.read_with(cx, |document, _| {
        match &document.slot_preview().unwrap().status {
            SlotPreviewStatus::Ready(preview) => Ok(preview.clone()),
            SlotPreviewStatus::Failed(error) => Err(error.clone()),
            state => panic!("unexpected preview state: {state:?}"),
        }
    })
}

#[gpui::test]
fn deleted_raw_rows_keep_exact_source_and_only_their_own_model_diagnostics(
    cx: &mut TestAppContext,
) {
    let fixture = Fixture::new(RAW);
    let (_project, document) = fixture.open(cx);
    let source = document.read_with(cx, |document, _| document.snapshot().document.clone());
    // 接점 1 §6.2: DeleteRow removes a physical row, including a short row;
    // semantic ColumnCount does not invent its TC/slot membership.
    for (line, broken, expected_reason, ending) in [
        (2, false, "", "LF"),
        (3, true, "오류 · 컬럼 수: 기대 6, 실제 5", "LF"),
        (4, true, "미확정 · WindowTime: WindowTime 표기 미확정", "LF"),
        (7, true, "미확정 · CSV: 혼합 줄바꿈 미확정", "CRLF"),
        (9, false, "", "없음"),
    ] {
        let row = source
            .rows()
            .iter()
            .find(|row| row.line == line)
            .unwrap()
            .id;
        let preview = request(&document, SlotCommand::DeleteRow { row }, cx).unwrap();
        assert_eq!(preview.removed().len(), 1);
        let prepared = prepare(&preview, &source);
        assert_eq!(
            prepared.rows[0].kind,
            PreviewRowKind::Removed {
                row,
                line: Some(line),
                broken,
            }
        );
        let shown = prepared.rows[0].text.as_ref();
        assert!(shown.ends_with(&format!("원문 「{}」", preview.removed()[0].source)));
        assert!(shown.contains(&format!("끝 줄바꿈: {ending}")));
        assert_eq!(shown.contains("깨진 줄"), broken);
        assert!(shown.contains(expected_reason));
        assert!(!shown.contains("슬롯"));
        assert_eq!(
            prepared.summary.as_deref(),
            Some(if broken {
                "지울 줄 1개 가운데 깨진 줄 1개 · 넣을 줄 0개 · 옮길 행 0개"
            } else {
                "지울 줄 1개 가운데 깨진 줄 0개 · 넣을 줄 0개 · 옮길 행 0개"
            })
        );
    }
    assert_eq!(
        document.read_with(cx, |document, _| document
            .snapshot()
            .document
            .source()
            .to_owned()),
        RAW
    );
    assert_eq!(
        fs::read_to_string(fixture.root.join("fake.csv")).unwrap(),
        RAW
    );
}

#[gpui::test]
fn group_deletions_list_disjoint_model_rows_and_exclude_unplaced_short_row(
    cx: &mut TestAppContext,
) {
    let fixture = Fixture::new(RAW);
    let (_project, document) = fixture.open(cx);
    let source = document.read_with(cx, |document, _| document.snapshot().document.clone());
    // 接점 2 §14.1: group members come from the document index. The five-cell
    // row has unknown identity, so it can only be deleted by an explicit row edit.
    for (command, expected_lines) in [
        (
            SlotCommand::DeleteSlot {
                slot: SlotKey { tc: 1, sequence: 1 },
            },
            vec![2, 4, 9],
        ),
        (SlotCommand::DeleteTestCase { tc: 1 }, vec![2, 4, 8, 9]),
    ] {
        let preview = request(&document, command, cx).unwrap();
        let lines: Vec<_> = preview
            .removed()
            .iter()
            .map(|row| source.row(row.id).unwrap().line)
            .collect();
        assert_eq!(lines, expected_lines);
        let prepared = prepare(&preview, &source);
        assert_eq!(
            prepared
                .rows
                .iter()
                .filter(|row| matches!(row.kind, PreviewRowKind::Removed { broken: true, .. }))
                .count(),
            1
        );
        assert_eq!(
            prepared.summary.as_deref(),
            Some(
                format!(
                    "지울 줄 {}개 가운데 깨진 줄 1개 · 넣을 줄 0개 · 옮길 행 0개",
                    expected_lines.len()
                )
                .as_str()
            )
        );
        for row in preview.removed() {
            assert!(
                prepared
                    .rows
                    .iter()
                    .any(|shown| shown.text.ends_with(&format!("원문 「{}」", row.source)))
            );
        }
    }
}

#[gpui::test]
fn unresolved_and_quoted_line_break_rows_are_rejected_without_fabricated_removals(
    cx: &mut TestAppContext,
) {
    let original = format!("{HEADER}1,1,Fake,,100,normal\n  \n1,1,Fake,,100,\"first\nsecond\"\n");
    let fixture = Fixture::new(&original);
    let (_project, document) = fixture.open(cx);
    let source = document.read_with(cx, |document, _| document.snapshot().document.clone());
    let unresolved: Vec<_> = source
        .lines()
        .iter()
        .filter_map(|line| match line.kind {
            LineKind::Unresolved { row, reason } => Some((row, reason)),
            _ => None,
        })
        .collect();
    assert_eq!(unresolved.len(), 3);
    for (row, reason) in unresolved {
        // 接점 1 §6.5: do not turn a rejected physical boundary into a deletion.
        let error = request(&document, SlotCommand::DeleteRow { row }, cx).unwrap_err();
        assert_eq!(
            error,
            SlotError::Edit(EditError::UnresolvedRowBoundary { row, reason })
        );
    }
    let preview = request(&document, SlotCommand::DeleteTestCase { tc: 1 }, cx).unwrap();
    assert_eq!(preview.removed().len(), 1);
    assert_eq!(preview.removed()[0].source, "1,1,Fake,,100,normal\n");
    assert_eq!(
        prepare(&preview, &source).summary.as_deref(),
        Some("지울 줄 1개 가운데 깨진 줄 0개 · 넣을 줄 0개 · 옮길 행 0개")
    );
    assert_eq!(
        document.read_with(cx, |document, _| document
            .snapshot()
            .document
            .source()
            .to_owned()),
        original
    );
}

#[gpui::test]
fn legacy_group_copy_cause_is_specific_and_leaves_document_and_file_unchanged(
    cx: &mut TestAppContext,
) {
    let original = format!(
        "{}1,1,Fake,,100,original\n",
        HEADER.replace("WindowTime", "Timeout")
    );
    let fixture = Fixture::new(&original);
    let (_project, document) = fixture.open(cx);
    let source = document.read_with(cx, |document, _| document.snapshot().document.clone());
    for command in [
        SlotCommand::DuplicateSlot {
            slot: SlotKey { tc: 1, sequence: 1 },
            numbers: Numbers {
                tc: "2".into(),
                sequence: "3".into(),
            },
            newline: None,
        },
        SlotCommand::DuplicateTestCase {
            tc: 1,
            new_tc: "2".into(),
            newline: None,
        },
    ] {
        let error = request(&document, command.clone(), cx).unwrap_err();
        assert!(matches!(
            error,
            SlotError::Edit(EditError::UnavailableColumn {
                column: Column::WindowTime,
                ..
            })
        ));
        assert_eq!(
            slot_command_error(&error, Some(&source), &command),
            "줄 2 · legacy Timeout 헤더라 이 행을 칸으로 복제할 수 없음(문서 02 §1 L28)"
        );
    }
    assert_eq!(
        document.read_with(cx, |document, _| document
            .snapshot()
            .document
            .source()
            .to_owned()),
        original
    );
    assert_eq!(
        fs::read_to_string(fixture.root.join("fake.csv")).unwrap(),
        original
    );
}

#[gpui::test]
fn inserted_bytes_and_explicit_move_locations_are_displayed_without_live_id_assumptions(
    cx: &mut TestAppContext,
) {
    let fixture = Fixture::new(RAW);
    let (_project, document) = fixture.open(cx);
    let source = document.read_with(cx, |document, _| document.snapshot().document.clone());
    // 接점 2 §14.3: a new ID is preview-local. The supplied raw row is sufficient
    // for display; no source-document diagnostic may be attached via that ID.
    for line in [3, 7, 9] {
        let row = source
            .rows()
            .iter()
            .find(|row| row.line == line)
            .unwrap()
            .id;
        let preview = request(
            &document,
            SlotCommand::DuplicateRow { row, newline: None },
            cx,
        );
        let preview = if line == 9 {
            // 接점 2 §14.1: unterminated EOF has no adjacent separator;
            // first disclose the missing choice, then retry with explicit LF.
            assert_eq!(preview.unwrap_err(), SlotError::NewlineRequired);
            request(
                &document,
                SlotCommand::DuplicateRow {
                    row,
                    newline: Some(Newline::Lf),
                },
                cx,
            )
            .unwrap()
        } else {
            preview.unwrap()
        };
        let prepared = prepare(&preview, &source);
        let inserted: Vec<_> = prepared
            .rows
            .iter()
            .filter(|row| row.kind == PreviewRowKind::Inserted)
            .collect();
        assert_eq!(inserted.len(), 1);
        assert!(source.row(preview.inserted()[0].id).is_none());
        assert!(
            inserted[0]
                .text
                .ends_with(&format!("원문 「{}」", preview.inserted()[0].source))
        );
        assert!(!inserted[0].text.contains("깨진 줄"));
        assert!(!inserted[0].text.contains("슬롯"));
    }
    let first = source.rows().iter().find(|row| row.line == 2).unwrap().id;
    let last = source.rows().iter().find(|row| row.line == 9).unwrap().id;
    let preview = request(
        &document,
        SlotCommand::MoveRow {
            slot: SlotKey { tc: 1, sequence: 1 },
            row: last,
            at: SlotPosition::Before(first),
            newline: None,
        },
        cx,
    )
    .unwrap();
    let prepared = prepare(&preview, &source);
    assert_eq!(preview.moved().len(), 1);
    assert_eq!(
        prepared.rows[0].kind,
        PreviewRowKind::Moved {
            row: last,
            before_line: 9,
            after_line: 2,
        }
    );
    assert_eq!(prepared.rows[0].text.as_ref(), "옮길 행 · 줄 9 → 줄 2");
}

#[gpui::test]
fn header_diagnostics_do_not_mark_an_unrelated_deleted_row_as_broken(cx: &mut TestAppContext) {
    let original = concat!(
        "TC#,Sequence,Command,Params,Description,WindowTime\n",
        "1,1,Fake,,normal,100\n",
    );
    let fixture = Fixture::new(original);
    let (_project, document) = fixture.open(cx);
    let source = document.read_with(cx, |document, _| document.snapshot().document.clone());
    assert!(!source.diagnostics().is_empty());
    assert!(
        source
            .diagnostics()
            .iter()
            .all(|diagnostic| diagnostic.line == 1)
    );
    let row = source.rows()[0].id;
    let preview = request(&document, SlotCommand::DeleteRow { row }, cx).unwrap();
    let prepared = prepare(&preview, &source);
    assert_eq!(
        prepared.rows[0].kind,
        PreviewRowKind::Removed {
            row,
            line: Some(2),
            broken: false,
        }
    );
    assert!(!prepared.rows[0].text.contains("깨진 줄"));
}

#[test]
fn line_ending_description_never_changes_supplied_raw_bytes() {
    for (raw, ending) in [
        ("a\n", "LF"),
        ("a\r\n", "CRLF"),
        ("a\r", "단독 CR"),
        ("a", "없음"),
    ] {
        assert_eq!(ending_label(raw), ending);
    }
}
