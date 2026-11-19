//! The stage stubs of the contract skeleton. The implementation package S1-6 replaces these
//! tests with tests of the decoders.

use hbs_bench::fixtures::{
    tree_dut_board_a, tree_dut_board_a_foreign, tree_sim_board_a, tree_sim_board_a_foreign,
};
use hbs_bench::{BenchKind, decode_dut_profile, decode_sim_model};
use hbs_schema::{Decoded, Diagnostic, DiagnosticData, DiagnosticKind, Layer, Severity, UnitTable};
use hbs_text::ByteRange;

fn stage_stub() -> Diagnostic {
    Diagnostic {
        severity: Severity::Error,
        layer: Layer::Structure,
        kind: DiagnosticKind(BenchKind::NotInThisStage.as_str()),
        range: ByteRange { start: 0, end: 0 },
        message: String::new(),
        data: DiagnosticData::None,
    }
}

/// The skeleton gives no profile, with and without an expected name, and the one stage
/// diagnostic is an error, so nothing downstream takes the result for a decoded profile.
#[test]
fn decode_dut_profile_answers_with_no_value_and_the_stage_diagnostic() {
    let units = UnitTable::product();
    for (tree, expected) in [
        (tree_dut_board_a(), Some("board_a")),
        (tree_dut_board_a(), None),
        (tree_dut_board_a_foreign(), Some("board_a_foreign")),
    ] {
        let decoded = decode_dut_profile(&tree, &units, expected);
        assert_eq!(
            decoded,
            Decoded {
                value: None,
                diagnostics: vec![stage_stub()],
            }
        );
        assert!(!decoded.diagnostics[0].message.is_empty());
    }
}

#[test]
fn decode_sim_model_answers_with_no_value_and_the_stage_diagnostic() {
    let units = UnitTable::product();
    for tree in [tree_sim_board_a(), tree_sim_board_a_foreign()] {
        assert_eq!(
            decode_sim_model(&tree, &units),
            Decoded {
                value: None,
                diagnostics: vec![stage_stub()],
            }
        );
    }
}
