//! Integration tests of `hbs_view_command`: the crate's one integration test target.
//! Its contract row adds the modules; a second `.rs` file directly under `tests\` would be a
//! second target.
#[cfg(not(feature = "fixtures"))]
compile_error!("run the contract 56 tests with --all-features");
#[cfg(feature = "fixtures")]
mod form;
#[cfg(feature = "fixtures")]
mod support;
#[cfg(feature = "fixtures")]
mod surface;
