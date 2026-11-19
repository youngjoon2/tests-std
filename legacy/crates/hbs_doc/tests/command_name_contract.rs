// Fixed, small inputs exercise public lookup/read/diff contracts.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use hbs_doc::*;

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";
const PADDED: &[(&str, &str)] = &[
    ("Fake ", "Fake "),
    ("\"Fake \"", "Fake "),
    (" Fake", " Fake"),
    ("\tFake", "\tFake"),
    ("Fake\t", "Fake\t"),
    ("\u{a0}Fake", "\u{a0}Fake"),
    ("Fake\u{a0}", "Fake\u{a0}"),
    ("\u{3000}Fake", "\u{3000}Fake"),
    ("Fake\u{3000}", "Fake\u{3000}"),
    ("Other ", "Other "),
    (" ", " "),
];

fn reference(command: Option<&str>) -> ExternalReference<'_> {
    ExternalReference {
        tc: "1",
        sequence: "1",
        command,
    }
}

fn slot() -> SlotKey {
    SlotKey { tc: 1, sequence: 1 }
}

fn whitespace() -> LookupUncertainty {
    LookupUncertainty::Unresolved(Uncertainty::SurroundingWhitespace)
}

#[test]
fn padded_commands_block_complete_exact_and_slot_only_without_becoming_candidates() {
    // Document 02 §1 L18, §5 L84 / HC-028/191: do not assume trim or literal inequality.
    for &(encoded, _) in PADDED {
        for prefix in ["", "1,1,Fake,,0,known\n"] {
            let doc = Document::from_text(&format!("{HEADER}{prefix}1,1,{encoded},,0,padded\n"));
            let row = doc.rows().last().unwrap();
            let observed = if prefix.is_empty() {
                RowLookup::SlotOnly {
                    slot: slot(),
                    rows: vec![row.id],
                }
            } else {
                RowLookup::Exact {
                    slot: slot(),
                    row: doc.rows()[0].id,
                }
            };
            assert_eq!(
                doc.lookup(reference(Some("Fake"))),
                Err(LookupError::Incomplete {
                    observed,
                    unresolved: vec![UnresolvedLookupRow {
                        row: row.id,
                        line: if prefix.is_empty() { 2 } else { 3 },
                        problems: vec![LookupProblem {
                            column: Column::Command,
                            reason: whitespace(),
                        }],
                    }],
                }),
                "{encoded:?} with prefix {prefix:?}"
            );
        }
    }
}

#[test]
fn padded_commands_do_not_block_progress_or_other_slots() {
    // HC-149/191, interface 9.3 rules 1/3: only required, relevant identities constrain lookup.
    for &(encoded, _) in PADDED {
        let doc = Document::from_text(&format!("{HEADER}1,1,{encoded},,0,padded\n"));
        assert_eq!(
            doc.lookup(reference(None)),
            Ok(RowLookup::SlotOnly {
                slot: slot(),
                rows: vec![doc.rows()[0].id],
            })
        );
        for (tc, sequence) in [("2", "1"), ("1", "2"), ("2", "-"), ("-", "2")] {
            let doc = Document::from_text(&format!(
                "{HEADER}1,1,Fake,,0,known\n{tc},{sequence},{encoded},,0,other-slot\n"
            ));
            assert_eq!(
                doc.lookup(reference(Some("Fake"))),
                Ok(RowLookup::Exact {
                    slot: slot(),
                    row: doc.rows()[0].id,
                })
            );
            assert_eq!(
                doc.lookup(reference(Some("Other"))),
                Ok(RowLookup::SlotOnly {
                    slot: slot(),
                    rows: vec![doc.rows()[0].id],
                })
            );
        }
    }
}

#[test]
fn command_references_share_numeric_surrounding_whitespace_rules() {
    // HC-149/191: document and reference names reject exactly the numeric reader's whitespace.
    let doc = Document::from_text(HEADER);
    for &(encoded, decoded) in PADDED {
        assert_eq!(
            doc.lookup(reference(Some(decoded))),
            Err(LookupError::UnresolvedReference {
                problems: vec![LookupProblem {
                    column: Column::Command,
                    reason: whitespace(),
                }],
            }),
            "{encoded:?}"
        );
    }
    for ch in [
        ' ', '\t', '\n', '\r', '\u{b}', '\u{c}', '\u{85}', '\u{a0}', '\u{1680}', '\u{2000}',
        '\u{2001}', '\u{2002}', '\u{2003}', '\u{2004}', '\u{2005}', '\u{2006}', '\u{2007}',
        '\u{2008}', '\u{2009}', '\u{200a}', '\u{2028}', '\u{2029}', '\u{202f}', '\u{205f}',
        '\u{3000}',
    ] {
        for value in [format!("{ch}1"), format!("1{ch}")] {
            for column in [Column::Tc, Column::Sequence, Column::Command] {
                let mut request = reference(Some("Fake"));
                match column {
                    Column::Tc => request.tc = &value,
                    Column::Sequence => request.sequence = &value,
                    Column::Command => request.command = Some(&value),
                    _ => unreachable!(),
                }
                assert_eq!(
                    doc.lookup(request),
                    Err(LookupError::UnresolvedReference {
                        problems: vec![LookupProblem {
                            column,
                            reason: whitespace()
                        }],
                    }),
                    "{column:?} {value:?}"
                );
            }
        }
    }
}

#[test]
fn shared_row_reader_and_lookup_agree_on_names_and_distinct_reasons() {
    // HC-146/148/191: the public reader adds identity policy without changing raw cell readings.
    let doc = Document::parse(fixtures::COMMAND_NAMES.bytes).unwrap();
    let expected = [
        Ok("Fake"),
        Err(whitespace()),
        Err(LookupUncertainty::Empty),
        Err(LookupUncertainty::Unresolved(Uncertainty::DashIdentity)),
        Ok("Fake Cmd"),
        Err(LookupUncertainty::Unavailable),
    ];
    assert_eq!(doc.rows().len(), expected.len());
    assert!(ROW_LOOKUP_ASSUMPTIONS.contains(&"HC-191"));
    for (row, expected) in doc.rows().iter().zip(expected) {
        assert_eq!(row.command_name(), expected);
        let query = expected.unwrap_or("Fake");
        let Err(LookupError::Incomplete {
            observed,
            unresolved,
        }) = doc.lookup(reference(Some(query)))
        else {
            panic!("fixture has unreadable identities")
        };
        let problem = unresolved
            .iter()
            .find(|item| item.row == row.id)
            .and_then(|item| {
                item.problems
                    .iter()
                    .find(|problem| problem.column == Column::Command)
            });
        match expected {
            Ok(_) => {
                assert_eq!(problem, None);
                assert_eq!(
                    observed,
                    RowLookup::Exact {
                        slot: slot(),
                        row: row.id
                    }
                );
            }
            Err(reason) => assert_eq!(
                problem,
                Some(&LookupProblem {
                    column: Column::Command,
                    reason
                })
            ),
        }
    }
}

#[test]
fn unreadable_slot_and_unrelated_padded_name_cannot_prove_absence() {
    // HC-149/191, interface 9.3 rule 2: an unreadable slot blocks even observed NotFound.
    let doc = Document::from_text(&format!("{HEADER}-,1, Other ,,0,unknown-slot\n"));
    assert_eq!(
        doc.lookup(reference(Some("Fake"))),
        Err(LookupError::Incomplete {
            observed: RowLookup::NotFound,
            unresolved: vec![UnresolvedLookupRow {
                row: doc.rows()[0].id,
                line: 2,
                problems: vec![
                    LookupProblem {
                        column: Column::Tc,
                        reason: LookupUncertainty::Unresolved(Uncertainty::DashIdentity)
                    },
                    LookupProblem {
                        column: Column::Command,
                        reason: whitespace()
                    },
                ],
            }],
        })
    );
}

#[test]
fn command_reading_keeps_cell_values_diagnostics_and_byte_diff_apply_unchanged() {
    // Document 02 §5 L82 / HC-146/191: identity uncertainty does not rewrite cells or diagnostics.
    for &(encoded, decoded) in PADDED {
        let base_line = format!("1,1,{encoded},,0,padded\n");
        let base_source = format!("{HEADER}{base_line}");
        let target_line = "1,1,Fake,,0,padded\n";
        let target_source = format!("{HEADER}{target_line}");
        let doc = Document::from_text(&base_source);
        let row = &doc.rows()[0];
        let cell = row.cell(Column::Command).unwrap();
        assert_eq!(cell.decoded(), Ok(decoded));
        assert_eq!(cell.input(), Input::Value(decoded));
        assert_eq!(doc.text(cell.span()), Some(encoded));
        assert!(doc.diagnostics().is_empty());
        assert_eq!(row.command_name(), Err(whitespace()));
        assert!(doc.lookup(reference(Some("Fake"))).is_err());
        assert_eq!(doc.serialize(), base_source.as_bytes());
        assert_eq!(cell.input(), Input::Value(decoded));
        assert!(doc.diagnostics().is_empty());
        let diff = doc.diff(&Document::from_text(&target_source));
        assert_eq!(diff.changes().len(), 1);
        assert_eq!(diff.changes()[0].kind, ChangeKind::Modify);
        assert_eq!(diff.changes()[0].base.physical_lines, 2..3);
        assert_eq!(diff.changes()[0].target.physical_lines, 2..3);
        assert_eq!(diff.base_text(0), Some(base_line.as_str()));
        assert_eq!(diff.target_text(0), Some(target_line));
        let mut editor = Editor::new(doc);
        editor.apply_diff(&diff, &[0]).unwrap();
        assert_eq!(editor.document().source(), target_source);
        editor.undo().unwrap();
        assert_eq!(editor.document().source(), base_source);
        assert!(editor.document().diagnostics().is_empty());
    }
}
