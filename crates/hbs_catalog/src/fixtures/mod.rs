//! Hand-made fixtures of contract 17 (plan C-2): values built by hand, behind the feature
//! `fixtures`. No product path calls them.
//!
//! - [`TEXT_SUPPLY_V1`]: the std pack's type file `packs/std/types/supply.type.toml`,
//!   embedded, and [`TEXT_DIGESTS_TYPES`], its digest file.
//! - [`tree_supply_v1`]: the ranged tree of that file, built with
//!   `hbs_schema::fixtures::TreeBuilder` over the embedded text.
//! - [`supply_v1`]: the [`DeviceType`](crate::DeviceType) that `decode_type` must give for
//!   that tree, as a struct literal.
//! - [`digest_supply_v1`]: the digest of the file, the value of `types.txt`.
//! - [`registry_std`], [`registry_two_majors`], [`registry_with_destructive`]: registries for
//!   the plan and engine fixtures, built from parts, not through `Registry::new`.
//! - The builders of the plain structs a stage-2 contract widens ([`device_type`],
//!   [`safe_state`], [`verb`], [`param`], [`reading`], [`reading_field`], [`twin`],
//!   [`twin_var`], [`twin_verb`], [`twin_reading`]): the value with every member a later
//!   contract adds "nothing declared" (S2-C plan W-3).
//! - The staged std pack of contract 24 (`fixtures/s2/packs/std/`, S2-C plan W-5):
//!   [`TEXT_STD_MANIFEST`] and the six type files, [`TEXT_DIGESTS_STD`], a digest per file,
//!   and the types the full decoder must give for the six files ([`std_supply_v1`],
//!   [`std_relay_v1`], [`std_debugger_v1`], [`std_console_v1`], [`std_can_v1`],
//!   [`std_raw_v1`]). The stage-1 values above keep their meaning until the cutover.
//!
//! Nothing here calls [`decode_type`](crate::decode_type), [`Registry::new`](crate::Registry::new),
//! a TOML reader, `parse_condition`, or a parser of numbers and quantities. A helper that is
//! given something it cannot build stops with a `panic!` that names the fixture and the piece
//! that is wrong.

mod builders;
mod registry;
mod std_pack;
mod supply;

pub use builders::{
    device_type, param, reading, reading_field, safe_state, twin, twin_reading, twin_var,
    twin_verb, verb,
};

pub use registry::{registry_std, registry_two_majors, registry_with_destructive};
pub use std_pack::{
    TEXT_DIGESTS_STD, TEXT_STD_CAN, TEXT_STD_CONSOLE, TEXT_STD_DEBUGGER, TEXT_STD_MANIFEST,
    TEXT_STD_RAW, TEXT_STD_RELAY, TEXT_STD_SUPPLY, digest_std_can, digest_std_console,
    digest_std_debugger, digest_std_manifest, digest_std_raw, digest_std_relay, digest_std_supply,
    std_can_v1, std_console_v1, std_debugger_v1, std_raw_v1, std_relay_v1, std_supply_v1,
};
pub use supply::{TEXT_DIGESTS_TYPES, TEXT_SUPPLY_V1, digest_supply_v1, supply_v1, tree_supply_v1};
