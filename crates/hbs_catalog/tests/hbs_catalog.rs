//! Integration tests of contract 17: the listed traits, the spelling table of the decode
//! kinds and their layers, the decoder on the std type file and on cases of every kind of
//! finding built from it, the principles and the order of the findings, properties on edited
//! trees, the registry, the member lookups, the byte properties of the type file and of its
//! digest file, and the agreement of the hand-made tree, model and registries with the file
//! and with each other; and the builders of the stage-2 contracts. Contract 24: the widened
//! surface, the lookups of the safe state, the effect and the stream, the staged std pack's
//! files against their fixtures, the stage-1 decoder's answer for them, and the rules the std
//! types satisfy. Contract 26: the member commands, the registry of packs and its lookups, the
//! search table and the strength order, the pin lookups, and the hand-made registry values and
//! parts. Contract 30: the demo pack's type file, its digest file, its group command, its unit
//! table and the registry of the demo project.
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

#[cfg(not(feature = "fixtures"))]
compile_error!(
    "the hbs_catalog tests read the type file through hbs_catalog::fixtures: run cargo with --all-features"
);

#[cfg(feature = "fixtures")]
mod builders;
#[cfg(feature = "fixtures")]
mod cases;
#[cfg(feature = "fixtures")]
mod commands;
#[cfg(feature = "fixtures")]
mod decode;
#[cfg(feature = "fixtures")]
mod demo_pack;
#[cfg(feature = "fixtures")]
mod device_type;
#[cfg(feature = "fixtures")]
mod diagnostics;
#[cfg(feature = "fixtures")]
mod forms;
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
mod registry;
#[cfg(feature = "fixtures")]
mod s2_surface;
#[cfg(feature = "fixtures")]
mod safe_lookup;
#[cfg(feature = "fixtures")]
mod search;
#[cfg(feature = "fixtures")]
mod std_files;
#[cfg(feature = "fixtures")]
mod std_stage_one;
#[cfg(feature = "fixtures")]
mod std_types;
#[cfg(feature = "fixtures")]
mod support;
#[cfg(feature = "fixtures")]
mod surface;
#[cfg(feature = "fixtures")]
mod type_file;
