//! Loading the registry parts (contract 26, `hbs_files.md` 29.1): discovery, reading the
//! listed files, digests, parsing the type files, and the mapping of the manifest model of
//! `hbs_bench` to the plain parts of `hbs_catalog` (plan OD-48 (b)). Selection, the unit table
//! and decoding are `hbs_catalog::Registry::build`.

use hbs_bench::Project;
use hbs_catalog::{PackState, PlaceProblem, RegistryParts};
use hbs_schema::TypeName;

use crate::discover::PackPlaces;

/// The parts of a registry from the given places (`hbs_files.md` 29.1). `project` is the
/// decoded project file of the project the places belong to, `None` without one. `states`
/// names the state of a pack by its id (the trust record of this PC from stage 3 on; empty in
/// stage 2): a pack it does not name is `ProductUnverified` in the product place and
/// `NotEnabled` in the project place, never `Enabled`. The user place is not read in stage 2;
/// the parts say so (`not_read`). It never fails: problems are values of the parts.
///
/// Stage stub (plan C-1): parts with no pack, no pin, no place left unread, and the one
/// problem [`PlaceProblem::NotInThisStage`]. The wave package of this crate (S2-N8) gives the
/// body.
pub fn load_registry(
    places: &PackPlaces,
    project: Option<&Project>,
    states: &[(TypeName, PackState)],
) -> RegistryParts {
    let _ = (places, project, states);
    RegistryParts {
        packs: Vec::new(),
        type_pins: Vec::new(),
        unmatched_pins: Vec::new(),
        not_read: Vec::new(),
        problems: vec![PlaceProblem::NotInThisStage],
    }
}
