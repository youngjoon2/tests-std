// Assertions intentionally unwrap expected successful edits and fixture views.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use hbs_doc::*;

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description";
fn editor(body: &str) -> Editor {
    Editor::new(Document::from_text(&format!("{HEADER}\n{body}")))
}
fn ids(doc: &Document) -> Vec<RowId> {
    doc.rows().iter().map(|r| r.id).collect()
}
fn set(row: RowId, column: Column, value: &str) -> Edit {
    Edit::SetCell {
        row,
        column,
        value: value.to_owned(),
    }
}
fn raw(span: Span, text: &str) -> Edit {
    Edit::Replace {
        span,
        text: text.to_owned(),
    }
}

#[test]
fn cells_replace_only_the_target_and_read_back_exact_values() {
    // T006 2/4/5/14; HC-146; document 02 §5 L82; interfaces 4.1 locality/identity.
    let source = format!(
        "\u{feff}# fake\r\n{HEADER}\r\n1,2,\"Fake\",\"key=zero;keep=false\",0,\"old\"\n\n2,3,Fake,,0,last"
    );
    let mut edit = Editor::new(Document::from_text(&source));
    let original_ids = ids(edit.document());
    let id = original_ids[0];
    for (column, value) in [
        (Column::Tc, "8"),
        (Column::Sequence, "7"),
        (Column::Command, "FakeOther"),
        (Column::WindowTime, "001"),
        (Column::Description, "한글😀, says \"fake\""),
    ] {
        let before = edit.snapshot();
        let span = before.row(id).unwrap().cell(column).unwrap().span();
        edit.apply(&[set(id, column, value)]).unwrap();
        let doc = edit.document();
        let new_cell = doc.row(id).unwrap().cell(column).unwrap();
        assert_eq!(new_cell.decoded(), Ok(value));
        assert_eq!(&doc.source()[..span.start], &before.source()[..span.start]);
        assert_eq!(
            &doc.source()[new_cell.span().end..],
            &before.source()[span.end..]
        );
        assert_eq!(ids(doc), original_ids);
    }
    assert!(edit.document().source().starts_with("\u{feff}# fake\r\n"));
    assert!(edit.document().source().ends_with("\n\n2,3,Fake,,0,last"));
}

#[test]
fn params_preserve_other_pairs_and_distinguish_empty_from_removal() {
    // T006 2/4/5; document 02 §2 L35-44, HC-150; empty/zero/false/omitted differ.
    let mut edit = editor("1,1,Fake,\"keep=\"\"a;b=c\"\";key=old;zero=0;bool=false\",0,fake\r\n");
    let id = edit.document().rows()[0].id;
    let others = "zero=0;bool=false";
    edit.apply(&[Edit::SetParamValue {
        row: id,
        index: 1,
        value: "한글😀;x=y".into(),
    }])
    .unwrap();
    assert!(
        edit.document()
            .source()
            .contains("keep=\"\"a;b=c\"\";key=\"\"한글😀;x=y\"\";zero=0;bool=false")
    );
    assert_eq!(
        edit.document().row(id).unwrap().params.pairs[1].value,
        Input::Value(ParamValue::Text("한글😀;x=y".into()))
    );
    edit.apply(&[Edit::RenameParam {
        row: id,
        index: 1,
        key: "newKey".into(),
    }])
    .unwrap();
    assert!(edit.document().source().contains(others));
    edit.apply(&[Edit::SetParamValue {
        row: id,
        index: 1,
        value: String::new(),
    }])
    .unwrap();
    assert!(
        matches!(edit.document().row(id).unwrap().params.lookup("newKey"), ParamLookup::Unique(pair) if pair.value == Input::Empty)
    );
    edit.apply(&[Edit::RemoveParam { row: id, index: 1 }])
        .unwrap();
    assert!(matches!(
        edit.document().row(id).unwrap().params.lookup("newKey"),
        ParamLookup::Missing
    ));
    assert!(
        edit.document()
            .source()
            .contains("keep=\"\"a;b=c\"\";zero=0;bool=false")
    );
    for (index, key) in [(0, "front"), (4, "back"), (2, "middle")] {
        edit.apply(&[Edit::InsertParam {
            row: id,
            index,
            key: key.into(),
            value: "x;y=z".into(),
        }])
        .unwrap();
        assert!(
            matches!(edit.document().row(id).unwrap().params.lookup(key), ParamLookup::Unique(pair) if pair.value == Input::Value(ParamValue::Text("x;y=z".into())))
        );
    }
    while !edit.document().row(id).unwrap().params.pairs.is_empty() {
        let index = edit.document().row(id).unwrap().params.pairs.len() - 1;
        edit.apply(&[Edit::RemoveParam { row: id, index }]).unwrap();
    }
    assert_eq!(edit.document().row(id).unwrap().params.input, Input::Empty);
    assert!(edit.document().source().ends_with(",\"\",0,fake\r\n"));
}

#[test]
fn params_add_csv_quotes_only_when_required() {
    // HC-146/150: quote at the CSV cell boundary only, retain all other source bytes.
    for old in ["", "-", "\"\"", "\"-\""] {
        let mut edit = editor(&format!("1,1,Fake,{old},0,last"));
        let id = edit.document().rows()[0].id;
        edit.apply(&[Edit::InsertParam {
            row: id,
            index: 0,
            key: "key".into(),
            value: "a;b=c".into(),
        }])
        .unwrap();
        assert!(
            edit.document()
                .source()
                .ends_with("1,1,Fake,\"key=\"\"a;b=c\"\"\",0,last")
        );
        edit.undo().unwrap();
        assert!(
            edit.document()
                .source()
                .ends_with(&format!("1,1,Fake,{old},0,last"))
        );
    }
    let mut edit = editor("1,1,Fake,left=0;key=x;right=false,0,last");
    let id = edit.document().rows()[0].id;
    edit.apply(&[Edit::SetParamValue {
        row: id,
        index: 1,
        value: "x,y".into(),
    }])
    .unwrap();
    assert!(
        edit.document()
            .source()
            .ends_with("1,1,Fake,\"left=0;key=x,y;right=false\",0,last")
    );
}

#[test]
fn unresolved_notation_and_bad_targets_are_typed_atomic_errors() {
    // T006 6/17; HC-146/150 explicitly leave these spellings unresolved. ER-1/5.
    let mut edit = editor("1,1,Fake,key=old;other=0,0,fake");
    let id = edit.document().rows()[0].id;
    let before = edit.snapshot();
    let rev = edit.revision();
    for (value, reason) in [
        ("a\"b", Uncertainty::ParamsQuoteSyntax),
        ("x\ny", Uncertainty::QuotedLineBreak),
        ("'x'", Uncertainty::SingleQuotedParams),
        (" x", Uncertainty::SurroundingWhitespace),
    ] {
        assert_eq!(
            edit.apply(&[Edit::SetParamValue {
                row: id,
                index: 0,
                value: value.into()
            }]),
            Err(EditError::Notation(reason))
        );
    }
    assert_eq!(
        edit.apply(&[set(id, Column::Description, "x\ry")]),
        Err(EditError::Notation(Uncertainty::QuotedLineBreak))
    );
    assert_eq!(
        edit.apply(&[Edit::RenameParam {
            row: id,
            index: 0,
            key: "OTHER".into()
        }]),
        Err(EditError::Notation(Uncertainty::ParamKeyCase))
    );
    assert_eq!(
        edit.apply(&[Edit::InsertParam {
            row: id,
            index: 2,
            key: "key".into(),
            value: "x".into()
        }]),
        Err(EditError::Notation(Uncertainty::DuplicateParamKey))
    );
    assert!(matches!(
        edit.apply(&[Edit::RemoveParam {
            row: id,
            index: usize::MAX
        }]),
        Err(EditError::ParamIndex { .. })
    ));
    for span in [
        Span {
            start: usize::MAX,
            end: usize::MAX,
        },
        Span { start: 3, end: 2 },
    ] {
        assert_eq!(
            edit.apply(&[raw(span, "x")]),
            Err(EditError::InvalidSpan(span))
        );
    }
    // A later failure rolls back the successful earlier operation and all history/revision effects.
    assert!(
        edit.apply(&[
            set(id, Column::Command, "FakeOther"),
            set(id, Column::Description, "x\ny")
        ])
        .is_err()
    );
    assert!(edit.document().same_content(&before));
    assert_eq!(edit.revision(), rev);
    assert!(!edit.can_undo());
    let mut unicode = editor("1,1,Fake,,0,한글😀");
    let byte = unicode.document().source().find('한').unwrap() + 1;
    let span = Span {
        start: byte,
        end: byte,
    };
    assert_eq!(
        unicode.apply(&[raw(span, "x")]),
        Err(EditError::InvalidSpan(span))
    );
}

#[test]
fn shared_history_atomic_batches_revision_content_and_noops() {
    // T006 3/9-13/15; interfaces 4.1 common history/revision/content equality.
    let mut edit = editor("1,1,Fake,key=old,0,fake");
    let initial = edit.snapshot();
    let initial_revision = edit.revision();
    let id = initial.rows()[0].id;
    let span = initial
        .row(id)
        .unwrap()
        .cell(Column::Command)
        .unwrap()
        .span();
    edit.apply(&[raw(span, "Other"), set(id, Column::Description, "changed")])
        .unwrap();
    let final_doc = edit.snapshot();
    let rev = edit.revision();
    assert!(rev > initial_revision);
    edit.undo().unwrap();
    assert_eq!(edit.document().serialize(), initial.serialize());
    assert_eq!(ids(edit.document()), ids(&initial));
    assert!(edit.revision() > rev);
    assert!(edit.document().same_content(&initial));
    let undone_rev = edit.revision();
    for commands in [
        vec![],
        vec![raw(Span { start: 0, end: 0 }, "")],
        vec![set(id, Column::Command, "Fake")],
        vec![
            set(id, Column::Command, "Other"),
            set(id, Column::Command, "Fake"),
        ],
    ] {
        assert!(!edit.apply(&commands).unwrap().changed);
        assert_eq!(edit.revision(), undone_rev);
        assert!(edit.can_redo());
    }
    edit.redo().unwrap();
    assert_eq!(edit.document().serialize(), final_doc.serialize());
    assert!(!edit.redo().unwrap().changed);
    edit.undo().unwrap();
    edit.apply(&[set(id, Column::Description, "branch")])
        .unwrap();
    assert!(!edit.can_redo());
    edit.undo().unwrap();
    assert!(!edit.undo().unwrap().changed);
    assert!(edit.document().same_content(&initial));
}

#[test]
fn semantic_noops_preserve_redundant_quotes() {
    // T006 13 and document 02 §5 L82: a no-op must not normalize existing quotation.
    let mut edit = editor("1,1,\"Fake\",\"key=\"\"0\"\"\",0,\"fake\"");
    let before = edit.snapshot();
    let id = before.rows()[0].id;
    let revision = edit.revision();
    assert!(
        !edit
            .apply(&[
                set(id, Column::Command, "Fake"),
                set(id, Column::Description, "fake"),
                Edit::SetParamValue {
                    row: id,
                    index: 0,
                    value: "0".into()
                },
                Edit::RenameParam {
                    row: id,
                    index: 0,
                    key: "key".into()
                },
            ])
            .unwrap()
            .changed
    );
    assert_eq!(edit.revision(), revision);
    assert!(edit.document().same_content(&before));
    assert!(!edit.can_undo());
}

#[test]
fn row_operations_preserve_source_numbers_endings_and_identity() {
    // T006 2/7/14/15; I2, HC-027: never renumber; move the source ending with the row.
    let mut edit = editor("8,7,Fake,key=0,0,first\r\n# keep\n2,3,Other,,0,last");
    let initial = edit.snapshot();
    let original = ids(&initial);
    let [first, last] = [original[0], original[1]];
    edit.apply(&[Edit::MoveRow {
        row: last,
        at: RowPosition::Before(first),
        separator: LineEnding::Lf,
    }])
    .unwrap();
    assert_eq!(ids(edit.document()), vec![last, first]);
    assert!(
        edit.document()
            .source()
            .ends_with("2,3,Other,,0,last\n8,7,Fake,key=0,0,first\r\n# keep\n")
    );
    edit.undo().unwrap();
    edit.apply(&[Edit::MoveRow {
        row: first,
        at: RowPosition::End,
        separator: LineEnding::CrLf,
    }])
    .unwrap();
    assert_eq!(ids(edit.document()), vec![last, first]);
    assert!(
        edit.document()
            .source()
            .ends_with("# keep\n2,3,Other,,0,last\r\n8,7,Fake,key=0,0,first\r\n")
    );
    edit.undo().unwrap();
    edit.apply(&[Edit::DuplicateRow {
        row: first,
        at: RowPosition::Before(last),
        separator: LineEnding::Lf,
    }])
    .unwrap();
    let copy = edit.document().rows()[1].id;
    assert!(!original.contains(&copy));
    assert_eq!(edit.document().rows()[1].tc.input, Input::Value(8));
    assert_eq!(edit.document().rows()[1].sequence.input, Input::Value(7));
    edit.apply(&[Edit::DeleteRow { row: first }]).unwrap();
    assert!(edit.document().row(first).is_none());
    assert!(edit.document().row(last).is_some());
    edit.undo().unwrap();
    assert!(edit.document().row(first).is_some());
    edit.redo().unwrap();
    edit.apply(&[Edit::InsertRow {
        at: RowPosition::End,
        values: ["9", "4", "Fake", "k=0", "", "new,\"text\""].map(str::to_owned),
        separator: LineEnding::Lf,
    }])
    .unwrap();
    let added = edit.document().rows().last().unwrap().id;
    assert!(![first, last, copy].contains(&added));
    assert!(edit.document().row(last).is_some());
    assert!(
        edit.document()
            .source()
            .ends_with("2,3,Other,,0,last\n9,4,Fake,k=0,,\"new,\"\"text\"\"\"\n")
    );
    edit.undo().unwrap();
    edit.apply(&[Edit::DuplicateRow {
        row: last,
        at: RowPosition::End,
        separator: LineEnding::Lf,
    }])
    .unwrap();
    let branch = edit.document().rows().last().unwrap().id;
    assert!(![first, last, copy, added].contains(&branch));
}

#[test]
fn identical_rows_move_by_id_and_noop_moves_preserve_revision() {
    // I2: identity is not derived from text or from physical position.
    let mut edit = editor("1,1,Fake,,0,same\n1,1,Fake,,0,same\n");
    let original = ids(edit.document());
    let before = edit.snapshot();
    edit.apply(&[Edit::MoveRow {
        row: original[0],
        at: RowPosition::End,
        separator: LineEnding::Lf,
    }])
    .unwrap();
    assert!(edit.document().same_content(&before));
    assert_eq!(ids(edit.document()), vec![original[1], original[0]]);
    let revision = edit.revision();
    assert!(
        !edit
            .apply(&[Edit::MoveRow {
                row: original[0],
                at: RowPosition::End,
                separator: LineEnding::Lf
            }])
            .unwrap()
            .changed
    );
    assert_eq!(edit.revision(), revision);
    edit.undo().unwrap();
    assert_eq!(ids(edit.document()), original);
}

#[test]
fn raw_split_merge_replace_and_whole_line_delete_have_defined_identity() {
    // T006 16; interfaces 4.1/I2. First affected row survives, untouched rows keep identity.
    let mut edit = editor("1,1,Fake,,0,first\n2,1,Fake,,0,last\n3,1,Fake,,0,tail");
    let original = ids(edit.document());
    let start = edit.document().row(original[0]).unwrap().span.start;
    edit.apply(&[raw(
        Span {
            start: start + 4,
            end: start + 4,
        },
        "\n",
    )])
    .unwrap();
    assert_eq!(edit.document().rows()[0].id, original[0]);
    assert!(!original.contains(&edit.document().rows()[1].id));
    assert!(edit.document().row(original[1]).is_some());
    edit.undo().unwrap();
    let separator = edit.document().row(original[0]).unwrap().span.end;
    edit.apply(&[raw(
        Span {
            start: separator,
            end: separator + 1,
        },
        "",
    )])
    .unwrap();
    assert_eq!(ids(edit.document()), vec![original[0], original[2]]);
    edit.undo().unwrap();
    let first_span = edit.document().row(original[0]).unwrap().span;
    edit.apply(&[raw(first_span, "9,9,EntirelyOther,,0,new")])
        .unwrap();
    assert_eq!(ids(edit.document()), original);
    edit.undo().unwrap();
    edit.apply(&[raw(
        Span {
            start: first_span.start,
            end: first_span.end + 1,
        },
        "",
    )])
    .unwrap();
    assert_eq!(ids(edit.document()), original[1..]);
    edit.undo().unwrap();
    let first_span = edit.document().row(original[0]).unwrap().span;
    edit.apply(&[raw(
        Span {
            start: first_span.start,
            end: first_span.start,
        },
        "9,9,Inserted,,0,new\n",
    )])
    .unwrap();
    assert_eq!(ids(edit.document())[1..], original);
    assert!(!original.contains(&edit.document().rows()[0].id));
}

#[test]
fn deleting_a_cell_prefix_keeps_its_row_id() {
    // T006 14: empty TC# is unresolved input, not a deleted row (HC-149).
    let mut edit = editor("1,1,Fake,,0,fake\n2,1,Fake,,0,tail");
    let original = ids(edit.document());
    edit.apply(&[set(original[0], Column::Tc, "")]).unwrap();
    assert_eq!(ids(edit.document()), original);
    assert_eq!(
        edit.document().rows()[0].tc.input,
        Input::Unresolved(Uncertainty::EmptyIdentity)
    );
}

#[test]
fn comment_like_tc_values_remain_cells_for_set_and_insert() {
    // Document 02 §1 L27; HC-146; T006 4/5: leading # must not erase a form row.
    for value in ["#x", " #x", "\t#x", "\u{3000}#x"] {
        let mut edit = editor("1,1,Fake,,0,keep\r\n2,1,Fake,,0,tail");
        let original = ids(edit.document());
        edit.apply(&[set(original[0], Column::Tc, value)]).unwrap();
        assert_eq!(ids(edit.document()), original);
        assert_eq!(
            edit.document()
                .row(original[0])
                .unwrap()
                .cell(Column::Tc)
                .unwrap()
                .decoded(),
            Ok(value)
        );
        assert_eq!(
            edit.document().source(),
            format!("{HEADER}\n\"{value}\",1,Fake,,0,keep\r\n2,1,Fake,,0,tail")
        );
        edit.undo().unwrap();
        edit.apply(&[Edit::InsertRow {
            at: RowPosition::Before(original[0]),
            values: [value, "3", "Fake", "", "0", "new"].map(str::to_owned),
            separator: LineEnding::Lf,
        }])
        .unwrap();
        let inserted = &edit.document().rows()[0];
        assert!(!original.contains(&inserted.id));
        assert_eq!(inserted.cell(Column::Tc).unwrap().decoded(), Ok(value));
        assert_eq!(ids(edit.document())[1..], original);
        assert_eq!(
            edit.document().source(),
            format!("{HEADER}\n\"{value}\",3,Fake,,0,new\n1,1,Fake,,0,keep\r\n2,1,Fake,,0,tail")
        );
    }
}

#[test]
fn raw_deletion_across_a_whole_row_and_next_prefix_keeps_the_survivor_id() {
    // T006 16; interface 6.4(3): a fully deleted row must not donate its ID to the survivor.
    let mut edit = editor("1,1,Fake,,0,a\n22,1,Fake,,0,b\n");
    let before = edit.snapshot();
    let original = ids(&before);
    edit.apply(&[raw(
        Span {
            start: before.rows()[0].span.start,
            end: before.rows()[1].span.start + 1,
        },
        "",
    )])
    .unwrap();
    assert_eq!(
        edit.document().source(),
        format!("{HEADER}\n2,1,Fake,,0,b\n")
    );
    assert_eq!(ids(edit.document()), vec![original[1]]);
    assert!(edit.document().row(original[0]).is_none());
    edit.undo().unwrap();
    assert_eq!(edit.document().serialize(), before.serialize());
    assert_eq!(ids(edit.document()), original);
    edit.redo().unwrap();
    assert_eq!(ids(edit.document()), vec![original[1]]);
}

#[test]
fn row_forms_reject_unresolved_sources_and_destinations_without_changing_history() {
    // HC-146; T006 5/17: physical offsets inside an open quote are not record boundaries.
    for tail in [
        "3,1,Fake,\"open\n",
        "3,1,Fake,\"open",
        "3,1,Fake,\"open\r\n4,1,Fake,,0,looks like data\n# comment\n\n\"closed\"\n",
    ] {
        let mut edit = editor(&format!("1,1,Fake,,0,a\n2,1,Fake,,0,b\n{tail}"));
        let first = edit.document().rows()[0].id;
        // Keep both undo and redo populated, so a rejection must preserve both histories.
        edit.apply(&[set(first, Column::Description, "kept")])
            .unwrap();
        edit.apply(&[set(first, Column::Description, "redo")])
            .unwrap();
        edit.undo().unwrap();
        let before = edit.snapshot();
        let revision = edit.revision();
        let reason = if tail.ends_with('\n') {
            Uncertainty::QuotedLineBreak
        } else {
            Uncertainty::UnclosedCsvQuote
        };
        let mut rejected = Vec::new();
        for row in &before.rows()[2..] {
            let error = EditError::UnresolvedRowBoundary {
                row: row.id,
                reason,
            };
            for at in [
                RowPosition::Before(first),
                RowPosition::Before(row.id),
                RowPosition::After(first),
                RowPosition::After(row.id),
                RowPosition::End,
            ] {
                rejected.push((
                    Edit::MoveRow {
                        row: row.id,
                        at,
                        separator: LineEnding::Lf,
                    },
                    error.clone(),
                ));
                rejected.push((
                    Edit::DuplicateRow {
                        row: row.id,
                        at,
                        separator: LineEnding::Lf,
                    },
                    error.clone(),
                ));
            }
            rejected.push((Edit::DeleteRow { row: row.id }, error));
        }
        let destinations = before.rows()[2..]
            .iter()
            .flat_map(|r| {
                [
                    (RowPosition::Before(r.id), r.id),
                    (RowPosition::After(r.id), r.id),
                ]
            })
            .chain([(RowPosition::End, before.rows().last().unwrap().id)]);
        for (at, row) in destinations {
            let error = EditError::UnresolvedRowBoundary { row, reason };
            rejected.push((
                Edit::InsertRow {
                    at,
                    values: ["5", "1", "Fake", "k=1", "0", "inserted"].map(str::to_owned),
                    separator: LineEnding::Lf,
                },
                error.clone(),
            ));
            rejected.push((
                Edit::DuplicateRow {
                    row: first,
                    at,
                    separator: LineEnding::Lf,
                },
                error.clone(),
            ));
            rejected.push((
                Edit::MoveRow {
                    row: first,
                    at,
                    separator: LineEnding::Lf,
                },
                error,
            ));
        }
        for (command, error) in rejected {
            assert_eq!(
                edit.apply(std::slice::from_ref(&command)),
                Err(error.clone())
            );
            // Even a preceding successful insertion/ID allocation in the batch is rolled back.
            assert_eq!(
                edit.apply(&[
                    Edit::DuplicateRow {
                        row: first,
                        at: RowPosition::Before(first),
                        separator: LineEnding::Lf
                    },
                    command,
                ]),
                Err(error)
            );
            assert!(std::sync::Arc::ptr_eq(&before, &edit.snapshot()));
            assert_eq!(edit.revision(), revision);
            assert!(edit.can_undo());
            assert!(edit.can_redo());
        }
        edit.redo().unwrap();
        assert_eq!(
            edit.document()
                .row(first)
                .unwrap()
                .cell(Column::Description)
                .unwrap()
                .decoded(),
            Ok("redo")
        );
        edit.undo().unwrap();
        assert_eq!(edit.document().serialize(), before.serialize());
        assert_eq!(ids(edit.document()), ids(&before));
        // Raw editing is still allowed across the entire uncertain region, and repairs its cells.
        edit.apply(&[raw(
            Span {
                start: before.rows()[2].span.start,
                end: before.source().len(),
            },
            "3,1,Fake,,0,repaired\n",
        )])
        .unwrap();
        assert_eq!(
            edit.document().rows()[2]
                .cell(Column::Description)
                .unwrap()
                .decoded(),
            Ok("repaired")
        );
    }
}

#[test]
fn established_rows_before_an_open_quote_can_still_be_reordered() {
    // HC-146 / T006 17: uncertainty in the tail must not disable established earlier boundaries.
    let mut edit = editor("1,1,Fake,,0,a\n2,1,Fake,,0,b\n3,1,Fake,\"open\n");
    let original = ids(edit.document());
    edit.apply(&[Edit::MoveRow {
        row: original[1],
        at: RowPosition::Before(original[0]),
        separator: LineEnding::Lf,
    }])
    .unwrap();
    assert_eq!(
        ids(edit.document()),
        vec![original[1], original[0], original[2]]
    );
    assert_eq!(
        edit.document().source(),
        format!("{HEADER}\n2,1,Fake,,0,b\n1,1,Fake,,0,a\n3,1,Fake,\"open\n")
    );
}

#[test]
fn row_forms_reject_unknown_destination_and_invalid_notation_atomically() {
    // T006 6/14/17; HC-146: an apparent comment in an open quote is not an established record.
    let mut edit = editor("1,1,Fake,\"open\n# possible continuation\n");
    let before = edit.snapshot();
    let first = before.rows()[0].id;
    let continuation = before.rows()[1].id;
    for command in [
        Edit::MoveRow {
            row: continuation,
            at: RowPosition::Before(first),
            separator: LineEnding::Lf,
        },
        Edit::DuplicateRow {
            row: continuation,
            at: RowPosition::Before(first),
            separator: LineEnding::Lf,
        },
    ] {
        assert_eq!(
            edit.apply(&[command]),
            Err(EditError::UnresolvedRowBoundary {
                row: continuation,
                reason: Uncertainty::QuotedLineBreak,
            })
        );
        assert!(edit.document().same_content(&before));
        assert_eq!(ids(edit.document()), ids(&before));
        assert!(!edit.can_undo());
    }
    let mut edit = editor("1,1,Fake,,0,last");
    let before = edit.snapshot();
    let values = ["2", "3", "Fake", "k=0", "", "new"].map(str::to_owned);
    assert_eq!(
        edit.apply(&[Edit::InsertRow {
            at: RowPosition::End,
            values: values.clone(),
            separator: LineEnding::None
        }]),
        Err(EditError::InvalidSeparator(LineEnding::None))
    );
    let mut bad = values.clone();
    bad[3] = "k='undefined'".into();
    assert_eq!(
        edit.apply(&[Edit::InsertRow {
            at: RowPosition::End,
            values: bad,
            separator: LineEnding::Lf
        }]),
        Err(EditError::Notation(Uncertainty::SingleQuotedParams))
    );
    let mut unknown = Editor::new(Document::from_text("TC#,Extra\n1,fake"));
    assert_eq!(
        unknown.apply(&[Edit::InsertRow {
            at: RowPosition::End,
            values,
            separator: LineEnding::Lf
        }]),
        Err(EditError::UnavailableHeader)
    );
    assert!(edit.document().same_content(&before));
}

#[test]
fn broken_rows_and_unknown_headers_accept_raw_repairs_without_guessing_columns() {
    // T006 17; document 02 §5 L88, interfaces 4.1 parser never rejects UTF-8.
    for body in [
        "1,1,Fake",
        "1,1,Fake,\"open\n# possible continuation\n2,1,Fake,,0,tail",
    ] {
        let mut edit = editor(body);
        let id = edit.document().rows()[0].id;
        assert!(matches!(
            edit.apply(&[set(id, Column::Description, "x")]),
            Err(EditError::UnavailableColumn { .. })
        ));
        let start = edit.document().rows()[0].span.start;
        edit.apply(&[raw(
            Span {
                start,
                end: edit.document().source().len(),
            },
            "1,1,UnknownCommand,key=0,0,repaired",
        )])
        .unwrap();
        assert!(edit.document().row(id).is_some());
        assert_eq!(edit.document().test_cases()[0].slots[0].rows, vec![id]);
        edit.apply(&[set(id, Column::Description, "form works")])
            .unwrap();
    }
    let mut edit = Editor::new(Document::from_text(
        "TC#,Sequence,Extra,Params,WindowTime,Description\n1,1,Fake,,0,x",
    ));
    let id = edit.document().rows()[0].id;
    assert!(matches!(
        edit.apply(&[set(id, Column::Description, "x")]),
        Err(EditError::UnavailableColumn { .. })
    ));
    let header = edit.document().header().unwrap().span;
    edit.apply(&[raw(header, HEADER)]).unwrap();
    assert!(edit.document().row(id).is_some());
    edit.apply(&[set(id, Column::Description, "fixed")])
        .unwrap();
    // Raw input with unknown quotation spelling is accepted verbatim.
    let end = edit.document().source().len();
    edit.apply(&[raw(Span { start: end, end }, "\n\"broken\n'unknown'")])
        .unwrap();
    assert!(edit.document().source().ends_with("\n\"broken\n'unknown'"));
}
