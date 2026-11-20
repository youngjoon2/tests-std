//! Decoding the tree of one DUT profile (`*.dut.toml`) that extends no other (contract 16
//! section 4, contract 23 section 16.7): the file read as one layer and resolved by itself.

use hbs_schema::{Decoded, Tree, UnitTable};

use crate::dut_file::read_dut_file;
use crate::kind::BenchKind;
use crate::layer::resolve;
use crate::profile::DutProfile;
use crate::read::Findings;

/// Decodes the tree of a `*.dut.toml`. `expected_name` is the name the file was given under
/// (the file name without `.dut.toml`), or `None` when the caller reads a stored copy that a
/// digest binds; then the name rule is not checked.
///
/// The file is read as one layer ([`decode_dut_layer`](crate::decode_dut_layer)) and resolved
/// by itself ([`resolve_profile`](crate::resolve_profile)); every finding of both is given,
/// also for a file with findings. A file with `extends` has the finding
/// `extends-needs-chain` on that key and no value: its chain is read by `hbs_files` and
/// resolved with [`resolve_profile`](crate::resolve_profile).
///
/// The value is `None` when any diagnostic is an error. A profile without `sim` decodes with
/// the warning `sim-model-missing`.
pub fn decode_dut_profile(
    tree: &Tree,
    units: &UnitTable,
    expected_name: Option<&str>,
) -> Decoded<DutProfile> {
    let mut found = Findings::new();
    let file = read_dut_file(&mut found, tree, units, expected_name);
    if let Some(extends) = &file.extends {
        found.add(BenchKind::ExtendsNeedsChain, extends.key, "extends");
        return found.finish(None);
    }
    let profile = resolve(&mut found, &[&file]);
    found.finish(profile)
}
