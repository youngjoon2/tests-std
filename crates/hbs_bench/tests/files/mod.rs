//! The DUT files of the slice (`fixtures/s1/project/duts/`) and their digest file: the byte
//! properties the contract fixes and the content plan 1.2 gives.

use hbs_bench::fixtures::{
    TEXT_DIGESTS_DUTS, TEXT_DUT_BOARD_A, TEXT_DUT_BOARD_A_FOREIGN, TEXT_SIM_BOARD_A,
    TEXT_SIM_BOARD_A_FOREIGN, digest_dut_board_a, digest_dut_board_a_foreign, digest_sim_board_a,
    digest_sim_board_a_foreign,
};
use hbs_schema::Digest;

use crate::support::lines;

/// Each file with its name, its length in bytes and its number of lines, counted by hand.
const FILES: [(&str, &str, usize, usize); 4] = [
    ("board_a.dut.toml", TEXT_DUT_BOARD_A, 172, 13),
    ("board_a.sim.toml", TEXT_SIM_BOARD_A, 123, 4),
    (
        "board_a_foreign.dut.toml",
        TEXT_DUT_BOARD_A_FOREIGN,
        188,
        13,
    ),
    ("board_a_foreign.sim.toml", TEXT_SIM_BOARD_A_FOREIGN, 170, 8),
];

#[test]
fn every_file_is_lf_text_without_byte_order_mark_that_ends_with_one_line_feed() {
    for (file, text, _, _) in FILES {
        assert!(!text.starts_with('\u{feff}'), "{file}: byte order mark");
        assert!(!text.contains('\r'), "{file}: carriage return");
        assert!(text.ends_with('\n'), "{file}: no final line feed");
        assert!(!text.ends_with("\n\n"), "{file}: blank line at the end");
    }
}

#[test]
fn every_file_has_no_tab_no_indentation_no_trailing_space_and_no_comment() {
    for (file, text, _, _) in FILES {
        assert!(!text.contains('\t'), "{file}: tab");
        assert!(!text.contains('#'), "{file}: comment");
        for (line, number) in lines(text).into_iter().zip(1..) {
            assert!(!line.ends_with(' '), "{file}:{number}: trailing space");
            assert!(!line.starts_with(' '), "{file}:{number}: indentation");
        }
    }
}

#[test]
fn every_file_has_its_length_and_its_number_of_lines() {
    for (file, text, length, count) in FILES {
        assert_eq!(text.len(), length, "{file}");
        assert_eq!(lines(text).len(), count, "{file}");
    }
}

/// Plan 1.2: `schema = 1`, `name`, `sim`, `[rail.vbat]` with four voltages and currents,
/// `[role.main]` of type `supply` fed by `vbat`. No other key.
#[test]
fn board_a_dut_is_the_profile_of_the_plan() {
    let expected = [
        "schema = 1",
        "name = \"board_a\"",
        "sim = \"board_a.sim.toml\"",
        "",
        "[rail.vbat]",
        "nominal = \"12 V\"",
        "min = \"6 V\"",
        "max = \"16 V\"",
        "max_current = \"3 A\"",
        "",
        "[role.main]",
        "type = \"supply\"",
        "feeds = \"vbat\"",
    ];
    assert_eq!(lines(TEXT_DUT_BOARD_A), expected);
}

/// Plan 1.2: one `[[rule]]` that draws current.
#[test]
fn board_a_sim_is_the_one_rule_of_the_plan() {
    let expected = [
        "[[rule]]",
        "when = [\"main.output == on\", \"main.voltage >= 9 V\"]",
        "after = \"300 ms\"",
        "draw = { role = \"main\", current = \"250 mA\" }",
    ];
    assert_eq!(lines(TEXT_SIM_BOARD_A), expected);
}

/// Plan 1.2: the foreign profile differs from `board_a` only in `name` and `sim`.
#[test]
fn the_foreign_profile_differs_from_board_a_in_the_name_and_the_model_only() {
    let board = lines(TEXT_DUT_BOARD_A);
    let foreign = lines(TEXT_DUT_BOARD_A_FOREIGN);
    assert_eq!(board.len(), foreign.len());
    let differing: Vec<usize> = (0..board.len())
        .filter(|index| board[*index] != foreign[*index])
        .map(|index| index + 1)
        .collect();
    assert_eq!(differing, [2, 3]);
    assert_eq!(foreign[1], "name = \"board_a_foreign\"");
    assert_eq!(foreign[2], "sim = \"board_a_foreign.sim.toml\"");
}

/// Plan 1.2: the foreign model is the rule of `board_a` plus a start state of the twin of
/// `main` at 30 V and 5 A.
#[test]
fn the_foreign_model_is_a_start_state_and_then_the_rule_of_board_a() {
    let foreign = lines(TEXT_SIM_BOARD_A_FOREIGN);
    assert_eq!(
        foreign[..4],
        [
            "[initial.main]",
            "voltage = \"30 V\"",
            "limit = \"5 A\"",
            ""
        ]
    );
    assert_eq!(foreign[4..], lines(TEXT_SIM_BOARD_A));
}

/// `fixtures/s1/digests/duts.txt`: the version line, then one line per file,
/// `sha256:<64 hex>`, two spaces, the path from the root of the repository.
#[test]
fn the_digest_file_lists_the_four_files_with_the_digests_of_the_fixtures() {
    let fixtures = [
        ("board_a.dut.toml", digest_dut_board_a()),
        ("board_a.sim.toml", digest_sim_board_a()),
        ("board_a_foreign.dut.toml", digest_dut_board_a_foreign()),
        ("board_a_foreign.sim.toml", digest_sim_board_a_foreign()),
    ];
    assert!(!TEXT_DIGESTS_DUTS.contains('\r'));
    assert!(!TEXT_DIGESTS_DUTS.starts_with('\u{feff}'));
    assert!(TEXT_DIGESTS_DUTS.ends_with('\n'));
    let listed = lines(TEXT_DIGESTS_DUTS);
    assert_eq!(listed[0], "hbs-digests 1");
    assert_eq!(listed.len(), 1 + fixtures.len());
    for (line, (file, fixture)) in listed[1..].iter().zip(&fixtures) {
        let (digest, path) = line
            .split_once("  ")
            .unwrap_or_else(|| panic!("no two spaces in `{line}`"));
        assert_eq!(path, format!("fixtures/s1/project/duts/{file}"));
        assert_eq!(Digest::new(digest).as_ref(), Some(fixture), "{file}");
    }
}

/// Four files, four digests: a digest copied to the wrong file shows here.
#[test]
fn no_two_files_have_the_same_text_or_the_same_digest() {
    let digests = [
        digest_dut_board_a(),
        digest_sim_board_a(),
        digest_dut_board_a_foreign(),
        digest_sim_board_a_foreign(),
    ];
    for index in 0..FILES.len() {
        for other in index + 1..FILES.len() {
            assert_ne!(FILES[index].1, FILES[other].1);
            assert_ne!(digests[index], digests[other]);
        }
    }
}
