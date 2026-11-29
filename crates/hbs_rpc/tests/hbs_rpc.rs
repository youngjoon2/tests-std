//! Integration tests of `hbs_rpc`: the crate's one integration test target (design 12 artifact
//! policy, `integrationTests` in `tools/policy/layers.json`). A second `.rs` file directly under
//! `tests\` would be a second target.
//!
//! The process tests start this executable again, as their peer (`--exact
//! support::peer::entry`, `--exact mcp::peer::entry`) and as the worker of their supervisor, so
//! each names a test by its full path from this root.

mod contract;
mod mcp;
// The peer and the supervision of the process tests, shared by `mcp` and `transport`.
// Assertions and fixture setup may panic in test code (LN-3).
#[cfg(windows)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod support;
mod transport;
