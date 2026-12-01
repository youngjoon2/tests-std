//! The local layer of a bench (contract change P2-C, ADR 0057; `hbs_bench.md` 33): the file
//! `<name>.bench.local.toml` beside the shared `<name>.bench.toml`, which changes only the
//! `address`, `unit`, `expect` and `settings` of devices the shared layer declares, key by key,
//! and the bench both layers make with the layer of every value.
//!
//! The types are real; the layer of a value is `hbs_schema::BenchLayer` (one spelling table
//! with the record). The decoder and the layering are skeletons: each answers the one finding
//! `not-in-this-stage` with the range `0..0` and no value, until package LB-N fills them and
//! removes the marker.

use hbs_schema::{BenchLayer, Decoded, Name, Spanned, Tree, TreeTable};
use hbs_text::ByteRange;

use crate::bench::{Address, Bench};
use crate::kind::BenchKind;
use crate::read::Findings;

/// The suffix of a local layer's file name (`desk3.bench.local.toml`).
pub const LOCAL_SUFFIX: &str = ".bench.local.toml";

/// One decoded local layer file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchLocal {
    /// `bench`: the name of the shared layer this layer belongs to.
    pub bench: Spanned<Name>,
    /// `[device.<name>]`, in file order.
    pub devices: Vec<LocalDevice>,
}

/// The keys one device of a local layer writes. `None`: the layer does not write that key,
/// so the shared layer's value stays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalDevice {
    pub name: Spanned<Name>,
    pub address: Option<Spanned<Address>>,
    pub unit: Option<u32>,
    /// `expect` as written; an empty table is a declaration (it clears the shared one).
    pub expect: Option<Vec<(Name, String)>>,
    pub settings: Option<TreeTable>,
}

/// The layer of each of a device's four layered keys in a layered bench. `None`: neither
/// layer writes the key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceLayers {
    pub device: Name,
    pub address: Option<BenchLayer>,
    pub unit: Option<BenchLayer>,
    pub expect: Option<BenchLayer>,
    pub settings: Option<BenchLayer>,
}

/// The bench both layers make, and the layers of its devices' values in the order of
/// `bench.devices`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayeredBench {
    pub bench: Bench,
    pub layers: Vec<DeviceLayers>,
}

/// Decodes the tree of a `<name>.bench.local.toml`. `expected_name` is the file name without
/// [`LOCAL_SUFFIX`], or `None` when the caller does not check the name rule (`hbs_bench.md`
/// 33.2). Skeleton: the finding `not-in-this-stage` and no value.
pub fn decode_bench_local(tree: &Tree, expected_name: Option<&str>) -> Decoded<BenchLocal> {
    let _ = (tree, expected_name);
    not_in_this_stage("bench local layer")
}

/// The bench the shared layer and the local layer make (`None`: no local layer), each value
/// with the layer that wrote it (`hbs_bench.md` 33.3). Skeleton: the finding
/// `not-in-this-stage` and no value.
pub fn layer_bench(shared: &Bench, local: Option<&BenchLocal>) -> Decoded<LayeredBench> {
    let _ = (shared, local);
    not_in_this_stage("bench layers")
}

fn not_in_this_stage<T>(place: &str) -> Decoded<T> {
    let mut found = Findings::new();
    found.add(
        BenchKind::NotInThisStage,
        ByteRange { start: 0, end: 0 },
        place,
    );
    found.finish(None)
}
