//! Integration tests of the contract-17 skeleton: the listed traits, the spelling table of the
//! decode kinds, the stage stubs, the functions delivered working (lookup and the member
//! lookups), the byte properties of the type file and of its digest file, and the agreement of
//! the hand-made tree, model and registries with the file and with each other.
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

#[cfg(not(feature = "fixtures"))]
compile_error!(
    "the hbs_catalog tests read the type file through hbs_catalog::fixtures: run cargo with --all-features"
);

#[cfg(feature = "fixtures")]
mod device_type;
#[cfg(feature = "fixtures")]
mod forms;
#[cfg(feature = "fixtures")]
mod kind;
#[cfg(feature = "fixtures")]
mod registry;
#[cfg(feature = "fixtures")]
mod skeleton;
#[cfg(feature = "fixtures")]
mod support;
#[cfg(feature = "fixtures")]
mod surface;
#[cfg(feature = "fixtures")]
mod type_file;
