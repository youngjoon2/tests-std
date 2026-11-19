//! Decoding the trees of a DUT profile and a simulation model into typed models.

use hbs_schema::{Decoded, Tree, UnitTable};

use crate::kind::stage_stub;
use crate::model::SimModel;
use crate::profile::DutProfile;

/// Decodes the tree of a `*.dut.toml`. `expected_name` is the name the file was given under
/// (the file name without `.dut.toml`), or `None` when the caller reads a stored copy.
///
/// The value is `None` when any diagnostic is an error. The skeleton decodes nothing: it
/// answers with no value and the one diagnostic of the stage kind.
pub fn decode_dut_profile(
    _tree: &Tree,
    _units: &UnitTable,
    _expected_name: Option<&str>,
) -> Decoded<DutProfile> {
    Decoded {
        value: None,
        diagnostics: vec![stage_stub("hbs_bench::decode_dut_profile")],
    }
}

/// Decodes the tree of a `*.sim.toml`.
///
/// The value is `None` when any diagnostic is an error. The skeleton decodes nothing: it
/// answers with no value and the one diagnostic of the stage kind.
pub fn decode_sim_model(_tree: &Tree, _units: &UnitTable) -> Decoded<SimModel> {
    Decoded {
        value: None,
        diagnostics: vec![stage_stub("hbs_bench::decode_sim_model")],
    }
}
