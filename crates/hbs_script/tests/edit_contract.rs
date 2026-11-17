#![allow(clippy::unwrap_used, clippy::expect_used)]
mod support;
use hbs_script::*;
use support::*;

const SOURCE: &str = fixtures::EDIT_HISTORY;

fn set(line: LineId, field: Field, value: &str) -> Edit {
    Edit::SetField {
        line,
        field,
        value: value.into(),
    }
}
fn comment(text: &str, at: LinePosition, separator: LineEnding) -> Edit {
    Edit::InsertLine {
        at,
        value: NewLine::Comment { text: text.into() },
        separator,
    }
}

#[test]
fn batch_history_restores_exact_bytes_ids_and_new_revisions() {
    // T081 decision 6; hbs_doc interface 6.1/6.3/6.4. Explicit BOM/mixed/EOF.
    let mut editor = Editor::new(Document::from_text(SOURCE));
    let saved = editor.snapshot();
    let original_ids = ids(&saved);
    assert_eq!(editor.revision().to_string(), "r0");
    assert!(saved.has_bom());
    assert_eq!(
        saved
            .lines()
            .iter()
            .map(|line| line.ending)
            .collect::<Vec<_>>(),
        [
            LineEnding::CrLf,
            LineEnding::Lf,
            LineEnding::Cr,
            LineEnding::Lf,
            LineEnding::None
        ]
    );
    let result = editor
        .apply(&[
            set(original_ids[0], Field::Number, "2"),
            set(original_ids[2], Field::Description, "next"),
        ])
        .unwrap();
    assert!(result.changed);
    assert!(result.reparented.is_empty());
    assert_eq!(result.revision.to_string(), "r1");
    assert_eq!(ids(editor.document()), original_ids);
    assert_eq!(
        editor.document().source(),
        "\u{feff}tc 2\r\n  slot 1  window \"300\"\n    \"Fake\"  @\"100\"  \"p=0\"   | next\r# keep\n    Fake"
    );
    let edited = editor.snapshot();
    assert_eq!(editor.undo().unwrap().revision.to_string(), "r2");
    assert_eq!(editor.document().serialize(), SOURCE.as_bytes());
    assert_eq!(ids(editor.document()), original_ids);
    assert!(!editor.can_undo());
    assert!(editor.can_redo());
    assert_eq!(editor.redo().unwrap().revision.to_string(), "r3");
    assert!(editor.document().same_content(&edited));
    assert_eq!(ids(editor.document()), ids(&edited));
    assert!(saved.same_content(&Document::from_text(SOURCE)));
    assert_eq!(result.revision.to_string(), "r1");
}

#[test]
fn same_values_and_net_neutral_batches_preserve_quotes_revision_and_redo() {
    let mut editor = Editor::new(Document::from_text(SOURCE));
    let original_ids = ids(editor.document());
    editor
        .apply(&[set(original_ids[0], Field::Number, "2")])
        .unwrap();
    editor.undo().unwrap();
    let revision = editor.revision();
    let outcome = editor
        .apply(&[
            set(original_ids[0], Field::Number, "1"),
            set(original_ids[2], Field::Command, "Fake"),
            set(original_ids[2], Field::Params, "p=0"),
            set(original_ids[2], Field::Description, " note "),
            Edit::SetWindow {
                line: original_ids[1],
                value: Some("300".into()),
            },
            Edit::SetWindow {
                line: original_ids[2],
                value: Some("100".into()),
            },
            set(original_ids[4], Field::Command, "Changed"),
            set(original_ids[4], Field::Command, "Fake"),
        ])
        .unwrap();
    assert!(!outcome.changed);
    assert_eq!(editor.revision(), revision);
    assert_eq!(editor.document().source(), SOURCE);
    assert_eq!(ids(editor.document()), original_ids);
    assert!(editor.can_redo());
    assert!(!editor.apply(&[]).unwrap().changed);
    assert!(!editor.undo().unwrap().changed);
    assert_eq!(editor.revision(), revision);
}

#[test]
fn rejection_rolls_back_source_ids_allocation_history_and_revision() {
    let mut editor = Editor::new(Document::from_text(SOURCE));
    let original_ids = ids(editor.document());
    editor
        .apply(&[comment("# first", LinePosition::End, LineEnding::Lf)])
        .unwrap();
    let abandoned = editor.document().line_id(6).unwrap();
    editor.undo().unwrap();
    let before = editor.snapshot();
    let revision = editor.revision();
    let failed = editor.apply(&[
        comment("# rolled back", LinePosition::End, LineEnding::Lf),
        set(original_ids[2], Field::Command, ""),
    ]);
    assert_eq!(failed, Err(EditError::EmptyCommand));
    assert!(before.same_content(editor.document()));
    assert_eq!(ids(editor.document()), ids(&before));
    assert_eq!(editor.revision(), revision);
    assert!(editor.can_redo());
    assert!(!editor.can_undo());
    editor.redo().unwrap();
    assert_eq!(editor.document().line_id(6), Some(abandoned));
    editor.undo().unwrap();
    editor
        .apply(&[comment("# new", LinePosition::End, LineEnding::Lf)])
        .unwrap();
    let allocated = editor.document().line_id(6).unwrap();
    assert_ne!(allocated, abandoned);
    // A failed transaction must not consume IDs: use another Editor from the
    // same original document and perform the same successful history only.
    let mut control = Editor::new(Document::from_text(SOURCE));
    control
        .apply(&[comment("# first", LinePosition::End, LineEnding::Lf)])
        .unwrap();
    control.undo().unwrap();
    control.redo().unwrap();
    control.undo().unwrap();
    control
        .apply(&[comment("# new", LinePosition::End, LineEnding::Lf)])
        .unwrap();
    assert_eq!(ids(editor.document()), ids(control.document()));
    assert!(!editor.can_redo());
}

#[test]
fn values_are_decoded_without_changing_surrounding_bytes() {
    // Interface 2.2; T081 acceptance 15. Each edit starts from original quoting.
    for (field, value) in [
        (Field::Command, "#Fake"),
        (Field::Command, "\tFake"),
        (Field::Command, " cmd | "),
        (Field::Command, "\"x\\y"),
        (Field::Params, "@first"),
        (Field::Params, " a|b\\\" "),
        (Field::Description, "\"start\\end"),
        (Field::Description, " 한글😀 | "),
    ] {
        let mut editor = Editor::new(Document::from_text(SOURCE));
        let old = editor.snapshot();
        let id = old.line_id(3).unwrap();
        editor.apply(&[set(id, field, value)]).unwrap();
        let line = editor.document().line(id).unwrap();
        let LineKind::Row {
            command,
            params,
            description,
            window,
            ..
        } = &line.kind
        else {
            panic!("row lost")
        };
        assert_eq!(
            command,
            if field == Field::Command {
                value
            } else {
                "Fake"
            }
        );
        assert_eq!(params, if field == Field::Params { value } else { "p=0" });
        assert_eq!(
            description,
            if field == Field::Description {
                value
            } else {
                " note "
            }
        );
        assert_eq!(window.as_deref(), Some("100"));
        assert_eq!(
            &editor.document().source()[..line.full.start],
            &SOURCE[..old.lines()[2].full.start]
        );
        assert_eq!(
            &editor.document().source()[line.full.end..],
            &SOURCE[old.lines()[2].full.end..]
        );
        assert_eq!(line.ending, LineEnding::Cr);
        assert_eq!(ids(editor.document()), ids(&old));
        editor.undo().unwrap();
        assert_eq!(editor.document().source(), SOURCE);
    }
}

#[test]
fn omitted_fields_can_be_inserted_at_tight_delimiters() {
    for row in [
        "    Fake",
        "    Fake|note",
        "    Fake @0|note",
        "    Fake \"\"|note",
    ] {
        let mut editor = Editor::new(Document::from_text(&format!("tc 1\n  slot 1\n{row}\n")));
        let id = editor.document().line_id(3).unwrap();
        editor
            .apply(&[
                set(id, Field::Params, "@p|x"),
                set(id, Field::Description, " new "),
            ])
            .unwrap();
        let LineKind::Row {
            command,
            params,
            description,
            ..
        } = &editor.document().line(id).unwrap().kind
        else {
            panic!("row lost")
        };
        assert_eq!(
            (command.as_str(), params.as_str(), description.as_str()),
            ("Fake", "@p|x", " new ")
        );
        assert!(editor.document().generate().is_ok());
    }
}

#[test]
fn window_presence_empty_and_removal_follow_generated_precedence() {
    // Interface 3.4: row @ > slot window > empty. Empty is not zero.
    let mut editor = Editor::new(Document::from_text("tc 1\n  slot 1\n    Fake\n"));
    let slot = editor.document().line_id(2).unwrap();
    let row = editor.document().line_id(3).unwrap();
    for (line, value, expected) in [
        (slot, Some("300"), "300"),
        (row, Some(""), ""),
        (slot, Some("400"), ""),
        (row, Some("0"), "0"),
        (row, None, "400"),
        (slot, None, ""),
    ] {
        editor
            .apply(&[Edit::SetWindow {
                line,
                value: value.map(str::to_owned),
            }])
            .unwrap();
        assert_eq!(
            cells(&editor.document().generate().unwrap().bytes)[0][4],
            expected
        );
        assert_eq!(editor.document().line_id(2), Some(slot));
        assert_eq!(editor.document().line_id(3), Some(row));
    }
    editor
        .apply(&[
            set(slot, Field::Number, " 01| "),
            set(editor.document().line_id(1).unwrap(), Field::Number, ""),
        ])
        .unwrap();
    let values = cells(&editor.document().generate().unwrap().bytes);
    assert_eq!(values[0][0], "");
    assert_eq!(values[0][1], " 01| ");
}

#[test]
fn invalid_values_missing_ids_and_invalid_ranges_are_typed_rejections() {
    let mut editor = Editor::new(Document::from_text(SOURCE));
    let original = editor.snapshot();
    let row = original.line_id(3).unwrap();
    let tc = original.line_id(1).unwrap();
    for field in [Field::Command, Field::Params, Field::Description] {
        for value in ["x\ny", "x\ry"] {
            assert_eq!(
                editor.apply(&[set(row, field, value)]),
                Err(EditError::CellLineBreak)
            );
        }
    }
    assert_eq!(
        editor.apply(&[Edit::SetWindow {
            line: row,
            value: Some("\n".into())
        }]),
        Err(EditError::CellLineBreak)
    );
    assert_eq!(
        editor.apply(&[Edit::SetWindow {
            line: tc,
            value: None
        }]),
        Err(EditError::UnavailableWindow(tc))
    );
    assert_eq!(
        editor.apply(&[set(row, Field::Number, "1")]),
        Err(EditError::UnavailableField {
            line: row,
            field: Field::Number
        })
    );
    for range in [
        1..2,
        SOURCE.len() + 1..SOURCE.len() + 1,
        RangeForTest::reversed(),
    ] {
        assert_eq!(
            editor.apply(&[Edit::Replace {
                range: range.clone(),
                text: String::new()
            }]),
            Err(EditError::InvalidRange(range))
        );
    }
    assert_eq!(editor.revision().to_string(), "r0");
    assert!(editor.document().same_content(&original));
    editor.apply(&[Edit::DeleteLine { line: row }]).unwrap();
    assert_eq!(
        editor.apply(&[set(row, Field::Command, "X")]),
        Err(EditError::MissingLine(row))
    );
    assert_eq!(
        editor.apply(&[comment("# x", LinePosition::After(row), LineEnding::Lf)]),
        Err(EditError::MissingLine(row))
    );
}
struct RangeForTest;
impl RangeForTest {
    fn reversed() -> std::ops::Range<usize> {
        let end = 0;
        3..end
    }
}

#[test]
fn inserting_each_kind_uses_its_indent_and_explicit_separator() {
    let mut editor = Editor::new(Document::from_text("\u{feff}"));
    let values = [
        NewLine::Tc { number: "1".into() },
        NewLine::Slot {
            number: "1".into(),
            window: Some("300".into()),
        },
        NewLine::Row {
            command: "Fake".into(),
            params: "p=0".into(),
            window: None,
            description: "note".into(),
        },
        NewLine::Comment {
            text: "# keep".into(),
        },
        NewLine::Blank,
        NewLine::Raw {
            csv: "broken\r".into(),
        },
    ];
    for value in values {
        editor
            .apply(&[Edit::InsertLine {
                at: LinePosition::End,
                value,
                separator: LineEnding::CrLf,
            }])
            .unwrap();
    }
    assert_eq!(
        editor.document().source(),
        "\u{feff}tc 1\r\n  slot 1 window 300\r\n    Fake p=0 | note\r\n# keep\r\n\r\nraw \"broken\\r\"\r\n"
    );
    assert!(
        editor
            .document()
            .lines()
            .iter()
            .all(|line| line.ending == LineEnding::CrLf)
    );
    assert_eq!(ids(editor.document()).len(), 6);
    for separator in [LineEnding::None, LineEnding::Cr] {
        let before = editor.snapshot();
        assert_eq!(
            editor.apply(&[comment("# x", LinePosition::End, separator)]),
            Err(EditError::InvalidSeparator(separator))
        );
        assert_eq!(
            editor.apply(&[Edit::MoveLine {
                line: before.line_id(1).unwrap(),
                at: LinePosition::End,
                separator
            }]),
            Err(EditError::InvalidSeparator(separator))
        );
        assert!(editor.document().same_content(&before));
    }
}

#[test]
fn structural_edits_work_on_invalid_lines_without_silent_repair() {
    let mut editor = Editor::new(Document::from_text("invalid\n    orphan\n"));
    let old = ids(editor.document());
    editor
        .apply(&[Edit::MoveLine {
            line: old[1],
            at: LinePosition::Before(old[0]),
            separator: LineEnding::Lf,
        }])
        .unwrap();
    assert_eq!(ids(editor.document()), [old[1], old[0]]);
    assert_eq!(editor.document().source(), "    orphan\ninvalid\n");
    assert!(editor.document().generate().is_err());
    let id = old[0];
    let range = editor.document().line(id).unwrap().content.clone();
    editor
        .apply(&[Edit::Replace {
            range,
            text: "tc 1".into(),
        }])
        .unwrap();
    assert!(matches!(
        editor.document().line(id).unwrap().kind,
        LineKind::Tc { .. }
    ));
}

#[test]
fn moving_identical_lines_is_a_real_identity_change() {
    let mut editor = Editor::new(Document::from_text("# same\n# same\n"));
    let original = editor.snapshot();
    let old = ids(&original);
    assert!(
        editor
            .apply(&[Edit::MoveLine {
                line: old[0],
                at: LinePosition::After(old[1]),
                separator: LineEnding::Lf
            }])
            .unwrap()
            .changed
    );
    assert!(editor.document().same_content(&original));
    assert_eq!(ids(editor.document()), [old[1], old[0]]);
    assert_eq!(editor.revision().to_string(), "r1");
    editor.undo().unwrap();
    assert_eq!(ids(editor.document()), old);
    editor.redo().unwrap();
    assert_eq!(ids(editor.document()), [old[1], old[0]]);
}

#[test]
fn before_after_and_end_moves_and_duplicates_preserve_terminators_and_ids() {
    // hbs_doc interface 6.2 policy adapted to ALL source lines; hand-assembled
    // physical line oracle. Includes original CR, CRLF, LF and EOF without EOL.
    let chunks = ["# same\r\n", "# same\n", "# cr\r", "# last"];
    let source = format!("\u{feff}{}", chunks.concat());
    for moving in [false, true] {
        for from in 0..chunks.len() {
            for boundary in 0..=chunks.len() {
                for separator in [LineEnding::Lf, LineEnding::CrLf] {
                    let mut editor = Editor::new(Document::from_text(&source));
                    let old = ids(editor.document());
                    let at = if boundary == chunks.len() {
                        LinePosition::End
                    } else if boundary % 2 == 0 {
                        LinePosition::Before(old[boundary])
                    } else {
                        LinePosition::After(old[boundary - 1])
                    };
                    let edit = if moving {
                        Edit::MoveLine {
                            line: old[from],
                            at,
                            separator,
                        }
                    } else {
                        Edit::DuplicateLine {
                            line: old[from],
                            at,
                            separator,
                        }
                    };
                    editor.apply(&[edit]).unwrap();
                    let mut order: Vec<_> = (0..chunks.len()).collect();
                    if moving && boundary != from && boundary != from + 1 {
                        order.remove(from);
                        order.insert(
                            if boundary > from {
                                boundary - 1
                            } else {
                                boundary
                            },
                            from,
                        );
                    } else if !moving {
                        order.insert(boundary, from);
                    }
                    let mut expected = String::from("\u{feff}");
                    for (index, chunk) in order.iter().enumerate() {
                        expected.push_str(chunks[*chunk]);
                        if !chunks[*chunk].ends_with(['\r', '\n']) && index + 1 < order.len() {
                            expected.push_str(if separator == LineEnding::Lf {
                                "\n"
                            } else {
                                "\r\n"
                            });
                        }
                    }
                    assert_eq!(
                        editor.document().source(),
                        expected,
                        "move={moving}, from={from}, at={boundary}"
                    );
                    let new_ids = ids(editor.document());
                    if moving {
                        assert_eq!(new_ids, order.iter().map(|i| old[*i]).collect::<Vec<_>>());
                    } else {
                        assert!(!old.contains(&new_ids[boundary]));
                        let retained: Vec<_> = new_ids
                            .iter()
                            .copied()
                            .filter(|id| old.contains(id))
                            .collect();
                        assert_eq!(retained, old);
                    }
                    editor.undo().unwrap();
                    assert_eq!(editor.document().source(), source);
                    assert_eq!(ids(editor.document()), old);
                }
            }
        }
    }
}

#[test]
fn insert_after_unterminated_eof_adds_only_boundaries_and_undo_removes_them() {
    let mut editor = Editor::new(Document::from_text("\u{feff}# first\r\n# last"));
    let old = ids(editor.document());
    editor
        .apply(&[comment(
            "# new",
            LinePosition::After(old[1]),
            LineEnding::Lf,
        )])
        .unwrap();
    assert_eq!(
        editor.document().source(),
        "\u{feff}# first\r\n# last\n# new\n"
    );
    assert_eq!(editor.document().line_id(2), Some(old[1]));
    editor.undo().unwrap();
    assert_eq!(editor.document().source(), "\u{feff}# first\r\n# last");
    assert_eq!(ids(editor.document()), old);
    editor.apply(&[Edit::DeleteLine { line: old[1] }]).unwrap();
    editor
        .apply(&[comment("# last", LinePosition::End, LineEnding::Lf)])
        .unwrap();
    assert_ne!(editor.document().line_id(2), Some(old[1]));
}

#[test]
fn untouched_parent_changes_use_ids_not_shifted_line_numbers() {
    let mut editor = Editor::new(Document::from_text("tc 1\n  slot 1\n    A\n    B\n    C\n"));
    let old = ids(editor.document());
    let result = editor
        .apply(&[Edit::InsertLine {
            at: LinePosition::Before(old[3]),
            value: NewLine::Slot {
                number: "2".into(),
                window: None,
            },
            separator: LineEnding::Lf,
        }])
        .unwrap();
    assert_eq!(result.reparented, [old[3], old[4]]);
    let new_slot = editor.document().line_id(4).unwrap();
    assert_eq!(editor.document().line_number(old[3]), Some(5));
    assert_eq!(editor.undo().unwrap().reparented, [old[3], old[4]]);
    assert_eq!(editor.redo().unwrap().reparented, [old[3], old[4]]);
    assert_eq!(editor.document().line_id(4), Some(new_slot));
    assert!(
        editor
            .apply(&[comment(
                "# before",
                LinePosition::Before(old[0]),
                LineEnding::Lf
            )])
            .unwrap()
            .reparented
            .is_empty()
    );
    assert!(
        editor
            .apply(&[set(new_slot, Field::Number, "9")])
            .unwrap()
            .reparented
            .is_empty()
    );
    let changed = editor.apply(&[Edit::DeleteLine { line: old[1] }]).unwrap();
    assert_eq!(changed.reparented, [old[2]]);
    assert_eq!(
        editor.document().line(old[2]).unwrap().kind,
        LineKind::Invalid
    );
    assert!(editor.document().generate().is_err());
    assert_eq!(editor.undo().unwrap().reparented, [old[2]]);
}

#[test]
fn moved_or_edited_rows_are_not_reported_as_untouched_reparenting() {
    let mut editor = Editor::new(Document::from_text(
        "tc 1\n  slot 1\n    A\n  slot 2\n    B\n",
    ));
    let old = ids(editor.document());
    let result = editor
        .apply(&[Edit::MoveLine {
            line: old[2],
            at: LinePosition::End,
            separator: LineEnding::Lf,
        }])
        .unwrap();
    assert!(result.reparented.is_empty());
    assert!(editor.undo().unwrap().reparented.is_empty());
    let result = editor
        .apply(&[
            set(old[4], Field::Description, "changed"),
            Edit::DeleteLine { line: old[3] },
        ])
        .unwrap();
    assert!(result.reparented.is_empty());
}

#[test]
fn raw_split_merge_delete_and_bom_edits_have_defined_identity() {
    let mut editor = Editor::new(Document::from_text("\u{feff}abc\ndef\nlast"));
    let old = ids(editor.document());
    editor
        .apply(&[Edit::Replace {
            range: 4..4,
            text: "\n".into(),
        }])
        .unwrap();
    assert_eq!(editor.document().source(), "\u{feff}a\nbc\ndef\nlast");
    assert_eq!(editor.document().line_id(1), Some(old[0]));
    assert!(!old.contains(&editor.document().line_id(2).unwrap()));
    assert_eq!(editor.document().line_id(3), Some(old[1]));
    editor.undo().unwrap();
    editor
        .apply(&[Edit::Replace {
            range: 6..7,
            text: String::new(),
        }])
        .unwrap();
    assert_eq!(editor.document().source(), "\u{feff}abcdef\nlast");
    assert_eq!(ids(editor.document()), [old[0], old[2]]);
    editor.undo().unwrap();
    editor
        .apply(&[Edit::Replace {
            range: 3..8,
            text: String::new(),
        }])
        .unwrap();
    assert_eq!(editor.document().source(), "\u{feff}ef\nlast");
    assert_eq!(ids(editor.document()), [old[1], old[2]]);
    editor
        .apply(&[Edit::Replace {
            range: 0..3,
            text: String::new(),
        }])
        .unwrap();
    assert!(!editor.document().has_bom());
    assert_eq!(ids(editor.document()), [old[1], old[2]]);
}

#[test]
fn source_boundary_collisions_and_bad_new_line_values_are_explicit() {
    let mut editor = Editor::new(Document::from_text("# first\r# middle\n\n"));
    let old = ids(editor.document());
    assert_eq!(
        editor.apply(&[Edit::DeleteLine { line: old[1] }]),
        Err(EditError::BoundaryCollision)
    );
    assert_eq!(
        editor.apply(&[Edit::InsertLine {
            at: LinePosition::After(old[0]),
            value: NewLine::Blank,
            separator: LineEnding::Lf
        }]),
        Err(EditError::BoundaryCollision)
    );
    for (value, error) in [
        (
            NewLine::Comment {
                text: "no marker".into(),
            },
            EditError::InvalidComment,
        ),
        (
            NewLine::Raw { csv: String::new() },
            EditError::InvalidRaw(DiagnosticKind::EmptyRaw),
        ),
        (
            NewLine::Raw { csv: "a\nb".into() },
            EditError::InvalidRaw(DiagnosticKind::MultipleRawLines),
        ),
    ] {
        assert_eq!(
            editor.apply(&[Edit::InsertLine {
                at: LinePosition::End,
                value,
                separator: LineEnding::Lf
            }]),
            Err(error)
        );
    }
    assert_eq!(editor.revision().to_string(), "r0");
    assert_eq!(ids(editor.document()), old);
    let mut bom = Editor::new(Document::from_text("# first\n\u{feff}invalid\n"));
    assert_eq!(
        bom.apply(&[Edit::MoveLine {
            line: bom.document().line_id(2).unwrap(),
            at: LinePosition::Before(bom.document().line_id(1).unwrap()),
            separator: LineEnding::Lf
        }]),
        Err(EditError::BoundaryCollision)
    );
}
