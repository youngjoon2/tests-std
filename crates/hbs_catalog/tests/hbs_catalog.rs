//! Integration tests of contract 17: the listed traits, the spelling table of the decode
//! kinds and their layers, the decoder on the std type file and on cases of every kind of
//! finding built from it, the principles and the order of the findings, properties on edited
//! trees, the registry, the member lookups, the byte properties of the type file and of its
//! digest file, and the agreement of the hand-made tree, model and registries with the file
//! and with each other; and the builders of the stage-2 contracts. Contract 24: the widened
//! surface, the lookups of the safe state, the effect and the stream, the stage-2 std pack's
//! files against their fixtures and decoded to them, the whole schema of the type file with a
//! case for every table, reference and kind, the twin rule of 16.9 branch by branch, and the
//! rules the std types satisfy. Contract 26:
//! the member commands, the registry of packs and its lookups, `build` from parts step by
//! step, the group commands, the search table, the strength order and the search properties,
//! the pin lookups, and the hand-made registry values and parts. Contract 27 row b: the
//! engine keywords as catalogue entries against their table and design 6.2. Contract 30: the demo pack's
//! type file, its digest file, its group command, its unit table and the registry of the demo
//! project. Stage 3's safety gate: the rule of safe verbs on its case table, the rule of the
//! release verb, and the keys `released_by` and `span`. The contract 25 widening: the public
//! grammar of type words, typed values and ranges, against its tables and against the decoder
//! (`grammar`). Judgment D-26: what a group protects, `protects` and `armed`, by declaration and
//! never by a group's name, and the supply type file of the std pack this build ships
//! (`protects`). Package FX-TWIN: the further cases of a twin reading (`twin_cases`). Package
//! FX-STD7: the std pack's revision 0.7.0, whose supply twin holds its load at its current limit
//! (`std_limit`).
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

#[cfg(not(feature = "fixtures"))]
compile_error!(
    "the hbs_catalog tests read the type file through hbs_catalog::fixtures: run cargo with --all-features"
);

#[cfg(feature = "fixtures")]
mod build;
#[cfg(feature = "fixtures")]
mod builders;
#[cfg(feature = "fixtures")]
mod cases;
#[cfg(feature = "fixtures")]
mod code_commands;
#[cfg(feature = "fixtures")]
mod commands;
#[cfg(feature = "fixtures")]
mod csv_map;
#[cfg(feature = "fixtures")]
mod decode;
#[cfg(feature = "fixtures")]
mod demo_pack;
#[cfg(feature = "fixtures")]
mod device_type;
#[cfg(feature = "fixtures")]
mod diagnostics;
#[cfg(feature = "fixtures")]
mod extract;
#[cfg(feature = "fixtures")]
mod forms;
#[cfg(feature = "fixtures")]
mod gate_rules;
#[cfg(feature = "fixtures")]
mod grammar;
#[cfg(feature = "fixtures")]
mod keywords;
#[cfg(feature = "fixtures")]
mod kind;
#[cfg(feature = "fixtures")]
mod pack_fixtures;
#[cfg(feature = "fixtures")]
mod packs;
#[cfg(feature = "fixtures")]
mod principles;
#[cfg(feature = "fixtures")]
mod properties;
#[cfg(feature = "fixtures")]
mod protects;
#[cfg(feature = "fixtures")]
mod registry;
#[cfg(feature = "fixtures")]
mod s2_surface;
#[cfg(feature = "fixtures")]
mod safe_lookup;
#[cfg(feature = "fixtures")]
mod schema;
#[cfg(feature = "fixtures")]
mod search;
#[cfg(feature = "fixtures")]
mod search_rules;
#[cfg(feature = "fixtures")]
mod session_stage;
#[cfg(feature = "fixtures")]
mod std_decode;
#[cfg(feature = "fixtures")]
mod std_files;
#[cfg(feature = "fixtures")]
mod std_limit;
#[cfg(feature = "fixtures")]
mod std_types;
#[cfg(feature = "fixtures")]
mod support;
#[cfg(feature = "fixtures")]
mod surface;
#[cfg(feature = "fixtures")]
mod twin_cases;
#[cfg(feature = "fixtures")]
mod twin_complete;
#[cfg(feature = "fixtures")]
mod type_file;
mod vendor_contract;
