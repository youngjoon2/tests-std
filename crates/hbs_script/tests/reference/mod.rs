//! The diagnostics of `parse` on every case of the diagnostic corpus of contract 22, and on
//! the two files of the error corpus of design 6.9, written in the form of the `.diag` files
//! (section 12.1), are the reference texts byte for byte (sections 27.3, 27.4 and 29).
//!
//! The corpus of contract 15 (`fixtures/s1/script/diag/`, `DIAG_CASES`) is retired from the
//! package S2-N4a on (section 27.5): its later forms now read as typed lines. It stays as a
//! frozen stage-1 reference, and the module `diag` keeps checking it as data
//! (`fixtures/README.md` addendum 5, S2-C decisions 52).

use hbs_schema::language::Language;
use hbs_schema::{Diagnostic, DiagnosticData};
use hbs_script::fixtures::{
    ERRORS_BOOT_SCRIPT_DIAG, ERRORS_CYCLE_SCRIPT_DIAG, S2_DIAG_CASES, TEXT_ERRORS_BOOT,
    TEXT_ERRORS_CYCLE,
};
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
            "{}:{} {} {} {} {}..{}\n",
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
    for case in S2_DIAG_CASES {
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

/// Section 27.4: the lines of this crate's layers of the error corpus.
#[test]
fn the_error_corpus_gives_the_lines_of_the_syntax_and_structure_layers() {
    for (name, text, diag) in [
        ("errors/boot", TEXT_ERRORS_BOOT, ERRORS_BOOT_SCRIPT_DIAG),
        ("errors/cycle", TEXT_ERRORS_CYCLE, ERRORS_CYCLE_SCRIPT_DIAG),
    ] {
        let document = document_lf(text);
        let script = parse(&document);
        assert_eq!(written(&document, &script.diagnostics), diag, "{name}");
    }
}

/// The `.diag` form leaves out the message and the data: the findings have a message for
/// people, and no data.
#[test]
fn every_finding_of_the_corpus_has_a_message_and_no_data() {
    for case in S2_DIAG_CASES {
        for finding in parse(&document_lf(case.text)).diagnostics {
            assert!(
                !finding.message_in(Language::English).is_empty(),
                "{}: {finding:?}",
                case.name
            );
            assert_eq!(finding.data, DiagnosticData::None, "{}", case.name);
        }
    }
}
