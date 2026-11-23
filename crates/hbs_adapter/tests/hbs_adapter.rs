//! Integration tests of `hbs_adapter`: the crate's one integration test target.
//! Its contract row adds the modules; a second `.rs` file directly under `tests\` would be a
//! second target.

#![cfg(test)]
mod contract;
mod plans;
mod serving;
