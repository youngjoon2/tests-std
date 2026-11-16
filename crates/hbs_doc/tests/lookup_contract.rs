// Test assertions use known fixed document examples and explicit error cases.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use hbs_doc::*;

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";
fn reference<'a>(
    tc: &'a str,
    sequence: &'a str,
    command: Option<&'a str>,
) -> ExternalReference<'a> {
    ExternalReference {
        tc,
        sequence,
        command,
    }
}
fn slot() -> SlotKey {
    SlotKey { tc: 1, sequence: 1 }
}

#[test]
fn doc02_example_exact_command_and_progress_slot_only() {
    // Document 02 §1 L9-L11, 04 L80, 03 L85: two rows, progress describes their slot only.
    let doc = Document::parse(include_bytes!("../fixtures/doc02-csv.csv")).unwrap();
    let ids: Vec<_> = doc.rows().iter().map(|row| row.id).collect();
    assert_eq!(
        doc.lookup(reference("1", "1", Some("ExpectCanRx"))),
        Ok(RowLookup::Exact {
            slot: slot(),
            row: ids[1]
        })
    );
    assert_eq!(
        doc.lookup(reference("1", "1", None)),
        Ok(RowLookup::SlotOnly {
            slot: slot(),
            rows: ids.clone()
        })
    );
    // T012 manager decision criterion 11: existing slot + unknown name is SlotOnly.
    assert_eq!(
        doc.lookup(reference("1", "1", Some("FakeMissing"))),
        Ok(RowLookup::SlotOnly {
            slot: slot(),
            rows: ids
        })
    );
    assert_eq!(
        doc.lookup(reference("9", "1", Some("ExpectCanRx"))),
        Ok(RowLookup::NotFound)
    );
    assert_eq!(
        doc.lookup(reference("1", "9", None)),
        Ok(RowLookup::NotFound)
    );
}

#[test]
fn all_duplicate_candidates_even_separated_and_different_other_cells() {
    // Document 02 §5 L84, 05 §6; HC-028/149/175. Do not use Params/time/description/order.
    let doc = Document::from_text(&format!(
        "{HEADER}1,1,ExpectCanRx,key=one,0,first\n9,2,Fake,,0,gap\n# gap\n1,1,EXPECTCANRX,key=two,300,second\n1,1,Other,,0,other\n"
    ));
    assert_eq!(
        doc.lookup(reference("1", "1", Some("expectcanrx"))),
        Ok(RowLookup::Ambiguous {
            slot: slot(),
            candidates: vec![doc.rows()[0].id, doc.rows()[2].id]
        })
    );
    assert_eq!(
        doc.lookup(reference("1", "1", None)),
        Ok(RowLookup::SlotOnly {
            slot: slot(),
            rows: vec![doc.rows()[0].id, doc.rows()[2].id, doc.rows()[3].id]
        })
    );
}

#[test]
fn ascii_only_names_and_literal_aliases_without_normalization() {
    // HC-188 / T012 criterion 13; document 02 §1 L29: alias knowledge is outside hbs_doc.
    assert!(ROW_LOOKUP_ASSUMPTIONS.contains(&"HC-188"));
    let doc = Document::from_text(&format!(
        "{HEADER}1,1,WaitTime,,0,fake\n1,2,ÄFake,,0,fake\n1,3,é,,0,fake\n1,4,Wait,,0,fake\n"
    ));
    assert!(matches!(
        doc.lookup(reference("1", "1", Some("waittime"))),
        Ok(RowLookup::Exact { .. })
    ));
    assert!(matches!(
        doc.lookup(reference("1", "1", Some("Wait"))),
        Ok(RowLookup::SlotOnly { .. })
    ));
    assert!(matches!(
        doc.lookup(reference("1", "4", Some("WaitTime"))),
        Ok(RowLookup::SlotOnly { .. })
    ));
    assert!(matches!(
        doc.lookup(reference("1", "2", Some("ÄfAKE"))),
        Ok(RowLookup::Exact { .. })
    ));
    assert!(matches!(
        doc.lookup(reference("1", "2", Some("äfake"))),
        Ok(RowLookup::SlotOnly { .. })
    ));
    assert!(matches!(
        doc.lookup(reference("1", "3", Some("e\u{301}"))),
        Ok(RowLookup::SlotOnly { .. })
    ));
    // HC-191 / T018: a reference with surrounding whitespace is unreadable, not a nonmatch.
    assert_eq!(
        doc.lookup(reference("1", "1", Some(" WaitTime"))),
        Err(LookupError::UnresolvedReference {
            problems: vec![LookupProblem {
                column: Column::Command,
                reason: LookupUncertainty::Unresolved(Uncertainty::SurroundingWhitespace),
            }],
        })
    );
}

#[test]
fn reference_and_document_numbers_share_all_reading_rules() {
    // HC-149; identical decoded spelling on both sides must yield the same numeric state.
    for value in [
        "",
        "-",
        "0",
        "00",
        "01",
        "-1",
        "+1",
        " 1",
        "1 ",
        "1.0",
        "x",
        "１",
        "18446744073709551616",
    ] {
        for column in [Column::Tc, Column::Sequence] {
            let (tc, seq) = if column == Column::Tc {
                (value, "1")
            } else {
                ("1", value)
            };
            let doc = Document::from_text(&format!("{HEADER}{tc},{seq},Fake,,0,fake\n"));
            let input = if column == Column::Tc {
                &doc.rows()[0].tc.input
            } else {
                &doc.rows()[0].sequence.input
            };
            let Input::Unresolved(reason) = input else {
                panic!("expected unresolved {value:?}")
            };
            assert_eq!(
                doc.lookup(reference(tc, seq, None)),
                Err(LookupError::UnresolvedReference {
                    problems: vec![LookupProblem {
                        column,
                        reason: LookupUncertainty::Unresolved(*reason)
                    }]
                })
            );
        }
    }
    for value in ["1", "42", "18446744073709551615"] {
        let doc = Document::from_text(&format!("{HEADER}\"{value}\",1,Fake,,0,fake\n"));
        assert!(matches!(
            doc.lookup(reference(value, "1", Some("Fake"))),
            Ok(RowLookup::Exact { .. })
        ));
    }
    // Already decoded upstream: quotation marks in a reference are literal, not CSV syntax.
    assert!(matches!(
        Document::from_text(HEADER).lookup(reference("\"1\"", "1", None)),
        Err(LookupError::UnresolvedReference { .. })
    ));
}

#[test]
fn uncertain_identities_block_exact_absence_and_slot_completeness() {
    // HC-149; T012 criterion 14: unreadable numbers are evidence gaps, never silent nonmatches.
    for bad in [
        ",1,Fake,,0,fake\n",
        "-,1,Fake,,0,fake\n",
        "01,1,Fake,,0,fake\n",
        "1,,Fake,,0,fake\n",
        "1,-,Fake,,0,fake\n",
        "1,x,Fake,,0,fake\n",
        "broken\n",
    ] {
        let doc = Document::from_text(&format!("{HEADER}1,1,Fake,,0,known\n{bad}"));
        let Err(LookupError::Incomplete {
            observed,
            unresolved,
        }) = doc.lookup(reference("1", "1", Some("Fake")))
        else {
            panic!("{bad:?}")
        };
        assert_eq!(
            observed,
            RowLookup::Exact {
                slot: slot(),
                row: doc.rows()[0].id
            }
        );
        assert_eq!(unresolved.len(), 1);
        assert_eq!(unresolved[0].row, doc.rows()[1].id);
        assert_eq!(unresolved[0].line, 3);
        assert!(!unresolved[0].problems.is_empty());
        assert!(matches!(
            doc.lookup(reference("1", "1", None)),
            Err(LookupError::Incomplete {
                observed: RowLookup::SlotOnly { .. },
                ..
            })
        ));
    }
    let doc = Document::from_text(&format!("{HEADER}-,1,Other,,0,fake\n"));
    assert!(matches!(
        doc.lookup(reference("1", "1", Some("Fake"))),
        Err(LookupError::Incomplete {
            observed: RowLookup::NotFound,
            ..
        })
    ));
    // A known mismatching dimension excludes the row without guessing its other number.
    assert_eq!(
        doc.lookup(reference("1", "2", None)),
        Ok(RowLookup::NotFound)
    );
    let doc = Document::from_text(&format!("{HEADER}9,-,Fake,,0,fake\n1,1,Fake,,0,fake\n"));
    assert!(matches!(
        doc.lookup(reference("1", "1", Some("Fake"))),
        Ok(RowLookup::Exact { .. })
    ));
}

#[test]
fn unreadable_command_blocks_command_lookup_but_not_slot_lookup() {
    // T012 criterion 14; HC-148: dash in Command has no empty-command meaning.
    for command in ["", "-"] {
        let doc = Document::from_text(&format!(
            "{HEADER}1,1,Fake,,0,fake\n1,1,{command},,0,fake\n"
        ));
        let Err(LookupError::Incomplete { unresolved, .. }) =
            doc.lookup(reference("1", "1", Some("Fake")))
        else {
            panic!("missing uncertainty")
        };
        assert_eq!(unresolved.len(), 1);
        assert_eq!(unresolved[0].problems[0].column, Column::Command);
        assert_eq!(
            doc.lookup(reference("1", "1", None)),
            Ok(RowLookup::SlotOnly {
                slot: slot(),
                rows: doc.rows().iter().map(|r| r.id).collect()
            })
        );
        assert!(matches!(
            doc.lookup(reference("1", "1", Some(command))),
            Err(LookupError::UnresolvedReference { .. })
        ));
    }
}

#[test]
fn unresolved_regions_and_unknown_headers_are_explicit_and_comments_are_not_candidates() {
    // HC-146/147; HC-022: open-quote tail is unresolved even when it resembles comments/blanks.
    let doc = Document::from_text(&format!(
        "{HEADER}1,1,Fake,,0,known\n1,1,\"open\n# apparent comment\n\n1,1,Fake,,0,tail\n"
    ));
    let Err(LookupError::Incomplete { unresolved, .. }) =
        doc.lookup(reference("1", "1", Some("Fake")))
    else {
        panic!("missing unresolved tail")
    };
    assert_eq!(
        unresolved.iter().map(|r| r.line).collect::<Vec<_>>(),
        [3, 4, 5, 6]
    );
    let doc = Document::from_text("Unknown,header\n1,1,Fake,,0,fake\n");
    assert!(matches!(
        doc.lookup(reference("1", "1", None)),
        Err(LookupError::Incomplete { .. })
    ));
    let doc = Document::from_text(&format!("{HEADER}# comment\n\n"));
    assert_eq!(
        doc.lookup(reference("1", "1", None)),
        Ok(RowLookup::NotFound)
    );
    let doc = Document::from_text(&format!("{HEADER}1,1,Fake,broken-param,0,fake\n"));
    // Params diagnostics do not narrow or disqualify a known identity (document 05 §6).
    assert!(matches!(
        doc.lookup(reference("1", "1", Some("Fake"))),
        Ok(RowLookup::Exact { .. })
    ));
}
