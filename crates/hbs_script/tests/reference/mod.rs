//! The diagnostics of `parse` on every case of the diagnostic corpus, written in the form of
//! the `.diag` files (contract 15, section 12.1), are the reference files byte for byte.

use hbs_schema::{Diagnostic, DiagnosticData};
use hbs_script::fixtures::DIAG_CASES;
use hbs_script::parse;
use hbs_text::TextDocument;
use hbs_text::fixtures::document_lf;

/// `hbs-diag 1`, then `<line>:<column> <severity> <layer> <kind> <start>..<end>` per finding.
fn written(document: &TextDocument, diagnostics: &[Diagnostic]) -> String {
    let mut text = String::from("hbs-diag 1\n");
    for finding in diagnostics {
        let position = document
            .position(finding.range.start)
            .unwrap_or_else(|| panic!("{finding:?} starts outside the document"));
        text.push_str(&format!(
            "{}:{} {} {} {} {}..{}
",
            position.line,
            position.column,
            finding.severity.as_str(),
            finding.layer.as_str(),
            finding.kind.0,
            finding.range.start,
            finding.range.end
        ));
    }
    text
}

#[test]
fn every_case_of_the_corpus_gives_its_reference_diagnostics() {
    for case in DIAG_CASES {
        let document = document_lf(case.text);
        let script = parse(&document);
        assert_eq!(
            written(&document, &script.diagnostics),
            case.diag,
            "{}",
            case.name
        );
    }
}

/// The `.diag` form leaves out the message and the data: the findings have a message for
/// people, and no data.
#[test]
fn every_finding_of_the_corpus_has_a_message_and_no_data() {
    for case in DIAG_CASES {
        for finding in parse(&document_lf(case.text)).diagnostics {
            assert!(!finding.message.is_empty(), "{}: {finding:?}", case.name);
            assert_eq!(finding.data, DiagnosticData::None, "{}", case.name);
        }
    }
}
