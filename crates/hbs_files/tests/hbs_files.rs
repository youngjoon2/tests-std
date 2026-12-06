//! Integration tests of contract 16 (files part): reading TOML into ranged trees, input
//! files, the two path rules and the digests; the fixture `product_place` of the stage-2
//! contracts (S2-C plan W-5); and contract 23: excerpts, the project root, file kinds, pack
//! digests, the data files of the example project and their decoding, profile chains, pack
//! discovery, range patches with their locality property, image segments, imports, and the
//! functions that were stage stubs; and contract 24: the digests and the place of the
//! std pack's files, and the digest of the example's simulation model. Contract 26: the
//! registry content digest, the stage-2 lines of the run input digest, the blocks of
//! `fixtures/s2/digests/registry.txt`, and the loader over the repository and its cases.
//! Contract 30: the files of the demo project, their digests, its pack and registry digests,
//! and its project root; and the digests of the scenario texts of contract 29. Contract change
//! S2-C4: the places of the app, and the excerpts of the load problems from their own bytes.
//! Contract change S3-CS: the user pack place (discovery, the pins, the selection of a version)
//! and the check of the product packs. Contract change KEY-C: the row patches of the key file
//! (`rows`, and their locality property in `locality`).
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

// The pack archive of ADR 0060: zips made by hand (`hbs_files::fixtures::zip`), read through
// the pinned handle of Windows.
#[cfg(all(windows, feature = "fixtures"))]
mod archive;
mod bench_layers;
#[cfg(feature = "fixtures")]
mod calc_declarations;
#[cfg(feature = "fixtures")]
mod chains;
mod data_files;
#[cfg(feature = "fixtures")]
mod demo_files;
#[cfg(feature = "fixtures")]
mod descriptors;
mod digests;
#[cfg(feature = "fixtures")]
mod discovery;
#[cfg(feature = "fixtures")]
mod example_files;
mod excerpts;
mod file_kinds;
mod fixture_files;
#[cfg(feature = "fixtures")]
mod images;
mod imports;
mod input_files;
mod input_limits;
mod language;
#[cfg(feature = "fixtures")]
mod load_cases;
mod locality;
#[cfg(feature = "fixtures")]
mod model_file;
mod pack_digests;
mod patches;
mod path_rules;
mod places;
#[cfg(feature = "fixtures")]
mod product_check;
#[cfg(feature = "fixtures")]
mod product_place;
#[cfg(feature = "fixtures")]
mod project_root;
mod refusals;
#[cfg(feature = "fixtures")]
mod registry_digests;
#[cfg(feature = "fixtures")]
mod registry_load;
mod robustness;
mod rows;
mod rules;
mod run_inputs;
mod saves;
mod shared_decode;
#[cfg(feature = "fixtures")]
mod skeleton;
#[cfg(feature = "fixtures")]
mod std_pack_files;
mod suites;
mod support;
mod surface;
mod trees;
#[cfg(feature = "fixtures")]
mod user_place;
mod values;

#[cfg(windows)]
mod install;
mod review_profile;
