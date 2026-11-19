//! The two bodies of the skeleton answer with the stage kind and make nothing up. The
//! implementation package replaces these tests when it writes the parser.

use hbs_schema::{DiagnosticData, DiagnosticKind, Severity};
use hbs_script::fixtures::{document_nothing, document_pass};
use hbs_script::{ScriptKind, parse, parse_condition};

#[test]
fn parse_answers_with_one_error_of_the_stage_kind_and_no_node() {
    for document in [document_pass(), document_nothing()] {
        let script = parse(&document);
        assert!(script.nodes.is_empty());
        assert_eq!(script.indent_unit, None);
        assert_eq!(script.diagnostics.len(), 1);
        let stub = &script.diagnostics[0];
        assert_eq!(
            stub.kind,
            DiagnosticKind(ScriptKind::NotInThisStage.as_str())
        );
        // An error: a plan made from this script is refused. It is not taken for a file
        // without tests.
        assert_eq!(stub.severity, Severity::Error);
        assert_eq!(stub.data, DiagnosticData::None);
    }
}

#[test]
fn parse_condition_answers_with_an_error_of_the_stage_kind() {
    let stub = parse_condition("output == on").unwrap_err();
    assert_eq!(
        stub.kind,
        DiagnosticKind(ScriptKind::NotInThisStage.as_str())
    );
    assert_eq!(stub.severity, Severity::Error);
}
