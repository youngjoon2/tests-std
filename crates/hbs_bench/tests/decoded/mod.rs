//! The decoders on the DUT files of the slice: the trees of the four files decode into the
//! model fixtures with no finding, and the name rule (contract 16, what the implementation
//! package closes, the first two items).

use hbs_bench::fixtures::{
    TEXT_DUT_BOARD_A, dut_board_a, dut_board_a_foreign, sim_board_a, sim_board_a_foreign,
    tree_dut_board_a, tree_dut_board_a_foreign, tree_sim_board_a, tree_sim_board_a_foreign,
};
use hbs_bench::{decode_dut_profile, decode_sim_model};
use hbs_schema::{Decoded, Layer, Severity, UnitTable};

use crate::support::{assert_findings, at, error, finding, range};

#[test]
fn board_a_decodes_into_its_profile_with_and_without_the_expected_name() {
    let units = UnitTable::product();
    for expected in [Some("board_a"), None] {
        assert_eq!(
            decode_dut_profile(&tree_dut_board_a(), &units, expected),
            Decoded {
                value: Some(dut_board_a()),
                diagnostics: Vec::new(),
            },
            "{expected:?}"
        );
    }
}

#[test]
fn the_foreign_profile_decodes_into_its_profile_with_and_without_the_expected_name() {
    let units = UnitTable::product();
    for expected in [Some("board_a_foreign"), None] {
        assert_eq!(
            decode_dut_profile(&tree_dut_board_a_foreign(), &units, expected),
            Decoded {
                value: Some(dut_board_a_foreign()),
                diagnostics: Vec::new(),
            },
            "{expected:?}"
        );
    }
}

#[test]
fn board_a_sim_decodes_into_its_model() {
    assert_eq!(
        decode_sim_model(&tree_sim_board_a(), &UnitTable::product()),
        Decoded {
            value: Some(sim_board_a()),
            diagnostics: Vec::new(),
        }
    );
}

#[test]
fn the_foreign_sim_decodes_into_its_model_with_the_start_state() {
    assert_eq!(
        decode_sim_model(&tree_sim_board_a_foreign(), &UnitTable::product()),
        Decoded {
            value: Some(sim_board_a_foreign()),
            diagnostics: Vec::new(),
        }
    );
}

/// The name rule: a profile read under another file name is refused, on the value of `name`.
#[test]
fn board_a_under_another_name_is_one_name_mismatch_on_the_name_value() {
    let decoded = decode_dut_profile(&tree_dut_board_a(), &UnitTable::product(), Some("board_b"));
    assert_eq!(decoded.value, None);
    assert_findings(
        &decoded.diagnostics,
        &[error("name-mismatch", Layer::Binding, range(18, 27))],
    );
    assert_eq!(at(TEXT_DUT_BOARD_A, range(18, 27)), "\"board_a\"");
}

/// The name is compared exactly: letter case and a prefix are other names.
#[test]
fn the_name_rule_compares_the_whole_name_with_letter_case() {
    let units = UnitTable::product();
    for other in ["Board_a", "board_a_", "board", "board_a_foreign", ""] {
        let decoded = decode_dut_profile(&tree_dut_board_a(), &units, Some(other));
        assert_eq!(decoded.value, None, "{other}");
        assert_findings(
            &decoded.diagnostics,
            &[error("name-mismatch", Layer::Binding, range(18, 27))],
        );
    }
}

/// A tree is never decoded as the other kind of file. The model's tree as a profile: `rule`
/// is a key no profile has, `schema` and `name` are missing (on the whole file), and so is
/// the model. The profile's tree as a model: every root key but `schema` is unknown there.
#[test]
fn a_tree_of_the_other_kind_of_file_gives_no_value_and_says_why() {
    let units = UnitTable::product();
    let profile = decode_dut_profile(&tree_sim_board_a(), &units, None);
    assert_eq!(profile.value, None);
    assert_findings(
        &profile.diagnostics,
        &[
            error("key-missing", Layer::Structure, range(0, 123)),
            error("key-missing", Layer::Structure, range(0, 123)),
            finding(
                "sim-model-missing",
                Severity::Warning,
                Layer::Structure,
                range(0, 123),
            ),
            error("key-unknown", Layer::Structure, range(2, 6)),
        ],
    );

    let model = decode_sim_model(&tree_dut_board_a(), &units);
    assert_eq!(model.value, None);
    assert_findings(
        &model.diagnostics,
        &[
            error("key-unknown", Layer::Structure, range(11, 15)),
            error("key-unknown", Layer::Structure, range(28, 31)),
            error("key-unknown", Layer::Structure, range(55, 59)),
            error("key-unknown", Layer::Structure, range(130, 134)),
        ],
    );
}
