//! Hand-made fixtures of contracts 16 and 23 (plan C-2): values built by hand, behind the
//! feature `fixtures`. No product path calls them.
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
//! - The TOML files of the example project (`fixtures/s2/example/`, contract 23), embedded,
//!   with the values the decoders of contract 23 must give for them ([`project_example`],
//!   [`dut_ecu_a`], [`dut_ecu_b`], [`bench_desk3`], [`manifest_relay8`]), their digests and
//!   digest file, and the devices `desk3` would report when opened ([`opened_desk3`]). No tree
//!   fixture is written for a stage-2 file: the wave package declares the trees its tests need
//!   (S2-C plan, annex B OD-D-16).
//! - The simulation model of the example project (contract 24): the text of
//!   `fixtures/s2/example/duts/ecu_a.sim.toml` and of its digest file, its digest, and the
//!   model the decoder of contract 24 must give for it ([`sim_ecu_a`]).
//! - The files of the demo project this crate decodes (`fixtures/s2/demo/`, contract 30),
//!   embedded, with their digests and the values the decoders must give for them
//!   ([`project_demo`], [`manifest_demo`], [`dut_rig_a`], [`sim_rig_a`]).
//!
//! Nothing here calls a decoder or a parser. A helper that is given something it cannot build
//! stops with a `panic!` that names the fixture and the piece that is wrong.

mod builders;
mod demo;
mod demo_descriptor;
mod demo_v2;
mod descriptor;
mod descriptor_corpus;
mod example;
mod files;
mod models;

pub use builders::{dut_profile, initial_state, limit_binding, rail, role, rule, sim_model};
pub use demo_descriptor::descriptor_demo_fan;
pub use demo_v2::{
    TEXT_DESCRIPTOR_DEMO_FAN, TEXT_MANIFEST_DEMO_V2, TEXT_PROJECT_DEMO_V2, manifest_demo_v2,
    project_demo_v2,
};
pub use descriptor::{descriptor_relay8, tree_descriptor_relay8};
pub use descriptor_corpus::{DESCRIPTOR_CORPUS, DescriptorCase, TEXT_DIGESTS_DESCRIPTORS};

pub use demo::{
    TEXT_DUT_RIG_A, TEXT_MANIFEST_DEMO, TEXT_PROJECT_DEMO, TEXT_SIM_RIG_A, digest_dut_rig_a,
    digest_manifest_demo, digest_project_demo, digest_sim_rig_a, dut_rig_a, manifest_demo,
    project_demo, sim_rig_a,
};

pub use example::{
    TEXT_BENCH_DESK3, TEXT_DESCRIPTOR_RELAY8, TEXT_DIGESTS_EXAMPLE, TEXT_DUT_ECU_A, TEXT_DUT_ECU_B,
    TEXT_MANIFEST_RELAY8, TEXT_PROJECT_EXAMPLE, bench_desk3, digest_bench_desk3,
    digest_descriptor_relay8, digest_dut_ecu_a, digest_dut_ecu_b, digest_manifest_relay8,
    digest_project_example, dut_ecu_a, dut_ecu_b, manifest_relay8, opened_desk3, project_example,
};
pub use files::{
    TEXT_DIGESTS_DUTS, TEXT_DUT_BOARD_A, TEXT_DUT_BOARD_A_FOREIGN, TEXT_SIM_BOARD_A,
    TEXT_SIM_BOARD_A_FOREIGN, digest_dut_board_a, digest_dut_board_a_foreign, digest_sim_board_a,
    digest_sim_board_a_foreign, tree_dut_board_a, tree_dut_board_a_foreign, tree_sim_board_a,
    tree_sim_board_a_foreign,
};
pub use models::{
    TEXT_DIGESTS_MODEL, TEXT_SIM_ECU_A, digest_sim_ecu_a, dut_board_a, dut_board_a_foreign,
    dut_no_feeds, dut_two_roles, sim_board_a, sim_board_a_foreign, sim_ecu_a,
};
