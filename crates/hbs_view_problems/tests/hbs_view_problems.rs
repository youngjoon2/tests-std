//! Windowless integration tests of contract 57.
#[cfg(not(feature = "fixtures"))]
compile_error!("run the contract 57 tests with --all-features");
#[cfg(feature = "fixtures")]
mod problems;
#[cfg(feature = "fixtures")]
mod support;
#[cfg(feature = "fixtures")]
mod surface;
