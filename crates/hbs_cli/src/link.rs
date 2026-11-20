//! The link to the simulator host (`hbs_cli.md` section 9, I12, HB-11).
//!
//! This module is the only one that holds the `hbs_rpc` connection of a run, and its entry
//! for a device call is the only one: it takes a `hbs_engine::CheckedCall` by value, opens
//! it with `into_parts` and sends it once as `device.invoke`. No other module of this crate
//! names the connection, the launch of the simulator or the invoke method; the test
//! `link` of `tests/hbs_cli.rs` checks that from the sources.
//!
//! Empty in the contract skeleton. The implementation package S1-15 writes it.
