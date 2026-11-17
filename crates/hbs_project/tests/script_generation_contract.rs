//! T082 consumption of the T083 generated-document contract.
//! These are prerequisite tests, not acceptance of the unimplemented file service.
#![allow(clippy::unwrap_used)]

use hbs_doc::{Document, GeneratedDocument, RowId};
use hbs_script::{Edit, Editor, Field, LineEnding, LineId, LinePosition, NewLine};

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";

fn input(source: &Editor) -> (Vec<u8>, Vec<Option<LineId>>) {
    let generated = source.document().generate().unwrap();
    // Use every physical output line, including raw, comment and blank lines.
    // A missing source ID is a broken correspondence, never a header-like None.
    let keys = generated
        .map
        .csv_to_source
        .iter()
        .map(|line| {
            line.source_line
                .map(|number| source.document().line_id(number).unwrap())
        })
        .collect();
    (generated.bytes, keys)
}

fn start(source: &Editor) -> GeneratedDocument<LineId> {
    let (bytes, keys) = input(source);
    GeneratedDocument::new(&bytes, &keys).unwrap()
}

fn regenerate(csv: &mut GeneratedDocument<LineId>, source: &Editor) {
    let (bytes, keys) = input(source);
    csv.regenerate(&bytes, &keys).unwrap();
    assert_eq!(csv.document().serialize(), bytes);
}

fn ids(csv: &GeneratedDocument<LineId>) -> Vec<RowId> {
    csv.document().rows().iter().map(|row| row.id).collect()
}

#[test]
fn slot_window_and_row_field_batch_preserves_all_source_row_ids_and_undo() {
    // Script interface section 3: slot window text is copied to every child row.
    let mut source = Editor::new(hbs_script::Document::from_text(
        "tc 1\n  slot 1 window 300\n    FakeA\n    FakeB\n",
    ));
    let slot = source.document().line_id(2).unwrap();
    let row = source.document().line_id(4).unwrap();
    let mut csv = start(&source);
    let initial = csv.snapshot();
    let before = ids(&csv);
    assert_eq!(
        initial.source(),
        format!("{HEADER}1,1,FakeA,,300,\n1,1,FakeB,,300,\n")
    );
    source
        .apply(&[
            Edit::SetWindow {
                line: slot,
                value: Some("400".into()),
            },
            Edit::SetField {
                line: row,
                field: Field::Description,
                value: "fake description".into(),
            },
        ])
        .unwrap();
    regenerate(&mut csv, &source);
    assert_eq!(ids(&csv), before);
    assert_eq!(
        csv.document().source(),
        format!("{HEADER}1,1,FakeA,,400,\n1,1,FakeB,,400,fake description\n")
    );
    source.undo().unwrap();
    regenerate(&mut csv, &source);
    assert_eq!(ids(&csv), before);
    assert!(csv.document().same_content(&initial));
    assert!(!source.can_undo());
    source.redo().unwrap();
    regenerate(&mut csv, &source);
    assert_eq!(ids(&csv), before);
}

#[test]
fn identical_and_distinct_raw_moves_use_line_identity_including_undo_redo() {
    for second_payload in [" \\n", "\\t\\n"] {
        let mut source = Editor::new(hbs_script::Document::from_text(&format!(
            "raw \" \\n\"\nraw \"{second_payload}\"\n"
        )));
        let first = source.document().line_id(1).unwrap();
        let second = source.document().line_id(2).unwrap();
        let initial_revision = source.revision();
        let mut csv = start(&source);
        let initial = csv.snapshot();
        let before = ids(&csv);
        source
            .apply(&[Edit::MoveLine {
                line: first,
                at: LinePosition::After(second),
                separator: LineEnding::Lf,
            }])
            .unwrap();
        regenerate(&mut csv, &source);
        assert_eq!(ids(&csv), [before[1], before[0]]);
        assert_ne!(source.revision(), initial_revision);
        if second_payload == " \\n" {
            assert!(csv.document().same_content(&initial));
        } else {
            assert_eq!(csv.document().source(), format!("{HEADER}\t\n \n"));
        }
        source.undo().unwrap();
        regenerate(&mut csv, &source);
        assert_eq!(ids(&csv), before);
        assert!(csv.document().same_content(&initial));
        source.redo().unwrap();
        regenerate(&mut csv, &source);
        assert_eq!(ids(&csv), [before[1], before[0]]);
    }
}

#[test]
fn deleted_keys_restore_first_ids_but_new_identical_lines_never_take_them() {
    let mut source = Editor::new(hbs_script::Document::from_text(
        "# fake\n\nraw \" \\n\"\nraw \"\\t\\n\"\n",
    ));
    let first = source.document().line_id(3).unwrap();
    let mut csv = start(&source);
    let before = ids(&csv);
    let (_, keys) = input(&source);
    assert_eq!(keys.len(), 5);
    assert_eq!(keys[0], None);
    assert!(keys[1..].iter().all(Option::is_some));
    source.apply(&[Edit::DeleteLine { line: first }]).unwrap();
    regenerate(&mut csv, &source);
    assert_eq!(ids(&csv), [before[1]]);
    source
        .apply(&[Edit::InsertLine {
            at: LinePosition::End,
            value: NewLine::Raw { csv: " \n".into() },
            separator: LineEnding::Lf,
        }])
        .unwrap();
    regenerate(&mut csv, &source);
    let inserted = ids(&csv)[1];
    assert!(!before.contains(&inserted));
    for _ in 0..2 {
        source.undo().unwrap();
        regenerate(&mut csv, &source);
    }
    assert_eq!(ids(&csv), before);
    for _ in 0..2 {
        source.redo().unwrap();
        regenerate(&mut csv, &source);
    }
    assert_eq!(ids(&csv), [before[1], inserted]);
}

#[test]
fn invalid_source_has_no_generated_csv_and_recovery_keeps_existing_key_pairs() {
    // ER-6 permits opening this UTF-8 source. Script section 3 forbids partial CSV.
    let invalid = hbs_script::Document::from_text("tc\n");
    assert_eq!(invalid.serialize(), b"tc\n");
    let failure = invalid.generate().unwrap_err();
    assert!(!failure.diagnostics.is_empty());
    assert_eq!(failure.diagnostics[0].line, 1);
    assert_eq!(failure.diagnostics[0].original, "tc");

    let mut source = Editor::new(hbs_script::Document::from_text(
        "tc 1\n  slot 1\n    FakeA\n",
    ));
    let mut csv = start(&source);
    let previous = csv.snapshot();
    let before = ids(&csv);
    source
        .apply(&[Edit::Replace {
            range: 0..4,
            text: "tc".into(),
        }])
        .unwrap();
    assert!(source.document().generate().is_err());
    // The retained T083 snapshot is still the old CSV; it is not a current plan.
    assert!(csv.document().same_content(&previous));
    assert_ne!(source.document().as_bytes(), previous.as_bytes());
    source.undo().unwrap();
    regenerate(&mut csv, &source);
    assert_eq!(ids(&csv), before);
    assert!(csv.document().same_content(&previous));
    assert!(
        csv.document()
            .same_content(&Document::from_text(&format!("{HEADER}1,1,FakeA,,,\n")))
    );
}
