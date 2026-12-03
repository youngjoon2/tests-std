//! Hand-made fixtures of contract 17 (plan C-2): values built by hand, behind the feature
//! `fixtures`. No product path calls them.
//!
//! - [`TEXT_SUPPLY_V1`]: the stage-1 std pack's type file, embedded from its frozen copy
//!   `fixtures/s1/types/supply.type.toml` (the stage-1 bytes `packs/std/types/supply.type.toml`
//!   had until the cutover S2-CX, S2-C plan L-8), and [`TEXT_DIGESTS_TYPES`], its digest file.
//! - [`tree_supply_v1`]: the ranged tree of that file, built with
//!   `hbs_schema::fixtures::TreeBuilder` over the embedded text.
//! - [`supply_v1`]: the [`DeviceType`](crate::DeviceType) that `decode_type` must give for
//!   that tree, as a struct literal.
//! - [`digest_supply_v1`]: the digest of the file, the value of `types.txt`.
//! - [`registry_std`], [`registry_two_majors`], [`registry_with_destructive`]: registries for
//!   the plan and engine fixtures, built from parts, not through `Registry::new`.
//! - Contract 26 (`hbs_catalog.md` 23.10): [`registry_pinned`]; the std pack as a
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
//! - The std pack of contract 24 (`packs/std/`, S2-C plan W-5 and L-8; 0.3.0 since S3-CS):
//!   [`TEXT_STD_MANIFEST`] and the six type files, [`TEXT_DIGESTS_STD`], a digest per file,
//!   and the types the full decoder must give for the six files ([`std_supply_v1`],
//!   [`std_relay_v1`], [`std_debugger_v1`], [`std_console_v1`], [`std_can_v1`],
//!   [`std_raw_v1`]). The stage-1 values above keep their meaning: they are the frozen
//!   stage-1 file's.
//! - The std pack this build ships (std 0.7.1, whose supply type file is the one of 0.7.0;
//!   judgment D-26 and FX-STD7): the supply type file
//!   [`TEXT_PRODUCT_SUPPLY`] (`packs/std/types/supply.type.toml`), its digest
//!   [`digest_product_supply`], its type [`product_supply_v1`] (the frozen supply with what its
//!   two protecting groups declare and a twin that holds its load at its current limit),
//!   [`std_registry_declared`], the std registry with that
//!   supply type (the frozen supply declares no protection), and [`std_registry_with_supply`],
//!   the std registry with a supply type of a test's own.
//! - The pack `demo` of contract 30 (`fixtures/s2/demo/`, `docs/interfaces/demo-pack.md`):
//!   [`TEXT_DEMO_FAN_TYPE`] and [`TEXT_DIGESTS_DEMO`], the digests of the type file, of the
//!   pack and of the demo project's registry content, the type [`demo_fan_v1`], the unit
//!   table [`units_demo`], the group command [`demo_spin_up`], and the registry of the demo
//!   project ([`demo_pack_entry`], [`registry_demo`], [`demo_snapshot`]).
//! - Stage 3's rule of safe verbs (`hbs_catalog.md` 26.1): the cases [`safe_verb_cases`], each
//!   a small type as a type file and as the same type built by hand, the role's safe position
//!   word and the faults the rule finds. The decoder's tests and `hbs_engine`'s tests read the
//!   one table.
//!
//! - The CSV draft import (ADR 0056, `fixtures/s7/csv/draft/`): the version 2 map
//!   [`TEXT_CSV_DRAFT_MAP`], its tree [`tree_csv_draft_map`] and the commands its decoding must
//!   give [`csv_draft_commands`], the type [`bench_v1`], the group [`bench_cycle`], and the
//!   registry of them [`registry_csv_draft`] (and [`registry_csv_draft_with`] for a map with
//!   more commands).
//! - The slot fixtures (ADR 0067, `fixtures/s13/slot/csv/`): the version 4 map
//!   [`TEXT_CSV_SLOT_MAP`], its tree [`tree_csv_slot_map`] and the commands its decoding must
//!   give [`csv_slot_commands`], the std registry with that map [`registry_csv_slot`] (and
//!   [`registry_csv_slot_with`] for a map with more commands), and the
//!   two maps the decoder refuses with their trees ([`TEXT_CSV_ABSENT_EXPECTED_MAP`],
//!   [`tree_csv_absent_expected_map`], [`TEXT_CSV_ABSENT_V3_MAP`], [`tree_csv_absent_v3_map`]).
//!
//! - The stage-3 declarations (contract change P3-C1, package P3-N1): the hand type file
//!   [`TEXT_RIG_BUS`] (`fixtures/s15/session/pack/types/bus.type.toml`), its declarations
//!   [`rig_bus_resources`], its type [`rig_bus_v1`] and the registry of it [`registry_rig_bus`].
//!
//! Nothing here calls [`decode_type`](crate::decode_type), [`Registry::new`](crate::Registry::new),
//! [`Registry::build`](crate::Registry::build), a TOML reader, `parse_condition`, or a parser of
//! numbers and quantities. A helper that is given something it cannot build stops with a
//! `panic!` that names the fixture and the piece that is wrong. The one table builder of
//! another crate the fixtures call is `UnitTable::with_units`: [`registry_two_dimensions`] and
//! [`units_demo`] call it (and [`registry_demo`] through [`units_demo`]), and a problem it
//! gives stops the fixture with a `panic!` that names the problem.

mod builders;
mod csv_draft;
mod csv_slot;
mod demo;
mod demo_v2;
mod registry;
mod rules;
mod session;
mod std_pack;
mod supply;

pub use builders::{
    device_type, param, reading, reading_field, safe_state, twin, twin_reading, twin_var,
    twin_verb, verb,
};

pub use csv_draft::{
    TEXT_CSV_DRAFT_MAP, bench_cycle, bench_v1, csv_draft_commands, registry_csv_draft,
    registry_csv_draft_with, tree_csv_draft_map,
};
pub use csv_slot::{
    TEXT_CSV_ABSENT_EXPECTED_MAP, TEXT_CSV_ABSENT_V3_MAP, TEXT_CSV_SLOT_MAP, csv_slot_commands,
    registry_csv_slot, registry_csv_slot_with, tree_csv_absent_expected_map,
    tree_csv_absent_v3_map, tree_csv_slot_map,
};
pub use demo::{
    TEXT_DEMO_FAN_TYPE, TEXT_DIGESTS_DEMO, demo_fan_v1, demo_pack_entry, demo_snapshot,
    demo_spin_up, digest_demo_fan_type, digest_demo_pack, digest_demo_registry, registry_demo,
    units_demo,
};
pub use demo_v2::{
    TEXT_DIGESTS_DEMO_V2, demo_pack_entry_v2, digest_demo_pack_v2, digest_demo_registry_v2,
    registry_demo_v2, vendor_demo_indicator,
};
pub use registry::{
    TEXT_ALPHA_FAN, TEXT_ALPHA_FAN_RPM, TEXT_BETA_PUMP, TEXT_BETA_PUMP_RPM, TEXT_DIGESTS_REGISTRY,
    alpha_fan_v1, beta_pump_v1, digest_example_registry, digest_std_pack, digest_std_registry,
    parts_two_dimensions, parts_unit_conflict, registry_pinned, registry_std,
    registry_two_dimensions, registry_two_majors, registry_unit_conflict,
    registry_with_destructive, std_pack_entry, std_registry, std_registry_declared,
    std_registry_with_supply, std_snapshot, tree_alpha_fan, tree_alpha_fan_rpm, tree_beta_pump,
    tree_beta_pump_rpm,
};
pub use rules::{SafeVerbCase, safe_verb_cases};
pub use session::{TEXT_RIG_BUS, registry_rig_bus, rig_bus_resources, rig_bus_v1};
pub use std_pack::{
    TEXT_DIGESTS_STD, TEXT_PRODUCT_SUPPLY, TEXT_STD_CAN, TEXT_STD_CONSOLE, TEXT_STD_DEBUGGER,
    TEXT_STD_MANIFEST, TEXT_STD_RAW, TEXT_STD_RELAY, TEXT_STD_SUPPLY, digest_product_supply,
    digest_std_can, digest_std_console, digest_std_debugger, digest_std_manifest, digest_std_raw,
    digest_std_relay, digest_std_supply, product_supply_v1, std_can_v1, std_console_v1,
    std_debugger_v1, std_raw_v1, std_relay_v1, std_supply_v1,
};
pub use supply::{TEXT_DIGESTS_TYPES, TEXT_SUPPLY_V1, digest_supply_v1, supply_v1, tree_supply_v1};
