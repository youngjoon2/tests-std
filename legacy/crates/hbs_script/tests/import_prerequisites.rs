// These tests record the existing contracts needed by T081, without changing
// parsing/generation or silently choosing an exception to the import rules.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use hbs_script::{DiagnosticKind, Document, LineKind, quote_value};

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";

#[test]
fn raw_lone_cr_then_blank_conflicts_with_required_lf_generation() {
    // T081 decisions 3/4 require exact raw bytes and a DSL Blank respectively.
    // Interface 3.2/3.3 generates that Blank as LF. Interface 2.3 rejects the
    // resulting CR+LF join, since it would collapse two physical CSV lines.
    // The CSV header itself is canonical (document 02 section 1 L9).
    let input = format!("{HEADER}broken\r\r");
    let csv = hbs_doc::Document::parse(input.as_bytes()).unwrap();
    assert_eq!(
        csv.header().unwrap().status,
        hbs_doc::HeaderStatus::Canonical
    );
    assert_eq!(csv.lines().len(), 3);
    let broken = &csv.lines()[1];
    let blank = &csv.lines()[2];
    assert!(matches!(broken.kind, hbs_doc::LineKind::Data(_)));
    assert!(csv.diagnostics().iter().any(|diagnostic| {
        diagnostic.line == 2
            && diagnostic.kind
                == hbs_doc::DiagnosticKind::ColumnCount {
                    expected: 6,
                    actual: 1,
                }
    }));
    assert_eq!(blank.kind, hbs_doc::LineKind::Blank);
    assert_eq!(broken.ending, hbs_doc::LineEnding::Cr);
    assert_eq!(blank.ending, hbs_doc::LineEnding::Cr);
    assert_eq!(csv.text(broken.span), Some("broken\r"));
    assert_eq!(csv.text(blank.span), Some("\r"));

    // This source is calculated from decisions 3/4, not an importer output.
    let source = format!("raw {}\n\n", quote_value("broken\r"));
    assert_eq!(source, "raw \"broken\\r\"\n\n");
    let script = Document::from_text(&source);
    assert_eq!(script.lines().len(), 2);
    assert_eq!(
        script.lines()[0].kind,
        LineKind::Raw {
            csv: "broken\r".into()
        }
    );
    assert_eq!(script.lines()[1].kind, LineKind::Blank);
    assert_eq!(script.diagnostics().len(), 1);
    assert_eq!(script.diagnostics()[0].line, 1);
    assert_eq!(script.diagnostics()[0].kind, DiagnosticKind::RawSplitCrLf);
    let error = script.generate().unwrap_err();
    assert_eq!(error.diagnostics, script.diagnostics());
    // T081 r2 decision: the importer rejects this exact boundary with CSV positions.
    assert_eq!(
        hbs_script::import_csv(input.as_bytes()),
        Err(hbs_script::ImportError::Boundary {
            previous_csv_line: 2,
            next_csv_line: 3,
            reason: hbs_script::BoundaryJoin::CarriageReturnLineFeed,
        })
    );
}

#[test]
fn invalid_slot_heading_detaches_rows_until_a_valid_slot() {
    // Interface 2.4; T072 review F1 / mutation P3; T081 decision 7.
    let script = Document::from_text(concat!(
        "tc 1\n",
        "  slot 1\n",
        "    FakeA\n",
        "  slot\n",
        "    FakeB\n",
        "  slot 2\n",
        "    FakeC\n",
    ));
    assert!(matches!(
        script.lines()[2].kind,
        LineKind::Row {
            tc_line: 1,
            slot_line: 2,
            ..
        }
    ));
    assert_eq!(script.lines()[3].kind, LineKind::Invalid);
    // Merely asserting failed generation misses P3: the bad heading already
    // prevents generation even when FakeB incorrectly retains slot 1.
    assert_eq!(script.lines()[4].kind, LineKind::Invalid);
    assert_eq!(
        script
            .diagnostics()
            .iter()
            .map(|error| (error.line, error.kind))
            .collect::<Vec<_>>(),
        [
            (4, DiagnosticKind::MissingSlotNumber),
            (5, DiagnosticKind::RowOutsideSlot)
        ]
    );
    assert!(matches!(
        script.lines()[5].kind,
        LineKind::Slot { tc_line: 1, .. }
    ));
    assert!(matches!(
        script.lines()[6].kind,
        LineKind::Row {
            tc_line: 1,
            slot_line: 6,
            ..
        }
    ));
}
