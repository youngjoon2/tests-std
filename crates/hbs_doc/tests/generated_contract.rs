#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::collections::HashSet;
use std::sync::Arc;

use hbs_doc::fixtures::generated as fixture;
use hbs_doc::*;

fn ids(document: &Document) -> Vec<RowId> {
    document.rows().iter().map(|row| row.id).collect()
}

#[test]
fn shared_slot_window_change_keeps_every_source_row_and_reclassifies_without_new_ids() {
    // An opaque source key needs neither Debug nor Ord, like a separate document's line ID.
    #[derive(Clone, PartialEq, Eq, Hash)]
    struct SourceLine(char);
    let sources = [None, Some(SourceLine('a')), Some(SourceLine('b'))];
    let before =
        b"TC#,Sequence,Command,Params,WindowTime,Description\n1,1,FakeA,,300,a\n1,1,FakeB,,300,b\n";
    let after =
        b"TC#,Sequence,Command,Params,WindowTime,Description\n1,1,FakeA,,400,a\n1,1,FakeB,,400,b\n";
    let mut generated = GeneratedDocument::new(before, &sources).unwrap();
    let old = ids(generated.document());
    generated.regenerate(after, &sources).unwrap();
    assert_eq!(ids(generated.document()), old);
    assert!(
        generated
            .document()
            .rows()
            .iter()
            .all(|row| row.window_time.input == Input::Value(400))
    );
    assert_eq!(generated.document().test_cases()[0].slots[0].rows, old);
    let unresolved = b"TC#,Sequence,Command,Params,WindowTime,Description\n \n\t\n";
    generated.regenerate(unresolved, &sources).unwrap();
    assert_eq!(ids(generated.document()), old);
    assert!(generated.document().test_cases().is_empty());
    generated.regenerate(after, &sources).unwrap();
    assert_eq!(ids(generated.document()), old);
    support::assert_reparsed(generated.document());
}

#[test]
fn shared_fixture_preserves_unchanged_changed_moved_rows_and_allocates_new_row() {
    // Fixture byte contract is explicit: BOM, mixed endings, final newline only in BASE.
    assert_eq!(
        fixture::BASE,
        concat!(
            "\u{feff}TC#,Sequence,Command,Params,WindowTime,Description\r\n",
            "1,1,FakeAlpha,key=0,300,unchanged\n \n \n",
            "1,1,FakeBeta,key=false,300,edit\n# fake comment\n\n",
        )
        .as_bytes()
    );
    assert_eq!(
        fixture::TARGET,
        concat!(
            "\u{feff}TC#,Sequence,Command,Params,WindowTime,Description\r\n",
            " \n1,1,FakeBeta,key=false,400,changed\n",
            "1,1,FakeAlpha,key=0,300,unchanged\n \r# fake comment\n\n",
            "2,1,FakeNew,,0,new",
        )
        .as_bytes()
    );
    let mut generated = GeneratedDocument::new(fixture::BASE, fixture::BASE_SOURCES).unwrap();
    let before = generated.snapshot();
    let old = ids(&before);
    generated
        .regenerate(fixture::BASE, fixture::BASE_SOURCES)
        .unwrap();
    assert_eq!(ids(generated.document()), old);
    generated
        .regenerate(fixture::TARGET, fixture::TARGET_SOURCES)
        .unwrap();
    let after = generated.document();
    assert_eq!(after.serialize(), fixture::TARGET);
    assert_eq!(ids(after)[..4], [old[2], old[3], old[0], old[1]]);
    assert!(!old.contains(&after.rows()[4].id));
    assert_eq!(after.rows()[1].window_time.input, Input::Value(400));
    assert_eq!(after.test_cases()[0].slots[0].rows, [old[3], old[0]]);
    assert_eq!(after.test_cases()[1].slots[0].rows, [after.rows()[4].id]);
    assert_eq!(before.serialize(), fixture::BASE);
    assert_eq!(ids(&before), old);
    support::assert_reparsed(after);
}

#[test]
fn identical_raw_move_changes_actual_ids_without_changing_bytes_or_edit_rejections() {
    let mut generated = GeneratedDocument::new(b" \n \n", &[Some('a'), Some('b')]).unwrap();
    let before = generated.snapshot();
    let old = ids(&before);
    generated
        .regenerate(b" \n \n", &[Some('b'), Some('a')])
        .unwrap();
    assert!(generated.document().same_content(&before));
    assert_eq!(ids(generated.document()), [old[1], old[0]]);
    assert_eq!(generated.document().row(old[0]).unwrap().line, 2);
    assert_eq!(generated.document().row(old[1]).unwrap().line, 1);
    support::assert_reparsed(generated.document());

    let mut editor = Editor::new(generated.document().clone());
    let snapshot = editor.snapshot();
    let revision = editor.revision();
    assert_eq!(
        editor.apply(&[Edit::MoveRow {
            row: old[0],
            at: RowPosition::Before(old[1]),
            separator: LineEnding::Lf,
        }]),
        Err(EditError::UnresolvedRowBoundary {
            row: old[0],
            reason: Uncertainty::WhitespaceOnlyLine,
        })
    );
    assert!(Arc::ptr_eq(&snapshot, &editor.snapshot()));
    assert_eq!(editor.revision(), revision);
    assert!(!editor.can_undo());
}

#[test]
fn changed_raw_rows_and_open_quote_candidates_keep_keys_and_diagnostics() {
    let mut generated = GeneratedDocument::new(b" \n\t\n", &[Some('a'), Some('b')]).unwrap();
    let old = ids(generated.document());
    generated
        .regenerate(b"\t\n \n", &[Some('b'), Some('a')])
        .unwrap();
    assert_eq!(generated.document().serialize(), b"\t\n \n");
    assert_eq!(ids(generated.document()), [old[1], old[0]]);
    // The first key changes to an open quote; the apparent comment is still an unresolved row.
    generated
        .regenerate(b"\"open\n# fake\n", &[Some('b'), Some('a')])
        .unwrap();
    assert_eq!(ids(generated.document()), [old[1], old[0]]);
    assert!(generated.document().lines().iter().all(|line| matches!(
        line.kind,
        LineKind::Unresolved {
            reason: Uncertainty::QuotedLineBreak,
            ..
        }
    )));
    assert_eq!(generated.document().serialize(), b"\"open\n# fake\n");
    support::assert_reparsed(generated.document());
}

#[test]
fn deleted_keys_restore_their_first_ids_without_lending_them_to_new_keys() {
    let mut generated = GeneratedDocument::new(b"a\nb\n", &[Some('a'), Some('b')]).unwrap();
    let old = ids(generated.document());
    generated.regenerate(b"b\n", &[Some('b')]).unwrap();
    assert_eq!(ids(generated.document()), [old[1]]);
    assert!(generated.document().row(old[0]).is_none());
    generated
        .regenerate(b"c\nb\na\n", &[Some('c'), Some('b'), Some('a')])
        .unwrap();
    let current = ids(generated.document());
    assert_eq!(current[1], old[1]);
    assert!(!old.contains(&current[0]));
    assert_eq!(current[2], old[0]);
    assert_eq!(current.iter().collect::<HashSet<_>>().len(), 3);
    generated.regenerate(b"", &[]).unwrap();
    generated.regenerate(b"a\n", &[Some('a')]).unwrap();
    assert_eq!(generated.document().rows()[0].id, old[0]);
    generated
        .regenerate(b"c changed\nb\na\n", &[Some('c'), Some('b'), Some('a')])
        .unwrap();
    assert_eq!(ids(generated.document()), current);
    support::assert_reparsed(generated.document());
}

#[test]
fn replacing_a_deleted_key_with_identical_bytes_cannot_take_its_id() {
    let mut generated = GeneratedDocument::new(b"same\n", &[Some('a')]).unwrap();
    let original = generated.document().rows()[0].id;
    generated.regenerate(b"", &[]).unwrap();
    generated.regenerate(b"same\n", &[Some('b')]).unwrap();
    let replacement = generated.document().rows()[0].id;
    assert_ne!(replacement, original);
    generated.regenerate(b"same\n", &[Some('a')]).unwrap();
    assert_eq!(generated.document().rows()[0].id, original);
    generated.regenerate(b"same\n", &[Some('b')]).unwrap();
    assert_eq!(generated.document().rows()[0].id, replacement);
}

#[test]
fn unmapped_candidates_always_get_new_ids_and_non_rows_have_none() {
    let bytes = b"TC#,Sequence,Command,Params,WindowTime,Description\n# fake\n\n \nbroken\n";
    let sources = [Some(0), Some(1), Some(2), None, None];
    let mut generated = GeneratedDocument::new(bytes, &sources).unwrap();
    let before = ids(generated.document());
    assert_eq!(before.len(), 2);
    assert_eq!(generated.document().lines()[0].kind, LineKind::Header);
    assert_eq!(generated.document().lines()[1].kind, LineKind::Comment);
    assert_eq!(generated.document().lines()[2].kind, LineKind::Blank);
    generated.regenerate(bytes, &sources).unwrap();
    assert!(
        ids(generated.document())
            .iter()
            .all(|id| !before.contains(id))
    );
    assert_eq!(generated.document().serialize(), bytes);
    support::assert_reparsed(generated.document());
}

#[test]
fn returning_mapping_or_row_classification_restores_the_keys_first_identity() {
    let mut generated = GeneratedDocument::new(b"a\n", &[Some('a')]).unwrap();
    let first = generated.document().rows()[0].id;
    generated.regenerate(b"a\n", &[None]).unwrap();
    let unmapped = generated.document().rows()[0].id;
    assert_ne!(unmapped, first);
    generated.regenerate(b"a\n", &[Some('a')]).unwrap();
    let mapped = generated.document().rows()[0].id;
    assert_eq!(mapped, first);
    for non_row in [
        "# fake\n",
        "\n",
        "TC#,Sequence,Command,Params,WindowTime,Description\n",
    ] {
        let previous = generated.document().rows()[0].id;
        generated
            .regenerate(non_row.as_bytes(), &[Some('a')])
            .unwrap();
        assert!(generated.document().rows().is_empty());
        assert!(generated.document().row(previous).is_none());
        generated.regenerate(b"a\n", &[Some('a')]).unwrap();
        assert_eq!(generated.document().rows()[0].id, first);
    }
}

#[test]
fn invalid_mapping_and_encoding_reject_atomically_with_specific_errors() {
    let mut generated = GeneratedDocument::new(b"a\nb\n", &[Some('a'), Some('b')]).unwrap();
    let before = generated.snapshot();
    let old = ids(&before);
    let bad = [
        (
            b"x\ny\n".as_slice(),
            vec![Some('a')],
            GeneratedDocumentError::MappingLength {
                physical_lines: 2,
                entries: 1,
            },
        ),
        (
            b"x\n".as_slice(),
            vec![Some('a'), None],
            GeneratedDocumentError::MappingLength {
                physical_lines: 1,
                entries: 2,
            },
        ),
        (
            b"x\ny\n".as_slice(),
            vec![Some('a'), Some('a')],
            GeneratedDocumentError::DuplicateSource {
                first_line: 1,
                duplicate_line: 2,
            },
        ),
        (
            b"# fake\n\n".as_slice(),
            vec![Some('a'), Some('a')],
            GeneratedDocumentError::DuplicateSource {
                first_line: 1,
                duplicate_line: 2,
            },
        ),
        (
            b"# fake\nx\n".as_slice(),
            vec![Some('a'), Some('a')],
            GeneratedDocumentError::DuplicateSource {
                first_line: 1,
                duplicate_line: 2,
            },
        ),
        (
            b"\xff".as_slice(),
            vec![Some('a')],
            GeneratedDocumentError::Parse(ParseError::InvalidUtf8 {
                valid_up_to: 0,
                error_len: Some(1),
            }),
        ),
    ];
    for (bytes, sources, error) in bad {
        assert_eq!(GeneratedDocument::new(bytes, &sources).unwrap_err(), error);
        assert_eq!(generated.regenerate(bytes, &sources), Err(error));
        assert!(Arc::ptr_eq(&before, &generated.snapshot()));
        assert_eq!(ids(generated.document()), old);
    }
    generated
        .regenerate(b"b changed\na changed\n", &[Some('b'), Some('a')])
        .unwrap();
    assert_eq!(ids(generated.document()), [old[1], old[0]]);
    assert_eq!(before.serialize(), b"a\nb\n");
}

#[test]
fn physical_lines_count_bom_and_endings_without_a_phantom_line() {
    for bytes in [b"".as_slice(), b"\xef\xbb\xbf".as_slice()] {
        let generated = GeneratedDocument::<char>::new(bytes, &[]).unwrap();
        assert_eq!(generated.document().serialize(), bytes);
        assert!(generated.document().lines().is_empty());
        assert!(generated.document().rows().is_empty());
    }
    let bytes = "\u{feff}한글😀\r\n \r# fake\n\nlast".as_bytes();
    let generated =
        GeneratedDocument::new(bytes, &[Some('a'), Some('b'), None, None, Some('c')]).unwrap();
    assert_eq!(generated.document().serialize(), bytes);
    assert_eq!(generated.document().lines().len(), 5);
    assert_eq!(generated.document().rows().len(), 3);
    support::assert_reparsed(generated.document());
}
