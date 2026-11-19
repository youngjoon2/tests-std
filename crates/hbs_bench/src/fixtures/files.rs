//! The DUT files of the slice, embedded, with the trees and digests of each.
//!
//! Every tree is declared in file order with `TreeBuilder`, which checks each declared token
//! against the text and refuses a text that holds more than was declared.

use hbs_schema::fixtures::{TreeBuilder, TreeItem};
use hbs_schema::{Digest, Tree};

/// `fixtures/s1/project/duts/board_a.dut.toml`: the DUT profile of the slice.
pub const TEXT_DUT_BOARD_A: &str =
    include_str!("../../../../fixtures/s1/project/duts/board_a.dut.toml");
/// `fixtures/s1/project/duts/board_a.sim.toml`: its simulation model.
pub const TEXT_SIM_BOARD_A: &str =
    include_str!("../../../../fixtures/s1/project/duts/board_a.sim.toml");
/// `fixtures/s1/project/duts/board_a_foreign.dut.toml`: the same profile under another name,
/// pointing at the model below.
pub const TEXT_DUT_BOARD_A_FOREIGN: &str =
    include_str!("../../../../fixtures/s1/project/duts/board_a_foreign.dut.toml");
/// `fixtures/s1/project/duts/board_a_foreign.sim.toml`: the same rule and a foreign start
/// state of the supply twin.
pub const TEXT_SIM_BOARD_A_FOREIGN: &str =
    include_str!("../../../../fixtures/s1/project/duts/board_a_foreign.sim.toml");

/// The digest file of the four files: `fixtures/s1/digests/duts.txt`.
pub const TEXT_DIGESTS_DUTS: &str = include_str!("../../../../fixtures/s1/digests/duts.txt");

/// The tree of `board_a.dut.toml`.
pub fn tree_dut_board_a() -> Tree {
    tree_profile("tree_dut_board_a", TEXT_DUT_BOARD_A, "board_a")
}

/// The tree of `board_a_foreign.dut.toml`.
pub fn tree_dut_board_a_foreign() -> Tree {
    tree_profile(
        "tree_dut_board_a_foreign",
        TEXT_DUT_BOARD_A_FOREIGN,
        "board_a_foreign",
    )
}

/// The two profiles have the same keys in the same order; only the name and the model's file
/// name differ.
fn tree_profile(fixture: &str, text: &str, profile: &str) -> Tree {
    TreeBuilder::new(fixture, text)
        .pair("schema", TreeItem::integer(1))
        .pair("name", TreeItem::text(profile))
        .pair("sim", TreeItem::text(&format!("{profile}.sim.toml")))
        .header(&["rail", "vbat"])
        .pair("nominal", TreeItem::text("12 V"))
        .pair("min", TreeItem::text("6 V"))
        .pair("max", TreeItem::text("16 V"))
        .pair("max_current", TreeItem::text("3 A"))
        .header(&["role", "main"])
        .pair("type", TreeItem::text("supply"))
        .pair("feeds", TreeItem::text("vbat"))
        .finish()
}

/// The tree of `board_a.sim.toml`.
pub fn tree_sim_board_a() -> Tree {
    rule(TreeBuilder::new("tree_sim_board_a", TEXT_SIM_BOARD_A)).finish()
}

/// The tree of `board_a_foreign.sim.toml`: the start state of `main`, then the same rule.
pub fn tree_sim_board_a_foreign() -> Tree {
    let start = TreeBuilder::new("tree_sim_board_a_foreign", TEXT_SIM_BOARD_A_FOREIGN)
        .header(&["initial", "main"])
        .pair("voltage", TreeItem::text("30 V"))
        .pair("limit", TreeItem::text("5 A"));
    rule(start).finish()
}

/// The one rule both models hold.
fn rule(builder: TreeBuilder<'_>) -> TreeBuilder<'_> {
    builder
        .array_header(&["rule"])
        .pair(
            "when",
            TreeItem::array(vec![
                TreeItem::text("main.output == on"),
                TreeItem::text("main.voltage >= 9 V"),
            ]),
        )
        .pair("after", TreeItem::text("300 ms"))
        .pair(
            "draw",
            TreeItem::inline(vec![
                ("role", TreeItem::text("main")),
                ("current", TreeItem::text("250 mA")),
            ]),
        )
}

// Digests of the four files, as `fixtures/s1/digests/duts.txt` lists them.

pub fn digest_dut_board_a() -> Digest {
    digest(
        "digest_dut_board_a",
        "sha256:3173ba07b5c71a3332a68573292abb667b8eb144b1f5fbf1171d7dfe9e4aff6c",
    )
}

pub fn digest_sim_board_a() -> Digest {
    digest(
        "digest_sim_board_a",
        "sha256:1446f334f5d7cd2dcb114e1ac3f5becc9f222967b345d1b337f2b92b2b0cf7a8",
    )
}

pub fn digest_dut_board_a_foreign() -> Digest {
    digest(
        "digest_dut_board_a_foreign",
        "sha256:58ab00eae3c4d37d43fb53123292d42c41e8ebccdf719878ab884ef14adc43a8",
    )
}

pub fn digest_sim_board_a_foreign() -> Digest {
    digest(
        "digest_sim_board_a_foreign",
        "sha256:83db6165d195a276f392ef19dc34407d53927244b3f014f7245bdb862d5b1368",
    )
}

fn digest(fixture: &str, text: &str) -> Digest {
    match Digest::new(text) {
        Some(digest) => digest,
        None => panic!("hbs_bench::fixtures::{fixture}: `{text}` is not a digest"),
    }
}
