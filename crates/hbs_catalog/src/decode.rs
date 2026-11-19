//! The type decoder: a ranged tree of one type file to a [`DeviceType`] and the findings.

use hbs_schema::{Decoded, Tree, UnitTable};

use crate::kind::stage_stub;
use crate::model::DeviceType;

/// Decodes the tree of one type file. `value` is `None` when any diagnostic is reported:
/// a file outside the stage-1 subset is never decoded with the unknown part ignored.
/// Every diagnostic carries a byte range of the file the tree was read from.
pub fn decode_type(_tree: &Tree, _units: &UnitTable) -> Decoded<DeviceType> {
    Decoded {
        value: None,
        diagnostics: vec![stage_stub("hbs_catalog::decode_type")],
    }
}
