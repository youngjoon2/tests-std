//! T082 prerequisite probes, not implementation acceptance tests.
//! The source-line identity required by T082 decision 3 cannot be supplied to
//! hbs_doc's immutable Document through its current public API. These examples
//! record why a byte diff or MoveRow alone does not meet that requirement.
#![allow(clippy::unwrap_used)]

use hbs_doc::{Document, Edit, EditError, Editor, LineEnding, RowPosition, Uncertainty};
use hbs_script::{Edit as SourceEdit, Editor as SourceEditor, LinePosition};

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";

fn generated(source: &SourceEditor) -> Document {
    Document::parse(&source.document().generate().unwrap().bytes).unwrap()
}

fn apply_all_diff(csv: &mut Editor, target: &Document) {
    let diff = csv.document().diff(target);
    let selected = (0..diff.changes().len()).collect::<Vec<_>>();
    csv.apply_diff(&diff, &selected).unwrap();
}

#[test]
fn generated_slot_window_diff_preserves_bytes_but_not_every_source_row_identity() {
    // hbs_script interface section 3: slot window is copied to every child row.
    // hbs_doc interface section 8.3: a changed range inherits only its first ID.
    let mut source = SourceEditor::new(hbs_script::Document::from_text(
        "tc 1\n  slot 1 window 300\n    FakeA\n    FakeB\n",
    ));
    let slot = source.document().line_id(2).unwrap();
    let source_ids = [
        source.document().line_id(3).unwrap(),
        source.document().line_id(4).unwrap(),
    ];
    let mut csv = Editor::new(generated(&source));
    assert_eq!(
        csv.document().source(),
        format!("{HEADER}1,1,FakeA,,300,\n1,1,FakeB,,300,\n")
    );
    let old_ids = [csv.document().rows()[0].id, csv.document().rows()[1].id];
    source
        .apply(&[SourceEdit::SetWindow {
            line: slot,
            value: Some("400".into()),
        }])
        .unwrap();
    assert_eq!(source.document().line_id(3), Some(source_ids[0]));
    assert_eq!(source.document().line_id(4), Some(source_ids[1]));
    let target = generated(&source);
    assert_eq!(
        target.source(),
        format!("{HEADER}1,1,FakeA,,400,\n1,1,FakeB,,400,\n")
    );
    apply_all_diff(&mut csv, &target);
    assert!(csv.document().same_content(&target));
    assert_eq!(csv.document().rows()[0].id, old_ids[0]);
    assert_ne!(csv.document().rows()[1].id, old_ids[1]);
}

#[test]
fn identical_raw_move_changes_source_identity_but_diff_is_empty_and_csv_move_rejects() {
    // Valid raw physical lines (script sections 2.3 and 9.2). Whitespace-only
    // CSV lines are deliberately unresolved, not silently repaired (doc 6.5).
    let mut source = SourceEditor::new(hbs_script::Document::from_text(
        "raw \" \\n\"\nraw \" \\n\"\n",
    ));
    let first = source.document().line_id(1).unwrap();
    let second = source.document().line_id(2).unwrap();
    let initial_source = source.snapshot();
    let initial_revision = source.revision();
    let mut csv = Editor::new(generated(&source));
    let initial_csv = csv.snapshot();
    let first_row = csv.document().rows()[0].id;
    let second_row = csv.document().rows()[1].id;
    assert_ne!(first_row, second_row);
    assert_eq!(csv.document().source(), format!("{HEADER} \n \n"));
    assert!(
        source
            .apply(&[SourceEdit::MoveLine {
                line: first,
                at: LinePosition::After(second),
                separator: hbs_script::LineEnding::Lf,
            }])
            .unwrap()
            .changed
    );
    assert_eq!(source.document().line_id(1), Some(second));
    assert_eq!(source.document().line_id(2), Some(first));
    assert!(source.document().same_content(&initial_source));
    assert_ne!(source.revision(), initial_revision);
    let target = generated(&source);
    assert!(csv.document().diff(&target).changes().is_empty());
    apply_all_diff(&mut csv, &target);
    // T082 needs [second_row, first_row]; byte comparison cannot supply it.
    assert_eq!(csv.document().rows()[0].id, first_row);
    assert_eq!(csv.document().rows()[1].id, second_row);
    assert_eq!(
        csv.apply(&[Edit::MoveRow {
            row: first_row,
            at: RowPosition::After(second_row),
            separator: LineEnding::Lf,
        }]),
        Err(EditError::UnresolvedRowBoundary {
            row: first_row,
            reason: Uncertainty::WhitespaceOnlyLine,
        })
    );
    assert!(csv.document().same_content(&initial_csv));
    assert!(!csv.can_undo());
    source.undo().unwrap();
    assert_eq!(source.document().line_id(1), Some(first));
    source.redo().unwrap();
    assert_eq!(source.document().line_id(1), Some(second));
}

#[test]
fn distinct_raw_move_diff_cannot_keep_both_source_line_identities() {
    let mut source = SourceEditor::new(hbs_script::Document::from_text(
        "raw \" \\n\"\nraw \"\\t\\n\"\n",
    ));
    let first = source.document().line_id(1).unwrap();
    let second = source.document().line_id(2).unwrap();
    let mut csv = Editor::new(generated(&source));
    let old_ids = [csv.document().rows()[0].id, csv.document().rows()[1].id];
    assert_eq!(csv.document().source(), format!("{HEADER} \n\t\n"));
    source
        .apply(&[SourceEdit::MoveLine {
            line: first,
            at: LinePosition::After(second),
            separator: hbs_script::LineEnding::Lf,
        }])
        .unwrap();
    assert_eq!(source.document().line_id(1), Some(second));
    assert_eq!(source.document().line_id(2), Some(first));
    let target = generated(&source);
    assert_eq!(target.source(), format!("{HEADER}\t\n \n"));
    apply_all_diff(&mut csv, &target);
    assert!(csv.document().same_content(&target));
    let actual_ids = [csv.document().rows()[0].id, csv.document().rows()[1].id];
    assert_ne!(actual_ids, [old_ids[1], old_ids[0]]);
}
