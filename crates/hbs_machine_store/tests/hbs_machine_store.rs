//! Integration tests of `hbs_machine_store`: the crate's one integration test target.
//! Its contract row adds the modules; a second `.rs` file directly under `tests\` would be a
//! second target.

#[cfg(feature = "fixtures")]
mod contract;

#[cfg(feature = "fixtures")]
mod storage;
