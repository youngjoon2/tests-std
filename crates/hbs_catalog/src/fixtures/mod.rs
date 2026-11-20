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
//! - Contract 26 (`hbs_catalog.md` 23.10): [`registry_pinned`]; the staged std pack as a
//!   registry ([`std_pack_entry`], [`std_registry`], [`std_snapshot`]) with the hand-hashed
//!   digests of `fixtures/s2/digests/registry.txt` ([`TEXT_DIGESTS_REGISTRY`],
//!   [`digest_std_pack`], [`digest_std_registry`], [`digest_example_registry`]); and two packs
//!   with their own units as hand-made parts and the registries `build` makes of them
//!   ([`parts_two_dimensions`], [`registry_two_dimensions`], [`parts_unit_conflict`],
//!   [`registry_unit_conflict`], with the four small type files and their trees).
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
//! [`Registry::build`](crate::Registry::build), a TOML reader, `parse_condition`, or a parser of
//! numbers and quantities. A helper that is given something it cannot build stops with a
//! `panic!` that names the fixture and the piece that is wrong. The one table builder of
//! another crate a fixture calls is `UnitTable::with_units` (`registry_two_dimensions`).

mod builders;
mod registry;
mod std_pack;
mod supply;

pub use builders::{
    device_type, param, reading, reading_field, safe_state, twin, twin_reading, twin_var,
    twin_verb, verb,
};

pub use registry::{
    TEXT_ALPHA_FAN, TEXT_ALPHA_FAN_RPM, TEXT_BETA_PUMP, TEXT_BETA_PUMP_RPM, TEXT_DIGESTS_REGISTRY,
    alpha_fan_v1, beta_pump_v1, digest_example_registry, digest_std_pack, digest_std_registry,
    parts_two_dimensions, parts_unit_conflict, registry_pinned, registry_std,
    registry_two_dimensions, registry_two_majors, registry_unit_conflict,
    registry_with_destructive, std_pack_entry, std_registry, std_snapshot, tree_alpha_fan,
    tree_alpha_fan_rpm, tree_beta_pump, tree_beta_pump_rpm,
};
pub use std_pack::{
    TEXT_DIGESTS_STD, TEXT_STD_CAN, TEXT_STD_CONSOLE, TEXT_STD_DEBUGGER, TEXT_STD_MANIFEST,
    TEXT_STD_RAW, TEXT_STD_RELAY, TEXT_STD_SUPPLY, digest_std_can, digest_std_console,
    digest_std_debugger, digest_std_manifest, digest_std_raw, digest_std_relay, digest_std_supply,
    std_can_v1, std_console_v1, std_debugger_v1, std_raw_v1, std_relay_v1, std_supply_v1,
};
pub use supply::{TEXT_DIGESTS_TYPES, TEXT_SUPPLY_V1, digest_supply_v1, supply_v1, tree_supply_v1};
