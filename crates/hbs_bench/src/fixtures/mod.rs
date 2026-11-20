//! Hand-made fixtures of contract 16 (plan C-2): values built by hand, behind the feature
//! `fixtures`. No product path calls them.
//!
//! - The DUT files of the slice, embedded: two DUT profiles and two simulation models
//!   (`fixtures/s1/project/duts/`), and their digest file.
//! - `tree_<file>()`: the tree `hbs_files::parse_toml` must give for each file, built by hand
//!   with `hbs_schema::fixtures::TreeBuilder` over the embedded text.
//! - `dut_<id>()` and `sim_<id>()`: the models the decoders must give for those trees, written
//!   as struct literals.
//! - `digest_<file>()`: the digests of the four files.
//! - [`dut_no_feeds`] and [`dut_two_roles`]: profiles of the process-free cases, which exist
//!   only as values.
//! - The builders of the plain structs a stage-2 contract widens ([`sim_model`],
//!   [`initial_state`], [`rule`], [`dut_profile`], [`rail`], [`role`], [`limit_binding`]):
//!   the value with every member a later contract adds "nothing declared" (S2-C plan W-3).
//!
//! Nothing here calls a decoder or a parser. A helper that is given something it cannot build
//! stops with a `panic!` that names the fixture and the piece that is wrong.

mod builders;
mod files;
mod models;

pub use builders::{dut_profile, initial_state, limit_binding, rail, role, rule, sim_model};

pub use files::{
    TEXT_DIGESTS_DUTS, TEXT_DUT_BOARD_A, TEXT_DUT_BOARD_A_FOREIGN, TEXT_SIM_BOARD_A,
    TEXT_SIM_BOARD_A_FOREIGN, digest_dut_board_a, digest_dut_board_a_foreign, digest_sim_board_a,
    digest_sim_board_a_foreign, tree_dut_board_a, tree_dut_board_a_foreign, tree_sim_board_a,
    tree_sim_board_a_foreign,
};
pub use models::{
    dut_board_a, dut_board_a_foreign, dut_no_feeds, dut_two_roles, sim_board_a, sim_board_a_foreign,
};
