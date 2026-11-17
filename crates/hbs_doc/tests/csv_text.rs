#![allow(clippy::unwrap_used)]

use hbs_doc::{CsvLineKind, CsvText, Document, LineEnding, LineKind, Span, Uncertainty};
use proptest::prelude::*;
use proptest::test_runner::RngSeed;

#[test]
fn independent_csv_has_no_header_number_params_or_dash_interpretation() {
    let csv = CsvText::from_text(
        "\u{feff}# fake\r\nAny,Columns\r\n\"한,😀\"\"글\",-,, 01 ,not;a=pair\r\n",
    );
    assert_eq!(csv.bom(), Some(Span { start: 0, end: 3 }));
    assert_eq!(csv.lines().len(), 3);
    assert_eq!(csv.lines()[0].kind, CsvLineKind::CommentLike);
    assert_eq!(csv.lines()[1].kind, CsvLineKind::Cells);
    assert_eq!(
        csv.lines()[2]
            .cells()
            .map(|c| c.decoded.unwrap())
            .collect::<Vec<_>>(),
        ["한,😀\"글", "-", "", " 01 ", "not;a=pair"]
    );
    assert!(csv.lines().iter().all(|line| line.issues().count() == 0));
    assert_eq!(csv.lines()[2].ending, LineEnding::CrLf);
}

#[test]
fn shared_physical_recovery_preserves_issues_and_ambiguous_continuations() {
    let csv = CsvText::from_text("\n \t\rquoted\"wrong,ok\n\"open\n# maybe continuation\n\nend");
    assert_eq!(csv.lines()[0].kind, CsvLineKind::Blank);
    assert_eq!(
        csv.lines()[1].kind,
        CsvLineKind::Unresolved(Uncertainty::WhitespaceOnlyLine)
    );
    assert!(
        csv.lines()[1]
            .issues()
            .any(|i| i.reason == Uncertainty::LoneCarriageReturn)
    );
    assert!(
        csv.lines()[1]
            .issues()
            .any(|i| i.reason == Uncertainty::MixedLineEndings)
    );
    assert_eq!(
        csv.lines()[2].cells().next().unwrap().decoded,
        Err(Uncertainty::CsvQuotePlacement)
    );
    for line in &csv.lines()[3..] {
        assert_eq!(
            line.kind,
            CsvLineKind::Unresolved(Uncertainty::QuotedLineBreak)
        );
    }
    assert!(csv.lines()[4..].iter().all(|line| line.cells().len() == 0));
    let eof = CsvText::from_text("\"open");
    assert_eq!(
        eof.lines()[0].cells().next().unwrap().decoded,
        Err(Uncertainty::UnclosedCsvQuote)
    );
    assert!(CsvText::parse(b"\xff").is_err());
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 256, failure_persistence: None, rng_seed: RngSeed::Fixed(92), ..ProptestConfig::default() })]
    #[test]
    fn arbitrary_small_utf8_partitions_and_matches_document_physical_reading(chars in proptest::collection::vec(any::<char>(), 0..160)) {
        let text: String = chars.into_iter().collect();
        let csv = CsvText::from_text(&text);
        let document = Document::from_text(&text);
        prop_assert_eq!(csv.as_bytes(), text.as_bytes());
        prop_assert_eq!(csv.bom(), document.bom());
        prop_assert_eq!(csv.lines().len(), document.lines().len());
        let mut joined = Vec::new();
        let mut end = 0;
        if let Some(bom) = csv.bom() {
            joined.extend_from_slice(&text.as_bytes()[bom.start..bom.end]);
            end = bom.end;
        }
        for (line, existing) in csv.lines().iter().zip(document.lines()) {
            prop_assert_eq!(line.span.start, end);
            end = line.span.end;
            joined.extend_from_slice(&text.as_bytes()[line.span.start..end]);
            prop_assert_eq!((line.number, line.span, line.content, line.ending), (existing.number, existing.span, existing.content, existing.ending));
            let cells = match existing.kind {
                LineKind::Header => &document.header().unwrap().cells[..],
                LineKind::Data(id) | LineKind::Unresolved { row: id, .. } => &document.row(id).unwrap().cells[..],
                _ => &[],
            };
            prop_assert_eq!(line.cells().len(), cells.len());
            for (generic, input) in line.cells().zip(cells) {
                prop_assert_eq!(generic.span, input.span());
                prop_assert_eq!(generic.decoded, input.decoded());
            }
        }
        prop_assert_eq!(end, text.len());
        prop_assert_eq!(joined, text.as_bytes());
    }
}
