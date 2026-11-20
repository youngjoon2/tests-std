//! A DUT profile that `extends` another: each file decoded as one layer, and the chain of
//! layers resolved into one profile (design 14: "적은 표는 통째로 바뀐다(합치지 않는다)").

use hbs_schema::{Decoded, Name, Spanned, Tree, UnitTable};
use hbs_text::ByteRange;

use crate::profile::DutProfile;
use crate::read;

/// One profile file as written: every key optional except `schema` and `name`, and the
/// ranges [`resolve_profile`] needs to place its findings. Only [`decode_dut_layer`] makes
/// one; what it keeps besides the name and `extends` is the wave package's to choose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DutLayer {
    name: Name,
    extends: Option<Spanned<Name>>,
}

impl DutLayer {
    /// The profile's `name`.
    pub fn name(&self) -> &Name {
        &self.name
    }

    /// The profile this layer extends, with the range of the value in its file.
    pub fn extends(&self) -> Option<&Spanned<Name>> {
        self.extends.as_ref()
    }
}

/// Decodes one profile file of a chain as a layer: the keys of the file, each checked by
/// itself. The checks that hold a value against another table (`rail-unknown`,
/// `role-unknown`, `limit-unknown`, `limit-binding-conflict`) wait for [`resolve_profile`],
/// because an ancestor may hold the other table. `expected_name` as for
/// [`decode_dut_profile`](crate::decode_dut_profile).
///
/// Stage stub: one finding `not-in-this-stage` on the root table, no value.
pub fn decode_dut_layer(
    tree: &Tree,
    units: &UnitTable,
    expected_name: Option<&str>,
) -> Decoded<DutLayer> {
    let _ = (units, expected_name);
    read::not_in_this_stage(tree.root.range, "dut profile layer")
}

/// Resolves a chain of layers, the leaf (the file the user gave) first and each next one the
/// profile the one before it extends, into one profile with `inherited` filled
/// (`hbs_bench.md`, the `extends` rules). Its findings have ranges in the leaf's file. The
/// empty chain has no file: its answer is no value and one finding `chain-empty` at `0..0`.
///
/// Stage stub: one finding `not-in-this-stage` at `0..0` and no value, for every chain. No
/// [`DutLayer`] exists before the wave package, so the empty chain is the only one that
/// reaches the stub, and it answers the stub too.
pub fn resolve_profile(leaf_first: &[DutLayer]) -> Decoded<DutProfile> {
    let _ = leaf_first;
    read::not_in_this_stage(ByteRange { start: 0, end: 0 }, "dut profile chain")
}
