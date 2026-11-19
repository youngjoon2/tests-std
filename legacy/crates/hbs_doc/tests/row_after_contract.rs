// Assertions unwrap expected successful public edits and fixture views.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use hbs_doc::*;

mod support;

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description";
const FIRST: &str = "1,1,FakeAction,,100,first";
const LAST: &str = "2,1,FakeAction,,200,other";
const ADDED: &str = "1,1,FakeNew,,300,new";

fn ids(doc: &Document) -> Vec<RowId> {
    doc.rows().iter().map(|row| row.id).collect()
}

fn insert(at: RowPosition, separator: LineEnding) -> Edit {
    Edit::InsertRow {
        at,
        values: ["1", "1", "FakeNew", "", "300", "new"].map(str::to_owned),
        separator,
    }
}

fn assert_history(editor: &mut Editor, before: &Document) {
    let after = editor.snapshot();
    support::assert_reparsed(&after);
    assert!(editor.undo().unwrap().changed);
    assert_eq!(editor.document().as_bytes(), before.as_bytes());
    assert_eq!(ids(editor.document()), ids(before));
    assert!(!editor.can_undo());
    assert!(editor.redo().unwrap().changed);
    assert_eq!(editor.document().as_bytes(), after.as_bytes());
    assert_eq!(ids(editor.document()), ids(&after));
}

#[test]
fn t075_fixture_inserts_immediately_after_slot_before_comments() {
    // T076 acceptance 1/2: the exact T075 B1 bytes, including BOM/endings/unterminated EOF.
    let source = format!("\u{feff}{HEADER}\r\n{FIRST}\r\n# fake comment\n\n{LAST}");
    assert_eq!(fixtures::ROW_AFTER.bytes, source.as_bytes());
    assert!(
        fixtures::ALL
            .iter()
            .any(|f| f.name == fixtures::ROW_AFTER.name)
    );
    let mut editor = Editor::new(Document::parse(fixtures::ROW_AFTER.bytes).unwrap());
    let before = editor.snapshot();
    let first = before.test_cases()[0].slots[0].rows[0];
    editor
        .apply(&[insert(RowPosition::After(first), LineEnding::CrLf)])
        .unwrap();
    assert_eq!(
        editor.document().source(),
        format!("\u{feff}{HEADER}\r\n{FIRST}\r\n{ADDED}\r\n# fake comment\n\n{LAST}")
    );
    let added = editor.document().rows()[1].id;
    assert!(!ids(&before).contains(&added));
    assert_eq!(
        ids(editor.document()),
        vec![first, added, before.rows()[1].id]
    );
    assert_history(&mut editor, &before);
}

#[test]
fn after_preserves_bom_comments_and_every_original_ending_with_explicit_separator() {
    // T076 acceptance 3: same and mixed endings, terminal/nonterminal anchors, BOM and EOF.
    // Lone CR is preserved, not selected as a new separator or claimed hilbench-compatible.
    for bom in ["", "\u{feff}"] {
        for header_ending in ["\n", "\r\n"] {
            for ending in ["\n", "\r\n", "\r", ""] {
                for tail in [
                    "",
                    "# fake comment\r\n\n",
                    "# fake comment\n\n2,1,Fake,,0,tail",
                ] {
                    if ending.is_empty() && !tail.is_empty() {
                        continue;
                    }
                    for (separator, newline) in [(LineEnding::Lf, "\n"), (LineEnding::CrLf, "\r\n")]
                    {
                        let prefix = format!("{bom}{HEADER}{header_ending}{FIRST}{ending}");
                        let source = format!("{prefix}{tail}");
                        let boundary = if ending.is_empty() { newline } else { "" };
                        let expected = format!("{prefix}{boundary}{ADDED}{newline}{tail}");
                        let mut editor = Editor::new(Document::from_text(&source));
                        let before = editor.snapshot();
                        let first = before.rows()[0].id;
                        editor
                            .apply(&[insert(RowPosition::After(first), separator)])
                            .unwrap();
                        assert_eq!(editor.document().source(), expected);
                        assert_eq!(
                            &editor.document().as_bytes()[..prefix.len()],
                            prefix.as_bytes()
                        );
                        assert_eq!(
                            &editor.document().as_bytes()[expected.len() - tail.len()..],
                            tail.as_bytes()
                        );
                        let added = editor.document().rows()[1].id;
                        assert!(!ids(&before).contains(&added));
                        assert_eq!(
                            ids(editor.document())
                                .into_iter()
                                .filter(|id| *id != added)
                                .collect::<Vec<_>>(),
                            ids(&before)
                        );
                        assert_history(&mut editor, &before);
                    }
                }
            }
        }
    }
}

#[test]
fn duplicate_and_move_after_use_existing_bytes_separator_and_identity_rules() {
    let source = format!("\u{feff}{HEADER}\r\n{FIRST}\r\n# fake comment\n\n{LAST}");
    for (from, after, moving, body) in [
        (
            0,
            0,
            false,
            format!("{FIRST}\r\n{FIRST}\r\n# fake comment\n\n{LAST}"),
        ),
        (
            1,
            0,
            false,
            format!("{FIRST}\r\n{LAST}\n# fake comment\n\n{LAST}"),
        ),
        (1, 0, true, format!("{FIRST}\r\n{LAST}\n# fake comment\n\n")),
        (0, 1, true, format!("# fake comment\n\n{LAST}\n{FIRST}\r\n")),
        (
            1,
            1,
            false,
            format!("{FIRST}\r\n# fake comment\n\n{LAST}\n{LAST}"),
        ),
    ] {
        let mut editor = Editor::new(Document::from_text(&source));
        let before = editor.snapshot();
        let original = ids(&before);
        let row = original[from];
        let at = RowPosition::After(original[after]);
        let command = if moving {
            Edit::MoveRow {
                row,
                at,
                separator: LineEnding::Lf,
            }
        } else {
            Edit::DuplicateRow {
                row,
                at,
                separator: LineEnding::Lf,
            }
        };
        editor.apply(&[command]).unwrap();
        assert_eq!(
            editor.document().source(),
            format!("\u{feff}{HEADER}\r\n{body}")
        );
        if moving {
            let expected = if from == 0 {
                vec![original[1], original[0]]
            } else {
                // Moving the second row above the intervening comments keeps data-row order.
                original.clone()
            };
            assert_eq!(ids(editor.document()), expected);
        } else {
            let copy = editor.document().rows()[after + 1].id;
            assert!(!original.contains(&copy));
            let mut expected = original.clone();
            expected.insert(after + 1, copy);
            assert_eq!(ids(editor.document()), expected);
        }
        assert_history(&mut editor, &before);
    }
}

#[test]
fn move_after_self_is_a_noop_including_unterminated_eof() {
    let mut editor = Editor::new(Document::parse(fixtures::ROW_AFTER.bytes).unwrap());
    let before = editor.snapshot();
    let revision = editor.revision();
    for row in before.rows() {
        assert!(
            !editor
                .apply(&[Edit::MoveRow {
                    row: row.id,
                    at: RowPosition::After(row.id),
                    separator: LineEnding::Lf,
                }])
                .unwrap()
                .changed
        );
        assert_eq!(editor.revision(), revision);
        assert!(std::sync::Arc::ptr_eq(&before, &editor.snapshot()));
        assert!(!editor.can_undo());
    }
}

#[test]
fn after_missing_row_and_invalid_separators_are_atomic_rejections() {
    let mut editor = Editor::new(Document::parse(fixtures::ROW_AFTER.bytes).unwrap());
    let first = editor.document().rows()[0].id;
    for separator in [LineEnding::None, LineEnding::Cr] {
        assert_eq!(
            editor.apply(&[insert(RowPosition::After(first), separator)]),
            Err(EditError::InvalidSeparator(separator))
        );
        assert!(!editor.can_undo());
    }
    editor.apply(&[Edit::DeleteRow { row: first }]).unwrap();
    let before = editor.snapshot();
    let revision = editor.revision();
    let remaining = before.rows()[0].id;
    for command in [
        insert(RowPosition::After(first), LineEnding::Lf),
        Edit::DuplicateRow {
            row: remaining,
            at: RowPosition::After(first),
            separator: LineEnding::Lf,
        },
        Edit::MoveRow {
            row: remaining,
            at: RowPosition::After(first),
            separator: LineEnding::Lf,
        },
    ] {
        assert_eq!(editor.apply(&[command]), Err(EditError::MissingRow(first)));
        assert!(std::sync::Arc::ptr_eq(&before, &editor.snapshot()));
        assert_eq!(editor.revision(), revision);
    }
    editor.undo().unwrap();
    assert_eq!(editor.document().as_bytes(), fixtures::ROW_AFTER.bytes);
}
